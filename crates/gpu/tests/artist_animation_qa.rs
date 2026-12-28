//! Synthetic animation pixel/history audit. LicenseRef-Dezijer-Fork-Only (see LICENSE-FORK.md).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use procraft_engine::{
    animation::{self, Animation},
    document::{Document, LayerId, Place},
};
use procraft_gpu::{Canvas, Gpu};

fn gpu() -> Gpu {
    let gpu = Gpu::headless().expect("real shader backend required, not a silent skip");
    eprintln!("{:?}", gpu.adapter.get_info());
    gpu
}
fn image(w: u32, h: u32, x: u32, y: u32, color: [u8; 4]) -> Vec<u8> {
    (0..w * h).flat_map(|i| if i % w == x && i / w == y { color } else { [0; 4] }).collect()
}
fn pixel(p: &[u8], w: u32, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * w + x) * 4) as usize;
    p[at..at + 4].try_into().unwrap()
}
#[test]
fn selecting_a_frame_mask_preserves_the_exact_animation_and_page_picture() {
    let gpu = gpu();
    let (w, h) = (31u32, 17u32);
    let mut doc = Document::new(w, h);
    doc.background_visible = false;
    let a = doc.current();
    let b = doc.add_layer();
    let c = doc.add_layer();
    let mask = doc.add_mask(b).unwrap();
    let mut canvas = Canvas::new(&gpu, &doc).unwrap();
    for (id, x, color) in [(a, 5, [255, 0, 0, 255]), (b, 15, [0, 255, 0, 255]), (c, 25, [0, 0, 255, 255])] {
        canvas.put_layer(id, image(w, h, x, 8, color));
    }
    canvas.put_layer(mask, [255; 4].repeat((w * h) as usize));
    for pages in [false, true] {
        doc.animation = Some(Animation { pages, onion_frames: 0, ..Animation::default() });
        assert!(doc.set_current(b));
        canvas.invalidate();
        canvas.render_finished(&gpu, &mut doc);
        let before = canvas.read_composite(&gpu).unwrap();
        assert_eq!(pixel(&before, w, 5, 8), [0; 4]);
        assert_eq!(pixel(&before, w, 15, 8), [0, 255, 0, 255]);
        assert_eq!(pixel(&before, w, 25, 8), [0; 4]);
        assert!(doc.set_current(mask));
        canvas.invalidate();
        canvas.render_finished(&gpu, &mut doc);
        let after = canvas.read_composite(&gpu).unwrap();
        assert_eq!(pixel(&after, w, 5, 8), [0; 4], "the other frame appeared when its neighbor's mask was selected");
        assert_eq!(after, before, "page/animation selection changed the selected frame's picture");
    }
    assert_eq!(gpu.errors(), 0);
}
#[test]
fn duplicate_reorder_hold_and_delete_animation_frames_undo_and_redo_pixel_exactly() {
    let gpu = gpu();
    let (w, h) = (31u32, 17u32);
    let mut doc = Document::new(w, h);
    doc.background_visible = false;
    doc.animation = Some(Animation { onion_frames: 0, background: true, foreground: true, ..Animation::default() });
    let mut canvas = Canvas::new(&gpu, &doc).unwrap();
    for i in 0..24u8 {
        let id = if i == 0 { doc.current() } else { doc.add_layer() };
        let color = [i, 255 - i, i * 8, 255];
        canvas.put_layer(
            id,
            image(
                w,
                h,
                if i == 0 {
                    0
                } else if i == 23 {
                    30
                } else {
                    15
                },
                8,
                color,
            ),
        );
        doc.animation.as_mut().unwrap().set_hold(id, u32::from(i % 5));
    }
    let all = animation::frames(&doc);
    assert!(doc.set_current(all[6]));
    canvas.invalidate();
    canvas.render_finished(&gpu, &mut doc);
    // Playback with static under/over layers: each actual GPU composite has the corresponding colour.
    for i in 1..23usize {
        canvas.set_play_frame(Some(i));
        canvas.render_finished(&gpu, &mut doc);
        let p = canvas.read_composite(&gpu).unwrap();
        let k = i as u8;
        assert_eq!(pixel(&p, w, 0, 8), [0, 255, 0, 255]);
        assert_eq!(pixel(&p, w, 15, 8), [k, 255 - k, k * 8, 255]);
        assert_eq!(pixel(&p, w, 30, 8), [23, 232, 184, 255]);
    }
    canvas.set_play_frame(None);
    canvas.render_finished(&gpu, &mut doc);
    type State = (Vec<(LayerId, u32, Vec<u8>)>, Vec<u8>, Option<usize>);
    let capture = |doc: &Document, canvas: &Canvas| -> State {
        let pixels = animation::frames(doc)
            .into_iter()
            .map(|id| (id, doc.animation.as_ref().unwrap().hold(id), canvas.read_layer(&gpu, id).unwrap()))
            .collect();
        (pixels, canvas.read_composite(&gpu).unwrap(), animation::current_frame(doc))
    };
    let mut states = vec![capture(&doc, &canvas)];
    // Same operation as a held frame split: split at its second held place and copy pigment.
    let target = all[8];
    let before = doc.clone();
    let hold = doc.animation.as_ref().unwrap().hold(target);
    let (copy, pairs) = doc.duplicate(target).unwrap();
    doc.animation.as_mut().unwrap().set_hold(target, 1);
    doc.animation.as_mut().unwrap().set_hold(copy, hold - 2);
    canvas.duplicate_layers(pairs, before);
    canvas.render_finished(&gpu, &mut doc);
    assert_eq!(canvas.read_layer(&gpu, copy).unwrap(), canvas.read_layer(&gpu, target).unwrap());
    states.push(capture(&doc, &canvas));
    let before = doc.clone();
    assert!(doc.move_to(copy, Place::Above(all[16])));
    canvas.record_document(before);
    canvas.render_finished(&gpu, &mut doc);
    states.push(capture(&doc, &canvas));
    let before = doc.clone();
    assert!(doc.delete_layer(target));
    canvas.record_document(before);
    canvas.render_finished(&gpu, &mut doc);
    states.push(capture(&doc, &canvas));
    let before = doc.clone();
    doc.animation.as_mut().unwrap().set_hold(copy, 6);
    canvas.record_document(before);
    canvas.render_finished(&gpu, &mut doc);
    states.push(capture(&doc, &canvas));
    for _ in 0..2 {
        for i in (0..states.len() - 1).rev() {
            canvas.undo();
            canvas.render_finished(&gpu, &mut doc);
            assert!(capture(&doc, &canvas) == states[i], "undo changed timeline or a frame's RGBA at step {i}");
        }
        for (i, expected) in states.iter().enumerate().skip(1) {
            canvas.redo();
            canvas.render_finished(&gpu, &mut doc);
            assert!(&capture(&doc, &canvas) == expected, "redo changed timeline or a frame's RGBA at step {i}");
        }
    }
    assert_eq!(gpu.errors(), 0);
    assert!(!gpu.is_lost());
}

#[test]
fn reopened_obj_submeshes_can_be_hidden_independently_and_uv_edits_reappear_after_undo() {
    use procraft_engine::mesh::{read_obj, write_obj};
    use procraft_gpu::{MeshView, Orbit, read_texture, wgpu};
    let gpu = gpu();
    let obj = "v -1 -0.7 0\nv -0.1 -0.7 0\nv -0.1 0.7 0\nv -1 0.7 0\n\
               v 0.1 -0.7 0\nv 1 -0.7 0\nv 1 0.7 0\nv 0.1 0.7 0\n\
               vt 0 0\nvt 0.5 0\nvt 0.5 1\nvt 0 1\nvt 0.5 0\nvt 1 0\nvt 1 1\nvt 0.5 1\n\
               usemtl shared\ng Left\nf 1/1 2/2 3/3 4/4\ng Right\nf 5/5 6/6 7/7 8/8\n";
    let original = read_obj(obj, None).unwrap();
    let reopened = read_obj(&write_obj(&original, "model.mtl", &["shared".into()]), None).unwrap();
    let mut a = MeshView::new(&gpu, &original, 64, wgpu::TextureFormat::Rgba8Unorm);
    let mut b = MeshView::new(&gpu, &reopened, 64, wgpu::TextureFormat::Rgba8Unorm);
    for v in [&mut a, &mut b] {
        v.orbit = Orbit { target: [0., 0., 0.], rotation: Orbit::rotation_of(0., 0.), distance: 3.5, fov: 0.9 };
        v.show_environment(&gpu, false);
    }
    let mut doc = Document::new(64, 64);
    let layer = doc.current();
    let mut canvas = Canvas::new(&gpu, &doc).unwrap();
    let texture = |left: [u8; 4]| {
        (0..64 * 64).flat_map(|i| if i % 64 < 32 { left } else { [20, 20, 245, 255] }).collect::<Vec<_>>()
    };
    canvas.put_layer(layer, texture([245, 20, 20, 255]));
    canvas.render_finished(&gpu, &mut doc);
    // Use the same actual GPU UV layer as both model views' base-color texture.
    let refresh = |v: &mut MeshView, c: &Canvas| {
        assert!(v.set_albedo(&gpu, 0, &c.read_layer(&gpu, layer).unwrap()));
    };
    let render = |v: &mut MeshView| {
        let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("QA model picture"),
            size: wgpu::Extent3d { width: 128, height: 128, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&Default::default());
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        v.render(&gpu, &mut enc, &view, 128, 128, [0., 0., 0., 1.]);
        gpu.queue.submit([enc.finish()]);
        read_texture(&gpu, &target, 128, 128).unwrap()
    };
    for v in [&mut a, &mut b] {
        refresh(v, &canvas);
    }
    let before = render(&mut b);
    assert_eq!(before, render(&mut a), "OBJ reopen changed actual 3D rendering");
    let l = pixel(&before, 128, 43, 64);
    let r = pixel(&before, 128, 85, 64);
    assert!(
        u16::from(l[0]) > 2 * u16::from(l[2]) && u16::from(r[2]) > 2 * u16::from(r[0]),
        "expected red and blue painted halves"
    );
    b.set_hidden(1, true);
    let hidden = render(&mut b);
    assert_eq!(pixel(&hidden, 128, 43, 64), l);
    assert_eq!(pixel(&hidden, 128, 85, 64), [0, 0, 0, 255]);
    b.set_hidden(1, false);
    assert_eq!(render(&mut b), before);
    // Edit the UV canvas, then return to the 3D view. Preserve exact pixel state on Undo and Redo.
    canvas.write_layer(layer, texture([20, 245, 20, 255]));
    canvas.render_finished(&gpu, &mut doc);
    refresh(&mut b, &canvas);
    let after = render(&mut b);
    let changed = pixel(&after, 128, 43, 64);
    assert!(u16::from(changed[1]) > 2 * u16::from(changed[0]));
    assert_eq!(pixel(&after, 128, 85, 64), r);
    canvas.undo();
    canvas.render_finished(&gpu, &mut doc);
    refresh(&mut b, &canvas);
    assert_eq!(render(&mut b), before);
    canvas.redo();
    canvas.render_finished(&gpu, &mut doc);
    refresh(&mut b, &canvas);
    assert_eq!(render(&mut b), after);
    assert_eq!(gpu.errors(), 0);
    assert!(!gpu.is_lost());
}
