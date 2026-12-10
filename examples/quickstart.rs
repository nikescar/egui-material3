// ============================================================================
// Module:       quickstart (example)
// Description:  A minimal egui-material3 app: the README's quick start.
//
// Dependencies: eframe, egui, egui_material3
// ============================================================================

//! Minimal egui-material3 app. This is the "Quick start" code from the README.
//!
//! ```sh
//! cargo run --example quickstart
//! ```

use eframe::egui;
use egui_material3::{
    fonts,
    theme::{apply_theme_context, theme_context_of, ThemeMode},
    MaterialButton, MaterialCheckbox, MaterialChip, MaterialSlider, MaterialSwitch, MaterialTheme,
};

fn main() -> eframe::Result {
    eframe::run_native(
        "egui-material3 quick start",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([480.0, 320.0]),
            ..Default::default()
        },
        Box::new(|cc| {
            // Roboto at the type scale's weights, Material Symbols (used by icon
            // names such as "check"), and the type scale mapped into egui's text styles.
            fonts::install(&cc.egui_ctx);
            // Compose's baseline light scheme for this context's widgets.
            MaterialTheme::set(&cc.egui_ctx, MaterialTheme::baseline(false));
            Ok(Box::<App>::default())
        }),
    )
}

#[derive(Default)]
struct App {
    notifications: bool,
    dark_mode: bool,
    volume: f32,
    starred: bool,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add(MaterialCheckbox::new(
                &mut self.notifications,
                "Email notifications",
            ));

            if ui
                .add(MaterialSwitch::new(&mut self.dark_mode).text("Dark mode"))
                .changed()
            {
                // Also themes egui's own visuals, so the panel background follows.
                let mut settings = theme_context_of(ui.ctx());
                settings.theme_mode = if self.dark_mode {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                };
                apply_theme_context(ui.ctx(), &settings, None::<fn() -> ThemeMode>);
            }

            ui.add(MaterialSlider::new(&mut self.volume, 0.0..=100.0).text("Volume"));
            ui.add(MaterialChip::filter("Starred only", &mut self.starred));

            if ui
                .add(MaterialButton::filled("Save").leading_icon("check"))
                .clicked()
            {
                // ...
            }
        });
    }
}
