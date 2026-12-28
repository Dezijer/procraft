//! Functional downstream quality fixtures using only synthetic art.
//! LicenseRef-Dezijer-Fork-Only (see LICENSE-FORK.md).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::panic)]

use procraft_engine::{
    animation::{self, Animation, Playback},
    document::{Document, LayerId, Place},
    mesh::{self, Mesh},
    native::{self, Export, LayerPixels},
};
use std::{
    borrow::Cow,
    collections::HashMap,
    fmt::Write as _,
    io::{self, Write},
};

fn package<'a>(doc: &'a Document, pixels: &'a dyn LayerPixels, composite: &'a [u8]) -> Export<'a> {
    Export {
        document: doc,
        pixels,
        composite,
        thumbnail_png: &[],
        name: "QA animation",
        author: "",
        strokes: 0,
        tracked_seconds: 0.,
        seed: 13,
        time_lapse: None,
        reference: None,
        reference_picture: None,
        turns: 0,
    }
}

#[test]
fn a_mask_of_a_top_level_frame_keeps_that_frame_current() {
    let mut doc = Document::new(16, 16);
    let first = doc.current();
    let second = doc.add_layer();
    let mask = doc.add_mask(second).unwrap();
    assert!(doc.set_current(mask));
    assert_eq!(animation::frames(&doc), vec![first, second]);
    for pages in [false, true] {
        doc.animation = Some(Animation { pages, ..Animation::default() });
        assert_eq!(
            animation::current_frame(&doc),
            Some(1),
            "selecting the frame's mask must not lose the current frame"
        );
    }
    // A grouped mask should resolve to the enclosing top-level group as well.
    let group = doc.combine_down(second).unwrap();
    assert_eq!(animation::frames(&doc), vec![group]);
    assert!(doc.set_current(mask));
    assert_eq!(animation::current_frame(&doc), Some(0));
}

#[test]
fn onion_skin_palette_survives_native_package_reopen() {
    let mut doc = Document::new(7, 9);
    let id = doc.current();
    let mut a = Animation {
        fps: 24,
        onion_frames: 5,
        onion_opacity: 0.33,
        playback: Playback::PingPong,
        blend_primary: true,
        background: false,
        foreground: false,
        ..Animation::default()
    };
    a.set_hold(id, 3);
    let pixels = HashMap::from([(id, [32, 64, 96, 128].repeat(7 * 9))]);
    let composite = vec![0; 7 * 9 * 4];
    for (before, after) in [([1., 0., 0.], [0., 1., 0.]), ([0.12, 0.31, 0.93], [0.81, 0.17, 0.44]), ([0.; 3], [0.; 3])]
    {
        a.before = before;
        a.after = after;
        doc.animation = Some(a.clone());
        let imported = native::read(&native::write(&package(&doc, &pixels, &composite))).unwrap();
        let got = imported.document.animation.as_ref().unwrap();
        assert_eq!(
            (got.before, got.after),
            (before, after),
            "onion colors chosen by the artist lost after export/reopen"
        );
        assert_eq!(got.hold(imported.document.current()), 3);
        assert_eq!(
            (got.fps, got.onion_frames, got.onion_opacity, got.playback, got.blend_primary),
            (24, 5, 0.33, Playback::PingPong, true)
        );
        assert_eq!(imported.pixels[0].1, pixels[&id]);
    }
}

fn panels(count: usize) -> Mesh {
    let mut obj = String::from("vt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\nusemtl shared\n");
    for i in 0..count {
        let x = i * 2;
        writeln!(&mut obj, "v {x} 0 0\nv {} 0 0\nv {} 1 0\nv {x} 1 0", x + 1, x + 1).unwrap();
    }
    for i in 0..count {
        let p = i * 4 + 1;
        writeln!(&mut obj, "g panel_{i:03}\nf {p}/1 {}/2 {}/3 {}/4", p + 1, p + 2, p + 3).unwrap();
    }
    mesh::read_obj(&obj, None).unwrap()
}

#[test]
fn a_reopened_exported_obj_keeps_separately_selectable_meshes_with_shared_material() {
    for count in [2, 32] {
        let original = panels(count);
        assert_eq!(original.parts.len(), 1);
        assert_eq!(original.submeshes.len(), count);
        let obj = mesh::write_obj(&original, "model.mtl", &["shared".to_owned()]);
        let reopened = mesh::read_obj(&obj, None).unwrap();
        assert_eq!(reopened.parts, original.parts);
        assert_eq!(reopened.triangles, original.triangles);
        assert_eq!(reopened.vertices, original.vertices);
        assert_eq!(reopened.submeshes, original.submeshes, "OBJ export merged separately editable submeshes");
        for i in 0..count {
            let from = [(i * 2) as f32 + 0.25, 0.75, 2.0];
            let hit = reopened.first_surface(from, [0., 0., -1.], |_| false).unwrap();
            assert_eq!(hit.submesh, Some(i));
            assert_eq!(hit.uv, [0.25, 0.75]);
            assert!(
                reopened.first_surface(from, [0., 0., -1.], |n| n == i).is_none(),
                "hidden mesh remained selectable"
            );
        }
    }
}

#[test]
fn obj_groups_remain_partitioned_by_material_without_changing_corner_data() {
    let obj = "v -1 -1 0\nv 1 -1 0\nv 1 1 0\nv -1 1 0\nvt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\n\
        g Shared name\nusemtl red\nf 1/1 2/2 3/3\nusemtl blue\nf 1/1 3/3 4/4\n\
        g Other panel\nusemtl red\nf 1/1 3/3 4/4\n";
    let initial = mesh::read_obj(obj, None).unwrap();
    let names = initial.parts.iter().map(|p| p.material.clone()).collect::<Vec<_>>();
    let again = mesh::read_obj(&mesh::write_obj(&initial, "model.mtl", &names), None).unwrap();
    assert_eq!(again.parts, initial.parts);
    assert_eq!(again.submeshes, initial.submeshes);
    // Indices may be renumbered on import, but the corners, UVs and normals used by each
    // triangle must remain the same.
    for (a, b) in again.triangles.iter().zip(&initial.triangles) {
        for (&a, &b) in a.iter().zip(b) {
            assert_eq!(again.vertices[a as usize], initial.vertices[b as usize]);
        }
    }
}

#[test]
fn animation_frame_order_holds_and_rgba_survive_ordinary_moves_and_package_export() {
    let (w, h) = (11u32, 9u32);
    let mut doc = Document::new(w, h);
    doc.background_visible = false;
    doc.animation = Some(Animation { background: true, foreground: true, ..Animation::default() });
    let mut pixels = HashMap::new();
    for i in 0..96u32 {
        let id = if i == 0 { doc.current() } else { doc.add_layer() };
        let color = [i as u8, (255 - i) as u8, 70, 255];
        pixels.insert(id, color.repeat((w * h) as usize));
        doc.rename(id, &format!("Frame-{i:03}"));
        doc.animation.as_mut().unwrap().set_hold(id, i % 7);
    }
    let before = animation::frames(&doc);
    for i in [31, 17, 62, 45] {
        let id = before[i];
        let old_hold = doc.animation.as_ref().unwrap().hold(id);
        assert!(doc.move_to(id, Place::Below(before[1])));
        assert_eq!(doc.animation.as_ref().unwrap().hold(id), old_hold);
    }
    // Splitting a hold at its third displayed place: same number of timeline places.
    let id = before[5];
    let hold = doc.animation.as_ref().unwrap().hold(id);
    assert_eq!(hold, 5);
    let (copy, remaps) = doc.duplicate(id).unwrap();
    for (src, dst) in remaps {
        pixels.insert(dst, pixels[&src].clone());
    }
    doc.rename(copy, "Duplicated frame");
    doc.animation.as_mut().unwrap().set_hold(id, 1);
    doc.animation.as_mut().unwrap().set_hold(copy, hold - 2);
    assert_eq!(doc.animation.as_ref().unwrap().hold(id) + doc.animation.as_ref().unwrap().hold(copy) + 2, hold + 1);
    // Hide a frame, then export/reopen: still kept as an editable layer, out of the timeline.
    assert!(doc.set_visible(before[48], false));
    let order = animation::frames(&doc);
    assert_eq!(order.len(), 96);
    let plays = animation::played(doc.animation.as_ref(), order.len());
    assert_eq!(plays.len(), 94);
    let composite = vec![0; (w * h * 4) as usize];
    let data = native::write_to(&package(&doc, &pixels, &composite), Vec::new()).unwrap();
    let reopened = native::read(&data).unwrap();
    let d = &reopened.document;
    let names = |doc: &Document| {
        animation::frames(doc).iter().map(|&id| doc.layer(id).unwrap().name.clone()).collect::<Vec<_>>()
    };
    assert_eq!(names(d), names(&doc));
    assert_eq!(animation::played(d.animation.as_ref(), order.len()), plays);
    for got in d.layers() {
        let old = doc.layers().iter().find(|old| old.name == got.name).unwrap();
        assert_eq!(old.visible, got.visible);
        assert_eq!(d.animation.as_ref().unwrap().hold(got.id), doc.animation.as_ref().unwrap().hold(old.id));
        assert_eq!(reopened.pixels.iter().find(|(id, _)| *id == got.id).unwrap().1, pixels[&old.id]);
    }
    // A normal source-read failure or interrupted write must not return success or change the document.
    struct MissingSecond<'a>(&'a HashMap<LayerId, Vec<u8>>, LayerId);
    impl LayerPixels for MissingSecond<'_> {
        fn pixels(&self, id: LayerId) -> io::Result<Option<Cow<'_, [u8]>>> {
            if id == self.1 { Err(io::Error::other("fixture layer unavailable")) } else { self.0.pixels(id) }
        }
    }
    let missing = MissingSecond(&pixels, before[48]);
    assert!(native::write_to(&package(&doc, &missing, &composite), Vec::new()).is_err());
    struct Short(usize);
    impl Write for Short {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.0 == 0 {
                return Err(io::Error::other("fixture disk write interruption"));
            }
            let n = buf.len().min(self.0);
            self.0 -= n;
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    assert!(native::write_to(&package(&doc, &pixels, &composite), Short(data.len() / 2)).is_err());
    let retried = native::write_to(&package(&doc, &pixels, &composite), Vec::new()).unwrap();
    assert_eq!(retried, data, "retry after local writer failure changed the animation");
}
