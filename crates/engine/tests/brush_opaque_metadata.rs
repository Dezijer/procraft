// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Copyright (c) 2026 the Dezijer fork contributors.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use procraft_engine::{
    brush::Brush,
    brushfile::{self, BrushFile, Pictures},
    brushlibrary::{self, SetOut},
    keyed::{Archive, Builder, Object},
    plist::Value,
    zip::{ZipReader, ZipWriter},
};

fn archived(name: &str, number: i64) -> Vec<u8> {
    let mut b = Builder::new();
    let named = b.string(name);
    let referenced = b.string("测试 / Тест 🖌");
    let deep = b.string("another nested value");
    let array = b.array(vec![Value::Int(number), deep], true);
    let key = b.string("list");
    let number_key = b.string("number");
    let dict = b.object(
        &["NSDictionary", "NSObject"],
        vec![
            ("NS.keys", Value::Array(vec![key, number_key])),
            ("NS.objects", Value::Array(vec![array, Value::Int(number)])),
        ],
    );
    let custom = b.object(&["SyntheticCustomObject", "NSObject"], vec![("data", Value::Int(42))]);
    let blob = b.add(Value::Data(vec![0, 1, 2, 3]));
    let root = b.object(
        &["SilicaBrush", "ValkyrieBrush", "NSObject"],
        vec![
            ("name", named),
            ("plotSpacing", Value::Real(0.2)),
            ("dynamicsGlazeType", Value::Int(2)), // a legacy alias, not preserved blindly
            ("shapeOrientation", Value::Int(3)),
            ("futureOpaqueScalar", Value::Real(0.731)),
            ("futureOpaqueBool", Value::Bool(true)),
            ("futureOpaqueInt", Value::Int(number)),
            ("futureOpaqueText", referenced),
            ("futureOpaqueDate", Value::Date(17.25)),
            (
                "futureOpaqueArray",
                Value::Array(vec![Value::Int(number), Value::String("in line".into()), Value::Bool(false)]),
            ),
            ("futureOpaqueDict", Value::Dict(vec![("nested".into(), Value::Array(vec![Value::Int(number)]))])),
            ("futureFoundationDict", dict),
            ("futureNull", Builder::null()),
            ("futureUnsupportedObject", custom),
            ("futureUnsupportedBlob", blob),
            ("futureTooLong", Value::String("z".repeat(8192))),
            ("futureInvalidDuplicate", Value::Dict(vec![("d".into(), Value::Int(1)), ("d".into(), Value::Int(2))])),
        ],
    );
    b.finish(root)
}

fn fixture(dual: bool) -> Vec<u8> {
    let mut zip = ZipWriter::new();
    zip.add("Brush.archive", &archived("Opaque primary", 41));
    if dual {
        zip.add("Sub01/Brush.archive", &archived("Opaque secondary", 77));
    }
    zip.finish()
}

// A lightweight engine-only mapping: the core's real brush_from also copies the bounded field
// container. Its complete library persistence path has a separate core integration test.
fn imported(file: BrushFile) -> Brush {
    let mut b = Brush { name: file.name.clone(), ..Brush::round_pen() };
    b.opaque_archive_fields = file.opaque_archive_fields.clone();
    for (k, v) in file.settings {
        b.set_setting(&k, v);
    }
    b.secondary = file.secondary.map(|f| Box::new(imported(*f)));
    b
}

fn pictures(dual: bool) -> Pictures<'static> {
    Pictures {
        shape_png: &[],
        grain_png: None,
        metallic_png: None,
        roughness_png: None,
        thumbnail_png: &[],
        author_png: None,
        signature_png: None,
        secondary: dual.then(|| Box::new(pictures(false))),
    }
}

fn check_metadata(root: Object<'_>, number: i64) {
    assert_eq!(root.real("futureOpaqueScalar"), Some(0.731));
    assert_eq!(root.bool("futureOpaqueBool"), Some(true));
    assert_eq!(root.int("futureOpaqueInt"), Some(number));
    assert_eq!(root.string("futureOpaqueText").as_deref(), Some("测试 / Тест 🖌"));
    assert_eq!(root.raw("futureOpaqueDate"), Some(&Value::Date(17.25)));
    assert_eq!(
        root.raw("futureOpaqueArray"),
        Some(&Value::Array(vec![Value::Int(number), Value::String("in line".into()), Value::Bool(false)]))
    );
    assert_eq!(
        root.raw("futureOpaqueDict"),
        Some(&Value::Dict(vec![("nested".into(), Value::Array(vec![Value::Int(number)]))]))
    );
    let dict = root.object("futureFoundationDict").unwrap();
    assert_eq!(dict.class(), Some("NSDictionary"));
    assert_eq!(dict.entry("number").unwrap().int(), Some(number));
    let list = dict.entry("list").unwrap().object().unwrap();
    assert_eq!(list.class(), Some("NSMutableArray"));
    // The independently rewritten file has the same semantic object tree. Recursive metadata
    // equality below also checks its values despite their new object indices.
    for k in [
        "futureUnsupportedObject",
        "futureUnsupportedBlob",
        "futureTooLong",
        "futureInvalidDuplicate",
        "dynamicsGlazeType",
        "shapeOrientation",
    ] {
        assert!(root.raw(k).is_none(), "{k} should not pass through");
    }
}

#[test]
fn scalar_arrays_and_dictionaries_survive_real_archive_export_after_known_edits() {
    let first = brushfile::read(&fixture(true)).unwrap();
    assert!(!first.opaque_archive_fields.is_empty());
    let mut b = imported(first.clone());
    // Reopen the small, separate metadata representation used in library JSON.
    b.opaque_archive_fields = procraft_engine::brush_metadata::OpaqueBrushFields::from_saved_text(
        &b.opaque_archive_fields.saved_text().unwrap(),
    );
    assert_eq!(b.opaque_archive_fields, first.opaque_archive_fields);
    assert!(procraft_engine::brush_metadata::OpaqueBrushFields::from_saved_text("not-base64").is_empty());
    b.name = "Edited primary".into();
    b.set_setting("spacing", 0.8);
    b.set_setting("rendering_mode", 5.0);
    let bytes = brushfile::write(&b, "Fixture", &pictures(true));
    let zip = ZipReader::new(&bytes).unwrap();
    for (prefix, number) in [("", 41), ("Sub01/", 77)] {
        let a = Archive::read(&zip.read(&format!("{prefix}Brush.archive")).unwrap()).unwrap();
        check_metadata(a.root().unwrap(), number);
    }
    let reloaded = brushfile::read(&bytes).unwrap();
    assert_eq!(reloaded.name, "Edited primary");
    assert_eq!(reloaded.opaque_archive_fields, first.opaque_archive_fields);
    assert_eq!(
        reloaded.secondary.as_ref().unwrap().opaque_archive_fields,
        first.secondary.unwrap().opaque_archive_fields
    );
    for (key, expected) in [("spacing", 0.8), ("rendering_mode", 5.0)] {
        let actual = reloaded.settings.iter().find(|(k, _)| k == key).unwrap().1;
        assert!((actual - expected).abs() < 1e-5, "{key} should remain edited, got {actual}");
    }
}

#[test]
fn set_and_library_export_keep_each_brush_and_dual_parts_metadata_independently() {
    let original = brushfile::read(&fixture(true)).unwrap();
    let dual = imported(original.clone());
    let single = imported(brushfile::read(&fixture(false)).unwrap());
    let set_file =
        brushfile::write_set("Fixture set", &[(&dual, "", pictures(true)), (&single, "", pictures(false))], |i| {
            format!("fixture-{i}")
        });
    let (set, brushes) = brushfile::read_set(&set_file).unwrap();
    assert_eq!(set, "Fixture set");
    assert_eq!(brushes.len(), 2);
    assert_eq!(brushes[0].opaque_archive_fields, original.opaque_archive_fields);
    assert_eq!(
        brushes[0].secondary.as_ref().unwrap().opaque_archive_fields,
        original.secondary.as_ref().unwrap().opaque_archive_fields
    );
    assert!(brushes[1].secondary.is_none());
    let library = brushlibrary::write(
        &[SetOut {
            name: "Two brushes",
            icon: None,
            brushes: vec![(&dual, "", pictures(true)), (&single, "", pictures(false))],
        }],
        [Some((0, 0)), None, None],
        |i| format!("{i:032x}"),
        10,
    );
    let loaded = brushlibrary::read(&library).unwrap();
    let brushes = &loaded.sets[0].brushes;
    assert_eq!(brushes[0].opaque_archive_fields, original.opaque_archive_fields);
    assert_eq!(
        brushes[0].secondary.as_ref().unwrap().opaque_archive_fields,
        original.secondary.unwrap().opaque_archive_fields
    );
    assert_eq!(brushes[1].opaque_archive_fields, single.opaque_archive_fields);
}

#[test]
fn metadata_json_compatibility_is_opt_in_for_existing_and_new_brushes() {
    let original = Brush::round_pen();
    assert!(original.opaque_archive_fields.is_empty());
    assert!(original.opaque_archive_fields.saved_text().is_none());
    let b = brushfile::read(&brushfile::write(&original, "", &pictures(false))).unwrap();
    assert!(b.opaque_archive_fields.is_empty());
}

#[test]
fn supported_metadata_survives_but_is_bounded_and_cannot_replace_owned_optional_fields() {
    use procraft_engine::{base64, brush_metadata::OpaqueBrushFields};
    // A saved metadata string is revalidated even if it was not produced by this version.
    let raw = base64::encode(&archived("Untrusted library metadata", 42));
    let opaque = OpaqueBrushFields::from_saved_text(&raw);
    assert!(!opaque.is_empty());
    let mut b = Brush::round_pen();
    b.opaque_archive_fields = opaque;
    b.set_setting("spacing", 0.55);
    // The modern writer need not emit certain optional fields; the saved archive cannot restore
    // a stale legacy alias even in that case.
    let bytes = brushfile::write(&b, "", &pictures(false));
    let zip = ZipReader::new(&bytes).unwrap();
    let a = Archive::read(&zip.read("Brush.archive").unwrap()).unwrap();
    let root = a.root().unwrap();
    check_metadata(root, 42);
    assert_ne!(root.string("name").as_deref(), Some("Untrusted library metadata"));
    let read = brushfile::read(&bytes).unwrap();
    assert!((read.settings.iter().find(|(k, _)| k == "spacing").unwrap().1 - 0.55).abs() < 1e-5);
    assert!(OpaqueBrushFields::from_saved_text(&"A".repeat(129 * 1024)).is_empty());

    let mut builder = Builder::new();
    let fields: Vec<_> = (0..100).map(|i| (format!("futureField{i}"), Value::Int(i))).collect();
    let root = builder.object(
        &["SilicaBrush", "ValkyrieBrush", "NSObject"],
        fields.iter().map(|(k, v)| (k.as_str(), v.clone())).collect(),
    );
    let mut zip = ZipWriter::new();
    zip.add("Brush.archive", &builder.finish(root));
    let brush = imported(brushfile::read(&zip.finish()).unwrap());
    let bytes = brushfile::write(&brush, "", &pictures(false));
    let zip = ZipReader::new(&bytes).unwrap();
    let archive = Archive::read(&zip.read("Brush.archive").unwrap()).unwrap();
    let root = archive.root().unwrap();
    assert_eq!(root.int("futureField0"), Some(0));
    assert_eq!(root.int("futureField63"), Some(63));
    assert!(root.raw("futureField64").is_none());
}
