// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
//! Artist-facing correction regression on the production Canvas and plugin compiler.
//! Require a software Vulkan adapter in QA rather than passing by silently skipping.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
use procraft_engine::document::{Document, LayerFilter};
use procraft_gpu::{Canvas, Filter, FilterReach, FilterTable, Gpu, LayerFilterProgram, read_layer_table_filter};
use std::collections::HashMap;

fn synthetic(width: u32, height: u32) -> Vec<u8> {
    (0..width * height)
        .flat_map(|i| {
            let (x, y) = (i % width, i / width);
            let a = [0u32, 1, 17, 64, 127, 191, 255][((x / 2 + y / 3) % 7) as usize];
            let colour = [(17 * x + 3 * y) % 256, (5 * x + 19 * y) % 256, (31 * x + 7 * y) % 256];
            [
                ((colour[0] * a + 127) / 255) as u8,
                ((colour[1] * a + 127) / 255) as u8,
                ((colour[2] * a + 127) / 255) as u8,
                a as u8,
            ]
        })
        .collect()
}

fn same_alpha_and_valid(actual: &[u8], original: &[u8]) {
    assert_eq!(actual.len(), original.len());
    for (a, b) in actual.chunks_exact(4).zip(original.chunks_exact(4)) {
        assert_eq!(a[3], b[3]);
        assert!(a[..3].iter().all(|&v| v <= a[3]), "invalid premultiplied sample {a:?}");
    }
}

#[test]
fn shipped_curves_layer_is_exactly_neutral_on_translucent_artwork() {
    const W: u32 = 256;
    const H: u32 = 31;
    let gpu = Gpu::headless_software().expect("software GPU required");
    let mut doc = Document::new(W, H);
    doc.background_visible = false;
    let base = doc.current();
    // Every alpha from 0 through 255, with varying straight colour ratios. Explicitly place
    // the two ordinary samples that demonstrated the original rounding artefact.
    let mut input: Vec<u8> = (0..W * H)
        .flat_map(|i| {
            let a = i % W;
            let y = i / W;
            let c = [(a * 73 + 23 * y) % 256, (a * 17 + 79 * y) % 256, (a * 41 + 53 * y) % 256];
            [((c[0] * a + 127) / 255) as u8, ((c[1] * a + 127) / 255) as u8, ((c[2] * a + 127) / 255) as u8, a as u8]
        })
        .collect();
    input[..8].copy_from_slice(&[140, 41, 64, 191, 129, 108, 10, 191]);
    let mut canvas = Canvas::new(&gpu, &doc).unwrap();
    canvas.put_layer(base, input.clone());
    canvas.render_finished(&gpu, &mut doc);
    let before = canvas.read_composite(&gpu).unwrap();

    // Compile the real checked-in plugin with the actual released host/table interface,
    // rather than merely compiling a miniature reproduction of its math.
    let src = include_str!("../../../plugins/infinite-plugins/filters/curves.wgsl");
    let program = gpu.make_filter(read_layer_table_filter(src, &[]).unwrap()).unwrap();
    let name = "audit.curves";
    let filter_id = doc.add_filter_layer(LayerFilter::new(name, []), "Curves");
    canvas.set_layer_filters(HashMap::from([(
        name.to_owned(),
        LayerFilterProgram {
            program,
            values: Vec::new(),
            reach: FilterReach::Within(0.0),
            table: Some(("curves".to_owned(), FilterTable::Curves { channels: 5 })),
        },
    )]));
    canvas.invalidate();
    canvas.render_finished(&gpu, &mut doc);
    assert_eq!(canvas.read_composite(&gpu).unwrap(), before, "identity curves changed artwork");

    // Nontrivial real edit is still applied, alpha remains intact, and lower-layer pixels
    // remain non-destructive. Resetting the curve restores exactly the original appearance.
    assert!(doc.set_filter_table(filter_id, "curves.1", &[0., 1., 1., 0.]));
    canvas.invalidate();
    canvas.render_finished(&gpu, &mut doc);
    let edited = canvas.read_composite(&gpu).unwrap();
    assert_ne!(edited, before, "a real red curve edit did not affect the image");
    same_alpha_and_valid(&edited, &before);
    assert_eq!(canvas.read_layer(&gpu, base).unwrap(), input);
    assert!(doc.set_filter_table(filter_id, "curves.1", &[0., 0., 1., 1.]));
    canvas.invalidate();
    canvas.render_finished(&gpu, &mut doc);
    assert_eq!(canvas.read_composite(&gpu).unwrap(), before, "reset curve left colour drift");
    assert_eq!(gpu.errors(), 0);
}

#[test]
fn built_in_adjustments_preserve_identity_selection_and_history() {
    const W: u32 = 37;
    const H: u32 = 29;
    let gpu = Gpu::headless_software().expect("software GPU required");
    let mut doc = Document::new(W, H);
    doc.background_visible = false;
    let layer = doc.current();
    let input = synthetic(W, H);
    let mut canvas = Canvas::new(&gpu, &doc).unwrap();
    canvas.put_layer(layer, input.clone());
    canvas.render_finished(&gpu, &mut doc);
    let before = canvas.read_layer(&gpu, layer).unwrap();
    assert_eq!(before, input);
    let lut: Vec<u8> = (0u8..=255).flat_map(|x| [x; 4]).collect();

    // The default slider positions must not alter any premultiplied pixels.
    for filter in [
        Filter::Hsb { hue: 0., saturation: 1., brightness: 0. },
        Filter::Curves,
        Filter::GradientMap { amount: 0. },
        Filter::Sharpen { amount: 0. },
        Filter::Blur { sigma: 0. },
    ] {
        canvas.set_table(&gpu, &lut);
        canvas.begin_transform(layer);
        canvas.set_filter(filter);
        canvas.render_finished(&gpu, &mut doc);
        assert_eq!(canvas.read_layer(&gpu, layer).unwrap(), before, "neutral {filter:?}");
        canvas.end_transform(false);
        canvas.render_finished(&gpu, &mut doc);
    }

    // A real saturation adjustment changes only fully selected pixels, leaves alpha unchanged,
    // and matches the documented Rec.601 luma. The undo and redo must restore exact RGBA bytes.
    let mask: Vec<u8> = (0..W * H).map(|i| if i % W < W / 2 { 0 } else { 255 }).collect();
    canvas.set_selection(&gpu, Some(&mask));
    let steps = canvas.undo_steps();
    canvas.begin_transform(layer);
    canvas.set_filter(Filter::Hsb { hue: 0., saturation: 0., brightness: 0. });
    canvas.render_finished(&gpu, &mut doc);
    let adjusted = canvas.read_layer(&gpu, layer).unwrap();
    same_alpha_and_valid(&adjusted, &before);
    assert_ne!(adjusted, before);
    for ((a, b), &chosen) in adjusted.chunks_exact(4).zip(before.chunks_exact(4)).zip(&mask) {
        if chosen == 0 {
            assert_eq!(a, b, "outside selection");
        } else {
            let l = (0.299 * f32::from(b[0]) + 0.587 * f32::from(b[1]) + 0.114 * f32::from(b[2])).round() as u8;
            assert!(a[..3].iter().all(|&v| v.abs_diff(l) <= 1), "wrong grayscale {a:?}, expected {l}");
        }
    }
    canvas.end_transform(true);
    canvas.render_finished(&gpu, &mut doc);
    assert_eq!(canvas.undo_steps(), steps + 1);
    canvas.undo();
    canvas.render_finished(&gpu, &mut doc);
    assert_eq!(canvas.read_layer(&gpu, layer).unwrap(), before);
    canvas.redo();
    canvas.render_finished(&gpu, &mut doc);
    assert_eq!(canvas.read_layer(&gpu, layer).unwrap(), adjusted);

    // Alpha-locked spatial filter and cancellation at an ordinary size (odd rows).
    canvas.set_selection(&gpu, None);
    canvas.set_filter_keeps_alpha(true);
    canvas.begin_transform(layer);
    canvas.set_filter(Filter::Blur { sigma: 2. });
    canvas.render_finished(&gpu, &mut doc);
    let blurred = canvas.read_layer(&gpu, layer).unwrap();
    same_alpha_and_valid(&blurred, &adjusted);
    assert_ne!(blurred, adjusted);
    canvas.end_transform(false);
    canvas.render_finished(&gpu, &mut doc);
    assert_eq!(canvas.read_layer(&gpu, layer).unwrap(), adjusted);
    assert_eq!(gpu.errors(), 0);
    assert!(!gpu.is_lost());
}
