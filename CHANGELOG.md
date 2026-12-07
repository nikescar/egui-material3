# Changelog

All notable changes to this project will be documented in this file.

## [0.38.1] - 2026-12-07

### Documentation

- Add CLAUDE.md project onboarding guide

### Miscellaneous

- Add git-cliff changelog automation and release script

## [0.38.0-pre] - 2026-12-06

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
- **build:** Make a fresh clone build on Windows/macOS
- Make cargo clippy --all-targets warning-free
- Remove panics from library code and the build script
- **widgets:** M3 state layers and AccessKit roles, labels and states
- **input:** Detect focus on the TextEdit's own id so the label floats
- **checkbox:** Draw the disabled check mark in surface so it stays visible
- **snackbar:** Keep the show time in egui memory so auto_dismiss fires
- **slider:** Mark the range slider changed and keep the dragged thumb
- **drawer:** Draw the modal scrim above the page so it blocks and dismisses
- **chips:** Call on_click for filter chips after toggling
- **select, menu, tabs:** Derive widget ids from the widget, not its position
- **datatable:** Scope the table's visuals to its own Ui
- **list:** Size items with three lines of text at least 88dp
- **imagelist:** Download remote images on a background thread, with size caps
- **examples:** Build the stories and svg_icon_demo with --all-features
- **notification:** Wire up auto_dismiss
- **dialog, actionsheet:** Remove raw-pointer unsafe around the open flag
- **treeview, breadcrumbs:** Real responses and roles; current crumb not disabled
- **imagelist:** Load every image source off the UI thread, with size and decode limits
- **image_utils:** Refuse SVGs and PNGs larger than 4096 px
- **integration:** Add 14 missing pub mod declarations
- **integration:** Add date_picker, time_picker mods and missing re-exports
- **integration:** Add all missing pub use re-exports and pub mod color
- **icon:** Add cfg(feature="svg") guards on resvg-dependent code
- Select helper_text/error_text now reserves layout space
- Select defaults to available_width instead of fixed 200px
- **stories:** Force glow renderer on OpenBSD
- **build:** Make a fresh clone build on Windows/macOS (#7)
- Resolve all clippy -D warnings and fmt issues on main
- Gate svg tests behind cfg(feature = "svg"), fix fmt
- **tests:** Add no_adapter_is_an_error to buttons snapshot helper
- **ci:** Catch wgpu panic in elevation snapshot, remove redundant build job, add multi-platform release binaries
- **tests:** Move no_adapter_is_an_error to support, guard all wgpu snapshot tests
- **tests:** Allow dead_code on no_adapter_is_an_error
- **tests:** Guard harness.render() against wgpu panic with no_adapter_render_error
- **build:** Skip SVG asset check on docs.rs (no network, no local files)
- **doctests:** Add missing use imports and fix compilation errors in doc examples
- **deps:** Apply library eframe pattern with per-OS renderer (#60)
- **ci:** Use pull_request_target and add write permissions for backport action
- Resolve egui 0.38 compat issues; remove egui-file-dialog (no 0.38 release yet)
- Resolve egui 0.38 API breaks (Shape::Clear, ColorImage::resolution, Visuals striped)

### Documentation

- **stories:** Full-screen dialog, dialog response, bottom and side sheets
- **actionsheet:** Make the doc examples compile
- **stories:** Expressive slider, wavy progress and loading indicator stories
- **stories:** Date and time picker stories
- **stories:** Scroll behaviours, flexible bars, overflow, bottom app bar and floating toolbars
- Rewrite README with M3 style, badges, branch table, contributors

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
- Port to egui, eframe and egui_extras 0.37
- **theme:** Material 3 foundation tokens, per-context theme and test harness
- **selection:** M3 checkbox, radio and switch on tokens
- **button:** M3 button sizes, shapes, toggle buttons, button groups and split button
- **input:** Material 3 text fields on the foundation tokens
- **select:** Exposed dropdown menu with keyboard, filtering and menu tokens
- **typography:** Bundled Roboto and Material Symbols, type scale text styles, icon rewrite
- **navigation:** M3 navigation bar and rail; drawer and tabs on the M3 tokens
- **stories:** Navigation story for the bar, rail, drawer and tabs
- **snackbar:** M3 snackbar host, durations, write-back and tokens
- **tooltip:** Plain tooltip on egui's Tooltip, and a rich tooltip
- **color:** Dynamic colour, a port of Material Color Utilities
- **dialog, sheets:** M3 dialogs, full-screen dialog, bottom and side sheets on a shared scrim
- **segmented-button, divider:** M3 segmented buttons and dividers
- **menu:** M3 menus with submenus, check and radio items, and keyboard
- **list:** M3 list tokens, leading media and controls, segmented lists
- **card:** M3 card tokens, elevation per state, and selectable cards
- **carousel:** Multi-browse, uncontained, hero and full-screen carousels
- **extras:** Data table, dash counter, timeline and layout grid draw with the context's Material 3 tokens
- **shapes:** RoundedPolygon, Morph and the 35 Material 3 Expressive shapes
- **slider:** M3 Expressive sizes, handle, stops, centred, range and vertical sliders
- **progress:** Round caps, wavy variants and Compose indeterminate timing
- **loading-indicator:** The M3 Expressive loading indicator
- Export the shapes and loading indicator modules and SliderSize
- **pickers:** Material 3 date and time pickers
- **deps:** Make dark-light and resvg optional, behind system-theme and svg features
- **chips:** M3 chips on tokens: paddings, colours, elevation, remove target, a11y, chip sets
- **badge:** M3 badges: error colours, 6 dot, 16 label, 999+, Compose offsets, a11y
- **fab:** M3 icon button sizes, widths, shapes and toggles, medium and extended FABs, FAB menu
- **search:** Material 3 search bar with docked and full-screen search views
- **app-bars:** M3 top app bars with scroll behaviours, bottom app bar, docked and floating toolbars
- Integrate all lnorton89 PRs (#8, #24-#59)
- User-selectable renderer backend (wgpu / glow / x11 / wayland) (#63)
- Restore egui-file-dialog using nikescar fork bump/egui-0.38 branch

### Miscellaneous

- Remove debug messages for selection colors
- Apply rustfmt formatting
- Add drawer enhancement docs and additional tests
- Add final integrate_prs.sh with all fixes baked in
- Update fix_lib_rs to replace full pub use block via Python
- Remove dead/unused code from story windows
- Merge main into integration/test-all-prs
- Merge origin/main (fix(build): Windows/macOS clone fix PR #7)
- Set version to 0.0.0 (injected from git tag at release)
- Gitignore distbin (CI artifact download dir)
- Fix distbin gitignore (was merged with /reference/ entry)
- Bump egui/eframe/egui_extras/egui_kittest to 0.38 git main; fix 0.38 API breaks

### Refactor

- **datatable:** Make cell tooltips optional with smart mode

### Build

- Download SVG assets only when EGUI_MATERIAL3_DOWNLOAD_SVG=1

### Ci

- Add PR check workflow (fmt, clippy, build, test)
- Drop clippy (unavailable on OpenBSD)
- Restore clippy (runs on Ubuntu CI)
- Add stale bot, split CI jobs, fix release workflow
- Add backport action for 0.37 and 0.33 branches
- Remove CI gate from release workflow, run build matrix directly
- Install mesa GLES and use software renderer for wgpu pixel tests
- Switch to Lavapipe Vulkan software renderer for wgpu pixel tests
- Add xvfb-run and WGPU_BACKEND=vulkan for Lavapipe wgpu rendering
- Use ppa:kisak/turtle Mesa for Vulkan software rendering (bevy_egui pattern)
- Add concurrency group to cancel duplicate runs on same ref
- Compile doc tests without running, run only lib and integration tests
- Move doc tests to tag-push-only workflow
- Move doc tests to release workflow (main branch)
- Mark eframe doc example ignore; set WGPU_BACKEND=gl for test stability
- Use macos-latest instead of macos-13 in release workflow
- Inject git tag version into Cargo.toml at release time
- Use trusted publishing (OIDC) for crates.io; add id-token permission
- Use rust-lang/crates-io-auth-action for trusted publishing

### Style

- Apply rustfmt
- Rustfmt
- Cargo fmt tests/paint.rs
- Fix doc comment indentation via cargo fmt
- Fix doc comment indentation in tabs.rs via stable cargo fmt

### Test

- **theme:** Add text color contrast validation tests
- Serialize global-theme tests
- Snackbar, snackbar host, tooltips and notification auto-dismiss
- **color:** Golden tests against Theme Builder exports and MCU's suite
- Dialogs, sheets and the scrim: tokens, 32 % scrim pixel, motion, close reasons, Escape, focus trap, drag to dismiss
- **extras:** Theme colours per context and light/dark snapshots
- **progress:** Use a whole number of cycles in the long-uptime test
- **slider, progress:** Geometry, keyboard, AccessKit and snapshots for sliders, progress and the loading indicator
- Date and time pickers: keyboard grid, range, year list, input validation, dial drag, dialogs and snapshots
- **app-bars:** Heights, collapse under scroll, scrolled colour, overflow, a11y and snapshots

## [0.0.4] - 2025-09-03


