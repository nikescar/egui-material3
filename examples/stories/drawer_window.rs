// ============================================================================
// Module:       stories::drawer_window (example)
// Description:  Navigation Drawer stories: permanent panel that expands to a
//               full 360 dp drawer or collapses to a 72 dp icon rail.
//
// Dependencies: eframe, egui_material3
// ============================================================================

//! Navigation Drawer stories.

#![doc(hidden)]

use crate::{
    DrawerItem, DrawerVariant, MaterialButton, MaterialDrawer, NavigationBadge, NavigationItem,
    NavigationRail,
};
use eframe::egui::{self, Layout, Ui, Window};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

// ---------------------------------------------------------------------------
// Window state
// ---------------------------------------------------------------------------

#[doc(hidden)]
pub struct DrawerWindow {
    pub open: bool,
    /// true = full 360 dp drawer; false = 72 dp collapsed rail
    drawer_expanded: bool,
    selected_idx: usize,
}

impl Default for DrawerWindow {
    fn default() -> Self {
        Self {
            open: false,
            drawer_expanded: true,
            selected_idx: 0,
        }
    }
}

// Item names (index matches selected_idx)
const ITEMS: &[(&str, &str)] = &[
    ("inbox", "Inbox"),
    ("send", "Outbox"),
    ("favorite", "Favorites"),
    ("delete", "Trash"),
    ("label", "Personal"),
    ("label", "Work"),
];

impl DrawerWindow {
    pub fn show(&mut self, ctx: &egui::Context) {
        let mut open = self.open;
        Window::new("Navigation Drawer Stories")
            .open(&mut open)
            .default_size([1000.0, 700.0])
            .show(ctx, |ui| {
                self.render_controls(ui);
                ui.separator();
                ui.add_space(4.0);
                self.render_demo(ui);
            });
        self.open = open;
    }

    fn render_controls(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Navigation Drawer");
            if ui.add(MaterialButton::filled("Spec").small()).clicked() {
                let _ =
                    webbrowser::open("https://m3.material.io/components/navigation-drawer/specs");
            }
        });
    }

    fn render_demo(&mut self, ui: &mut Ui) {
        let available = ui.available_size();
        let panel_w: f32 = if self.drawer_expanded { 360.0 } else { 72.0 };

        ui.allocate_ui_with_layout(available, Layout::left_to_right(egui::Align::Min), |ui| {
            // ---- Left panel ----
            ui.allocate_ui_with_layout(
                egui::vec2(panel_w, available.y),
                Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_min_width(panel_w);
                    ui.set_max_width(panel_w);
                    if self.drawer_expanded {
                        self.render_expanded(ui);
                    } else {
                        self.render_collapsed(ui);
                    }
                },
            );

            // ---- Content area ----
            let content_rect = ui.available_rect_before_wrap();

            // Scrim overlay when expanded — clicking collapses to rail
            if self.drawer_expanded {
                let scrim_resp = ui.interact(
                    content_rect,
                    ui.scope_id().with("scrim"),
                    egui::Sense::click(),
                );
                ui.painter().rect_filled(
                    content_rect,
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_black_alpha(32),
                );
                if scrim_resp.clicked() {
                    self.drawer_expanded = false;
                }
            }

            // Content
            let name = ITEMS
                .get(self.selected_idx)
                .map(|(_, n)| *n)
                .unwrap_or("Inbox");
            let drawer_expanded = self.drawer_expanded;
            let mut content_ui = ui.new_child(egui::UiBuilder::new().max_rect(content_rect));
            egui::ScrollArea::vertical().show(&mut content_ui, |ui| {
                ui.add_space(16.0);
                ui.heading(format!("{name} — Content Area"));
                ui.add_space(8.0);
                if drawer_expanded {
                    ui.colored_label(
                        egui::Color32::GRAY,
                        "Click anywhere on the dimmed area to collapse the drawer.",
                    );
                } else {
                    ui.label("Tap ☰ in the rail to expand the drawer.");
                }
                ui.add_space(8.0);
                ui.group(|ui| {
                    ui.label("📧 New message from John Doe");
                    ui.label("💼 Meeting invitation from Sarah");
                    ui.label("📰 Newsletter from Tech Blog");
                    ui.label("⚙️ System notification");
                });
            });
        });
    }

    /// Full 360 dp drawer: hamburger button + MaterialDrawer widget.
    fn render_expanded(&mut self, ui: &mut Ui) {
        // Hamburger button
        let hamburger = crate::material_symbol::material_symbol_text("menu");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add_space(16.0);
            if ui
                .add(egui::Button::new(hamburger).frame(false))
                .on_hover_text("Collapse drawer")
                .clicked()
            {
                self.drawer_expanded = false;
            }
        });

        // AtomicUsize shared with on_click closures (called synchronously in draw pass)
        let sel = Arc::new(AtomicUsize::new(self.selected_idx));

        let mail_items = {
            let (s0, s1, s2, s3) = (sel.clone(), sel.clone(), sel.clone(), sel.clone());
            vec![
                DrawerItem::new("Inbox")
                    .icon("inbox")
                    .active(self.selected_idx == 0)
                    .badge("128")
                    .on_click(move || s0.store(0, Ordering::SeqCst)),
                DrawerItem::new("Outbox")
                    .icon("send")
                    .active(self.selected_idx == 1)
                    .on_click(move || s1.store(1, Ordering::SeqCst)),
                DrawerItem::new("Favorites")
                    .icon("favorite")
                    .active(self.selected_idx == 2)
                    .on_click(move || s2.store(2, Ordering::SeqCst)),
                DrawerItem::new("Trash")
                    .icon("delete")
                    .active(self.selected_idx == 3)
                    .on_click(move || s3.store(3, Ordering::SeqCst)),
            ]
        };

        let label_items = {
            let (s4, s5) = (sel.clone(), sel.clone());
            vec![
                DrawerItem::new("Personal")
                    .icon("label")
                    .active(self.selected_idx == 4)
                    .on_click(move || s4.store(4, Ordering::SeqCst)),
                DrawerItem::new("Work")
                    .icon("label")
                    .active(self.selected_idx == 5)
                    .on_click(move || s5.store(5, Ordering::SeqCst)),
            ]
        };

        // MaterialDrawer as Widget (render_drawer_content in the available space)
        let mut always_open = true;
        ui.add(
            MaterialDrawer::new(DrawerVariant::Permanent, &mut always_open)
                .header("Mail", Some("all destinations"))
                .section(Some("Mail"), mail_items)
                .section(Some("Labels"), label_items),
        );

        self.selected_idx = sel.load(Ordering::SeqCst);
    }

    /// Collapsed 96 dp rail: hamburger header + NavigationRail.
    fn render_collapsed(&mut self, ui: &mut Ui) {
        // Split borrow: selected_idx and drawer_expanded are distinct fields.
        let selected = &mut self.selected_idx;
        let expanded = &mut self.drawer_expanded;
        ui.add(
            NavigationRail::new(selected)
                .header(move |ui| {
                    let hamburger = crate::material_symbol::material_symbol_text("menu");
                    if ui
                        .add(egui::Button::new(hamburger).frame(false))
                        .on_hover_text("Expand drawer")
                        .clicked()
                    {
                        *expanded = true;
                    }
                })
                .item(
                    NavigationItem::new("inbox", "Inbox")
                        .badge(NavigationBadge::Large("128".into())),
                )
                .item(NavigationItem::new("send", "Outbox"))
                .item(NavigationItem::new("favorite", "Favorites"))
                .item(NavigationItem::new("delete", "Trash"))
                .item(NavigationItem::new("label", "Personal"))
                .item(NavigationItem::new("label", "Work")),
        );
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_expanded() {
        let w = DrawerWindow::default();
        assert!(w.drawer_expanded, "drawer should start expanded");
    }

    #[test]
    fn default_selects_inbox() {
        let w = DrawerWindow::default();
        assert_eq!(w.selected_idx, 0);
    }

    #[test]
    fn items_count() {
        assert_eq!(ITEMS.len(), 6, "4 mail + 2 label items");
    }

    #[test]
    fn atomic_on_click_updates_selection() {
        let sel = Arc::new(AtomicUsize::new(0));
        let s = sel.clone();
        let cb: Box<dyn Fn() + Send + Sync> = Box::new(move || s.store(2, Ordering::SeqCst));
        cb();
        assert_eq!(sel.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn renders_without_panic() {
        let ctx = egui::Context::default();
        crate::MaterialTheme::set(&ctx, crate::MaterialTheme::baseline(false));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, 800.0),
            )),
            ..Default::default()
        };
        let mut w = DrawerWindow {
            open: true,
            ..Default::default()
        };
        ctx.run(input, |ctx| w.show(ctx));
    }

    #[test]
    fn renders_collapsed_without_panic() {
        let ctx = egui::Context::default();
        crate::MaterialTheme::set(&ctx, crate::MaterialTheme::baseline(false));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, 800.0),
            )),
            ..Default::default()
        };
        let mut w = DrawerWindow {
            open: true,
            drawer_expanded: false,
            selected_idx: 0,
        };
        ctx.run(input, |ctx| w.show(ctx));
    }
}
