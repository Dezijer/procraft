// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
//! A zero-ink screen must not stain white artwork, and nonzero inks still render.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
use procraft_engine::document::{Document, LayerFilter};
use procraft_gpu::{Canvas, Filter, FilterReach, Gpu, LayerFilterProgram, read_layer_filter};
use std::collections::HashMap;
const W: u32 = 83;
const H: u32 = 61;

fn white() -> Vec<u8> {
    (0..W * H)
        .flat_map(|i| {
            let a = [0, 1, 17, 64, 127, 191, 255][(i % 7) as usize];
            [a; 4]
        })
        .collect()
}
fn gray() -> Vec<u8> {
    [128u8, 128, 128, 255].repeat((W * H) as usize)
}
fn gray_changed(actual: &[u8], before: &[u8]) {
    assert_ne!(actual, before, "positive ink fixture did not render dots");
    assert_eq!(actual.len(), before.len());
    for (p, q) in actual.chunks_exact(4).zip(before.chunks_exact(4)) {
        assert_eq!(p[3], q[3]);
        assert!(p[..3].iter().all(|v| *v <= p[3]));
    }
}

#[test]
fn native_halftone_zero_ink_keeps_white_and_nonzero_ink_prints() {
    let gpu = Gpu::headless_software().expect("software GPU required");
    let mut doc = Document::new(W, H);
    doc.background_visible = false;
    let layer = doc.current();
    let mut canvas = Canvas::new(&gpu, &doc).unwrap();
    for input in [[255u8; 4].repeat((W * H) as usize), white()] {
        canvas.put_layer(layer, input.clone());
        canvas.render_finished(&gpu, &mut doc);
        for kind in 0..=2 {
            canvas.begin_transform(layer);
            canvas.set_filter(Filter::Halftone { pitch: 6., kind });
            canvas.render_finished(&gpu, &mut doc);
            assert_eq!(canvas.read_layer(&gpu, layer).unwrap(), input, "zero ink kind {kind}");
            canvas.end_transform(false);
            canvas.render_finished(&gpu, &mut doc);
        }
    }
    let input = gray();
    canvas.put_layer(layer, input.clone());
    canvas.render_finished(&gpu, &mut doc);
    for kind in 0..=2 {
        canvas.begin_transform(layer);
        canvas.set_filter(Filter::Halftone { pitch: 6., kind });
        canvas.render_finished(&gpu, &mut doc);
        gray_changed(&canvas.read_layer(&gpu, layer).unwrap(), &input);
        canvas.end_transform(false);
        canvas.render_finished(&gpu, &mut doc);
    }
    assert_eq!(gpu.errors(), 0);
}

#[test]
fn shipped_halftone_layer_zero_ink_keeps_white_and_nonzero_ink_prints() {
    let gpu = Gpu::headless_software().expect("software GPU required");
    let mut doc = Document::new(W, H);
    doc.background_visible = false;
    let base = doc.current();
    let mut canvas = Canvas::new(&gpu, &doc).unwrap();
    let input = white();
    canvas.put_layer(base, input.clone());
    canvas.render_finished(&gpu, &mut doc);
    let before = canvas.read_composite(&gpu).unwrap();
    let src = include_str!("../../../plugins/infinite-plugins/filters/halftone.wgsl");
    let program = gpu.make_filter(read_layer_filter(src, &["value".to_owned()]).unwrap()).unwrap();
    let name = "audit.halftone";
    doc.add_filter_layer(LayerFilter::new(name, [("value".to_owned(), 0.5)]), "Halftone");
    canvas.set_layer_filters(HashMap::from([(
        name.to_owned(),
        LayerFilterProgram {
            program,
            values: vec![("value".to_owned(), 0.5)],
            reach: FilterReach::Within(0.),
            table: None,
        },
    )]));
    canvas.invalidate();
    canvas.render_finished(&gpu, &mut doc);
    assert_eq!(canvas.read_composite(&gpu).unwrap(), before);
    let positive = gray();
    canvas.put_layer(base, positive.clone());
    canvas.render_finished(&gpu, &mut doc);
    gray_changed(&canvas.read_composite(&gpu).unwrap(), &positive);
    assert_eq!(canvas.read_layer(&gpu, base).unwrap(), positive);
    assert_eq!(gpu.errors(), 0);
}
