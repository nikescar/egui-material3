#![doc(hidden)]

use super::bing_wallpaper::{BingGridState, HttpActor};
use crate::{layout_grid, MaterialButton, MaterialCard2};
use eframe::egui::{self, Ui, Window};
use std::collections::HashMap;

// ---------------------------------------------------------------------------
// Treemap types
// ---------------------------------------------------------------------------

pub(crate) struct TreemapTile {
    pub(crate) col_span: usize,
    #[allow(dead_code)]
    pub(crate) img_w: u32,
    #[allow(dead_code)]
    pub(crate) img_h: u32,
    pub(crate) url: String,
}

pub(crate) struct TreemapRow {
    pub(crate) tiles: Vec<TreemapTile>,
    pub(crate) height: f32,
}

type RowRenderInfo = Vec<(f32, Vec<(usize, String, bool, bool)>)>;

enum TileState {
    Loading(async_channel::Receiver<Result<Vec<u8>, String>>),
    Loaded,
    Failed,
}

struct TreemapState {
    rows: Vec<TreemapRow>,
    image_states: HashMap<String, TileState>,
    roll_seed: u64,
    actor: HttpActor,
}

impl TreemapState {
    fn new() -> Self {
        let mut s = Self {
            rows: Vec::new(),
            image_states: HashMap::new(),
            roll_seed: 1,
            actor: HttpActor::new(),
        };
        s.rows = generate_treemap(s.roll_seed);
        s
    }

    fn roll(&mut self) {
        self.roll_seed = self.roll_seed.wrapping_add(1);
        self.image_states.clear();
        self.rows = generate_treemap(self.roll_seed);
    }

    fn ensure_images(&mut self) {
        for row in &self.rows {
            for tile in &row.tiles {
                if !self.image_states.contains_key(&tile.url) {
                    let rx = self.actor.fetch_bytes(tile.url.clone());
                    self.image_states
                        .insert(tile.url.clone(), TileState::Loading(rx));
                }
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

    fn pick_idx(&mut self, len: usize) -> usize {
        self.next_u64() as usize % len
    }
}

// ---------------------------------------------------------------------------
// Treemap generation
// ---------------------------------------------------------------------------

fn col_span_to_img_w(span: usize) -> u32 {
    match span {
        12 => 1200,
        9 => 900,
        8 => 800,
        6 => 600,
        4 => 400,
        3 => 300,
        2 => 200,
        _ => 400,
    }
}

fn random_spans(rng: &mut Rng, count: usize) -> Vec<usize> {
    match count {
        1 => vec![12],
        2 => {
            let opts: &[&[usize]] = &[&[6, 6], &[4, 8], &[8, 4]];
            opts[rng.pick_idx(opts.len())].to_vec()
        }
        3 => {
            let opts: &[&[usize]] = &[&[4, 4, 4], &[3, 3, 6], &[6, 3, 3], &[3, 6, 3]];
            opts[rng.pick_idx(opts.len())].to_vec()
        }
        4 => vec![3, 3, 3, 3],
        _ => vec![12],
    }
}

pub(crate) fn generate_treemap(seed: u64) -> Vec<TreemapRow> {
    let mut rng = Rng::new(seed);
    let total = rng.range_u32(5, 12) as usize; // 5..=11
    let mut rows = Vec::new();
    let mut remaining = total;
    let mut tile_index = 0u64;

    while remaining > 0 {
        let items_this_row = rng.range_u32(1, (remaining.min(4) as u32) + 1) as usize;
        let spans = random_spans(&mut rng, items_this_row);
        let height = rng.range_u32(120, 281) as f32;

        let tiles = spans
            .iter()
            .map(|&span| {
                let img_w = col_span_to_img_w(span);
                let img_h = height as u32;
                let tile_seed = seed.wrapping_mul(1000).wrapping_add(tile_index);
                let url = format!("https://picsum.photos/seed/{tile_seed}/{img_w}/{img_h}");
                tile_index += 1;
                TreemapTile {
                    col_span: span,
                    img_w,
                    img_h,
                    url,
                }
            })
            .collect();

        rows.push(TreemapRow { tiles, height });
        remaining -= items_this_row;
    }

    rows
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

        // Collect render info upfront to avoid borrow conflicts in closures
        let render_rows: RowRenderInfo = self
            .treemap
            .rows
            .iter()
            .map(|row| {
                let infos = row
                    .tiles
                    .iter()
                    .map(|t| {
                        let loaded = self.treemap.is_loaded(&t.url);
                        let failed = self.treemap.is_failed(&t.url);
                        (t.col_span, t.url.clone(), loaded, failed)
                    })
                    .collect();
                (row.height, infos)
            })
            .collect();

        let old_spacing = ui.spacing().item_spacing;
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 2.0);

        for (row_idx, (row_height, tile_infos)) in render_rows.into_iter().enumerate() {
            let mut grid = layout_grid().columns(12).gutter(2.0).margin(0.0);

            for (span, url, loaded, failed) in tile_infos {
                grid = grid.cell(span, move |ui| {
                    ui.set_min_height(row_height);
                    if loaded {
                        let size = egui::vec2(ui.available_width(), row_height);
                        ui.add(egui::Image::from_uri(url.as_str()).fit_to_exact_size(size));
                    } else if failed {
                        ui.centered_and_justified(|ui| {
                            ui.label("⚠");
                        });
                    } else {
                        ui.centered_and_justified(|ui| {
                            ui.spinner();
                        });
                    }
                });
            }

            ui.push_id(("treemap_row", row_idx), |ui| {
                ui.add(grid);
            });
        }

        ui.spacing_mut().item_spacing = old_spacing;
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
            let rows = generate_treemap(seed);
            let total: usize = rows.iter().map(|r| r.tiles.len()).sum();
            assert!(
                (5..=11).contains(&total),
                "seed {seed}: total {total} not in 5..=11"
            );
        }
    }

    #[test]
    fn each_row_spans_sum_to_12() {
        for seed in 0u64..20 {
            for row in generate_treemap(seed) {
                let sum: usize = row.tiles.iter().map(|t| t.col_span).sum();
                assert_eq!(sum, 12, "seed {seed}: row spans sum {sum} != 12");
            }
        }
    }

    #[test]
    fn row_height_in_range() {
        for seed in 0u64..20 {
            for row in generate_treemap(seed) {
                assert!(
                    row.height >= 120.0 && row.height <= 280.0,
                    "height {} out of [120,280]",
                    row.height
                );
            }
        }
    }

    #[test]
    fn tile_url_picsum_format() {
        let rows = generate_treemap(1);
        for row in &rows {
            for tile in &row.tiles {
                assert!(tile.url.starts_with("https://picsum.photos/seed/"));
                assert!(
                    tile.url.contains(&tile.img_w.to_string()),
                    "url {} missing img_w {}",
                    tile.url,
                    tile.img_w
                );
                assert!(
                    tile.url.contains(&tile.img_h.to_string()),
                    "url {} missing img_h {}",
                    tile.url,
                    tile.img_h
                );
            }
        }
    }

    #[test]
    fn roll_changes_layout() {
        let mut state = TreemapState::new();
        let urls_before: Vec<String> = state
            .rows
            .iter()
            .flat_map(|r| r.tiles.iter().map(|t| t.url.clone()))
            .collect();
        state.roll();
        let urls_after: Vec<String> = state
            .rows
            .iter()
            .flat_map(|r| r.tiles.iter().map(|t| t.url.clone()))
            .collect();
        assert_ne!(urls_before, urls_after, "roll should change URLs");
    }
}
