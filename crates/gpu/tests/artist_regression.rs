//! Independent downstream quality-audit fixtures. Only uses synthetic artwork.
//! Fork-specific original test code: LicenseRef-Dezijer-Fork-Only (see LICENSE-FORK.md).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use procraft_engine::brush::Brush;
use procraft_engine::document::{Document, LayerId};
use procraft_engine::geom::Vec2;
use procraft_engine::stroke::Stamp;
use procraft_gpu::{Canvas, Gpu, StrokeStyle, StrokeTool};

fn require_gpu() -> Gpu {
    let gpu = Gpu::headless().expect("headless adapter required; no skipped case counts as a pass");
    eprintln!("checking on {:?}", gpu.adapter.get_info());
    gpu
}

fn compare(got: &[u8], want: &[u8], width: usize, why: &str) {
    assert_eq!(got.len(), want.len(), "{why}: byte count");
    if let Some(first) = got.chunks_exact(4).zip(want.chunks_exact(4)).position(|(a, b)| a != b) {
        let n = got.chunks_exact(4).zip(want.chunks_exact(4)).filter(|(a, b)| a != b).count();
        panic!(
            "{why}: {n} differing pixels; first ({}, {}) {:?} != {:?}",
            first % width,
            first / width,
            &got[first * 4..first * 4 + 4],
            &want[first * 4..first * 4 + 4]
        );
    }
}

fn path(x: f32, y: f32, count: u32, step: f32) -> Vec<Stamp> {
    (0..count)
        .map(|i| Stamp {
            distance: i as f32 * step,
            time_ms: f64::from(i) * 8.0,
            ..Stamp::round(
                Vec2::new(x + i as f32 * step, y + (i as f32 * 0.2).sin() * 4.0),
                12.0,
                0.35 + 0.5 * (i as f32 * 0.18).sin().abs(),
            )
        })
        .collect()
}

fn wet(keep: bool, mode: f32) -> StrokeStyle {
    let mut brush = Brush::round_pen();
    brush.set_setting("wet_dilution", 0.82);
    brush.set_setting("wet_pull", 0.8);
    brush.set_setting("wet_charge", 0.15);
    // Make both a glaze and blending eligible for the resident wet renderer.
    brush.set_setting("wet_edges", 0.2);
    brush.set_setting("rendering_mode", mode);
    brush.set_setting("wet_keep_pigment", if keep { 1.0 } else { 0.0 });
    StrokeStyle::for_brush(&brush, StrokeTool::Paint, [0.85, 0.05, 0.15], 0.8, false)
}
fn lay(
    gpu: &Gpu,
    doc: &mut Document,
    canvas: &mut Canvas,
    layer: LayerId,
    style: StrokeStyle,
    stamps: &[Stamp],
    chunk: usize,
) {
    canvas.begin_stroke(layer, style);
    for stamps in stamps.chunks(chunk) {
        canvas.add_stamps(stamps);
        canvas.render_finished(gpu, doc);
    }
    canvas.end_stroke();
    canvas.render_finished(gpu, doc);
}

#[test]
fn varied_coverage_and_eraser_undo_redo_remain_exact_after_history_packing() {
    let gpu = require_gpu();
    let (w, h) = (333, 129);
    let mut doc = Document::new(w, h);
    doc.background_visible = false;
    let mut canvas = Canvas::new(&gpu, &doc).unwrap();
    let first = doc.current();
    let second = doc.add_layer();
    canvas.set_resident_budget(1 << 28);
    canvas.keep_recent_history(Some(0));
    canvas.render_finished(&gpu, &mut doc);
    let read = |c: &Canvas| -> [Vec<u8>; 3] {
        [c.read_layer(&gpu, first).unwrap(), c.read_layer(&gpu, second).unwrap(), c.read_composite(&gpu).unwrap()]
    };
    let mut history = vec![read(&canvas)];
    let ink = StrokeStyle::new(StrokeTool::Paint, [0.2, 0.4, 0.9], 0.62);
    let eraser = StrokeStyle::new(StrokeTool::Erase, [0.; 3], 0.67);
    // A white stroke is actual pigment on the active layer, not the separate lower layer.
    for (layer, s, y) in [
        (first, ink, 37.0),
        (second, StrokeStyle::new(StrokeTool::Paint, [1.; 3], 0.7), 60.0),
        (second, wet(true, 2.0), 64.0),
        (second, eraser, 68.0),
        (first, wet(false, 2.0), 40.0),
        (second, wet(true, 5.0), 67.0),
    ] {
        lay(&gpu, &mut doc, &mut canvas, layer, s, &path(150.0, y, 64, 2.5), 7);
        let bytes = read(&canvas);
        assert!(bytes != *history.last().unwrap(), "operation did not alter any pixel");
        for pixels in &bytes[..2] {
            assert!(pixels.chunks_exact(4).all(|p| p[..3].iter().all(|v| *v <= p[3])), "invalid premultiplied paint");
        }
        history.push(bytes);
    }
    assert_eq!(canvas.undo_steps(), history.len() - 1);
    canvas.pack_history_now(&gpu);
    assert!(canvas.history_packed_bytes() > 0, "history must actually have been packed");
    for i in (0..history.len() - 1).rev() {
        canvas.undo();
        canvas.render_finished(&gpu, &mut doc);
        for (k, (got, want)) in read(&canvas).iter().zip(&history[i]).enumerate() {
            compare(got, want, w as usize, &format!("undo {i} plane {k}"));
        }
    }
    assert!(!canvas.can_undo());
    for (i, saved) in history.iter().enumerate().skip(1) {
        canvas.redo();
        canvas.render_finished(&gpu, &mut doc);
        for (k, (got, want)) in read(&canvas).iter().zip(saved).enumerate() {
            compare(got, want, w as usize, &format!("redo {i} plane {k}"));
        }
    }
    assert!(!canvas.can_redo());
    // A cancelled wet stroke must not alter either layer or the composite.
    canvas.begin_stroke(second, wet(true, 2.0));
    canvas.add_stamps(&path(155.0, 64.0, 64, 2.5));
    canvas.render_finished(&gpu, &mut doc);
    canvas.cancel_stroke();
    canvas.render_finished(&gpu, &mut doc);
    assert_eq!(canvas.undo_steps(), history.len() - 1);
    for (k, (got, want)) in read(&canvas).iter().zip(history.last().unwrap()).enumerate() {
        compare(got, want, w as usize, &format!("cancel plane {k}"));
    }
    // A new stroke after successful undo must invalidate redo.
    canvas.undo();
    canvas.render_finished(&gpu, &mut doc);
    lay(&gpu, &mut doc, &mut canvas, second, ink, &path(150.0, 42.0, 64, 2.5), 7);
    assert!(!canvas.can_redo(), "redo must not restore an abandoned stroke");
    assert_eq!(gpu.errors(), 0);
    assert!(!gpu.is_lost());
}

#[test]
fn preserve_pigment_consistent_across_gpu_texture_path_and_frame_boundaries() {
    let gpu = require_gpu();
    let (w, h) = (521, 129);
    let run = |mode: f32, keep: bool, textures: bool, chunk: usize, lower_white: bool| {
        let mut doc = Document::new(w, h);
        doc.background_visible = false;
        let mut canvas = Canvas::new(&gpu, &doc).unwrap();
        if lower_white {
            canvas.fill_layer(doc.current(), [255; 3]);
            canvas.render_finished(&gpu, &mut doc);
            doc.add_layer();
        }
        let top = doc.current();
        let before = (0..w * h)
            .flat_map(|i| {
                let x = i % w;
                // Semi-transparent white and opaque blue alongside blank regions.
                match x {
                    210..=225 => [128, 128, 128, 128],
                    286..=301 => [0, 0, 255, 255],
                    _ => [0; 4],
                }
            })
            .collect();
        canvas.put_layer(top, before);
        canvas.render_finished(&gpu, &mut doc);
        canvas.set_wet_textures(textures);
        canvas.set_smudge_tiles(Some(256));
        let samples = path(160.0, 64.0, 130, 1.5);
        canvas.begin_stroke(top, wet(keep, mode));
        for part in samples.chunks(chunk) {
            canvas.add_stamps(part);
            canvas.render_finished(&gpu, &mut doc);
            assert_eq!(canvas.uses_wet_textures(), textures, "renderer silently used the other path");
        }
        canvas.end_stroke();
        canvas.render_finished(&gpu, &mut doc);
        let bytes = canvas.read_layer(&gpu, top).unwrap();
        let i = |x, y| ((y * w + x) * 4) as usize;
        eprintln!(
            "mode={mode}, keep={keep}, textures={textures}, batch={chunk}, lower={lower_white}; empty {:?}, white {:?}, blue {:?}",
            &bytes[i(180, 64)..i(180, 64) + 4],
            &bytes[i(218, 64)..i(218, 64) + 4],
            &bytes[i(294, 64)..i(294, 64) + 4]
        );
        assert_eq!(gpu.errors(), 0);
        assert!(!gpu.is_lost());
        bytes
    };
    assert!(
        gpu.device.features().contains(procraft_gpu::wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)
            && gpu.device.limits().max_storage_textures_per_shader_stage >= 4,
        "audit requires a texture-capable renderer"
    );
    for mode in [2.0, 5.0] {
        let mut legacy = None;
        for keep in [false, true] {
            let all = run(mode, keep, false, 130, false);
            let a = |rgba: &[u8], x: u32| rgba[((64 * w + x) * 4 + 3) as usize];
            if keep {
                assert!(
                    a(&all, 180) > 210 && a(&all, 180) > a(legacy.as_deref().unwrap(), 180),
                    "coverage should survive a stroke over empty canvas"
                );
                assert_eq!(a(&all, 294), 255, "opaque painted pigment must not become transparent");
                assert!(a(&all, 218) > 128, "partly covered painted pigment should gain coverage");
            } else {
                legacy = Some(all.clone());
            }
            compare(&run(mode, keep, false, 7, false), &all, w as usize, "windowed frame batching");
            compare(&run(mode, keep, true, 130, false), &all, w as usize, "texture vs windowed");
            compare(&run(mode, keep, true, 7, false), &all, w as usize, "texture frame batching");
            compare(&run(mode, keep, true, 7, true), &all, w as usize, "lower layer must not be sampled");
        }
    }
}

#[test]
fn painted_artwork_export_preserves_odd_rows_transparency_and_reports_io_failures() {
    use procraft_engine::native::{self, Export, LayerPixels};
    use std::{
        borrow::Cow,
        collections::HashMap,
        io::{self, Write},
    };
    let gpu = require_gpu();
    let (w, h) = (521, 137);
    let mut doc = Document::new(w, h);
    doc.background_visible = false;
    let mut canvas = Canvas::new(&gpu, &doc).unwrap();
    let first = doc.current();
    doc.rename(first, "Pencils");
    let second = doc.add_layer();
    doc.rename(second, "Glazes");
    doc.set_opacity(second, 0.45);
    for (id, style, y) in [
        (first, StrokeStyle::new(StrokeTool::Paint, [0.24, 0.6, 0.8], 0.5), 45.0),
        (second, wet(true, 2.0), 72.0),
        (second, wet(false, 2.0), 76.0),
    ] {
        lay(&gpu, &mut doc, &mut canvas, id, style, &path(120.0, y, 156, 2.0), 16);
    }
    let pixels: HashMap<_, _> =
        [first, second].into_iter().map(|id| (id, canvas.read_layer(&gpu, id).unwrap())).collect();
    let composite = canvas.read_composite(&gpu).unwrap();
    let export = Export {
        document: &doc,
        pixels: &pixels,
        composite: &composite,
        thumbnail_png: &[],
        name: "Color audit",
        author: "",
        strokes: 3,
        tracked_seconds: 15.0,
        seed: 37,
        time_lapse: None,
        reference: None,
        reference_picture: None,
        turns: 0,
    };
    let saved = native::write_to(&export, Vec::new()).expect("export");
    assert!(!saved.is_empty());
    let opened = native::read(&saved).unwrap();
    assert_eq!(opened.name, "Color audit");
    assert_eq!((opened.document.width(), opened.document.height()), (w, h));
    assert!(!opened.document.background_visible);
    for (i, id) in [first, second].into_iter().enumerate() {
        let layer = &opened.document.layers()[i];
        assert_eq!(layer.name, doc.layer(id).unwrap().name);
        assert_eq!(layer.opacity, doc.layer(id).unwrap().opacity);
        let px = &opened.pixels.iter().find(|(l, _)| *l == layer.id).unwrap().1;
        compare(px, &pixels[&id], w as usize, "export and open");
    }
    let mut reopened = opened.document;
    let mut loaded = Canvas::new(&gpu, &reopened).unwrap();
    for (id, px) in opened.pixels {
        loaded.put_layer(id, px);
    }
    loaded.render_finished(&gpu, &mut reopened);
    compare(&loaded.read_composite(&gpu).unwrap(), &composite, w as usize, "recomposite exported drawing");

    struct BrokenRead;
    impl LayerPixels for BrokenRead {
        fn pixels(&self, _: LayerId) -> io::Result<Option<Cow<'_, [u8]>>> {
            Err(io::Error::other("synthetic layer read failure"))
        }
    }
    let broken = Export { pixels: &BrokenRead, ..export };
    assert!(native::write_to(&broken, Vec::new()).is_err());
    // Simulate a full disk, safely in memory: failure must be reported, never success.
    struct FullAfter(usize);
    impl Write for FullAfter {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            if self.0 == 0 {
                return Err(io::Error::other("synthetic disk full"));
            }
            let n = self.0.min(b.len());
            self.0 -= n;
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    for budget in [0, 64, saved.len() / 2, saved.len() - 1] {
        assert!(native::write_to(&export, FullAfter(budget)).is_err(), "write failure at byte {budget} was hidden");
    }
    compare(&canvas.read_composite(&gpu).unwrap(), &composite, w as usize, "failed export must not change source");
    assert_eq!(gpu.errors(), 0);
}

#[test]
fn symmetry_centre_overlap_does_not_double_brush_or_eraser_strength() {
    use procraft_engine::{geom::IRect, mesh::read_obj};
    use procraft_gpu::{MeshView, Orbit, StrokeCarry, wgpu};
    let gpu = require_gpu();
    let side = 128usize;
    let mesh =
        read_obj("v -1 -1 0\nv 1 -1 0\nv 1 1 0\nv -1 1 0\nvt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\nf 1/1 2/2 3/3 4/4\n", None)
            .unwrap();
    let run = |tool: StrokeTool, mirror: bool| {
        let mut view = MeshView::new(&gpu, &mesh, side as u32, wgpu::TextureFormat::Rgba8Unorm);
        view.orbit = Orbit { target: [0., 0., 0.], rotation: Orbit::rotation_of(0., 0.), distance: 3.0, fov: 0.9 };
        view.mirror_paint_x = mirror;
        let mut src = Document::new(128, 128);
        let mut screen = Canvas::new(&gpu, &src).unwrap();
        let pos = Vec2::new(64., 64.);
        // The stroke map is coverage even for an erasing destination stroke.
        let style = StrokeStyle::new(StrokeTool::Paint, [0.1, 0.3, 1.0], 0.45);
        screen.begin_stroke(src.current(), style);
        screen.add_stamps(&[Stamp::round(pos, 8., 1.)]);
        screen.render(&gpu, &mut src, None);
        let mut doc = Document::new(128, 128);
        let mut dst = Canvas::new(&gpu, &doc).unwrap();
        if tool == StrokeTool::Erase {
            dst.fill_layer(doc.current(), [255, 0, 0]);
            dst.render_finished(&gpu, &mut doc);
        }
        let before = dst.read_layer(&gpu, doc.current()).unwrap();
        dst.begin_drawn_stroke(doc.current(), StrokeStyle::new(tool, [0.1, 0.3, 1.0], 0.45));
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        let carry = StrokeCarry {
            part: 0,
            stroke: screen.stroke_view(),
            was: None,
            size: (128, 128),
            bounds: IRect::around(pos, 10.),
            fresh: None,
        };
        let rects = view.carry_stroke(&gpu, &mut encoder, &carry, dst.stroke_target());
        gpu.queue.submit([encoder.finish()]);
        dst.stroke_drawn_in(&rects);
        dst.end_stroke();
        dst.render_finished(&gpu, &mut doc);
        let after = dst.read_layer(&gpu, doc.current()).unwrap();
        assert!(after != before);
        dst.undo();
        dst.render_finished(&gpu, &mut doc);
        compare(&dst.read_layer(&gpu, doc.current()).unwrap(), &before, side, "undo centre/mirror");
        dst.redo();
        dst.render_finished(&gpu, &mut doc);
        compare(&dst.read_layer(&gpu, doc.current()).unwrap(), &after, side, "redo centre/mirror");
        after
    };
    for tool in [StrokeTool::Paint, StrokeTool::Erase] {
        let plain = run(tool, false);
        let mirror = run(tool, true);
        let center = (64 * side + 64) * 4;
        eprintln!("centre plain {:?}, mirrored {:?}", &plain[center..center + 4], &mirror[center..center + 4]);
        assert_eq!(
            &plain[center..center + 4],
            &mirror[center..center + 4],
            "plane of symmetry must not double strength"
        );
        let delta = plain.iter().zip(&mirror).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
        assert!(delta <= 2, "centre brush reflected footprint differs by {delta} byte levels");
    }
    assert_eq!(gpu.errors(), 0);
}
