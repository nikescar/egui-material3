#![doc(hidden)]

use super::bing_wallpaper::{BingGridState, HttpActor};
use crate::{MaterialButton, MaterialCard2};
use eframe::egui::{self, Ui, Window};
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Treemap types
// ---------------------------------------------------------------------------

pub(crate) struct TreemapTile {
    pub(crate) area_weight: f32,
    pub(crate) url: String,
}

struct LayoutItem {
    url: String,
    rect: egui::Rect,
}

enum TileState {
    Loading(async_channel::Receiver<Result<Vec<u8>, String>>),
    Loaded,
    Failed,
}

struct TreemapState {
    tiles: Vec<TreemapTile>,
    layout: Vec<LayoutItem>,
    last_bounds: Option<egui::Rect>,
    image_states: HashMap<String, TileState>,
    roll_seed: u64,
    actor: HttpActor,
}

impl TreemapState {
    fn new() -> Self {
        let mut s = Self {
            tiles: Vec::new(),
            layout: Vec::new(),
            last_bounds: None,
            image_states: HashMap::new(),
            roll_seed: 1,
            actor: HttpActor::new(),
        };
        s.tiles = generate_treemap(s.roll_seed);
        s
    }

    fn roll(&mut self) {
        self.roll_seed = self.roll_seed.wrapping_add(1);
        self.image_states.clear();
        self.layout.clear();
        self.last_bounds = None;
        self.tiles = generate_treemap(self.roll_seed);
    }

    fn recompute_if_needed(&mut self, bounds: egui::Rect) {
        if bounds.width() <= 0.0 || bounds.height() <= 0.0 {
            return;
        }
        if self.last_bounds == Some(bounds) {
            return;
        }
        self.last_bounds = Some(bounds);
        self.layout = squarified_layout(&self.tiles, bounds);
    }

    fn ensure_images(&mut self) {
        for tile in &self.tiles {
            if !self.image_states.contains_key(&tile.url) {
                let rx = self.actor.fetch_bytes(tile.url.clone());
                self.image_states
                    .insert(tile.url.clone(), TileState::Loading(rx));
            }
        }
    }

    fn poll(&mut self, ctx: &egui::Context) {
        let resolved: Vec<(String, Result<Vec<u8>, String>)> = self
            .image_states
            .iter()
            .filter_map(|(url, state)| {
                if let TileState::Loading(rx) = state {
                    rx.try_recv().ok().map(|r| (url.clone(), r))
                } else {
                    None
                }
            })
            .collect();

        for (url, result) in resolved {
            match result {
                Ok(bytes) => {
                    ctx.include_bytes(url.clone(), bytes);
                    self.image_states.insert(url, TileState::Loaded);
                }
                Err(_) => {
                    self.image_states.insert(url, TileState::Failed);
                }
            }
        }

        if self
            .image_states
            .values()
            .any(|s| matches!(s, TileState::Loading(_)))
        {
            ctx.request_repaint();
        }
    }

    fn is_loaded(&self, url: &str) -> bool {
        matches!(self.image_states.get(url), Some(TileState::Loaded))
    }

    fn is_failed(&self, url: &str) -> bool {
        matches!(self.image_states.get(url), Some(TileState::Failed))
    }

    fn any_loading(&self) -> bool {
        self.image_states
            .values()
            .any(|s| matches!(s, TileState::Loading(_)))
    }
}

// ---------------------------------------------------------------------------
// RNG (xorshift64 — deterministic, no deps)
// ---------------------------------------------------------------------------

struct Rng {
    state: u64,
}

impl Rng {
    fn new(seed: u64) -> Self {
        // avoid zero state
        Self {
            state: seed ^ 0x9e3779b97f4a7c15,
        }
    }

    fn next_u64(&mut self) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state
    }

    fn range_u32(&mut self, lo: u32, hi: u32) -> u32 {
        // hi exclusive
        lo + (self.next_u64() as u32 % (hi - lo))
    }
}

// ---------------------------------------------------------------------------
// Squarified treemap layout (Bruls et al.)
// ---------------------------------------------------------------------------

fn squarified_layout(tiles: &[TreemapTile], bounds: egui::Rect) -> Vec<LayoutItem> {
    let total: f32 = tiles.iter().map(|t| t.area_weight).sum();
    if total <= 0.0 || bounds.area() <= 0.0 {
        return Vec::new();
    }
    let scale = bounds.area() / total;
    let items: Vec<(usize, f32)> = tiles
        .iter()
        .enumerate()
        .map(|(i, t)| (i, t.area_weight * scale))
        .collect();
    let mut out = Vec::with_capacity(tiles.len());
    let mut row: Vec<(usize, f32)> = Vec::new();
    squarify(&items, &mut row, bounds, tiles, &mut out);
    out
}

fn squarify(
    remaining: &[(usize, f32)],
    row: &mut Vec<(usize, f32)>,
    rect: egui::Rect,
    tiles: &[TreemapTile],
    out: &mut Vec<LayoutItem>,
) {
    if remaining.is_empty() {
        if !row.is_empty() {
            layout_row(row, rect, tiles, out);
        }
        return;
    }
    let short_side = rect.width().min(rect.height());
    let next = remaining[0];
    if row.is_empty() || worst_aspect(row, short_side) >= worst_aspect_with(row, next, short_side) {
        row.push(next);
        squarify(&remaining[1..], row, rect, tiles, out);
    } else {
        let next_rect = layout_row(row, rect, tiles, out);
        row.clear();
        squarify(remaining, row, next_rect, tiles, out);
    }
}

fn worst_aspect(row: &[(usize, f32)], w: f32) -> f32 {
    let sum: f32 = row.iter().map(|(_, a)| a).sum();
    let max_a = row.iter().map(|(_, a)| *a).fold(0.0_f32, f32::max);
    let min_a = row.iter().map(|(_, a)| *a).fold(f32::INFINITY, f32::min);
    let w2 = w * w;
    let s2 = sum * sum;
    if s2 <= 0.0 {
        return f32::INFINITY;
    }
    ((w2 * max_a) / s2).max(s2 / (w2 * min_a))
}

fn worst_aspect_with(row: &[(usize, f32)], next: (usize, f32), w: f32) -> f32 {
    let mut temp = row.to_vec();
    temp.push(next);
    worst_aspect(&temp, w)
}

fn layout_row(
    row: &[(usize, f32)],
    rect: egui::Rect,
    tiles: &[TreemapTile],
    out: &mut Vec<LayoutItem>,
) -> egui::Rect {
    let row_area: f32 = row.iter().map(|(_, a)| a).sum();
    if row_area <= 0.0 {
        return rect;
    }
    if rect.width() >= rect.height() {
        let row_w = row_area / rect.height();
        let mut y = rect.top();
        for &(idx, area) in row {
            let h = area / row_w;
            out.push(LayoutItem {
                url: tiles[idx].url.clone(),
                rect: egui::Rect::from_min_size(egui::pos2(rect.left(), y), egui::vec2(row_w, h)),
            });
            y += h;
        }
        egui::Rect::from_min_max(egui::pos2(rect.left() + row_w, rect.top()), rect.max)
    } else {
        let row_h = row_area / rect.width();
        let mut x = rect.left();
        for &(idx, area) in row {
            let w = area / row_h;
            out.push(LayoutItem {
                url: tiles[idx].url.clone(),
                rect: egui::Rect::from_min_size(egui::pos2(x, rect.top()), egui::vec2(w, row_h)),
            });
            x += w;
        }
        egui::Rect::from_min_max(egui::pos2(rect.left(), rect.top() + row_h), rect.max)
    }
}

// ---------------------------------------------------------------------------
// Treemap generation
// ---------------------------------------------------------------------------

pub(crate) fn generate_treemap(seed: u64) -> Vec<TreemapTile> {
    let mut rng = Rng::new(seed);
    let total = rng.range_u32(5, 12) as usize; // 5..=11
    (0..total)
        .map(|i| {
            let weight = 1.0 + (rng.range_u32(0, 41) as f32) * 0.1; // 1.0–5.0
            let tile_seed = seed.wrapping_mul(1000).wrapping_add(i as u64);
            TreemapTile {
                area_weight: weight,
                url: format!("https://picsum.photos/seed/{tile_seed}/600/400"),
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Window
// ---------------------------------------------------------------------------

#[doc(hidden)]
pub struct ImageListWindow {
    pub open: bool,
    bing: BingGridState,
    treemap: TreemapState,
}

impl Default for ImageListWindow {
    fn default() -> Self {
        Self {
            open: false,
            bing: BingGridState::new(),
            treemap: TreemapState::new(),
        }
    }
}

impl ImageListWindow {
    pub fn show(&mut self, ctx: &egui::Context) {
        self.bing.poll(ctx);
        self.bing.ensure_loading();
        self.treemap.poll(ctx);
        let mut open = self.open;
        Window::new("Image List Stories")
            .open(&mut open)
            .default_size([1000.0, 700.0])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.render_controls(ui);
                    ui.add_space(8.0);
                    self.render_treemap(ui);
                    ui.add_space(16.0);
                    ui.separator();
                    ui.add_space(8.0);
                    self.render_bing_grid(ui);
                });
            });
        self.open = open;
    }

    fn render_controls(&mut self, ui: &mut Ui) {
        ui.push_id("imagelist_controls", |ui| {
            ui.horizontal(|ui| {
                ui.heading("Image List");
                if ui.add(MaterialButton::filled("Target").small()).clicked() {
                    let _ = webbrowser::open(
                        "https://github.com/v5tech/bing-wallpaper/raw/refs/heads/main/bing-wallpaper.md",
                    );
                }
            });
        });
    }

    fn render_treemap(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.heading("Treemap Image List");
            if ui.add(MaterialButton::filled("Roll").small()).clicked() {
                self.treemap.roll();
            }
            if self.treemap.any_loading() {
                ui.spinner();
            }
        });

        self.treemap.ensure_images();

        let available_width = ui.available_width();
        let (response, painter) =
            ui.allocate_painter(egui::vec2(available_width, 500.0), egui::Sense::hover());
        let bounds = response.rect;

        self.treemap.recompute_if_needed(bounds);

        // Collect render info upfront to avoid borrow conflicts in closures
        let render_items: Vec<(egui::Rect, String, bool, bool)> = self
            .treemap
            .layout
            .iter()
            .map(|item| {
                let loaded = self.treemap.is_loaded(&item.url);
                let failed = self.treemap.is_failed(&item.url);
                (item.rect, item.url.clone(), loaded, failed)
            })
            .collect();

        for (rect, url, loaded, failed) in render_items {
            if loaded {
                ui.put(
                    rect,
                    egui::Image::from_uri(url.as_str()).fit_to_exact_size(rect.size()),
                );
            } else {
                painter.rect_filled(
                    rect,
                    0.0,
                    egui::Color32::from_gray(if failed { 60 } else { 40 }),
                );
            }
        }
    }

    fn render_bing_grid(&mut self, ui: &mut Ui) {
        ui.heading("Bing Wallpapers");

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
                                        egui::Image::from_uri(url.as_str()).fit_to_exact_size(size),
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

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_deterministic() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        assert_eq!(a.next_u64(), b.next_u64());
        assert_eq!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn rng_different_seeds_differ() {
        let mut a = Rng::new(1);
        let mut b = Rng::new(2);
        assert_ne!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn generate_tile_count_in_range() {
        for seed in 0u64..20 {
            let tiles = generate_treemap(seed);
            assert!(
                (5..=11).contains(&tiles.len()),
                "seed {seed}: count {} not in 5..=11",
                tiles.len()
            );
        }
    }

    #[test]
    fn tile_weights_positive() {
        for seed in 0u64..20 {
            for tile in generate_treemap(seed) {
                assert!(tile.area_weight > 0.0, "weight must be positive");
            }
        }
    }

    #[test]
    fn tile_url_picsum_format() {
        for tile in generate_treemap(1) {
            assert!(
                tile.url.starts_with("https://picsum.photos/seed/"),
                "url {} wrong format",
                tile.url
            );
        }
    }

    #[test]
    fn squarified_fills_bounds() {
        let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 500.0));
        let tiles = generate_treemap(1);
        let layout = squarified_layout(&tiles, bounds);
        assert_eq!(layout.len(), tiles.len());
        let total_area: f32 = layout.iter().map(|l| l.rect.area()).sum();
        // should fill within 1% of bounds area
        let diff = (total_area - bounds.area()).abs() / bounds.area();
        assert!(
            diff < 0.01,
            "layout area {total_area} != bounds area {}",
            bounds.area()
        );
    }

    #[test]
    fn roll_changes_layout() {
        let mut state = TreemapState::new();
        let urls_before: Vec<String> = state.tiles.iter().map(|t| t.url.clone()).collect();
        state.roll();
        let urls_after: Vec<String> = state.tiles.iter().map(|t| t.url.clone()).collect();
        assert_ne!(urls_before, urls_after, "roll should change URLs");
    }
}
