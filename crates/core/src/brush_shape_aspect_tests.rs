// Original downstream regression fixtures: LicenseRef-Dezijer-Fork-Only (see LICENSE-FORK.md).
// All pictures here are synthetic masks, not another application's brush assets.
use super::*;

fn archived_texture(shape: &[u8], grain: Option<&[u8]>, inverted: bool) -> BrushFile {
    let mut brush = Brush::round_pen();
    // A named embedded image exercises the file's actual inversion flag.
    if inverted {
        brush.stock.shape = Some(StockImage { name: "Shape.png".into(), inverted: true });
    }
    let pictures = Pictures {
        shape_png: shape,
        grain_png: grain,
        metallic_png: None,
        roughness_png: None,
        thumbnail_png: &[],
        author_png: None,
        signature_png: None,
        secondary: None,
    };
    brushfile::read(&brushfile::write(&brush, "", &pictures)).unwrap()
}

fn rasters(texture: &Texture) -> (Source, FullGrain) {
    let (image, source, _) = shape_for(texture);
    assert_eq!(image, None);
    let source = source.unwrap();
    let full = shape_file_for(texture, Some(&source)).unwrap();
    assert_eq!(full.source, source.id);
    (source, full.full)
}

// Full-coverage quadrants are distinct, so a wrong rotation, crop or stretch fails independently.
fn quadrant(x: usize, y: usize, w: usize, h: usize) -> u8 {
    [64, 255, 192, 128][usize::from(x >= w / 2) + 2 * usize::from(y >= h / 2)]
}

fn assert_mask(actual: &[u8], expected: &[u8], description: &str) {
    assert_eq!(actual.len(), expected.len(), "{description}: mask length");
    if let Some((i, (&a, &e))) = actual.iter().zip(expected).enumerate().find(|(_, (a, e))| a != e) {
        let n = actual.len().isqrt();
        panic!("{description}: pixel ({}, {}) is {a}, expected {e}", i % n, i / n);
    }
}

fn rectangular_fixture(w: usize, h: usize) -> Vec<u8> {
    (0..w * h).map(|i| quadrant(i % w, i / w, w, h)).collect()
}

fn expected_mask(n: usize, w: usize, h: usize, inverted: bool) -> Vec<u8> {
    let left = (n - w) / 2;
    let top = (n - h) / 2;
    (0..n * n)
        .map(|i| {
            let (x, y) = (i % n, i / n);
            if !(left..left + w).contains(&x) || !(top..top + h).contains(&y) {
                return 0;
            }
            let v = quadrant(x - left, y - top, w, h);
            if inverted { 255 - v } else { v }
        })
        .collect()
}

#[test]
fn embedded_landscape_shape_preserves_proportions_at_both_resolutions() {
    let (w, h) = (512, 256);
    let png = sized_gray_png(w, h, &rectangular_fixture(w as usize, h as usize));
    let file = archived_texture(&png, None, false);
    let (small, full) = rasters(&file.shape);
    assert_mask(&small.pixels, &expected_mask(256, 256, 128, false), "small stamp mask");
    assert_eq!(full.side, 512);
    assert_mask(&full.pixels.unwrap(), &expected_mask(512, 512, 256, false), "full stamp mask");
}

#[test]
fn embedded_inverted_portrait_shape_has_black_padding_and_keeps_orientation() {
    let (w, h) = (256, 512);
    let png = sized_gray_png(w, h, &rectangular_fixture(w as usize, h as usize));
    let file = archived_texture(&png, None, true);
    assert!(matches!(&file.shape, Texture::Image { inverted: true, .. }));
    let (small, full) = rasters(&file.shape);
    assert_mask(&small.pixels, &expected_mask(256, 128, 256, true), "small inverted stamp");
    assert_eq!(full.side, 512);
    assert_mask(&full.pixels.unwrap(), &expected_mask(512, 256, 512, true), "full inverted stamp");
}

#[test]
fn embedded_rgba_shape_keeps_alpha_inside_its_fitted_rectangle() {
    let (w, h) = (512usize, 256usize);
    let rgba: Vec<u8> = (0..w * h).flat_map(|i| [255, 255, 255, quadrant(i % w, i / w, w, h)]).collect();
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgba);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&rgba).unwrap();
    writer.finish().unwrap();
    let file = archived_texture(&bytes, None, false);
    let (small, full) = rasters(&file.shape);
    assert_mask(&small.pixels, &expected_mask(256, 256, 128, false), "alpha-aware small shape");
    assert_mask(&full.pixels.unwrap(), &expected_mask(512, 512, 256, false), "alpha-aware full shape");
}

#[test]
fn fitted_shape_survives_a_second_brush_archive_roundtrip() {
    let (w, h) = (512, 256);
    let png = sized_gray_png(w, h, &rectangular_fixture(w as usize, h as usize));
    let (small, full) = rasters(&archived_texture(&png, None, false).shape);
    // Same canonical grey PNG that shape_png writes from a FullGrain when sharing the brush.
    let exported = sized_gray_png(full.side, full.side, full.pixels.as_ref().unwrap());
    let (back_small, back_full) = rasters(&archived_texture(&exported, None, false).shape);
    assert_mask(&small.pixels, &back_small.pixels, "canonical mask after export");
    assert_eq!(full.id, back_full.id);
    assert_eq!(full.pixels, back_full.pixels);
}

#[test]
fn square_shapes_retain_the_legacy_resize_and_inversion() {
    for side in [31, 256, 512, 1024] {
        let original: Vec<u8> = (0..side * side).map(|i| ((i * 39 + (i / side) * 137) % 251) as u8).collect();
        let png = sized_gray_png(side as u32, side as u32, &original);
        for inverted in [false, true] {
            let file = archived_texture(&png, None, inverted);
            let (_, source, _) = shape_for(&file.shape);
            let source = source.unwrap();
            assert_eq!(source.pixels.to_vec(), gray_square((side, side, 1), &original, inverted, TEXTURE_SIZE));
            let full = shape_file_for(&file.shape, Some(&source));
            if side <= TEXTURE_SIZE {
                assert!(full.is_none());
            } else {
                let full = full.unwrap().full;
                assert_eq!(&**full.pixels.unwrap(), &gray_square((side, side, 1), &original, inverted, side));
            }
        }
    }
}

#[test]
fn grain_tiles_retain_their_previous_resize_and_original_width() {
    for (w, h) in [(512, 256), (256, 512)] {
        let original = rectangular_fixture(w, h);
        let png = sized_gray_png(w as u32, h as u32, &original);
        let file = archived_texture(&png, Some(&png), false);
        let (_, source) = grain_for(&file.grain, None);
        let source = source.unwrap();
        assert_eq!(source.pixels.to_vec(), gray_square((w, h, 1), &original, false, TEXTURE_SIZE));
        let grain = grain_file_for(&file.grain, Some(&source)).unwrap();
        assert_eq!(grain.width, w as u32);
        let full = grain.full.unwrap();
        assert_eq!(full.side, 512);
        assert_eq!(&**full.pixels.unwrap(), &gray_square((w, h, 1), &original, false, 512));
    }
}

#[test]
fn very_thin_shape_keeps_a_one_pixel_nonempty_extent() {
    for (w, h) in [(1024, 1), (1, 1024)] {
        let png = sized_gray_png(w, h, &vec![255; 1024]);
        let (small, full) = rasters(&archived_texture(&png, None, false).shape);
        assert_eq!(small.pixels.iter().filter(|&&v| v != 0).count(), 256);
        let full_pixels = full.pixels.unwrap();
        assert_eq!(full_pixels.iter().filter(|&&v| v != 0).count(), 1024);
        // The long dimension must follow the source orientation, not the other axis.
        let at = |x: usize, y: usize| full_pixels[y * 1024 + x];
        if w > h {
            assert_eq!((at(0, 511), at(1023, 511), at(511, 0)), (255, 255, 0));
        } else {
            assert_eq!((at(511, 0), at(511, 1023), at(0, 511)), (255, 255, 0));
        }
    }
}

#[test]
fn tiny_non_square_shape_is_fitted_without_cropping() {
    let png = sized_gray_png(2, 1, &[64, 192]);
    let (_, small, _) = shape_for(&archived_texture(&png, None, false).shape);
    let small = small.unwrap();
    let n = TEXTURE_SIZE;
    let at = |x, y| small.pixels[y * n + x];
    assert_eq!((at(0, 128), at(255, 128)), (64, 192));
    assert_eq!((at(128, 0), at(128, 63), at(128, 192), at(128, 255)), (0, 0, 0, 0));
}

#[test]
fn odd_sized_shape_has_the_same_small_mask_after_export() {
    let (w, h) = (731usize, 263usize);
    let pixels: Vec<u8> = (0..w * h).map(|i| ((i % w * 17 + i / w * 53) % 251) as u8).collect();
    let png = sized_gray_png(w as u32, h as u32, &pixels);
    let (small, full) = rasters(&archived_texture(&png, None, false).shape);
    assert_eq!(full.side, 1024);
    let normalized = sized_gray_png(full.side, full.side, full.pixels.as_ref().unwrap());
    let (back, kept) = rasters(&archived_texture(&normalized, None, false).shape);
    assert_mask(&small.pixels, &back.pixels, "canonical small mask across export");
    assert_eq!(full.id, kept.id);
}
