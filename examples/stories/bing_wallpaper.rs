// ============================================================================
// Module:       stories::bing_wallpaper
// Description:  Shared bing wallpaper manifest loader and grid state.
//               Uses a smol actor + ureq for non-blocking HTTP fetches.
//               Images are loaded as bytes and registered via ctx.include_bytes
//               so egui_extras can decode them without an HTTP image loader.
//
// Dependencies: smol, async_channel, ureq
// ============================================================================
#![doc(hidden)]

use async_channel::{bounded, unbounded, Sender};
use eframe::egui;
use std::collections::HashMap;
use std::io::Read;
use std::time::Duration;

const MANIFEST_URL: &str =
    "https://github.com/v5tech/bing-wallpaper/raw/refs/heads/main/bing-wallpaper.md";

// ---------------------------------------------------------------------------
// Data model
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct BingImage {
    pub date: String,
    pub title: String,
    pub thumbnail_url: String,
    // kept for future "open full image" actions
    #[allow(dead_code)]
    pub full_url: String,
}

// ---------------------------------------------------------------------------
// Markdown parser  (format: "DATE | [TITLE (© copy)](URL)")
// ---------------------------------------------------------------------------

pub fn parse_manifest(text: &str) -> Vec<BingImage> {
    text.lines()
        .filter_map(|line| {
            if !line.contains("| [") {
                return None;
            }
            let (date_part, rest) = line.split_once(" | ")?;
            let date = date_part.trim().to_string();
            let md = rest.trim();
            let title_start = md.find('[')? + 1;
            let title_end = md.find(']')?;
            let url_start = md.find("](")? + 2;
            let url_end = md.rfind(')')?;
            if url_start >= url_end {
                return None;
            }
            let title = md[title_start..title_end].to_string();
            let base_url = md[url_start..url_end].to_string();
            let sep = if base_url.contains('?') { "&" } else { "?" };
            let thumbnail_url = format!("{}{}w=320&h=240", base_url, sep);
            let full_url = format!("{}{}w=1920&h=1080", base_url, sep);
            Some(BingImage {
                date,
                title,
                thumbnail_url,
                full_url,
            })
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Smol HTTP actor — handles both text and binary fetches
// ---------------------------------------------------------------------------

enum HttpMsg {
    GetText {
        url: String,
        reply_to: Sender<Result<String, String>>,
    },
    GetBytes {
        url: String,
        reply_to: Sender<Result<Vec<u8>, String>>,
    },
}

#[derive(Clone)]
pub struct HttpActor {
    sender: async_channel::Sender<HttpMsg>,
}

impl HttpActor {
    pub fn new() -> Self {
        let (sender, receiver) = unbounded::<HttpMsg>();
        smol::spawn(async move {
            while let Ok(msg) = receiver.recv().await {
                match msg {
                    HttpMsg::GetText { url, reply_to } => {
                        let result = smol::unblock(move || {
                            let agent = ureq::AgentBuilder::new()
                                .timeout(Duration::from_secs(15))
                                .build();
                            agent
                                .get(&url)
                                .call()
                                .map_err(|e| e.to_string())
                                .and_then(|r| r.into_string().map_err(|e| e.to_string()))
                        })
                        .await;
                        let _ = reply_to.send(result).await;
                    }
                    HttpMsg::GetBytes { url, reply_to } => {
                        let result = smol::unblock(move || {
                            let agent = ureq::AgentBuilder::new()
                                .timeout(Duration::from_secs(15))
                                .build();
                            agent
                                .get(&url)
                                .call()
                                .map_err(|e| e.to_string())
                                .and_then(|r| {
                                    let mut buf = Vec::new();
                                    r.into_reader()
                                        .read_to_end(&mut buf)
                                        .map(|_| buf)
                                        .map_err(|e| e.to_string())
                                })
                        })
                        .await;
                        let _ = reply_to.send(result).await;
                    }
                }
            }
        })
        .detach();
        Self { sender }
    }

    pub fn fetch_text(&self, url: String) -> async_channel::Receiver<Result<String, String>> {
        let (reply_tx, reply_rx) = bounded(1);
        let sender = self.sender.clone();
        smol::spawn(async move {
            let _ = sender
                .send(HttpMsg::GetText {
                    url,
                    reply_to: reply_tx,
                })
                .await;
        })
        .detach();
        reply_rx
    }

    pub fn fetch_bytes(&self, url: String) -> async_channel::Receiver<Result<Vec<u8>, String>> {
        let (reply_tx, reply_rx) = bounded(1);
        let sender = self.sender.clone();
        smol::spawn(async move {
            let _ = sender
                .send(HttpMsg::GetBytes {
                    url,
                    reply_to: reply_tx,
                })
                .await;
        })
        .detach();
        reply_rx
    }
}

// ---------------------------------------------------------------------------
// Per-image loading state
// ---------------------------------------------------------------------------

enum ImageState {
    Loading(async_channel::Receiver<Result<Vec<u8>, String>>),
    Loaded,
    Failed,
}

// ---------------------------------------------------------------------------
// Grid state shared by layout-grid and card-2 stories
// ---------------------------------------------------------------------------

pub struct BingGridState {
    pub images: Vec<BingImage>,
    pub visible_count: usize,
    pub loading: bool,
    pub error: Option<String>,
    actor: HttpActor,
    manifest_pending: Option<async_channel::Receiver<Result<String, String>>>,
    image_states: HashMap<String, ImageState>,
}

impl BingGridState {
    pub fn new() -> Self {
        Self {
            images: Vec::new(),
            visible_count: 8,
            loading: false,
            error: None,
            actor: HttpActor::new(),
            manifest_pending: None,
            image_states: HashMap::new(),
        }
    }

    /// Start manifest load if not already running or done.
    pub fn ensure_loading(&mut self) {
        if self.loading || !self.images.is_empty() || self.error.is_some() {
            return;
        }
        self.loading = true;
        self.manifest_pending = Some(self.actor.fetch_text(MANIFEST_URL.to_string()));
    }

    /// Start fetching thumbnail bytes for `url` if not already tracked.
    pub fn ensure_image(&mut self, url: &str) {
        if self.image_states.contains_key(url) {
            return;
        }
        let rx = self.actor.fetch_bytes(url.to_string());
        self.image_states
            .insert(url.to_string(), ImageState::Loading(rx));
    }

    /// Call once per frame: drains manifest + image receivers, registers bytes.
    pub fn poll(&mut self, ctx: &egui::Context) {
        // manifest
        if let Some(rx) = &self.manifest_pending {
            if let Ok(result) = rx.try_recv() {
                self.manifest_pending = None;
                self.loading = false;
                match result {
                    Ok(text) => {
                        self.images = parse_manifest(&text);
                        self.error = None;
                    }
                    Err(e) => self.error = Some(e),
                }
            }
        }

        // image bytes — collect URLs that resolved this frame
        let resolved: Vec<(String, Result<Vec<u8>, String>)> = self
            .image_states
            .iter()
            .filter_map(|(url, state)| {
                if let ImageState::Loading(rx) = state {
                    rx.try_recv().ok().map(|r| (url.clone(), r))
                } else {
                    None
                }
            })
            .collect();

        for (url, result) in resolved {
            match result {
                Ok(bytes) => {
                    // Register bytes so egui_extras image decoder can find them
                    ctx.include_bytes(url.clone(), bytes);
                    self.image_states.insert(url, ImageState::Loaded);
                }
                Err(_) => {
                    self.image_states.insert(url, ImageState::Failed);
                }
            }
        }

        // repaint while any images are still loading
        if self
            .image_states
            .values()
            .any(|s| matches!(s, ImageState::Loading(_)))
        {
            ctx.request_repaint();
        }
    }

    pub fn is_image_loaded(&self, url: &str) -> bool {
        matches!(self.image_states.get(url), Some(ImageState::Loaded))
    }

    pub fn is_image_failed(&self, url: &str) -> bool {
        matches!(self.image_states.get(url), Some(ImageState::Failed))
    }

    pub fn load_more(&mut self, n: usize) {
        self.visible_count += n;
    }

    pub fn visible_images(&self) -> &[BingImage] {
        let end = self.visible_count.min(self.images.len());
        &self.images[..end]
    }

    pub fn has_more(&self) -> bool {
        self.visible_count < self.images.len()
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"## Bing Wallpaper

2026-12-06 | [Bowman's Beach Mangrove Canal, Sanibel Island, Florida (© Diana Robinson Photography/Getty Images)](https://cn.bing.com/th?id=OHR.SanibelMangroves_EN-US7417090778_UHD.jpg)

2026-12-05 | [Cheetah female and cub, Samburu, Kenya (© Andy Rouse/Nature Picture Library)](https://cn.bing.com/th?id=OHR.CheetahLove_EN-US7276134357_UHD.jpg)
"#;

    #[test]
    fn parses_two_entries() {
        let images = parse_manifest(SAMPLE);
        assert_eq!(images.len(), 2);
        assert_eq!(images[0].date, "2026-12-06");
        assert!(images[0].title.contains("Sanibel"));
        assert!(images[0].thumbnail_url.contains("w=320&h=240"));
        assert!(images[0].full_url.contains("w=1920&h=1080"));
    }

    #[test]
    fn thumbnail_appends_with_ampersand_when_query_exists() {
        let images = parse_manifest(SAMPLE);
        assert!(
            images[0].thumbnail_url.contains("?id="),
            "original param preserved"
        );
        assert!(images[0].thumbnail_url.ends_with("&w=320&h=240"));
    }

    #[test]
    fn skips_header_and_empty_lines() {
        let images = parse_manifest(SAMPLE);
        assert!(!images.iter().any(|i| i.date.starts_with('#')));
    }

    #[test]
    fn grid_state_starts_empty() {
        let state = BingGridState::new();
        assert_eq!(state.visible_count, 8);
        assert!(!state.loading);
        assert!(state.images.is_empty());
    }

    #[test]
    fn load_more_increments() {
        let mut state = BingGridState::new();
        state.load_more(4);
        assert_eq!(state.visible_count, 12);
    }
}
