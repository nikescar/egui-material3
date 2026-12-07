<h1 align="center">egui-material3</h1>

<p align="center">
  <a href="https://crates.io/crates/egui-material3"><img src="https://img.shields.io/crates/v/egui-material3?style=for-the-badge" alt="Crates.io"></a>
  <a href="LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20%7C%20Apache--2.0-blue?style=for-the-badge" alt="License"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/rust-2021-orange?style=for-the-badge&logo=rust&logoColor=white" alt="Rust 2021"></a>
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/egui-0.37-blueviolet?style=for-the-badge" alt="egui 0.37"></a>
  <a href="https://docs.rs/egui-material3"><img src="https://img.shields.io/docsrs/egui-material3?style=for-the-badge" alt="docs.rs"></a>
</p>

**Material Design 3 components and theming for [egui](https://github.com/emilk/egui): buttons, chips, dialogs, navigation, pickers, dynamic colour, and more — no WebView, pure Rust.**

<table>
<tr><td><b>Full M3 component set</b></td><td>Buttons, FABs, chips, badges, cards, carousels, dialogs, sheets, drawers, navigation bar/rail, tabs, search, top/bottom app bars, sliders, progress, pickers, tooltips, snackbars, data tables, tree view, and more.</td></tr>
<tr><td><b>Dynamic colour</b></td><td>Port of Material Color Utilities: seed a palette from any colour, switch light/dark mode and contrast level at runtime, or follow the OS preference with the <code>system-theme</code> feature.</td></tr>
<tr><td><b>M3 tokens throughout</b></td><td>Colours, typography, shape, elevation, state layers, and AccessKit a11y roles wired to the M3 token system — not hard-coded values.</td></tr>
<tr><td><b>Optional SVG icons</b></td><td>Solar (~1,200 icons), Noto Emoji (~3,600), and Twemoji (~3,700) bundled as optional features; rasterised with <code>resvg</code> at runtime (<code>svg</code> feature). Zero cost when unused.</td></tr>
<tr><td><b>No feature is on by default</b></td><td><code>svg</code>, <code>system-theme</code>, <code>ondemand</code>, and <code>spreadsheet</code> are all opt-in; a minimal app pulls in only egui and serde.</td></tr>
<tr><td><b>Interactive component explorer</b></td><td><code>cargo run --example stories --features "wgpu,x11,wayland"</code> opens a live gallery with every component, all variants, and theme switching.</td></tr>
</table>

<img src="./resources/screenshot.png" alt="Material Design 3 Components" width="700"/>

---

## Branches & Versions

This crate's version tracks egui so you can always pick the right branch for your project:

| Branch | egui version | Status |
|--------|-------------|--------|
| `main` | 0.38 (current) | active development |
| `0.37` | 0.37 | maintenance |
| `0.33` | 0.33 | legacy |

```toml
# Always pulls the latest compatible release for your egui version
egui-material3 = "0.38"   # egui 0.38 — main branch
egui-material3 = "0.37"   # egui 0.37
egui-material3 = "0.33"   # egui 0.33
```

---

## Quick Install

```bash
# No features (core widgets only)
cargo add egui-material3

# SVG icons + OS dark-mode detection
cargo add egui-material3 --features "svg,system-theme"

# All SVG icon and emoji collections (~39 MB binary increase)
cargo add egui-material3 --features svg_emoji

# Full-featured
cargo add egui-material3 --features "svg,system-theme,ondemand,spreadsheet"
```

Or in `Cargo.toml`:

```toml
[dependencies]
egui-material3 = { version = "0.38", features = ["svg", "system-theme"] }
```

---

## Renderer backend

`egui-material3` does not pull in a renderer by default. Choose a renderer and, on Linux/BSD, a windowing backend:

| Feature | What it adds |
|---------|-------------|
| `wgpu`  | DirectX 12 / Metal / Vulkan renderer |
| `glow`  | OpenGL ES renderer (required on BSD and Android) |
| `x11`   | X11 windowing (Linux, BSD) |
| `wayland` | Wayland windowing (Linux) |

```bash
# Windows / macOS
cargo run --example stories --features wgpu

# Linux (Vulkan + both windowing backends)
cargo run --example stories --features "wgpu,x11,wayland"

# BSD (glow + X11; wgpu has no BSD backend)
cargo run --example stories --features "glow,x11"

# Android
cargo run --example stories --features glow

# OpenGL fallback on Linux
cargo run --example stories --features "glow,x11,wayland"
```

---

## Target Sections in Cargo.toml

Platform-specific dependency blocks for projects targeting multiple OSes:

```toml
# Windows
[target.'cfg(target_os = "windows")'.dependencies]
eframe         = { git = "https://github.com/emilk/egui", default-features = false, features = ["default_fonts", "wgpu"] }
egui-material3 = { git = "https://github.com/nikescar/egui-material3", branch = "main", default-features = false, features = ["wgpu"], optional = true }

# macOS
[target.'cfg(target_os = "macos")'.dependencies]
eframe         = { git = "https://github.com/emilk/egui", default-features = false, features = ["default_fonts", "wgpu"] }
egui-material3 = { git = "https://github.com/nikescar/egui-material3", branch = "main", default-features = false, features = ["wgpu"], optional = true }

# Linux
[target.'cfg(target_os = "linux")'.dependencies]
eframe         = { git = "https://github.com/emilk/egui", default-features = false, features = ["default_fonts", "wgpu", "x11", "wayland"], optional = true }
egui-material3 = { git = "https://github.com/nikescar/egui-material3", branch = "main", default-features = false, features = ["wgpu", "x11", "wayland"], optional = true }

# BSD
[target.'cfg(any(target_os = "openbsd", target_os = "freebsd", target_os = "netbsd"))'.dependencies]
eframe         = { git = "https://github.com/emilk/egui", default-features = false, features = ["default_fonts", "glow", "x11"], optional = true }
egui-material3 = { git = "https://github.com/nikescar/egui-material3", branch = "main", default-features = false, features = ["glow", "x11"], optional = true }

# Android
[target.'cfg(target_os = "android")'.dependencies]
eframe         = { git = "https://github.com/emilk/egui", default-features = false, features = ["default_fonts", "glow", "android-native-activity"] }
egui-material3 = { git = "https://github.com/nikescar/egui-material3", branch = "main", default-features = false, features = ["glow"], optional = true }
```

---

## Features

| Feature | Default | What it adds |
|---------|---------|-------------|
| `wgpu` | off | DirectX 12 / Metal / Vulkan renderer. Required to run examples on Windows, macOS, Linux. |
| `glow` | off | OpenGL ES renderer. Required on BSD and Android; fallback on other platforms. |
| `x11` | off | X11 windowing backend (Linux, BSD). Combine with `wgpu` or `glow`. |
| `wayland` | off | Wayland windowing backend (Linux). Combine with `wgpu` or `glow`. |
| `svg` | off | SVG icon rasterisation via resvg: `MaterialIconButton::svg`, `MaterialFab::svg_data`, `image_utils::svg_to_png_bytes`. Without it, SVG widgets paint nothing. |
| `system-theme` | off | `detect_os_theme()` / `ThemeMode::Auto` follows the OS light/dark setting via the `dark-light` crate. Without it, returns `ThemeMode::Light`. |
| `ondemand` | off | Online images in `MaterialImageList`; Google Fonts downloads in `setup_google_fonts`. |
| `spreadsheet` | off | `MaterialSpreadsheet` with SQLite backend. |
| `svg_solar` | off | ~1,200 Solar UI/UX icons embedded at compile time (enables `svg`). |
| `svg_noto` | off | ~3,600 Noto Emoji embedded at compile time (enables `svg`). |
| `svg_twemoji` | off | ~3,700 Twemoji embedded at compile time (enables `svg`). |
| `svg_emoji` | off | All three icon collections above. |

---

## Quick Start

```rust
use eframe::egui;
use egui_material3::{
    MaterialButton, MaterialCheckbox, MaterialSlider, ButtonVariant,
    theme::{setup_google_fonts, setup_local_theme, load_fonts, load_themes},
};

fn main() -> Result<(), eframe::Error> {
    eframe::run_native(
        "My M3 App",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            setup_google_fonts(Some("Roboto"));
            setup_local_theme(None);
            load_fonts(&cc.egui_ctx);
            load_themes();
            Ok(Box::<MyApp>::default())
        }),
    )
}

#[derive(Default)]
struct MyApp { checked: bool, value: f32 }

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add(MaterialButton::new("Filled").variant(ButtonVariant::Filled));
            ui.add(MaterialCheckbox::new(&mut self.checked, "Enable"));
            ui.add(MaterialSlider::new(&mut self.value, 0.0..=100.0));
        });
    }
}
```

---

## Components

### Input & Selection
- **MaterialButton** — filled, outlined, text, elevated, tonal; sizes; toggle groups; split button
- **MaterialIconButton** — standard, filled, filled tonal, outlined, toggle
- **MaterialCheckbox**, **MaterialSwitch**, **MaterialRadio** / **MaterialRadioGroup**
- **MaterialSlider** / **MaterialRangeSlider** — M3 Expressive style with shape library
- **MaterialSelect** — exposed dropdown with filter, keyboard nav, and menu alignment
- **MaterialChip** — filter, assist, input, suggestion; chip sets

### Navigation & Layout
- **MaterialTopAppBar** — standard, center-aligned, medium, large; scroll behaviours; collapse/expand
- **MaterialBottomAppBar**, **MaterialToolbar** — docked and floating variants
- **MaterialNavigationBar**, **MaterialNavigationRail**
- **MaterialDrawer** — permanent, dismissible, modal
- **MaterialTabs** — primary and secondary
- **MaterialBreadcrumbs**, **MaterialMenu**, **MaterialSearchBar** / **MaterialSearchView**

### Feedback & Information
- **MaterialDialog** — standard and full-screen
- **MaterialBottomSheet**, **MaterialSideSheet** — shared scrim
- **MaterialSnackbar** — host, durations, write-back
- **MaterialTooltip** — rich tooltip
- **MaterialBadge** — dot, label, error colours, Compose offsets
- **MaterialProgress** — linear, circular, wavy, loading indicator
- **MaterialNotification**

### Data Display
- **MaterialCard2** — elevated, filled, outlined; selection state
- **MaterialCarousel** — Compose-keyline multi-browse, hero, full-screen, uncontained
- **MaterialList** — one-, two-, three-line; visual density
- **MaterialDataTable** — sorting, selection, custom cells
- **MaterialSpreadsheet** — SQLite backend (`spreadsheet` feature)
- **MaterialTimeline**, **MaterialTreeView**

### Media & Icons
- **MaterialImageList** — standard, masonry, woven; online/offline; smart cache (`ondemand`)
- **MaterialLayoutGrid**
- **MaterialFab** — primary, secondary, tertiary, surface, branded; medium and extended
- **MaterialIcon**, **MaterialSymbol** — outlined, rounded, sharp

---

## Examples

```bash
# Interactive component explorer — start here (Linux)
cargo run --example stories --features "wgpu,x11,wayland"

# Windows / macOS
cargo run --example stories --features wgpu

# Widget gallery
cargo run --example widget_gallery_example --features "wgpu,x11,wayland"

# Nobel Prize data table demo
cargo run --example nobel_prizes_example --features "wgpu,x11,wayland"

# SVG icon demo (requires feature)
cargo run --example svg_icon_demo --features "wgpu,x11,wayland,svg_solar"

# Run stories with optional features
cargo run --example stories --features "wgpu,x11,wayland,svg,system-theme,ondemand"
```

---

## Documentation

- [API docs — docs.rs](https://docs.rs/egui-material3)
- [Material Design 3 Guidelines](https://m3.material.io/)
- [Examples](./examples/)
- [Changelog](./CHANGELOG.md)

---

## Contributing

Issues and pull requests are welcome. Please check the [open issues](https://github.com/nikescar/egui-material3/issues) or open a new one before starting large changes.

```bash
cargo build                          # check it compiles
cargo run --example stories --features "wgpu,x11,wayland"   # smoke-test the UI (Linux)
```

## Contributors

<a href="https://github.com/nikescar/egui-material3/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=nikescar/egui-material3" />
</a>

---

## License

Licensed under either of:

- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)
- Apache License, Version 2.0 ([LICENSE-Apache-2.0](LICENSE-Apache-2.0) or <http://www.apache.org/licenses/LICENSE-2.0>)

at your option.
