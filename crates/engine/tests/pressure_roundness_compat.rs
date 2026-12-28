// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Original downstream regression fixtures only; see LICENSE-FORK.md.
//! Exercise the file's two pressure-roundness endpoints through the real StrokeBuilder;
//! no claim that this substitutes for an original Procreate reference rendering.

use procraft_engine::{
    brush::{Brush, PressureCurve, PressureCurves, Taper},
    brushfile::{BrushFile, Pictures, read, read_set, set_sizes, write},
    curve::Curve,
    geom::Vec2,
    input::{Pointer, Sample},
    stroke::{Stamp, StrokeBuilder},
};

fn imported(f: BrushFile) -> Brush {
    let mut b = Brush::round_pen();
    for (key, val) in f.settings {
        b.set_setting(&key, val);
    }
    set_sizes(&mut b, f.max_size, f.min_size);
    b.shape.rotation = f.shape_angle;
    b.pressure_curve = f.pressure_curve.as_deref().map(Curve::new).unwrap_or_default();
    b.size_curve = f.size_curve.as_deref().map(Curve::new).unwrap_or_default();
    b.opacity_curve = f.opacity_curve.as_deref().map(Curve::new).unwrap_or_default();
    b.pressure_curves = PressureCurves::default();
    for (kind, points) in f.pressure_curves {
        b.pressure_curves.set(kind, Some(Curve::new(&points)));
    }
    b
}

fn round_trip(b: &Brush) -> Result<Brush, &'static str> {
    let pictures = Pictures {
        shape_png: &[],
        grain_png: None,
        metallic_png: None,
        roughness_png: None,
        thumbnail_png: &[],
        author_png: None,
        signature_png: None,
        secondary: None,
    };
    read(&write(b, "Synthetic endpoint fixture", &pictures)).map(imported).ok_or("synthetic brush must round-trip")
}

fn flat_brush(max: f32) -> Brush {
    let mut b = Brush {
        min_size: 0.0,
        pressure_size: 0.0,
        pressure_opacity: 0.0,
        streamline: 0.0,
        pressure_smoothing: 0.0,
        pen_taper: Taper::NONE,
        touch_taper: Taper::NONE,
        ..Brush::round_pen()
    };
    b.set_setting("pressure_roundness", 0.8); // min = 0.2, from the file's complemented minimum
    b.set_setting("pressure_roundness_max", max);
    b.set_setting("tilt_roundness", 0.0);
    b
}

fn tap(b: Brush, pressure: f32, pointer: Pointer) -> Result<Stamp, &'static str> {
    let sample = Sample::at(Vec2::new(16.0, 32.0), pressure, 0.0);
    let mut s = StrokeBuilder::with_seed(b, 16.0, pointer, 9173);
    s.add(&[sample]);
    s.finish().into_iter().next().ok_or("a tap's stamp")
}

fn near(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.01, "roundness {actual} != {expected}");
}

#[test]
fn file_roundness_at_full_pressure_uses_its_saved_maximum() -> Result<(), &'static str> {
    let old = round_trip(&flat_brush(1.0))?;
    let imported = round_trip(&flat_brush(0.4))?;
    near(imported.setting("pressure_roundness_max"), 0.4);
    near(imported.setting("pressure_roundness"), 0.8);
    // Positive control: the baseline's existing light-pressure minimum already works.
    near(tap(old.clone(), 0.25, Pointer::Stylus)?.roundness, 0.4);
    near(tap(old.clone(), 1.0, Pointer::Stylus)?.roundness, 1.0);
    let high = tap(imported.clone(), 1.0, Pointer::Stylus)?;
    near(high.roundness, 0.4);
    near(tap(imported.clone(), 0.25, Pointer::Stylus)?.roundness, 0.25);
    near(tap(imported.clone(), 0.5, Pointer::Stylus)?.roundness, 0.3);
    // Changing the endpoint alone does not change width or opacity on a stationary stamp.
    let reference = tap(old, 1.0, Pointer::Stylus)?;
    assert_eq!(high.radius, reference.radius);
    assert_eq!(high.alpha, reference.alpha);
    // The existing no-pressure path takes full pressure regardless of reported touch force.
    assert_eq!(tap(imported.clone(), 0.1, Pointer::Finger)?, tap(imported, 0.9, Pointer::Finger)?);
    Ok(())
}

#[test]
fn the_existing_roundness_pressure_curve_drives_both_endpoints_after_import() -> Result<(), &'static str> {
    let mut b = flat_brush(0.4);
    // Reversing the roundness curve must reverse the interpolation, not bypass the curve.
    b.pressure_curves.set(PressureCurve::Roundness, Some(Curve::new(&[Vec2::new(0.0, 1.0), Vec2::new(1.0, 0.0)])));
    let b = round_trip(&b)?;
    near(tap(b.clone(), 0.1, Pointer::Stylus)?.roundness, 0.38);
    near(tap(b, 0.9, Pointer::Stylus)?.roundness, 0.22);
    Ok(())
}

#[test]
fn an_old_archive_without_the_full_pressure_field_still_defaults_to_one() {
    use procraft_engine::{keyed::Builder, plist::Value, zip::ZipWriter};
    let mut b = Builder::new();
    let name = b.string("Legacy endpoint fixture");
    let root = b.object(
        &["SilicaBrush", "ValkyrieBrush", "NSObject"],
        vec![("name", name), ("dynamicsPressureShapeRoundnessMinimum", Value::Real(0.2))],
    );
    let mut z = ZipWriter::new();
    z.add("Brush.archive", &b.finish(root));
    let legacy = imported(read(&z.finish()).unwrap());
    near(legacy.setting("pressure_roundness_max"), 1.0);
    near(legacy.setting("pressure_roundness"), 0.8);
}

#[test]
fn live_preview_keeps_the_same_full_pressure_endpoint_as_the_finished_stamp() -> Result<(), &'static str> {
    let mut b = flat_brush(0.3);
    b.set_setting("pressure_roundness", 0.1); // min 0.9, intentionally greater than maximum
    let b = round_trip(&b)?;
    let sample = Sample::at(Vec2::new(16.0, 32.0), 1.0, 0.0);
    let mut s = StrokeBuilder::with_seed(b.clone(), 16.0, Pointer::Stylus, 9173);
    let shown = s.preview(&[sample]);
    near(shown[0].roundness, 0.3);
    s.add(&[sample]);
    near(s.finish()[0].roundness, 0.3);
    near(tap(b, 0.1, Pointer::Stylus)?.roundness, 0.84);
    Ok(())
}

fn path(b: Brush, pointer: Pointer) -> Vec<Stamp> {
    let mut s = StrokeBuilder::with_seed(b, 16.0, pointer, 9173);
    let samples: Vec<_> = (0..=20)
        .map(|i| {
            let t = i as f32 / 20.0;
            Sample {
                tilt: 0.35 + t * 0.4,
                roll: t * std::f32::consts::TAU,
                azimuth: 0.4,
                ..Sample::at(Vec2::new(20.0 + t * 80.0, 50.0 + 12.0 * t), 0.1 + 0.9 * t, i as f64 * 8.0)
            }
        })
        .collect();
    s.add(&samples);
    s.finish()
}

#[test]
fn omitted_and_explicit_default_maximum_keep_legacy_geometry() {
    // Source files made by ProCraft itself, not proprietary Procreate goldens. Compare their
    // numeric settings, sizes and pressure curves without claiming to import texture pixels.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../legacy-brushes");
    let mut sets: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "brushset"))
        .collect();
    sets.sort();
    let mut total = 0;
    let mut stamps = 0;
    let mut digest = 0xcbf29ce484222325u64;
    for set in sets {
        let (_, brushes) = read_set(&std::fs::read(set).unwrap()).unwrap();
        for f in brushes {
            let b = imported(f);
            assert_eq!(b.setting("pressure_roundness_max"), 1.0);
            let mut implicit = b.clone();
            implicit.extra.remove("pressure_roundness_max");
            for pointer in [Pointer::Stylus, Pointer::Finger] {
                let expected = path(implicit.clone(), pointer);
                let actual = path(b.clone(), pointer);
                assert_eq!(actual, expected, "default changed");
                assert!(!actual.is_empty());
                stamps += actual.len();
                // Printed for before/after comparison on the same build target (not a cross-target
                // golden hash; Debug formatting and float implementations may vary).
                for byte in format!("{actual:?}").bytes() {
                    digest = (digest ^ u64::from(byte)).wrapping_mul(0x100000001b3);
                }
            }
            total += 1;
        }
    }
    assert_eq!(total, 204);
    eprintln!("legacy settings: {total} brushes, {stamps} stamps, digest {digest:016x}");
}

#[test]
fn a_zero_maximum_leaves_finite_stamps_even_with_taper() -> Result<(), &'static str> {
    let mut b = flat_brush(0.0);
    b.set_setting("pressure_roundness", 1.0);
    b.pen_taper = Taper { start: 0.2, end: 0.2, size: 1.0, opacity: 0.5 };
    let path = path(round_trip(&b)?, Pointer::Stylus);
    assert!(!path.is_empty());
    assert!(path.iter().all(|s| s.roundness.is_finite() && s.radius.is_finite() && s.roundness >= 0.05));
    Ok(())
}
