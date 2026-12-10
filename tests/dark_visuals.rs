//! Integration tests: dark visuals.
//!
//! Each test themes its own context with `apply_theme_context`, so they run
//! in parallel without sharing the process-wide default.

use egui_material3::theme::{
    apply_theme_context, theme_context_of, MaterialThemeContext, ThemeMode,
};
use egui_material3::MaterialTheme;

fn lum(c: egui::Color32) -> u32 {
    c.r() as u32 + c.g() as u32 + c.b() as u32
}

fn settings(mode: ThemeMode) -> MaterialThemeContext {
    MaterialThemeContext {
        theme_mode: mode,
        ..Default::default()
    }
}

#[test]
fn explicit_modes_use_their_scheme() {
    let ctx = egui::Context::default();
    set_theme_mode(ThemeMode::Light);
    apply_theme(&ctx, None::<fn() -> ThemeMode>);
    let light = ctx.style().visuals.panel_fill;
    set_theme_mode(ThemeMode::Dark);
    apply_theme(&ctx, None::<fn() -> ThemeMode>);
    let dark = ctx.style().visuals.panel_fill;
    println!("light={light:?} dark={dark:?}");
    assert!(lum(dark) < lum(light), "panel_fill not darker in Dark mode");
}

#[test]
fn auto_mode_follows_detector() {
    let ctx = egui::Context::default();
    set_theme_mode(ThemeMode::Auto);
    apply_theme(&ctx, Some(|| ThemeMode::Dark));
    let dark = ctx.style().visuals.panel_fill;
    apply_theme(&ctx, Some(|| ThemeMode::Light));
    let light = ctx.style().visuals.panel_fill;
    assert!(
        lum(dark) < lum(light),
        "Auto+Dark detector not dark: {dark:?} vs {light:?}"
    );
}

#[test]
fn clearing_returns_to_the_default() {
    let ctx = egui::Context::default();
    apply_theme_context(&ctx, &settings(ThemeMode::Dark), None::<fn() -> ThemeMode>);
    MaterialTheme::clear(&ctx);
    assert_eq!(
        theme_context_of(&ctx).theme_mode,
        MaterialThemeContext::default().theme_mode,
        "settings fall back to the default once cleared"
    );
}
