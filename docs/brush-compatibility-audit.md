# Brush interoperability audit (Android source editor and file format)

Baseline: fork/integration-mobile-art e9c3896619f989c162e9e13c1b92b12138e1cf82.
Scope: .brush / .brushset / .brushlibrary, imported masks, studio parameters, and paint-engine correspondence. Not a claim of pixel-identical Apple Procreate rendering. No paid or external proprietary brush files downloaded.

## Matrix

| Area | File reader/writer | Native behavior | Current limitation / verification |
|---|---|---|---|
| Shape and grain (embedded PNG/JPEG), inversion | Recognized, stock references also preserved by name | White paint masks; grayscale/alpha; small rendering masks + full image up to 1024²; grain width kept | 2048+ detail necessarily reduced; RGB images become masks rather than color textures; non-square brush-file images are stretched to square. Full/Pocket photo-source import now routes through the same size/alpha-aware converter, which letterboxes rectangles instead. Gallery exports opaque sRGB mask, not the original color photograph/file. |
| Named stock textures without bytes | Stock name and inversion retained | ProCraft's stock source or procedural stand-in selected | Even a preserved name is not proof of the original texture; unknown names use heuristics; original Procreate data is required for exact comparison. |
| Source shelf | Content-hash-identified shape/grain copies, separate from brush-store GC | Reusable full-resolution mask independent of originating brush/library | Stored in app-private files; not part of .brushlibrary by itself. Already attached mask is exported with its brush. |
| Stroke path: spacing, spacing version/jitter, lateral/longitudinal jitter, falloff, stabilization, pressure smoothing, motion filtering and expression | Mapped, curves/scales and some legacy defaults converted | Computed by StrokeBuilder | Math/latency not proven equal to Procreate; compare strokes of matched timing and scale. Very close spacing constrains max size. |
| Shape scatter, count, jitter, rotation, randomized, flip X/Y, roundness | Mapped, incl. shape count and orientation | Stamp position, angle, squash and flip computed | Stamp placement geometry implemented, random sequences and filter kernels need reference. |
| Grain mode, movement, scale, zoom, rotation, depth/min/jitter, offset, brightness, contrast, blend/filter | Mapped by file units and blend IDs | Grain patch placement and sampling in strokes/GPU; fixed vs moving grain, depth and scale | Native GPU sampling differs unless measured; grain rotation/editor orientation and moving texture scale need reference line tests. |
| Pressure, touch vs pen taper, pressure response curves, tilt angles, bleed, gradation, roundness | Read and written; timing/curves normalized | Geometry and paint controls consume these | Maximum pressure roundness and pressure size clamp are retained but not applied. Missing curve keys mean no curve; old files use fallback defaults. |
| Barrel rotation | Shape azimuth/roll + relative/absolute rotation mapped | Rotation/turn of stamp works | roll_size, roll_opacity, roll_bleed, roll_hue, roll_saturation, roll_brightness, roll_secondary and attack_roll retained but not applied. Device must report barrel roll. |
| Speed and color dynamics | Speed size/opacity/spacing; stamp/stroke hue, saturation, lightness, darkness, secondary; pen pressure/tilt color and roll variants mapped | StrokeBuilder computes deterministic jitter/per-stamp color, secondary mix; pressure/tilt and speed effects | Roll color fields retained only. Randomness and color-space math not visually compared with Procreate. |
| Glaze/render modes and blend (including Behind) | Six mode switch triples + old glaze/render version support; translated blend IDs; wet edge and burnt edge settings | Native GPU coverage/transfer and composition | Legacy mode conversion can deliberately clear wet dilution according to old glaze type. Native kernels need controlled reference tests; unknown blend numbers use fallback mapping, not unknown-enum passthrough. |
| Wet mix (dilution/load/attack/pull/grade/blur/blur jitter/wet jitter) | All eight recognized | GPU wet brush and smudge pipeline | Does not prove identical paint pickup/edge behavior/alpha accumulation. Fork-only Preserve pigment survives ProCraft export/reimport through OWN_ROWS plugin settings (existing test a_brush_keeps_its_plugins_rows_through_its_file_and_odd_lines_are_left_out); it is not a Procreate-native field. |
| Dual brush | Secondary brush from Sub01 and dual blend/classic flag; both masks/settings/curves in file | Native dual layering and blending | Complex combining interleaved stamps and different primary/secondary wet mixes need actual reference renders. |
| Author, own preview, slider notches and tool slider/pressure values | Fields imported, valid preview/images and author retained, library tool choices serialized | Display/editor behavior | Supplied quick-look preview is not evidence native stroke matches. Unknown archive objects/fields are not retained verbatim. |
| Unknown or future fields | Import only known schema | No semantic interpretation | Generic forward-extension limitation demonstrated by synthetic unknown field fixture; known control positive control. Do not claim that hypothetical field exists in original Procreate. |

### Code anchors

* crates/engine/src/brushfile.rs: PLAIN holds 161 direct field mappings; read_in, add_brush, pressure_curve_key handle additional switch triples, curve, texture, blend, dual and compatibility rules.
* crates/engine/src/studio.rs: Brush::setting and set_setting store native fields and extended parameters; merely storing a key does not prove rendering.
* crates/engine/src/stroke.rs: StrokeBuilder; roll_turns consumes roll for shape rotation, but roll color/size/opacity/bleed settings are not referenced.
* crates/core/src/brush_files.rs: brush_from, shape_for, grain_for, full_image, gray_square; current fallback names versus original image detail.
* crates/core/src/studio.rs: source_from_picture, studio_source_picture, set_studio_source; full pixel retrieval and bounded texture dimensions.
* crates/gpu/src/canvas.rs and shaders: wet mix, alpha threshold and grain brightness/contrast; a CPU stamp test does not validate GPU blending.

### Priority follow-up

1. Fix Pocket photo import: prior 512-square center crop ignored alpha and removed 1024 detail. Share Full's source converter and test lossless own PNG reimport, partially transparent source and whole rectangular input. Distinct from embedded .brush textures.
2. Probe persisted-but-ineffective controls with deterministic samples and positive working control; implement only after measuring the corresponding reference behavior. Pressure clamp/max roundness matter on ordinary pressure styluses; barrel roll only for styluses/devices that provide the channel.
3. Transparent round-tripping of unmapped file fields is a design task: preserve user-owned original archive/attachment bytes without silently losing changes made in ProCraft; never treat unknown fields as implemented. Record original source provenance; never bundle another app's proprietary images.
4. For long-term true interoperability, prioritize shape/grain and common paint behavior, then color dynamics, dual and wet mixing. Do not optimize to supplied stock thumbnails (they can hide engine differences).

## Reference comparison protocol

Only compare against user-owned/self-created brushes and lawful exports. Create simple named fixtures in original Procreate, one parameter changed from a baseline each time. Export their actual brush archives, PNG artwork with transparent background and, where possible, recorded stylus channel values/path timing. Keep reference and ProCraft outputs at 1024×1024, same color profile, brush size in canvas pixels, opacity 100%, identical canvas and initial colors. For pressure/tilt/barrel features capture compatible pen data (record device, input limits, stabilization settings, version); if unavailable don't call a feature parity pass.

| Reference fixture | Stroke script / measure |
|---|---|
| One-pixel checker/ramp shape, asymmetric tip | Single stamps at 32/128/512 px; compare bounds, orientation, mask coverage and alpha; both inverted and not. |
| High-frequency moving and textured grain | Two long parallel strokes at same scale; compare texture alignment, spatial frequency, intensity distribution and phase. |
| Pressure & speed & tilt & taper | Straight line with 20%, 50%, 95% pressure, pauses, rising/falling taper; compare alpha/radius/ellipse per sample; low/high input speed runs. |
| Barrel roll | Fixed azimuth, tilt, pressure while turning roll through a known 0→90→180° path; compare shape, width, opacity, HSV/secondary color independently. |
| Scatter/count/randomness and color dynamics | Repeat seeded paths when possible; otherwise compare distributions from 30+ runs, not exact random-pixel identity. |
| Glaze & wet mixing | Overlapping blue/red swatches on transparent and opaque white backgrounds, both stroke directions; compare RGBA along overlap, paint displacement and pickup/transfer, compare 6 render modes and 8 wet controls one at a time. |
| Dual brush | Asymmetric primary, second with independent grain/count, several blend modes; compare coverage and alpha of isolated components and combination. |

Report both exact file/property retention and measured rendering metrics. Separate deterministic expectation (perfectly grayscale mask must roundtrip byte-for-byte) from optical comparison (alpha MAE, width and pitch error, RGB/DeltaE only with normalized color management). Include independent positive/negative controls and device limitations; no blanket "100% compatible" based solely on reading a file.

## Executed checks

* Rust 1.99 CPU engine audit: 204 ProCraft-owned brushes across 21 bundled legacy .brushset files successfully parsed, each named and containing finite settings.
* Ten mapped but ineffective controls: independently written and read through brush archive, then two versions drawn with the same seeded stylus path (pressure, tilt and roll varied). Every compared output has 148 exactly equal Stamp structures, including geometry, pigment color/tint, shape orientation, alpha, grain state and transfer. Scatter positive control produced different stamps. These are manual limitation probes, ignored by ordinary test runs, so implementing missing behavior is not treated as a CI regression.
* Unknown synthetic field fixture: known plotSpacing retained, hypothetical futureFixtureParameter dropped on re-export. The manual test diagnoses forward compatibility rather than requiring the defect forever.
* Java SourceChecks: real PNG files for 256, 512, 1024 masks; all 1,376,256 decoded pixels compare byte-exact, opaque sRGB; independent decoder, separate shape/grain storage, reopening, corruption recovery/dedup checked.
* Existing engine suites on the same checkout: 25 brushfile tests passed (1 intentionally ignored), 3 brushlibrary tests passed, 132 stroke tests passed (1 intentionally ignored). This covers round-trips of ordinary brush and dual brush settings, legacy conversions, and stamp geometry, timing, tilt, pressure, speed, curvature, scatter and color logic. It is not a GPU pixel-parity claim.
* The exact Rust source_from_picture and image_side functions were copied verbatim to a standalone harness linked against the compiled image 0.25.10 dependency. A real 1024² mask with alternating alpha 64/255 and a partially transparent 1024×512 rectangle passed; the harness checked every pixel, size, and the padded rectangle edges. This validates the conversion code, not Android decoding.
* The full core native build was started with Rust 1.99 and locked dependencies. It reached compilation of procraft-core but was cancelled at the audit time/resource limit (available temporary storage ~780 MB). The new multi-format integration test in crates/core/tests/brush_source_roundtrip_audit.rs was therefore not executed. In particular no verified result for the full core BrushSession import/export/restart of the synthetic PNG fixture is claimed.
* Android UI not tested on a device. SourcePictureImportTest is prepared to exercise real PNG decode and the Android/Rust boundary with a test converter (including alpha and rectangular dimensions); it was not run in this audit. Physical-phone gallery permissions, Compose layout, Android application build and Procreate reference rendering remain outside the verified results.

Explicit diagnostic command: cargo test -p procraft-engine --test brush_compatibility_audit -- --include-ignored --nocapture.
