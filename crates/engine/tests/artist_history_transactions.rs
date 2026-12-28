// Original downstream functional regression suite.
// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Ordinary undo/redo snapshot serialization on bounded, synthetic premultiplied raster layers.
use procraft_engine::canvas_history::{History, Pixels, Region, Rows, Small, Step};
use procraft_engine::document::Document;
use std::sync::mpsc::sync_channel;
use std::thread;

type TestResult<T> = Result<T, Box<dyn std::error::Error>>;

fn change(image: &mut [u8], width: usize, height: usize, seed: &mut u64, step: usize) -> TestResult<()> {
    let mut next = |n: usize| {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed as usize % n
    };
    let (cx, cy) = (next(width), next(height));
    let radius = 2 + next(width.min(height).min(24));
    let color = [next(256) as u8, next(256) as u8, next(256) as u8];
    // Ordinary translucent/opaque marks and eraser passes, including partial edge tiles.
    for y in cy.saturating_sub(radius)..(cy + radius + 1).min(height) {
        for x in cx.saturating_sub(radius)..(cx + radius + 1).min(width) {
            let d2 = x.abs_diff(cx).pow(2) + y.abs_diff(cy).pow(2);
            if d2 <= radius * radius {
                let alpha = if step % 5 == 4 { 0 } else { 255 - d2 * 255 / (radius * radius) };
                let at = (y * width + x) * 4;
                image.get_mut(at..at + 4).ok_or("synthetic pixel outside image")?.copy_from_slice(&[
                    (color[0] as usize * alpha / 255) as u8,
                    (color[1] as usize * alpha / 255) as u8,
                    (color[2] as usize * alpha / 255) as u8,
                    alpha as u8,
                ]);
            }
        }
    }
    Ok(())
}

fn packed(before: &[u8], after: &[u8], width: usize, height: usize) -> TestResult<Pixels> {
    // Simulate readback rows with ordinary alignment padding. The packed region itself is tight.
    let stride = (width * 4).div_ceil(256) * 256;
    let mut padded = vec![0u8; stride * height];
    for (src, dst) in after.chunks_exact(width * 4).zip(padded.chunks_exact_mut(stride)) {
        dst.get_mut(..width * 4).ok_or("padded row too short")?.copy_from_slice(src);
    }
    Ok(Small::of(before, width as u32, Some(Rows { data: &padded, stride }))
        .ok_or("unable to pack history region")?
        .pack())
}

fn restore(packed: &Pixels, current: &[u8], width: usize, height: usize) -> TestResult<Vec<u8>> {
    let decoded = packed.region(width as u32, height as u32).ok_or("unable to decode history region")?;
    let mut result = decoded.rows;
    for [x, y, w, h] in decoded.as_it_is {
        for yy in y as usize..(y + h) as usize {
            let start = (yy * width + x as usize) * 4;
            let end = start + w as usize * 4;
            let src = current.get(start..end).ok_or("history source row outside image")?;
            result.get_mut(start..end).ok_or("history destination row outside image")?.copy_from_slice(src);
        }
    }
    Ok(result)
}

fn check_snapshot(bytes: &[u8], expected: &[Vec<u8>], width: usize, height: usize, at: usize) -> TestResult<usize> {
    let h: History = serde_json::from_slice(bytes)?;
    assert_eq!(h.undo.len(), at);
    assert_eq!(h.redo.len(), expected.len() - 1 - at);
    let (layer, pixels) = h.layers.first().ok_or("snapshot missing layer")?;
    let mut image = pixels.unpack(width * height * 4).ok_or("unable to unpack snapshot layer")?;
    let expected_at = expected.get(at).ok_or("expected current image missing")?;
    assert_eq!(&image, expected_at, "snapshot current layer");
    for (i, step) in h.undo.iter().rev().enumerate() {
        let region = step.pixels.first().ok_or("undo region missing")?;
        assert_eq!(region.layer, *layer);
        image = restore(&region.pixels, &image, width, height)?;
        assert_eq!(&image, expected.get(at - i - 1).ok_or("expected undo image missing")?, "restored undo step {i}");
    }
    image = expected_at.clone();
    for (i, step) in h.redo.iter().rev().enumerate() {
        let region = step.pixels.first().ok_or("redo region missing")?;
        image = restore(&region.pixels, &image, width, height)?;
        assert_eq!(&image, expected.get(at + i + 1).ok_or("expected redo image missing")?, "restored redo step {i}");
    }
    Ok(h.undo.len() + h.redo.len())
}

#[test]
fn history_snapshots_survive_parallel_serialization_and_redo() -> TestResult<()> {
    const EDITS: usize = 24;
    let mut verified = 0;
    let mut marks = 0;
    let mut snapshots = 0;
    // Deliberately odd sizes and edge tiles, one worker and one queued save: bounded test.
    for (w, h) in [(33usize, 41usize), (127, 65), (257, 129)] {
        for seed in 1u64..=8 {
            let doc = Document::new(w as u32, h as u32);
            let id = doc.current();
            let mut image = vec![0u8; w * h * 4];
            let mut expected = vec![image.clone()];
            let mut history = History {
                steps_made: 0,
                undo: vec![],
                redo: vec![],
                selection: None,
                layers: vec![],
                stores: vec![],
                next_plane: 1,
            };
            let mut dice = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
            // Immutable packed snapshots (actual Arc<Vec<u8>>) serialize independently of later edits.
            let (send, recv) = sync_channel::<(History, usize)>(1);
            let writer = thread::spawn(move || {
                let mut saved = Vec::new();
                for (snapshot, at) in recv {
                    saved.push((serde_json::to_vec(&snapshot).unwrap(), at));
                }
                saved
            });
            let step = |pixels, made| Step {
                made,
                name: Some("Synthetic stroke".into()),
                doc: None,
                pixels: vec![Region { layer: id, rect: [0, 0, w as i32, h as i32], pixels }],
                selection: None,
                flip: None,
                stores: vec![],
            };
            for i in 1..=EDITS {
                let old = image.clone();
                change(&mut image, w, h, &mut dice, i)?;
                expected.push(image.clone());
                history.undo.push(step(packed(&old, &image, w, h)?, i as u64));
                history.steps_made += 1;
                marks += 1;
                if i % 6 == 0 {
                    history.layers = vec![(id, Pixels::pack(&image))];
                    send.send((history.clone(), i)).unwrap();
                }
            }
            drop(send);
            let saved = writer.join().unwrap();
            for (bytes, at) in saved {
                verified += check_snapshot(&bytes, &expected[..=at], w, h, at)?;
                snapshots += 1;
            }
            // Move eight steps from the undo side to the redo side like a normal edit history.
            let mut at = EDITS;
            for _ in 0..8 {
                let undo = history.undo.pop().unwrap();
                let before = restore(&undo.pixels[0].pixels, &image, w, h)?;
                assert_eq!(before, expected[at - 1]);
                history.redo.push(step(packed(&image, &before, w, h)?, undo.made));
                image = before;
                at -= 1;
            }
            history.layers = vec![(id, Pixels::pack(&image))];
            let bytes = serde_json::to_vec(&history).unwrap();
            verified += check_snapshot(&bytes, &expected, w, h, at)?;
            snapshots += 1;
        }
    }
    eprintln!("{marks} edits, {snapshots} serialized snapshots, {verified} byte-exact undo/redo restores");
    assert_eq!((marks, snapshots, verified), (576, 120, 2016));
    Ok(())
}
