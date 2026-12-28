// SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only
// Original fork test harness only; see LICENSE-FORK.md. The imported upstream zip.rs is unchanged.
//! Standalone host test for the release ZIP reader and writer, without the GPU/Android build.
//! See docs/private-apk-size.md for the temporary Cargo manifest and arguments.

#[cfg(test)]
#[path = "../crates/engine/src/zip.rs"]
mod zip;

#[test]
fn repack_preserves_every_quick_look() {
    use std::time::Instant;

    let raw = std::fs::read(std::env::var_os("QUICK_LOOK_REFERENCE").unwrap()).unwrap();
    let packed = std::fs::read(std::env::var_os("QUICK_LOOK_ARCHIVE").unwrap()).unwrap();
    let a = zip::ZipReader::new(&raw).unwrap();
    let b = zip::ZipReader::new(&packed).unwrap();
    let names: Vec<_> = a.names().collect();
    assert_eq!(b.names().collect::<Vec<_>>(), names);
    assert!(a.names_agree() && b.names_agree());

    let mut w = zip::ZipWriter::new();
    let start = Instant::now();
    for name in &names {
        let original = a.read(name).unwrap();
        assert_eq!(b.read(name).unwrap(), original, "{name}");
        w.add(name, &original);
    }
    let rebuilt = w.finish();
    println!("Rust writer: {} bytes in {:?}", rebuilt.len(), start.elapsed());
    let c = zip::ZipReader::new(&rebuilt).unwrap();
    assert_eq!(c.names().collect::<Vec<_>>(), names);
    assert!(rebuilt.len() < raw.len());
    for name in &names {
        assert_eq!(a.read(name), c.read(name), "{name}");
    }
    for (label, reader) in [("reference", &a), ("packed", &b), ("Rust writer", &c)] {
        let read_median = |entries: &[&str]| {
            let mut timings = Vec::new();
            for _ in 0..7 {
                let start = Instant::now();
                for name in entries {
                    std::hint::black_box(reader.read(name).unwrap());
                }
                timings.push(start.elapsed());
            }
            timings.sort();
            timings[3]
        };
        println!("{label}: all {} entries {:?}", names.len(), read_median(&names));
        if names.len() >= 13 {
            println!("{label}: first 12 {:?}; last 12 {:?}", read_median(&names[1..13]),
                read_median(&names[names.len() - 12..]));
        }
    }
    if let Some(path) = std::env::var_os("QUICK_LOOK_REPACK") {
        std::fs::write(path, rebuilt).unwrap();
    }
}
