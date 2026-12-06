#![doc(hidden)]

use super::bing_wallpaper::BingGridState;
use crate::{MaterialButton, MaterialCard2};
use eframe::egui::{self, Ui, Window};

#[doc(hidden)]
pub struct ImageListWindow {
    pub open: bool,
    bing: BingGridState,
}

impl Default for ImageListWindow {
    fn default() -> Self {
        Self {
            open: false,
            bing: BingGridState::new(),
        }
    }
}

impl ImageListWindow {
    pub fn show(&mut self, ctx: &egui::Context) {
        self.bing.poll(ctx);
        self.bing.ensure_loading();
        let mut open = self.open;
        Window::new("Image List Stories")
            .open(&mut open)
            .default_size([1000.0, 700.0])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.render_controls(ui);
                    ui.add_space(8.0);
                    self.render_bing_grid(ui);
                });
            });
        self.open = open;
    }

    fn render_controls(&mut self, ui: &mut Ui) {
        ui.push_id("imagelist_controls", |ui| {
            ui.horizontal(|ui| {
                ui.heading("Image List — Bing Wallpapers");
                if ui.add(MaterialButton::filled("Target").small()).clicked() {
                    let _ = webbrowser::open(
                        "https://github.com/v5tech/bing-wallpaper/raw/refs/heads/main/bing-wallpaper.md",
                    );
                }
            });
        });
    }

    fn render_bing_grid(&mut self, ui: &mut Ui) {
        if let Some(err) = &self.bing.error {
            ui.colored_label(egui::Color32::RED, format!("Error: {err}"));
            return;
        }

        if self.bing.images.is_empty() {
            if self.bing.loading {
                ui.spinner();
            } else {
                ui.label("Loading manifest…");
            }
            return;
        }

        let images = self.bing.visible_images().to_vec();
        let available = ui.available_width();
        let gutter = 2.0;
        let col_width = (available - gutter * 3.0) / 4.0;
        let img_height = (col_width * 240.0 / 320.0).round();

        for img in &images {
            self.bing.ensure_image(&img.thumbnail_url);
        }

        let old_spacing = ui.spacing().item_spacing;
        ui.spacing_mut().item_spacing = egui::vec2(gutter, gutter);

        for chunk in images.chunks(4) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(gutter, gutter);
                for img in chunk {
                    let loaded = self.bing.is_image_loaded(&img.thumbnail_url);
                    let failed = self.bing.is_image_failed(&img.thumbnail_url);
                    let url = img.thumbnail_url.clone();
                    let size = egui::vec2(col_width, img_height);
                    ui.add(
                        MaterialCard2::elevated()
                            .media_area(move |ui| {
                                if loaded {
                                    ui.add(
                                        egui::Image::from_uri(url.as_str())
                                            .fit_to_exact_size(size),
                                    );
                                } else if failed {
                                    ui.centered_and_justified(|ui| {
                                        ui.label("⚠");
                                    });
                                } else {
                                    ui.centered_and_justified(|ui| {
                                        ui.spinner();
                                    });
                                }
                            })
                            .media_height(img_height)
                            .header(&img.title, Some(img.date.as_str()))
                            .width(col_width),
                    );
                }
            });
        }

        ui.spacing_mut().item_spacing = old_spacing;

        if self.bing.has_more() {
            ui.add_space(4.0);
            if ui.add(MaterialButton::filled("Load More")).clicked() {
                self.bing.load_more(4);
            }
        }
    }
}
