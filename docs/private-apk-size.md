<!-- SPDX-License-Identifier: LicenseRef-Dezijer-Fork-Only; see LICENSE-FORK.md for this original fork report. -->
# Android size assessment

Baseline: ProCraft commit `0c29d4d`. No preview is removed, resized, re-encoded, or painted again by this change.

## Exact lossless result

| Quick Look ZIP | Bytes |
| --- | ---: |
| Baseline (stored) | 61,284,337 |
| Repacked by ProCraft's actual Rust ZipWriter | 44,645,084 |
| Difference | 16,639,253 (27.15%) |

There are 599 entries, including the 16-byte `preview-key`; all 61,204,811 payload bytes and entry order match the baseline. 598 entries use standard ZIP DEFLATE, and the key remains stored. The generator now uses ZipWriter's existing compress-if-smaller method. The release already regenerates the archive against the build's own preview key; the checked-in archive's original key is unchanged rather than falsely identifying stale images as newly rendered.

The APK generally embeds the archive into the native core because `drawn_previews.rs` uses `include_bytes!`. The ZIP reduction is **not** a measured APK reduction. A separate outer zlib-level-6 experiment on the entire ZIP alone yielded 44,843,443 bytes before and 44,618,807 after. An uncompressed APK native library preserves most of the internal saving, whereas an already-compressed native library may save far less. Exact APK comparisons must use the same ABI, edition, toolchain, build mode, and signing/packaging.

## Reader verification and performance

A standalone release build of the exact engine `zip.rs` with Rust 1.95 and `miniz_oxide 0.8.9` passed 12/12 tests (11 existing ZIP tests, plus every Quick Look name, data, CRC, and round trip). On this x86-64 host, reading all entries took a median 58.7 ms from stored ZIP versus 327.5 ms for Rust's compressed output, first 12 entries 0.29 vs 2.53 ms, last 12 0.37 vs 3.19 ms. Inflation is additional work, not a claim of faster reading. The reader opens the directory lazily, inflates only the requested entry and checks CRC and length. The app's existing LRU and disk preview cache remain unchanged. The library's existing timing fixture now also compresses entries, so it exercises inflation. Android timing and end-to-end GPU/library tests require a device/build.

Reproduce exact-content check:

```sh
repo="$(pwd)"
git show 0c29d4d:assets/brushes/quick-look.zip > /tmp/quick-look-reference.zip
python tools/check_quick_looks.py assets/brushes/quick-look.zip --reference /tmp/quick-look-reference.zip
```

Standalone reader test (no Android SDK or GPU needed):

```sh
work="$(mktemp -d)"
cat > "$work/Cargo.toml" <<TOML
[package]
name = "quicklook-verification"
version = "0.1.0"
edition = "2024"
[lib]
path = "$repo/tools/verify_quick_looks.rs"
[dependencies]
miniz_oxide = "=0.8.9"
TOML
QUICK_LOOK_REFERENCE=/tmp/quick-look-reference.zip \
QUICK_LOOK_ARCHIVE="$repo/assets/brushes/quick-look.zip" \
QUICK_LOOK_REPACK="$work/repacked.zip" \
cargo test --manifest-path "$work/Cargo.toml" --release -- --nocapture
python "$repo/tools/check_quick_looks.py" "$work/repacked.zip" --reference /tmp/quick-look-reference.zip
cmp "$work/repacked.zip" "$repo/assets/brushes/quick-look.zip"
```

## Decisions not shipped

- All 15 bundled plugin archives have distinct Git blob IDs; the eight historical version-1 archives are also unique and used by migration tests, not packaged by the runtime. No byte-identical archive deduplication is proven; removing these would risk user plugin migrations or bundled functionality.
- Alternative code-free estimate: bzip2 level 9 gave 38,242,968 payload bytes, LZMA preset 6 gave 41,631,776 (each entry compressed separately, stored if larger; ZIP overhead not included). Both require new decoder paths and are unsupported by the stock ZIP reader, so neither is shipped. Lossy or PNG re-encoding changes would violate the exact-byte requirement.
- Both Android and Pocket target minSdk 26. Android's APS2 relocation packing is supported at API 23+, while RELR requires API 28+, with older Android-specific tags for API 28–29. Do not select RELR for an API 26 artifact. Compare an actual NDK-built ELF's dynamic relocation tags (e.g. llvm-readelf -d) before trying explicit APS2: it may already be enabled. [NDK linker guide](https://android.googlesource.com/platform/ndk/+/main/docs/BuildSystemMaintainers.md#relr-and-relocation-packing).
- Preserve memory-map-friendly uncompressed native libraries and 16 KB ELF/ZIP alignment if already used. The release build must validate with `zipalign -c -P 16 -v 4 APK` and relevant ELF program-header alignment, then install on API 26 and current 16 KB page devices. Compressing native libraries can reduce download size but change extraction and installed footprint. No packaging/linker switches are changed here. [Android 16 KB compatibility](https://developer.android.com/guide/practices/page-sizes), [zipalign](https://developer.android.com/tools/zipalign).
