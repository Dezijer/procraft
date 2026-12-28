//! Self-generated layered artwork round-trip keeps a group's blend and opacity.
#![allow(clippy::unwrap_used)]
use std::collections::HashMap;

use procraft_engine::{
    document::{BlendMode, Document, LayerKind},
    formats::{self, PsdKind, PsdLayer},
    keyed::Builder,
    native::{self, Export},
    plist::Value,
    psd,
    zip::ZipWriter,
};

#[test]
fn native_group_modes_survive_layered_package_round_trip() {
    const W: u32 = 8;
    const H: u32 = 8;
    let mut regressions = Vec::new();
    // Include all modes, explicit group opacity, nested groups and a normal passthrough control.
    for mode in BlendMode::ALL {
        let mut doc = Document::new(W, H);
        let base = doc.current();
        doc.rename(base, "Outside");
        let child = doc.add_layer();
        doc.rename(child, "Inside");
        let group = doc.group_chosen().unwrap();
        doc.rename(group, "Inner");
        doc.set_blend(group, mode);
        doc.set_opacity(group, 0.61);
        doc.set_current(group);
        let outer = doc.group_chosen().unwrap();
        doc.rename(outer, "Outer");
        doc.set_opacity(outer, 1.0);
        doc.set_blend(outer, BlendMode::Normal);
        let pixels = HashMap::from([
            (base, [80, 40, 20, 255].repeat((W * H) as usize)),
            (child, [20, 100, 50, 255].repeat((W * H) as usize)),
        ]);
        let flat = [120, 120, 120, 255].repeat((W * H) as usize);
        let back = native::read(&native::write(&Export {
            document: &doc,
            pixels: &pixels,
            composite: &flat,
            thumbnail_png: &[],
            name: "group blend",
            author: "",
            strokes: 0,
            tracked_seconds: 0.0,
            seed: 4,
            time_lapse: None,
            reference: None,
            reference_picture: None,
            turns: 0,
        }))
        .unwrap();
        let inner = back.document.layers().iter().find(|l| l.name == "Inner").unwrap();
        let outer = back.document.layers().iter().find(|l| l.name == "Outer").unwrap();
        let child = back.document.layers().iter().find(|l| l.name == "Inside").unwrap();
        assert_eq!(inner.kind, LayerKind::Group);
        assert_eq!(inner.parent, Some(outer.id));
        assert_eq!(child.parent, Some(inner.id));
        assert_eq!(inner.opacity, 0.61);
        assert!(outer.passes_through());
        let child_px = back.pixels.iter().find(|(id, _)| *id == child.id).unwrap();
        assert_eq!(child_px.1, [20, 100, 50, 255].repeat((W * H) as usize));
        if inner.blend != mode {
            regressions.push((mode, inner.blend));
        }
    }
    assert!(regressions.is_empty(), "native group modes lost {regressions:?}");
}

#[test]
fn psd_group_modes_and_opacity_survive_self_round_trip() {
    const W: u32 = 8;
    const H: u32 = 8;
    let outside = [80, 40, 20, 255].repeat((W * H) as usize);
    let inside = [20, 100, 50, 255].repeat((W * H) as usize);
    let part = PsdLayer {
        name: "Inside",
        kind: PsdKind::Pixels { rgba: &inside, mask: None },
        opacity: 1.0,
        visible: true,
        blend: BlendMode::Normal,
        clipped: false,
    };
    let end = || PsdLayer {
        name: "",
        kind: PsdKind::GroupEnd,
        opacity: 1.0,
        visible: true,
        blend: BlendMode::Normal,
        clipped: false,
    };
    let begin = |name, mode, opacity| PsdLayer {
        name,
        kind: PsdKind::GroupStart { open: true },
        opacity,
        visible: true,
        blend: mode,
        clipped: false,
    };
    let mut regressions = Vec::new();
    // PSD has no distinct Shade, which the writer intentionally maps to Darken.
    for mode in BlendMode::ALL.into_iter().filter(|m| *m != BlendMode::Shade) {
        let layers = [
            begin("Outer", BlendMode::Normal, 1.0),
            begin("Inner", mode, 0.61),
            PsdLayer {
                name: part.name,
                kind: PsdKind::Pixels { rgba: &inside, mask: None },
                opacity: part.opacity,
                visible: part.visible,
                blend: part.blend,
                clipped: part.clipped,
            },
            end(),
            end(),
            PsdLayer {
                name: "Outside",
                kind: PsdKind::Pixels { rgba: &outside, mask: None },
                opacity: 1.0,
                visible: true,
                blend: BlendMode::Normal,
                clipped: false,
            },
        ];
        let bytes = formats::psd(W, H, formats::DPI as f32, &[], &layers, &inside, None);
        let back = psd::read(&bytes).unwrap();
        let inner = back.document.layers().iter().find(|l| l.name == "Inner").unwrap();
        let outer = back.document.layers().iter().find(|l| l.name == "Outer").unwrap();
        let child = back.document.layers().iter().find(|l| l.name == "Inside").unwrap();
        assert_eq!(inner.kind, LayerKind::Group);
        assert_eq!(inner.parent, Some(outer.id));
        assert_eq!(child.parent, Some(inner.id));
        assert!(outer.passes_through());
        let child_px = back.pixels.iter().find(|(id, _)| *id == child.id).unwrap();
        assert_eq!(child_px.1, inside);
        if inner.blend != mode || (inner.opacity - 0.61).abs() > 0.5 / 255.0 {
            regressions.push((mode, inner.blend, inner.opacity));
        }
    }
    assert!(regressions.is_empty(), "PSD group settings lost {regressions:?}");
}

#[test]
fn legacy_native_groups_without_a_blend_field_keep_their_default_behavior() {
    let mut b = Builder::new();
    let name = b.string("Old group");
    let layer_name = b.string("Old layer");
    let child = b.object(&["SilicaLayer", "NSObject"], vec![("name", layer_name)]);
    let children = b.array(vec![child], true);
    let group = b.object(
        &["SilicaGroup", "ValkyrieGroup", "NSObject"],
        vec![("name", name), ("children", children), ("opacity", Value::Real(1.0))],
    );
    let size = b.string("{8, 8}");
    let items = b.array(vec![group], true);
    let root = b.object(&["SilicaDocument", "NSObject"], vec![("size", size), ("unwrappedLayers", items)]);
    let mut zip = ZipWriter::new();
    zip.add("Document.archive", &b.finish(root));
    let back = native::read(&zip.finish()).unwrap();
    let g = back.document.layers().iter().find(|l| l.name == "Old group").unwrap();
    let l = back.document.layers().iter().find(|l| l.name == "Old layer").unwrap();
    assert_eq!(g.blend, BlendMode::Normal);
    assert!(g.passes_through());
    assert_eq!(l.parent, Some(g.id));
}
