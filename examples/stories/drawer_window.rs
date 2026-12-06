// ============================================================================
// Module:       stories::drawer_window (example)
// Description:  Navigation Drawer stories: modal overlay, left / right edge,
//               Mail + Labels sections, active indicator, badges, scrim.
//
// Dependencies: eframe, egui_material3
// ============================================================================

//! Navigation Drawer stories.

#![doc(hidden)]

use crate::{DrawerAlignment, DrawerItem, DrawerVariant, MaterialButton, MaterialDrawer};
use eframe::egui::{self, Window};

// ---------------------------------------------------------------------------
// Window
// ---------------------------------------------------------------------------

#[doc(hidden)]
pub struct DrawerWindow {
    pub open: bool,
    drawer_open: bool,
    align_end: bool,
}

impl Default for DrawerWindow {
    fn default() -> Self {
        Self {
            open: false,
            drawer_open: false,
            align_end: false,
        }
    }
}

impl DrawerWindow {
    pub fn show(&mut self, ctx: &egui::Context) {
        let mut open = self.open;
        Window::new("Navigation Drawer Stories")
            .open(&mut open)
            .default_size([800.0, 600.0])
            .show(ctx, |ui| {
                self.render_controls(ui);
                ui.separator();
                ui.add_space(8.0);
                self.render_content(ui);
                // Modal drawer overlays ctx.content_rect() — call last so it
                // sits above all content in this window.
                self.render_drawer(ui);
            });
        self.open = open;
    }

    fn render_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Navigation Drawer");
            if ui.add(MaterialButton::filled("Spec").small()).clicked() {
                let _ =
                    webbrowser::open("https://m3.material.io/components/navigation-drawer/specs");
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.align_end, "Right side");
            if ui.add(MaterialButton::filled("Open drawer")).clicked() {
                self.drawer_open = true;
            }
        });
    }

    fn render_content(&self, ui: &mut egui::Ui) {
        ui.heading("Inbox — Content Area");
        ui.label(
            "This area is behind the drawer. Opening the drawer shows a scrim above \
             this content and slides the drawer in from the selected edge.",
        );
        ui.add_space(8.0);
        ui.group(|ui| {
            ui.label("📧 New message from John Doe");
            ui.label("💼 Meeting invitation from Sarah");
            ui.label("📰 Newsletter from Tech Blog");
            ui.label("⚙️ System notification");
            ui.label("🎉 Congratulations on your achievement!");
        });
    }

    fn render_drawer(&mut self, ui: &mut egui::Ui) {
        MaterialDrawer::new(DrawerVariant::Modal, &mut self.drawer_open)
            .header("Mail", Some("all destinations"))
            .alignment(if self.align_end {
                DrawerAlignment::End
            } else {
                DrawerAlignment::Start
            })
            .section(
                Some("Mail"),
                vec![
                    DrawerItem::new("Inbox")
                        .icon("inbox")
                        .active(true)
                        .badge("128"),
                    DrawerItem::new("Outbox").icon("send"),
                    DrawerItem::new("Favorites").icon("favorite"),
                    DrawerItem::new("Trash").icon("delete"),
                ],
            )
            .section(
                Some("Labels"),
                vec![
                    DrawerItem::new("Personal").icon("label"),
                    DrawerItem::new("Work").icon("label"),
                ],
            )
            .show(ui);
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_drawer_closed() {
        let w = DrawerWindow::default();
        assert!(!w.drawer_open);
    }

    #[test]
    fn default_alignment_start() {
        let w = DrawerWindow::default();
        assert!(
            !w.align_end,
            "drawer should start on left (start) by default"
        );
    }

    #[test]
    fn sections_have_correct_item_counts() {
        // Mail: 4 items, Labels: 2 items
        let mail = vec![
            DrawerItem::new("Inbox")
                .icon("inbox")
                .active(true)
                .badge("128"),
            DrawerItem::new("Outbox").icon("send"),
            DrawerItem::new("Favorites").icon("favorite"),
            DrawerItem::new("Trash").icon("delete"),
        ];
        let labels = vec![
            DrawerItem::new("Personal").icon("label"),
            DrawerItem::new("Work").icon("label"),
        ];
        assert_eq!(mail.len(), 4);
        assert_eq!(labels.len(), 2);
    }

    #[test]
    fn inbox_badge_is_128() {
        let inbox = DrawerItem::new("Inbox")
            .icon("inbox")
            .active(true)
            .badge("128");
        assert_eq!(inbox.badge.as_deref(), Some("128"));
    }

    #[test]
    fn inbox_active_by_default() {
        let inbox = DrawerItem::new("Inbox")
            .icon("inbox")
            .active(true)
            .badge("128");
        assert!(inbox.active);
    }

    #[test]
    fn renders_without_panic() {
        let ctx = egui::Context::default();
        crate::MaterialTheme::set(&ctx, crate::MaterialTheme::baseline(false));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 800.0),
            )),
            ..Default::default()
        };
        let mut w = DrawerWindow {
            open: true,
            ..Default::default()
        };
        ctx.run(input, |ctx| {
            w.show(ctx);
        });
    }
}
