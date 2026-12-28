// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Copyright (c) 2026 the Dezijer fork contributors.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
use procraft_engine::{
    brush::Brush,
    brushfile::{Pictures, read, read_set, write},
    geom::Vec2,
    input::{Pointer, Sample},
    stroke::{Stamp, StrokeBuilder},
};

fn pictureless() -> Pictures<'static> {
    Pictures {
        shape_png: &[],
        grain_png: None,
        metallic_png: None,
        roughness_png: None,
        thumbnail_png: &[],
        author_png: None,
        signature_png: None,
        secondary: None,
    }
}

fn changed(key: &str, value: f32) -> Brush {
    let mut b = Brush::round_pen();
    // Enable a meaningful pressure response. Keep time, seed and actual path fixed.
    b.set_setting("pressure_size", 0.6);
    b.set_setting("pressure_opacity", 0.6);
    b.set_setting("pressure_roundness", 0.5);
    b.set_setting("wet_dilution", 0.6);
    b.set_setting("input_style", 2.0);
    b.set_setting(key, value);
    // Use the actual file reader and writer, not only the UI setting map.
    let f = read(&write(&b, "Synthetic audit", &pictureless())).expect("round-trip read");
    let have = f.settings.iter().find(|(k, _)| k == key).expect("mapped field").1;
    assert!((have - value).abs() < 1e-5, "{key} lost in file: {have}");
    let mut imported = Brush::round_pen();
    for (k, v) in f.settings {
        imported.set_setting(&k, v);
    }
    imported
}

fn stamp_path(b: Brush) -> Vec<Stamp> {
    let mut stroke = StrokeBuilder::with_seed(b, 16.0, Pointer::Stylus, 7264);
    let samples: Vec<_> = (0..=40u8)
        .map(|i| {
            let t = f32::from(i) / 40.0;
            Sample {
                roll: t * std::f32::consts::TAU,
                tilt: 0.1 + 0.8 * t,
                azimuth: 0.4,
                ..Sample::at(Vec2::new(20.0 + t * 190.0, 36.0), 0.05 + 0.95 * t, f64::from(i) * 8.0)
            }
        })
        .collect();
    stroke.add(&samples);
    stroke.finish()
}

#[test]
fn supplied_legacy_fixtures_parse_as_actual_procraft_brushset_files() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../legacy-brushes");
    let mut total = 0;
    let mut sets = 0;
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let p = entry.path();
        if p.extension().and_then(|v| v.to_str()) != Some("brushset") {
            continue;
        }
        let (set, brushes) = read_set(&std::fs::read(&p).unwrap()).expect("real packaged brushset parses");
        assert!(!set.is_empty());
        assert!(brushes.iter().all(|b| !b.name.is_empty() && !b.settings.is_empty()));
        assert!(brushes.iter().all(|b| b.settings.iter().all(|(_, v)| v.is_finite())));
        // These are produced by ProCraft's known-schema writer; they should not be mistaken for
        // new unknown metadata, or make saved libraries larger after the update.
        assert!(brushes.iter().all(|b| b.opaque_archive_fields.is_empty()), "{set}");
        eprintln!("{set}: {}", brushes.len());
        sets += 1;
        total += brushes.len();
    }
    assert_eq!(sets, 21);
    assert_eq!(total, 204);
}

/// Demonstrates these existing limitations, not successful implementation. If functionality
/// is later added, invert the equality for its field and rename this regression accordingly.
#[test]
#[ignore = "manual compatibility diagnostic: not a requirement to preserve missing rendering; update when implementing"]
fn retained_pressure_size_switch_and_scalar_barrel_roll_fields_still_do_not_change_stamps() {
    let positive_a = stamp_path(changed("scatter", 0.0));
    let positive_b = stamp_path(changed("scatter", 0.9));
    assert!(positive_a.len() > 10);
    assert_ne!(positive_a, positive_b, "the harness must detect a working setting");
    for (key, lo, hi) in [
        ("roll_size", 0.0, 0.85),
        ("roll_opacity", 0.0, 0.85),
        ("roll_bleed", 0.0, 0.85),
        ("roll_hue", 0.0, 0.85),
        ("roll_saturation", 0.0, 0.85),
        ("roll_brightness", 0.0, 0.85),
        ("roll_secondary", 0.0, 0.85),
        ("attack_roll", 0.0, 1.0),
        ("pressure_size_clamped", 0.0, 1.0),
    ] {
        let a = stamp_path(changed(key, lo));
        let b = stamp_path(changed(key, hi));
        assert_eq!(a.len(), b.len(), "{key}");
        assert!(a == b, "{key} now affects rendered stamps; update the compatibility record");
        eprintln!("{key}: retained in file, identical {} stamps", a.len());
    }
}

#[test]
fn unknown_scalar_should_be_retained_on_reexport() {
    use procraft_engine::{
        keyed::{Archive, Builder},
        plist::Value,
        zip::{ZipReader, ZipWriter},
    };
    let mut b = Builder::new();
    let name = b.string("New parameter fixture");
    let root = b.object(
        &["SilicaBrush", "ValkyrieBrush", "NSObject"],
        vec![
            ("name", name),
            ("plotSpacing", Value::Real(0.2)),
            // Deliberately hypothetical forward-version field; not a claim about a real Procreate key.
            ("futureFixtureParameter", Value::Real(0.731)),
        ],
    );
    let mut archive = ZipWriter::new();
    archive.add("Brush.archive", &b.finish(root));
    let f = read(&archive.finish()).expect("unknown field shouldn't prevent import");
    let mut brush = Brush::round_pen();
    brush.name = f.name;
    brush.opaque_archive_fields = f.opaque_archive_fields;
    for (k, v) in f.settings {
        brush.set_setting(&k, v);
    }
    let bytes = write(&brush, "Synthetic audit", &pictureless());
    let zip = ZipReader::new(&bytes).unwrap();
    let out = Archive::read(&zip.read("Brush.archive").unwrap()).unwrap();
    let root = out.root().unwrap();
    assert!((root.real("plotSpacing").unwrap() - 0.2).abs() < 1e-5, "positive control: known field retained");
    assert_eq!(root.real("futureFixtureParameter"), Some(0.731));
}
