// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Copyright (c) 2026 the Dezijer fork contributors.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
use procraft_core::{CanvasSession, SourceKind, source_from_picture};
use procraft_engine::{
    brush::Brush,
    brushfile::{Pictures, write_set},
};

fn mask(n: usize, seed: usize) -> Vec<u8> {
    (0..n * n).map(|i| ((i % n * 17 + i / n * 151 + seed) & 255) as u8).collect()
}

fn png(n: usize, data: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut e = png::Encoder::new(&mut bytes, n as u32, n as u32);
        e.set_color(png::ColorType::Grayscale);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().unwrap();
        w.write_image_data(data).unwrap();
    }
    bytes
}

const KEYS: [&str; 14] = [
    "spacing",
    "scatter",
    "falloff",
    "pressure_size",
    "pressure_opacity",
    "tilt_size",
    "pen_taper_start",
    "jitter_size",
    "grain_depth",
    "grain_scale",
    "wet_dilution",
    "rendering_mode",
    "stamp_hue",
    "stroke_saturation",
];

fn fixture(name: &str, n: usize) -> (Brush, Vec<u8>, Vec<u8>) {
    let mut b = Brush { name: name.to_owned(), ..Brush::round_pen() };
    for (i, k) in KEYS.iter().enumerate() {
        b.set_setting(k, if *k == "rendering_mode" { 4.0 } else { ((i * 7) % 9 + 1) as f32 / 10.0 });
    }
    (b, png(n, &mask(n, 3)), png(n, &mask(n, 101)))
}

fn snapshot(s: &CanvasSession, name: &str) -> (Vec<u8>, Vec<u8>, Vec<f32>) {
    let b = s.brush_library().into_iter().flat_map(|set| set.brushes).find(|b| b.name == name).expect("fixture brush");
    assert!(s.select_brush_by_id(b.id));
    s.studio_begin();
    let result = (
        s.studio_source_picture(SourceKind::Shape),
        s.studio_source_picture(SourceKind::Grain),
        s.studio_settings(KEYS.map(str::to_owned).to_vec()),
    );
    s.studio_end(false);
    result
}

fn exact_mask(before: &[u8], after: &[u8], label: &str) {
    assert_eq!(before.len(), after.len(), "{label}: resolution changed");
    let mismatch = before.iter().zip(after).position(|(a, b)| a != b);
    assert!(mismatch.is_none(), "{label}: first changed pixel {mismatch:?}");
}

fn near_settings(before: &[f32], after: &[f32], label: &str) {
    assert_eq!(before.len(), KEYS.len());
    assert_eq!(after.len(), KEYS.len());
    for (i, (a, b)) in before.iter().zip(after).enumerate() {
        assert!((a - b).abs() < 1e-5, "{label}: {}: {a} vs {b}", KEYS[i]);
    }
}

fn same_snapshot(before: &(Vec<u8>, Vec<u8>, Vec<f32>), after: &(Vec<u8>, Vec<u8>, Vec<f32>), label: &str) {
    exact_mask(&before.0, &after.0, &format!("{label} shape"));
    exact_mask(&before.1, &after.1, &format!("{label} grain"));
    near_settings(&before.2, &after.2, label);
}

#[test]
fn real_png_masks_grain_and_shape_stay_byte_exact_through_brushset_and_single_brush_and_restart() {
    let inputs = [fixture("Audit 256", 256), fixture("Audit 512", 512), fixture("Audit 1024", 1024)];
    let list: Vec<_> = inputs
        .iter()
        .map(|(b, a, g)| {
            (
                b,
                "Fixture Author",
                Pictures {
                    shape_png: a,
                    grain_png: Some(g),
                    metallic_png: None,
                    roughness_png: None,
                    thumbnail_png: &[],
                    author_png: None,
                    signature_png: None,
                    secondary: None,
                },
            )
        })
        .collect();
    let bytes = write_set("Own test masks", &list, |i| format!("fixture-{i}"));
    let base = std::env::temp_dir().join(format!("procraft-own-source-fixture-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let path = base.join("library.json").to_string_lossy().into_owned();
    let s = CanvasSession::new(32, 32);
    assert!(s.save_brush_library_file(path.clone()));
    let set = s.import_any_brushes(bytes, Some("Own test masks.brushset".into()), 0).unwrap();
    let record = s.brush_library()[set as usize].clone();
    let before: Vec<_> = inputs
        .iter()
        .enumerate()
        .map(|(i, (brush, _, _))| {
            let current = snapshot(&s, &brush.name);
            let n = 256 << i;
            exact_mask(&current.0, &mask(n, 3), &format!("{} imported shape", brush.name));
            exact_mask(&current.1, &mask(n, 101), &format!("{} imported grain", brush.name));
            near_settings(&KEYS.map(|k| brush.setting(k)), &current.2, &brush.name);
            current
        })
        .collect();
    assert!(s.save_brush_library_file(path.clone()));
    let reopened = CanvasSession::new(32, 32);
    assert!(reopened.load_brush_library_file(path));
    for (i, (b, _, _)) in inputs.iter().enumerate() {
        same_snapshot(&before[i], &snapshot(&reopened, &b.name), &format!("restart for {}", b.name));
    }
    let other = CanvasSession::new(32, 32);
    let exported = s.brush_set_as_file_by_id(record.id).expect("set export");
    other.import_any_brushes(exported, Some("Own test masks.brushset".into()), 0).expect("set reimport");
    for (i, (b, _, _)) in inputs.iter().enumerate() {
        same_snapshot(&before[i], &snapshot(&other, &b.name), &format!("round-trip for {}", b.name));
    }
    let selected = record.brushes.iter().find(|brush| brush.name == "Audit 1024").unwrap();
    let single = s.brush_as_file_by_id(selected.id).expect("single export");
    let single_session = CanvasSession::new(32, 32);
    single_session.import_any_brushes(single, Some("Own test.brush".into()), 0).expect("single reimport");
    same_snapshot(&before[2], &snapshot(&single_session, &selected.name), "single brush");
    // Library-file path (a distinct format; import creates a separate current library).
    let library_session = CanvasSession::new(32, 32);
    let lib_dir = base.join("libraries");
    assert!(!library_session.open_brushes(lib_dir.to_string_lossy().into_owned()));
    let new_index = library_session.new_brush_library().expect("create dedicated library");
    assert_eq!(new_index, 1);
    let new_id = library_session.brush_libraries()[new_index as usize].id;
    assert!(library_session.open_brush_library_by_id(new_id));
    assert!(library_session.brush_libraries().iter().any(|library| library.id == new_id && library.current));
    library_session
        .import_any_brushes(
            write_set("Own test masks", &list, |i| format!("fixture-{i}")),
            Some("Test.brushset".into()),
            0,
        )
        .expect("import into dedicated library");
    let file = library_session.brush_library_as_file().expect("library export");
    let old = library_session.brush_libraries().len();
    assert_eq!(library_session.import_any_brushes(file, Some("Own tests.brushlibrary".into()), 0), Some(0));
    assert_eq!(library_session.brush_libraries().len(), old + 1);
    for (i, (b, _, _)) in inputs.iter().enumerate() {
        same_snapshot(&before[i], &snapshot(&library_session, &b.name), &format!("brushlibrary for {}", b.name));
    }
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn photo_import_preserves_mask_detail_and_composites_alpha_without_crop() {
    let n = 1024;
    let pixels: Vec<_> = (0..n * n)
        .flat_map(|i| {
            let v = (i + i / n) & 1;
            if v == 0 { [255, 255, 255, 64] } else { [255, 255, 255, 255] }
        })
        .collect();
    let got = source_from_picture(pixels, n as u32, n as u32);
    assert_eq!(got.len(), n * n);
    for (i, &v) in got.iter().enumerate() {
        assert_eq!(v, if (i + i / n) & 1 == 0 { 64 } else { 255 }, "pixel {i}");
    }
    let wide = source_from_picture([255, 255, 255, 64].repeat(n * n / 2), n as u32, n as u32 / 2);
    assert_eq!(wide.len(), n * n);
    assert_eq!(wide[(n / 4 - 1) * n], 0);
    assert_eq!(wide[(n / 4) * n], 64);
    assert_eq!(wide[(3 * n / 4) * n - 1], 64);
    assert_eq!(wide[(3 * n / 4) * n], 0);
}
