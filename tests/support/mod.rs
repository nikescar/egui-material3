#![cfg(feature = "kittest")]
//! Shared kittest harness for widget tests.
//!
//! `harness_for` builds a headless egui_kittest harness whose context holds
//! `theme` (via `MaterialTheme::set`), so tests never touch the global theme
//! and run in parallel. `themes` gives the light, dark and high-contrast
//! parametrisation every widget test should cover.

use egui_kittest::Harness;
use egui_material3::theme::{ContrastLevel, MaterialThemeContext};
use egui_material3::MaterialTheme;

/// A harness of `size` points drawing `app` with `theme`.
pub fn harness_for<'a>(
    theme: MaterialTheme,
    size: egui::Vec2,
    app: impl FnMut(&mut egui::Ui) + 'a,
) -> Harness<'a> {
    // Icon glyphs come from the Material Symbols font, which tests do not load.
    // Eight 0.25 s steps let the longest transition (the search view's
    // 100 ms delay and 600 ms expand) settle within `run`.
    let mut harness = Harness::builder()
        .with_size(size)
        .with_max_steps(8)
        .allow_missing_glyphs()
        .build_ui(app);
    MaterialTheme::set(&harness.ctx, theme);
    harness.run();
    harness
}

/// Wraps `try_snapshot_options`, turning a wgpu adapter-not-found panic into a
/// `RenderError` so callers can skip gracefully on headless CI.
#[allow(dead_code)]
pub fn no_adapter_is_an_error<T>(
    render: impl FnOnce() -> Result<T, egui_kittest::SnapshotError>,
) -> Result<T, egui_kittest::SnapshotError> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(render)).unwrap_or_else(|_| {
        Err(egui_kittest::SnapshotError::RenderError {
            err: "no adapter: the renderer could not be created".to_owned(),
        })
    })
}

/// Wraps `harness.render()` (returns `Result<_, String>`), turning a wgpu
/// adapter-not-found panic into an `Err` so callers can skip on headless CI.
#[allow(dead_code)]
pub fn no_adapter_render_error<T>(render: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(render))
        .unwrap_or_else(|_| Err("no adapter: the renderer could not be created".to_owned()))
}

/// Light, dark and dark high-contrast themes from the default theme file.
pub fn themes() -> Vec<(&'static str, MaterialTheme)> {
    let file = MaterialThemeContext::default().material_theme;
    let from = |dark, contrast| match &file {
        Some(file) => MaterialTheme::from_theme_file(file, dark, contrast),
        None => MaterialTheme::baseline(dark),
    };
    vec![
        ("light", from(false, ContrastLevel::Normal)),
        ("dark", from(true, ContrastLevel::Normal)),
        ("dark_high_contrast", from(true, ContrastLevel::High)),
    ]
}
