// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Copyright (c) 2026 the Dezijer fork contributors.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
use procraft_core::CanvasSession;
use procraft_engine::{
    brushfile,
    keyed::{Archive, Builder},
    plist::Value,
    zip::{ZipReader, ZipWriter},
};

const NAME: &str = "Opaque persistence fixture";

fn file() -> Vec<u8> {
    let mut builder = Builder::new();
    let name = builder.string(NAME);
    let root = builder.object(
        &["SilicaBrush", "ValkyrieBrush", "NSObject"],
        vec![
            ("name", name),
            ("plotSpacing", Value::Real(0.2)),
            ("fixtureFutureData", Value::Array(vec![Value::String("metadata only".into()), Value::Int(81)])),
        ],
    );
    let mut zip = ZipWriter::new();
    zip.add("Brush.archive", &builder.finish(root));
    zip.finish()
}

fn id(s: &CanvasSession) -> u64 {
    s.brush_library().into_iter().flat_map(|set| set.brushes).find(|b| b.name == NAME).expect("imported fixture").id
}

#[test]
fn native_brush_import_retains_inert_metadata_across_studio_edits_library_json_and_export() {
    let s = CanvasSession::new(32, 32);
    let expected = brushfile::read(&file()).unwrap().opaque_archive_fields;
    assert!(!expected.is_empty());
    s.import_any_brushes(file(), Some("Opaque fixture.brush".into()), 0).expect("import fixture");
    assert!(s.select_brush_by_id(id(&s)));
    s.studio_begin();
    s.set_studio_setting("spacing".into(), 0.8);
    s.studio_end(true);
    let json = s.saved_brush_library();
    assert!(json.contains("opaque_archive_fields"));
    let restarted = CanvasSession::new(32, 32);
    assert!(restarted.load_brush_library(json));
    let bytes = restarted.brush_as_file_by_id(id(&restarted)).expect("export restarted brush");
    let read = brushfile::read(&bytes).unwrap();
    assert_eq!(read.opaque_archive_fields, expected);
    let spacing = read.settings.iter().find(|(k, _)| k == "spacing").unwrap().1;
    assert!((spacing - 0.8).abs() < 1e-5);
    let zip = ZipReader::new(&bytes).unwrap();
    let archive = Archive::read(&zip.read("Brush.archive").unwrap()).unwrap();
    assert_eq!(
        archive.root().unwrap().raw("fixtureFutureData"),
        Some(&Value::Array(vec![Value::String("metadata only".into()), Value::Int(81)]))
    );
}
