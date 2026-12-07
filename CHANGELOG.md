# Changelog

All notable changes to this project will be documented in this file.

## [0.33.1] - 2026-12-07

### Miscellaneous

- Add git-cliff changelog automation and release script

## [0.33.0] - 2026-12-06

### Bug Fixes

- Use primary_container for text selection background
- Use semi-transparent primary for text selection
- Use inverse_surface for text selection (egui doesn't support alpha)
- Examples were bypassing theme.rs selection colors
- Hide datatable last row overflow
- Add clipping for widget cells in datatable
- **select:** Add text clipping to prevent overflow
- **select:** Center text vertically with symmetric margins
- **select:** Use fixed height for dropdown options with text clipping
- **input:** Add IME patch for egui 0.33 to fix backspace/arrow keys
- **input:** Center text vertically in input fields
- **theme:** Use correct dark scheme instead of token swapping for dark mode
- **list:** Render background after drawer content for correct sizing
- **datatable:** Sorting now persists correctly across redraws
- **datatable:** Apply responsive font sizing to cell content
- **list:** Fix multiline text overlap and add editable drawer example
- **list:** Align trailing widgets and text with multiline content
- **list:** Balance top/bottom padding for wrapped text without overline
- **theme:** Sync dark mode state across all color lookups
- **theme:** Use surface for panel_fill; add dark visuals tests
- **chips:** Correct vertical centering with font-aware metrics
- Select helper_text/error_text now reserves layout space
- Select defaults to available_width instead of fixed 200px
- Resolve all clippy -D warnings and fmt issues on 0.37 branch
- Gate svg tests behind cfg(feature = "svg"), fix fmt
- Use eframe::App::update in doc example; move doc tests to release workflow
- Mark eframe doc example as ignore (dev-deps unavailable to doctests)

### Documentation

- Add renderer backend section and OS-specific usage to README

### Features

- **select:** Add compact mode with minimal padding
- **datatable:** Add static height drawer example
- **dialog:** Enhance API to support programmatic closing from content
- **input:** Add Material Design 3 text input component
- **examples:** Add egui widget gallery window
- **datatable:** Add selective drawer support with row-level conditions
- **button:** Use mode-aware text colors for Filled buttons
- **datatable:** Add CSV export and dialog-based row addition
- **datatable:** Add cell tooltips and header font size configuration
- **list:** Add optional drawer functionality with selective expansion
- **list:** Add multi-line secondary text with balanced vertical centering
- **list:** Add icon label below leading icon
- **datatable:** Add responsive design for small screens
- **datatable:** Add CompactMode to override auto-responsive behavior
- **list:** Add fill_width option to MaterialList
- **list:** Add editable list example with custom trailing widgets
- **examples:** Improve drawer list layout with overlapping controls
- User-selectable renderer backend (wgpu / glow / x11 / wayland) (#65)

### Miscellaneous

- Remove debug messages for selection colors
- Apply rustfmt formatting
- Add drawer enhancement docs and additional tests
- Remove dead/unused code from story windows
- Bump version to 0.33.0
- Set version to 0.0.0 (injected from git tag at release)
- Gitignore distbin (CI artifact download dir)
- Fix distbin gitignore (was merged with /reference/ entry)

### Refactor

- **datatable:** Make cell tooltips optional with smart mode

### Ci

- Add features to release build matrix for 0.33 (glow/x11/wayland)
- Use macos-latest instead of macos-13 in release workflow
- Inject git tag version into Cargo.toml at release time
- Use trusted publishing (OIDC) for crates.io; add id-token permission
- Use rust-lang/crates-io-auth-action for trusted publishing

### Test

- **theme:** Add text color contrast validation tests
- Serialize global-theme tests

## [0.0.4] - 2025-09-03


