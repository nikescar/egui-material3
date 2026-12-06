#![doc(hidden)]

use crate::{image_list, MaterialButton};
use eframe::egui::{self, Ui, Window};

#[doc(hidden)]
pub struct ImageListWindow {
    pub open: bool,
    columns: usize,
    text_protected: bool,
    item_spacing: f32,
}

impl Default for ImageListWindow {
    fn default() -> Self {
        Self {
            open: false,
            columns: 3,
            text_protected: false,
            item_spacing: 2.0,
        }
    }
}

impl ImageListWindow {
    pub fn show(&mut self, ctx: &egui::Context) {
        let mut open = self.open;
        Window::new("Image List Stories")
            .open(&mut open)
            .default_size([1000.0, 700.0])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.render_controls(ui);
                    ui.add_space(20.0);
                    self.render_image_list_examples(ui);
                });
            });
        self.open = open;
    }

    fn render_controls(&mut self, ui: &mut Ui) {
        ui.push_id("imagelist_controls", |ui| {
            ui.horizontal(|ui| {
                ui.heading("Image List Controls");
                if ui.add(MaterialButton::filled("Target").small()).clicked() {
                    let _ = webbrowser::open(
                        "https://github.com/v5tech/bing-wallpaper/raw/refs/heads/main/bing-wallpaper.md",
                    );
                }
            });
        });
    }

    fn render_image_list_examples(&mut self, ui: &mut Ui) {
        ui.heading("Standard Image List");

        let list = image_list()
            .id_salt("standard_imagelist")
            .columns(self.columns)
            .item_spacing(self.item_spacing)
            .text_protected(self.text_protected)
            .item_with_callback("Photo 001", "resources/320x240.png", || {})
            .item_with_callback("Photo 002", "resources/320x240.png", || {})
            .item_with_callback("Photo 003", "resources/320x240.png", || {})
            .item_with_callback("Photo 004", "resources/320x240.png", || {})
            .item_with_callback("Photo 005", "resources/320x240.png", || {})
            .item_with_callback("Photo 006", "resources/320x240.png", || {});

        ui.add(list);
    }
}
