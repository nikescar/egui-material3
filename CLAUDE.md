# egui-material3

Material Design 3 component library for [egui](https://github.com/emilk/egui). Rust library crate; ships components, theming, color science, and an MVVM layer.

## Build & Run

```bash
# Interactive component gallery (primary dev target)
cargo run --example stories --features "wgpu,x11,wayland"

# Tests (requires Vulkan/GL — see CI for xvfb setup)
cargo test --lib --tests --features "wgpu,x11,wayland"

# Doc tests
cargo test --doc

# Lint (must be warning-free)
cargo clippy --all-targets --features "wgpu,x11,wayland" -- -D warnings

# Format
cargo fmt

# Docs
cargo doc --no-deps --open

# Release (tags, generates CHANGELOG, pushes — triggers CI release)
./scripts/release.sh <version>   # e.g. 0.38.0
```

## Project Structure

```
src/
  lib.rs              — public API, re-exports
  material_theme.rs   — MaterialTheme: load/switch themes, light/dark
  fonts.rs            — font loading (Roboto, Material Symbols)
  color/              — HCT color science, DynamicScheme, TonalPalette
  tokens/             — M3 design tokens
  mvvm/               — ViewModel trait, ValState, RefState (reactive state)
  button/             — MaterialButton (builder, rendering, tokens, types)
  datatable/          — MaterialDataTable
  list/               — list_item, list, ListTile*
  shapes/             — M3 shape morphing (Morph, Cubic, CornerRounding)
  date_picker/        — DatePicker
  time_picker/        — TimePicker
  carousel/           — Carousel
  <widget>.rs         — all other components (one file per widget)
examples/
  stories/            — component gallery: main.rs + one *_window.rs per widget
  *.rs                — standalone examples (mvvm, nobel_prizes, etc.)
tests/                — integration tests (egui_kittest widget tests)
resources/            — fonts (.ttf), theme JSONs, sample data
scripts/
  release.sh          — bump version, generate CHANGELOG, tag
tools/                — codegen scripts (color tokens, fonts)
```

## Component Pattern

Complex widgets get a directory with `builder.rs / rendering.rs / tokens.rs / types.rs`.
Simple widgets are a single `src/<name>.rs`.
Every widget has a matching `examples/stories/<name>_window.rs` demo.

Public types use `Material` prefix: `MaterialButton`, `MaterialTheme`, `MaterialInput`, etc.

## Features

| Feature | Purpose |
|---------|---------|
| `wgpu` / `glow` | Renderer — required for examples and tests |
| `x11` / `wayland` | Linux windowing (add both for Linux dev) |
| `svg` | SVG rendering via resvg |
| `svg_solar` / `svg_noto` / `svg_twemoji` | Bundled icon/emoji sets (large binaries) |
| `system-theme` | OS dark/light detection via dark-light |
| `ondemand` | Remote image loading (ureq) |
| `spreadsheet` | SQLite-backed spreadsheet (diesel, rusqlite) |

## Cargo.toml Version

`version = "0.0.0"` — the CI release workflow substitutes the real version from the git tag at publish time. Do not change it manually.

## Conventions

- Conventional commits: `feat:`, `fix:`, `chore:`, `ci:`, `perf:`, `refactor:`, `doc:`
- `chore(release):` commits are skipped by git-cliff (don't use for real changes)
- Branches: `main` (current), `0.37`, `0.33` (maintenance); feature branches `feat/*` / `fix/*`
- No `panic!` or `unwrap` in library code
- Clippy warnings are errors in CI — keep `--all-targets` clean
- `cargo fmt` before committing

## Testing

- Unit tests: co-located in source files (`#[cfg(test)]`)
- Integration tests: `tests/` — use `egui_kittest` for widget-level tests
- Snapshot tests: `egui_kittest` with `features = ["snapshot", "wgpu"]`
- Doc tests: all `#[doc]` examples must compile and run

## egui Version

Tracking egui **git main** (not a crates.io release). `[patch.crates-io]` in `Cargo.toml` redirects all egui/eframe/egui_extras/egui_kittest to the git repo. When egui breaks the API, fix it in this crate before merging.
