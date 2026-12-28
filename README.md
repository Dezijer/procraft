<p align="center">
  <img src="assets/app-icon/procraft-1024.png" alt="ProCraft's app icon: a paintbrush in a warm-to-cool blend, in a black outline, on a black tile" width="128">
</p>

<h1 align="center">ProCraft</h1>

<p align="center">
  <b>Digital painting for Android tablets and phones, powered by a Rust engine and wgpu renderer.</b><br>
  Pressure-sensitive brushes, layer editing, masks, adjustments, selection and transform, animation and 3D painting.
</p>

<p align="center">
  <a href="https://github.com/Dezijer/procraft/releases"><img src="https://raw.githubusercontent.com/Kunzisoft/Github-badge/main/get-it-on-github.png" alt="Get it on GitHub" height="60"></a>
  <a href="https://apps.obtainium.imranr.dev/redirect?r=obtainium://add/https://github.com/Dezijer/procraft"><img src="https://raw.githubusercontent.com/ImranR98/Obtainium/main/assets/graphics/badge_obtainium.png" alt="Get it on Obtainium" height="60"></a>
</p>

<p align="center">
  <img alt="Rust engine" src="https://img.shields.io/badge/engine-Rust-lightblue?style=flat&logo=rust&logoColor=white">
  <img alt="GPU renderer: wgpu" src="https://img.shields.io/badge/renderer-wgpu-lightblue?style=flat">
  <img alt="Kotlin and Jetpack Compose" src="https://img.shields.io/badge/UI-Kotlin%20%C2%B7%20Jetpack%20Compose-blue?style=flat">
  <img alt="Minimum: Android 8 (API 26)" src="https://img.shields.io/badge/min-Android%208%20%28API%2026%29-blue?style=flat">
  <img alt="Target: Android 16 (API 36)" src="https://img.shields.io/badge/target-Android%2016%20%28API%2036%29-blue?style=flat">
  <a href="#license"><img alt="Licensing information" src="https://img.shields.io/badge/license-details-blue?style=flat"></a>
  <img alt="Desktop: Windows and Linux" src="https://img.shields.io/badge/desktop-Windows%20%C2%B7%20Linux-blue?style=flat">
  <img alt="Status: beta" src="https://img.shields.io/badge/status-beta-lightblue?style=flat">
</p>

## Download

Android Release previews are available on the [Releases page](https://github.com/Dezijer/procraft/releases). Choose the newest preview and expand its assets:

| Edition | Recommended for |
| --- | --- |
| `ProCraft-Full-arm64-release-preview.apk` | Tablets and larger screens |
| `ProCraft-Pocket-arm64-release-preview.apk` | Phones and smaller screens |

Both APKs target ARM64 Android devices. SHA-256 checksums are included with each release. These are test-signed preview builds: export or back up your artwork before uninstalling or changing signing certificates. Windows, Linux and iPad packages are not included in the current preview.

## Recent changes

- **Brushes:** Preserve pigment mode in Wet Mix, imported shape and grain reuse and export, accurate full-pressure roundness, rectangular shape-mask fitting, and 16.6 MB smaller bundled brush-preview archive.
- **Canvas and gestures:** optional one-finger panning in Pocket, consistent off-canvas paint retention, four-finger full-screen gestures and a global hover-fill switch.
- **Layers and file formats:** consistent clipping after merges and edits, safer layer deletion, group blend modes retained on reopen, and group opacity and blend modes retained in PSD round-trips.
- **Filters:** corrected adjustment-layer mask blending, identity Curves and zero-ink Halftone; bundled Infinite Plugins 1.0.27.
- **Animation and 3D:** model-local X-axis paint/eraser symmetry, retained frame selection and onion-skin colors, corrected playback direction and OBJ mesh-group export. Android playback and preview caches are cleared appropriately when leaving an artwork.

[Full release notes and downloads](https://github.com/Dezijer/procraft/releases) include the complete changes and the remaining preview limitations.

### Rendering regression comparisons

<table>
  <tr>
    <td width="33%"><img src="https://raw.githubusercontent.com/Dezijer/procraft/1fc74c5b51f4fb151b58950977b9719b916268bb/docs/release-images/2026.12.29/halftone-zero-ink.png" alt="Halftone zero-ink comparison"><br><sub>Halftone: no stray ink on pure white.</sub></td>
    <td width="33%"><img src="https://raw.githubusercontent.com/Dezijer/procraft/1fc74c5b51f4fb151b58950977b9719b916268bb/docs/release-images/2026.12.29/curves-identity.png" alt="Identity Curves comparison"><br><sub>Curves: identity leaves pixels unchanged.</sub></td>
    <td width="33%"><img src="https://raw.githubusercontent.com/Dezijer/procraft/fcf8c4a56e8bdbfc1e55b012f5ce12651ad5ef75/docs/release-images/2026.12.29/multiply-mask.png" alt="Multiply adjustment mask comparison"><br><sub>Multiply: masks preserve unfiltered pixels.</sub></td>
  </tr>
</table>

These are actual GPU readbacks from synthetic regression canvases. The preview has passed automated ARM64 builds, tests covering 54 filter paths, 27 blend modes, and 28,800 layer operations. Full physical-device validation and direct GPU brush parity testing are still pending.

## Found a bug?

[Report a problem](https://github.com/Dezijer/procraft/issues/new?template=report-a-bug.yml) or [suggest a feature](https://github.com/Dezijer/procraft/issues). Tell us what happened, what you were doing, and what you expected, if you can. Screenshots and screen recordings help; please hide any private information. No technical knowledge is needed. Reports in your own language are welcome. If possible, include your device, stylus and app version.

<p align="center">
  <img src="assets/app-icon/procraft-pocket-256.png" alt="ProCraft Pocket's app icon: the same paintbrush in a black outline on a dark cream tile" width="56" align="absmiddle">&nbsp;&nbsp;
  <b>ProCraft Pocket</b>
</p>

<p align="center">
  <img src="docs/images/switch-interface.jpg" alt="Switching from Full UI to Pocket UI, step by step, on a phone: 1, tap Actions (the wrench) in the top bar; 2, open the Prefs tab and tap Interface, the last row, which reads Full; 3, pick Pocket in the menu" width="80%">
</p>

<p align="center">
  <a href="#painting">Painting</a> ·
  <a href="#layers-and-colour">Layers &amp; colour</a> ·
  <a href="#adjustments-and-transform">Adjustments &amp; transform</a> ·
  <a href="#actions">Actions</a> ·
  <a href="#planned-features">Planned features</a> ·
  <a href="#building-instructions">Building</a>
</p>

<br>

<p align="center">
  <img src="docs/images/demo.webp" alt="Dusk painted in ProCraft from a blank canvas, at a person's pace: the Soft Airbrush picked in the brush library and its size set; colours picked on the Classic square; the sky filled indigo by dragging the colour onto the canvas and airbrushed in bands of purple, magenta, orange and gold; a new layer for a glow and one for the sun, a circle that snaps round and is filled; two ranges of hills outlined and filled; pines and birds inked; stars airbrushed and made to glow with Bloom; the Layers panel opened on its seven layers" width="100%">
  <br>
  <sub><b>Dusk</b>, painted from a blank canvas on a Lenovo Legion Tab: the brush library, the colour picker, the layers, a sun snapped round and filled, hills filled the same way, pines, stars with Bloom. About 1:20; the <a href="docs/images/demo.mp4">full video</a> (MP4, 2:21) shows every menu at close to real speed. Every stroke is a pen stroke with pressure, eased in and out, played by the <a href="tools/showcase">demo script</a>.</sub>
</p>

<br>

<p align="center">
  <img src="docs/images/canvas.jpg" alt="The finished Dusk on the canvas: a sky from deep indigo through purple, magenta and orange to gold, a pale sun with a soft glow, birds, two ranges of purple hills with dark pines, and stars; the top bar with Gallery and the tools, and the sidebar with the size and opacity sliders, undo and redo" width="100%">
  <br>
  <sub>The canvas: the tools along the top, size and opacity in the sidebar, the whole screen for the painting.</sub>
</p>

<br>

## Painting

<table>
<tr>
<td width="50%"><img src="docs/images/brushes.jpg" alt="The Brush library over Dusk: the sets Sketching, Inking, Drawing, Painting (chosen), Watercolour, Calligraphy, Airbrushing, Spray Paint, Charcoals, Textures and Abstract, each with its icon, and the Painting set's brushes with a preview stroke each"><br><sub>The brush library: eleven sets of our own brushes, each previewed with a stroke.</sub></td>
<td width="50%"><img src="docs/images/studio.jpg" alt="The Brush Studio on Round Brush: the tabs from Stroke path to About this brush, the Shape tab with its shape source and input style, and the Drawing Pad with a pressure scribble"><br><sub>The Brush Studio: stroke path, stabilization, taper, shape, grain, rendering, wet mix, colour dynamics and more, tried out on the drawing pad.</sub></td>
</tr>
</table>

<br>

## Brush files

Brushes come in from a file manager (open with ProCraft) or from the brush library's **+ › Add from File**.

| File Type | Parsing Method | Plugin Engine Support |
|---|---|---|
| `.brush`, `.brushset`, `.brushlibrary` | read as they are, every setting kept; edited in the Brush Studio | not needed |
| `.abr` (Photoshop) | tips, textures and dynamics made into ProCraft brushes | not yet |
| `.gbr`, `.gih`, `.vbr` (GIMP) | tips (each image of a pipe, the shape of a generated brush) made into ProCraft brushes | not yet |
| `.kpp`, `.bundle` (Krita) | made into ProCraft brushes | **Krita tools** plugin: drawn as Krita draws them, with a Krita brush studio of its own |
| `.sut`, `.sutg` (Clip Studio Paint) | made into ProCraft brushes; textures it keeps encrypted come in as their previews | not yet |
| A picture (`.png`, `.jpg`) of ibisPaint brush QR codes, through **Add from File** | each code's settings made into a ProCraft brush on a round tip; a code holds no pictures, so patterns and textures don't come | not yet |

<sub>A brush made from another app's file keeps its look as closely as ProCraft's engine allows; a plugin engine draws it the way that app does. Plugins are off until you turn them on in Actions › Plugins.</sub>

<br>

## Layers and colour

<table>
<tr>
<td width="50%"><img src="docs/images/layers.jpg" alt="The Layers panel over Dusk: seven layers, each with its thumbnail (stars, pines, the near and far hills, the sun, its glow and the sky), their blend mode letters and visibility boxes, and the background colour"><br><sub>Layers with blend modes, opacity, alpha lock, clipping masks, masks and groups. Layers past what the GPU holds are kept compressed, so artworks with hundreds of layers open and paint smoothly.</sub></td>
<td width="50%"><img src="docs/images/colour.jpg" alt="The Colors panel on its Disc tab: a hue ring around a saturation and brightness disc, the current and previous colours, and the Classic, Harmony, Value and Palettes tabs"><br><sub>Colour: disc, classic, harmony, value (with hex) and palettes.</sub></td>
</tr>
</table>

<br>

## Adjustments and transform

<table>
<tr>
<td width="50%"><img src="docs/images/adjust.jpg" alt="Hue, Saturation, Brightness on Dusk's sky: the hue moved to 40 percent turns the sky blue at the top and pink at the horizon, with the Hue, Saturation and Brightness sliders below"><br><sub>Hue, saturation, brightness on the sky layer, live. Also colour balance, curves, gradient map, blurs, noise, sharpen, bloom, glitch, halftone, chromatic aberration, liquify and clone, on the layer or painted on.</sub></td>
<td width="50%"><img src="docs/images/transform.jpg" alt="Transform in Warp on the sun layer: a mesh with corner handles over the sun, and the toolbar with Freeform, Uniform, Distort and Warp, then Advanced Mesh, Flip Horizontal, Flip Vertical, Rotate 45, Fit to Canvas, Bilinear and Reset"><br><sub>Transform: freeform, uniform, distort and warp, with snapping. Selection: automatic, freehand, rectangle and ellipse, with feather.</sub></td>
</tr>
</table>

<br>

## Actions

<p align="center">
  <img src="docs/images/actions.jpg" alt="The Actions panel on its Canvas tab over Dusk: Crop and Resize, the Animation Assist, Page Assist, Drawing Guide and Reference switches, Edit Drawing Guide, Flip horizontal, Flip vertical and Canvas information, under the Add, Canvas, Share, Video, Prefs and Help tabs" width="100%">
  <br>
  <sub>Actions: add files, photos and text; the canvas, its guides and assists; share as PNG, JPEG, PSD, PDF, TIFF, GIF or MP4; a time-lapse of every artwork; preferences and gesture controls.</sub>
</p>

<br>

## Planned features

The shared engine and interfaces support Android, desktop and iPad development. Current downloadable previews are Android ARM64.

| Area | Status |
|---|---|
| Canvas: the top bar, the sidebar (size, opacity, modify, undo, redo), full screen, gestures (pinch, rotate, quick fit, two- and three-finger taps, scrub to clear) | ✅ |
| Brush engine: shape and grain sources, stroke path, stabilization, taper, rendering and glazes, wet mix, colour dynamics, pen pressure and tilt; the library and the Brush Studio | ✅ |
| Layers: blend modes, opacity, alpha lock, clipping masks, masks, groups, merge, the reference layer; large artworks kept compressed off the GPU | ✅ |
| Colour: disc, classic, harmony, value and palettes; history; eyedropper; filling by dragging the colour onto the canvas | ✅ |
| Adjustments, each with its toolbar, on the layer or painted on | ✅ |
| Selection (automatic, freehand, shapes, feather) and transform (freeform, uniform, distort, warp, snapping) | ✅ |
| Shapes that snap clean, drawing guides and drawing assist (2D, isometric, perspective, symmetry), text | ✅ |
| Animation and page assists, the reference window | ✅ |
| Gallery: stacks, new-canvas presets, import and share (PNG, JPEG, PSD, PDF, TIFF, GIF, MP4), time-lapse | 🚧 nearly done |
| 3D painting: OBJ and USDZ models, texture sets, painting on the mesh, lights and environments | 🚧 |
| Desktop: Windows and Linux, the same interface with a mouse, a pen tablet and keyboard shortcuts; an installer, an AppImage and a .deb | 🚧 beta |
| iPad: the same app in SwiftUI over the shared engine, with the Apple Pencil's hover, squeeze and barrel roll; an unsigned .ipa to sideload | 🚧 beta |
| Plugins: `.procraft-plugin` files you import in Actions › Plugins, each off until you turn it on and gone without a trace when you turn it off. Filters (a few lines of WGSL, under Adjustments) and sandboxed WebAssembly that changes how the app behaves, such as Interface, Touch offset and ColorDrop tools. How to write one: [docs/plugins.md](docs/plugins.md) | ✅ |
| More for plugins: buttons that change the artwork (asking permission first), panels of their own, the colour picker drawn their way, kinds of artwork and of layer of their own, such as Vector layers | ✅ |
| Brush engines in plugins: brush files another app's engine draws, drawn by a plugin as that app draws them, with a brush studio of its own, such as Krita tools (Krita's pixel brush) | 🚧 |
| Reference pictures on the canvas and round it, never part of the artwork, with Krita's sets of them (`.krf`): the Krita tools plugin (on the iPad they show, without its pickers yet) | ✅ |
| Phones: ProCraft Pocket, the Pocket UI, in both downloads and switched in Prefs › Interface (alpha) | 🚧 |

<sub>✅ works today · 🚧 in progress · ⬜ not started · 🚫 not planned</sub>

<br>

## Installing on an iPad

When an iPad package (`procraft-<version>-ipados-unsigned.ipa`) is available in [Releases](https://github.com/Dezijer/procraft/releases), install it with a sideloading tool that signs it with your own Apple ID:

* **AltStore** (with a Windows PC or a Mac): install AltServer on the computer and, through it, AltStore on the iPad, then in AltStore's My Apps tap **+** and pick the .ipa.
* **SideStore** (no computer once it is set up): install it as its own guide says, then in its My Apps tap **+** and pick the .ipa.
* **Sideloadly** (Windows or Mac): plug the iPad in, drop the .ipa on Sideloadly, enter your Apple ID and press Start.

The first time, iPadOS asks you to trust your Apple ID (Settings › General › VPN & Device Management) and, from iPadOS 16, to turn on Developer Mode (Settings › Privacy & Security). With a free Apple ID an app signed this way runs for 7 days before it must be refreshed (AltStore and SideStore do that by themselves while the computer or the app is reachable), and only 3 such apps can be installed at once.

<br>

## Installing on NixOS

Nix installation uses the project's Linux release archives once those packages and their checksums have been published. Enable `experimental-features = nix-command flakes`.

* **Run it**: `nix run github:Dezijer/procraft`
* **Add it to your configuration**: `procraft.url = "github:Dezijer/procraft";` among your flake's inputs, then `nixpkgs.overlays = [ procraft.overlays.default ];` and `environment.systemPackages = [ pkgs.procraft ];`
* Or run the AppImage with nixpkgs' `appimage-run`: `appimage-run procraft-<version>-linux-x86_64.AppImage`

<br>

## Building Instructions
*One Gradle command builds the whole app: it compiles the Rust engine with [cargo-ndk](https://github.com/bbqsrc/cargo-ndk) and generates the Kotlin bindings.*

* Clone this repository
* Make sure you have at least 6 GB of free disk space
* enter `android` and run `./gradlew assembleFullRelease -Pprocraft.abis=arm64-v8a` (`assemblePocketRelease` for ProCraft Pocket), or open that folder in Android Studio and press Run.
* the desktop app: `cargo run --release -p procraft-desktop` from the repository's root; its installer and packages with `packaging/windows/package.ps1` (WiX v5) and `packaging/linux/package.sh` (nfpm, appimagetool).
* the iPad app, on a Mac with Xcode and XcodeGen: `ios/build-ipa.sh` makes the unsigned .ipa.

Build time dependencies:

<details>
  <summary>required tools</summary>

  ```
      rustup, with the aarch64-linux-android and x86_64-linux-android targets
      cargo install cargo-ndk --version "^4" --locked
      Android SDK (API 37) and NDK 29.0.14206865
      JDK 17 or newer
  ```
</details>

`cargo test --workspace` runs the engine's and the renderer's tests on the desktop.

| Path | What |
|---|---|
| `crates/engine` | document, brushes, stroke geometry, canvas view (no GPU) |
| `crates/gpu` | wgpu renderer: layers, strokes, compositing, display |
| `crates/core` | what both apps share above the renderer: the canvas session, every touch and gesture, the tools' state (adjustments, transform, selection, crop, Recolor) and which of them a button ends, the gallery, presets, gradients, time-lapse, the brush library's files, the layer menu, exports and their file names, and keyboard shortcuts; with the Android app's UniFFI bindings |
| `android` | the Android app (Gradle) |
| `desktop` | the desktop app (egui) for Windows and Linux |
| `ios` | the iPad app (SwiftUI over `crates/core`) |
| `packaging` | the desktop app's Windows installer and Linux packages, as the release workflow builds them |

The current Android previews are built in CI. Desktop and iPad build instructions are provided for development; those platforms are not part of the current APK release.

## Translations

Pass new app labels, accessibility text, and notices through `tr`. Use a full message
with numbered placeholders for values that may move in another language. Keep saved
keys, brush settings, and artwork names out of the lookup.

Run `python tools/check_i18n.py --catalog` to list the English messages. The
App translations are in `crates/core/src/i18n/`. Edit the second string in each
pair and keep its placeholders. Register new language catalogs
in `crates/core/src/i18n.rs` using language tags such as `pt-BR`. Missing entries
use the parent language or English.
The app follows the system language unless one is picked under Help › Advanced
settings › Language (System is the default). On Android the pick is the app's own
language, the same as Settings › Apps › ProCraft › Language from Android 13 (AppCompat
keeps it before); the tablet and Pocket interfaces share it. The desktop keeps it in
its settings file. The iPad uses iOS's own language setting for the app, in the
Settings app. Set `PROCRAFT_LANGUAGE` to start the desktop app in a language for one
run.

Android generates its localized widget strings from `android/app/build.gradle.kts`.
`ios/localize.sh` generates the system Settings, bundle, and widget strings for
iPad. The pull request check flags new hardcoded text in app and plugin sources
and checks the catalogs' placeholders. A message no catalog has yet shows in English;
`python tools/check_i18n.py --catalog --complete` lists each one a catalog lacks.

Put plugin translations in the manifest's `locales` object, keyed by language tag
and then by English message. Manifest labels and descriptions use their text as keys.
The packaging scripts put these translations in `assets/procraft-locales.json`.
Version 2 plugins can mark labels, choices, and notices with a local `message!` macro.
For text with values, call `ui.translate` with the source message and its numbered values.
Version 1 plugins use `kit::message!` and declare interface 24 or later when passing values.

<br>

## License

Licensing: [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE) for the material covered by those licenses. Separately designated contributions are governed by [LICENSE-FORK.md](LICENSE-FORK.md). See [AI-DISCLOSURE.md](AI-DISCLOSURE.md) for external contribution requirements. Existing attribution and third-party licenses remain in force.

- **Third-party material:** the Inter font, Lucide icons and the light panoramas the app bundles,
  and the libraries it's built with, are listed in [NOTICE](NOTICE).
- **Every asset**, with its author, source and licence, is in [ATTRIBUTION.md](ATTRIBUTION.md).
- **Icons** drawn using vector outlines ([`tools/icons/draw_icons.py`](tools/icons/draw_icons.py),
  to the [style guide](docs/icons/STYLE_GUIDE.md)).
- **The demo painting**, *Dusk*, was made in ProCraft; see [ATTRIBUTION.md](ATTRIBUTION.md).

<br>

## Misc info for myself

Try to use [semantic commit](https://kapeli.com/cheat_sheets/Semantic_Commits.docset/Contents/Resources/Documents/index)
messages. Use `feat:` / `fix:` / `chore:` / `docs:` / etc.
