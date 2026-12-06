// ============================================================================
// Module:       stories::drawer_window (example)
// Description:  Navigation Drawer + mail inbox stories.
//               Left nav drawer (expand/collapse) + mail list + mail viewer.
//
// Reference data: reference/mail/_components/data.tsx
// ============================================================================

//! Navigation Drawer stories — email inbox demo.

#![doc(hidden)]

use crate::{
    DrawerItem, DrawerVariant, MaterialButton, MaterialDrawer, NavigationBadge, NavigationItem,
    NavigationRail,
};
use eframe::egui::{self, Layout, RichText, ScrollArea, Stroke, Ui, Window};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

// ---------------------------------------------------------------------------
// Mail data types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MailFolder {
    Inbox,
    Sent,
    Favorites,
    Trash,
    Personal,
    Work,
}

fn folder_for(idx: usize) -> MailFolder {
    match idx {
        0 => MailFolder::Inbox,
        1 => MailFolder::Sent,
        2 => MailFolder::Favorites,
        3 => MailFolder::Trash,
        4 => MailFolder::Personal,
        _ => MailFolder::Work,
    }
}

fn folder_label(idx: usize) -> &'static str {
    match idx {
        0 => "Inbox",
        1 => "Sent",
        2 => "Favorites",
        3 => "Trash",
        4 => "Personal",
        _ => "Work",
    }
}

#[derive(Clone)]
struct Mail {
    id: usize,
    from_name: &'static str,
    from_email: &'static str,
    subject: &'static str,
    body: &'static str,
    received: &'static str,
    folder: MailFolder,
    is_read: bool,
}

fn sample_mails() -> Vec<Mail> {
    vec![
        Mail {
            id: 0,
            from_name: "William Smith",
            from_email: "william@example.com",
            subject: "Meeting Tomorrow",
            body: "Hi,\n\nLet's have a meeting tomorrow to discuss the project. I've been reviewing the project details and have some ideas I'd like to share. It's crucial that we align on our next steps to ensure the project's success.\n\nPlease come prepared with any questions or insights you may have.\n\nLooking forward to our meeting!\n\nBest regards,\nWilliam",
            received: "2 days ago",
            folder: MailFolder::Inbox,
            is_read: true,
        },
        Mail {
            id: 1,
            from_name: "Alice Johnson",
            from_email: "alice@example.com",
            subject: "Re: Project Update",
            body: "Thank you for the project update. It looks great! I've gone through the report, and the progress is impressive. The team has done a fantastic job.\n\nI have a few minor suggestions that I'll include in the attached document. Let's discuss these during our next meeting.\n\nKeep up the excellent work!\n\nBest regards,\nAlice",
            received: "3 days ago",
            folder: MailFolder::Inbox,
            is_read: true,
        },
        Mail {
            id: 2,
            from_name: "Bob Thompson",
            from_email: "bob@example.com",
            subject: "Weekend Plans",
            body: "Hey,\n\nAny plans for the weekend? I was thinking of going hiking in the nearby mountains. It's been a while since we had some outdoor fun.\n\nIf you're interested, let me know and we can plan the details. It'll be a great way to unwind and enjoy nature.\n\nLooking forward to your response!\n\nBob",
            received: "5 days ago",
            folder: MailFolder::Inbox,
            is_read: false,
        },
        Mail {
            id: 3,
            from_name: "Carol Williams",
            from_email: "carol@example.com",
            subject: "Re: Question about Budget",
            body: "Hi,\n\nI wanted to follow up on the budget question from last week. After reviewing the numbers with the finance team, I think we have some flexibility in Q2.\n\nLet's schedule a call to discuss the options in detail. I'm available Tuesday or Wednesday afternoon.\n\nCarol",
            received: "1 week ago",
            folder: MailFolder::Inbox,
            is_read: false,
        },
        Mail {
            id: 4,
            from_name: "Me",
            from_email: "me@example.com",
            subject: "Project Status Report — Week 12",
            body: "Hi Team,\n\nPlease find attached the weekly project status report. We're on track to meet the Q1 deadline.\n\nKey highlights this week:\n• Completed feature X implementation\n• Started integration testing phase\n• Documentation updated to v2.1\n\nLet me know if you have any questions.\n\nBest,\nMe",
            received: "1 day ago",
            folder: MailFolder::Sent,
            is_read: true,
        },
        Mail {
            id: 5,
            from_name: "Me",
            from_email: "me@example.com",
            subject: "Re: Meeting Tomorrow",
            body: "Sounds great! I'll be there at 10am.\n\nI've prepared a brief deck covering the three main areas we discussed last week. Looking forward to aligning on the roadmap.\n\nSee you tomorrow!\n\nBest,\nMe",
            received: "2 days ago",
            folder: MailFolder::Sent,
            is_read: true,
        },
        Mail {
            id: 6,
            from_name: "David Chen",
            from_email: "david@example.com",
            subject: "New Project Idea",
            body: "Hi,\n\nI have an exciting new project idea I'd like to pitch to the team. It involves leveraging our existing infrastructure to open up a new revenue stream.\n\nThe core concept is to offer a self-serve tier that dramatically reduces onboarding time. I've drafted a one-pager I can share.\n\nCan we schedule a time to discuss?\n\nDavid",
            received: "4 days ago",
            folder: MailFolder::Favorites,
            is_read: true,
        },
        Mail {
            id: 7,
            from_name: "Emily Davis",
            from_email: "emily@example.com",
            subject: "🎉 Important Announcement",
            body: "Dear Team,\n\nI'm thrilled to announce that we've successfully completed the project ahead of schedule!\n\nThis is a testament to everyone's hard work and dedication over the past quarter. The client is extremely happy with the results.\n\nCelebration lunch is on Friday at noon — location TBD. Details to follow.\n\nEmily",
            received: "6 days ago",
            folder: MailFolder::Favorites,
            is_read: true,
        },
        Mail {
            id: 8,
            from_name: "Frank Miller",
            from_email: "frank@example.com",
            subject: "Vacation Plans",
            body: "Hey,\n\nI'll be on vacation from the 15th to the 22nd. I've delegated my responsibilities to Sarah during that period.\n\nPlease reach out to her if anything urgent comes up. I'll have limited email access.\n\nSee you when I'm back!\n\nFrank",
            received: "2 weeks ago",
            folder: MailFolder::Personal,
            is_read: true,
        },
        Mail {
            id: 9,
            from_name: "Grace Liu",
            from_email: "grace@example.com",
            subject: "Re: Conference Registration",
            body: "Hi,\n\nI've completed the registration for the upcoming tech conference. The early bird discount was successfully applied — we saved about $200 per attendee.\n\nSchedule highlights have been forwarded to the team calendar. The keynote on day 2 looks especially relevant to our current roadmap.\n\nGrace",
            received: "1 week ago",
            folder: MailFolder::Work,
            is_read: false,
        },
    ]
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn avatar_color(name: &str) -> egui::Color32 {
    const COLORS: &[egui::Color32] = &[
        egui::Color32::from_rgb(239, 68, 68),
        egui::Color32::from_rgb(249, 115, 22),
        egui::Color32::from_rgb(34, 197, 94),
        egui::Color32::from_rgb(59, 130, 246),
        egui::Color32::from_rgb(168, 85, 247),
        egui::Color32::from_rgb(236, 72, 153),
        egui::Color32::from_rgb(14, 165, 233),
    ];
    let hash = name.bytes().fold(0usize, |a, b| a.wrapping_add(b as usize));
    COLORS[hash % COLORS.len()]
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

fn truncate(s: &str, max_chars: usize) -> &str {
    s.char_indices().nth(max_chars).map_or(s, |(i, _)| &s[..i])
}

// ---------------------------------------------------------------------------
// Navigation drawer item names
// ---------------------------------------------------------------------------

const ITEMS: &[(&str, &str)] = &[
    ("inbox", "Inbox"),
    ("send", "Outbox"),
    ("favorite", "Favorites"),
    ("delete", "Trash"),
    ("label", "Personal"),
    ("label", "Work"),
];

const MAIL_LIST_W: f32 = 320.0;

// ---------------------------------------------------------------------------
// Window state
// ---------------------------------------------------------------------------

#[doc(hidden)]
pub struct DrawerWindow {
    pub open: bool,
    /// true = full 360 dp drawer, false = 96 dp collapsed rail
    drawer_expanded: bool,
    /// Active nav item index (matches ITEMS)
    selected_idx: usize,
    /// Mail data (mutated to mark read)
    mails: Vec<Mail>,
    /// Index into mails of the currently viewed message
    selected_mail: Option<usize>,
    /// Reply compose text
    reply_text: String,
}

impl Default for DrawerWindow {
    fn default() -> Self {
        Self {
            open: false,
            drawer_expanded: true,
            selected_idx: 0,
            mails: sample_mails(),
            selected_mail: None,
            reply_text: String::new(),
        }
    }
}

// ---------------------------------------------------------------------------
// Main impl
// ---------------------------------------------------------------------------

impl DrawerWindow {
    pub fn show(&mut self, ctx: &egui::Context) {
        let mut open = self.open;
        Window::new("Navigation Drawer Stories")
            .open(&mut open)
            .default_size([1200.0, 780.0])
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
        let panel_w: f32 = if self.drawer_expanded { 360.0 } else { 96.0 };

        ui.allocate_ui_with_layout(available, Layout::left_to_right(egui::Align::Min), |ui| {
            // ---- Left nav panel ----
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

            let content_rect = ui.available_rect_before_wrap();

            // Scrim overlay when expanded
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

            // Split content_rect into mail list (320dp) + mail viewer (rest)
            let list_rect = egui::Rect::from_min_max(
                content_rect.min,
                egui::pos2(content_rect.min.x + MAIL_LIST_W, content_rect.max.y),
            );
            let sep_x = content_rect.min.x + MAIL_LIST_W;
            let viewer_rect = egui::Rect::from_min_max(
                egui::pos2(sep_x + 1.0, content_rect.min.y),
                content_rect.max,
            );

            // Separator line
            ui.painter().line_segment(
                [
                    egui::pos2(sep_x, content_rect.min.y),
                    egui::pos2(sep_x, content_rect.max.y),
                ],
                Stroke::new(1.0, ui.visuals().window_stroke().color),
            );

            // Advance outer cursor past the whole content area
            ui.allocate_rect(content_rect, egui::Sense::hover());

            // Mail list
            let mut list_ui = ui.new_child(egui::UiBuilder::new().max_rect(list_rect));
            self.render_mail_list(&mut list_ui);

            // Mail viewer
            let mut viewer_ui = ui.new_child(egui::UiBuilder::new().max_rect(viewer_rect));
            self.render_mail_viewer(&mut viewer_ui);
        });
    }

    // ---- Navigation drawer: expanded state ---------------------------------

    fn render_expanded(&mut self, ui: &mut Ui) {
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

        let prev_idx = self.selected_idx;

        let mut always_open = true;
        ui.add(
            MaterialDrawer::new(DrawerVariant::Permanent, &mut always_open)
                .header("Mail", Some("all destinations"))
                .section(Some("Mail"), mail_items)
                .section(Some("Labels"), label_items),
        );

        let new_idx = sel.load(Ordering::SeqCst);
        if new_idx != prev_idx {
            self.selected_idx = new_idx;
            self.selected_mail = None;
        }
    }

    // ---- Navigation drawer: collapsed rail ---------------------------------

    fn render_collapsed(&mut self, ui: &mut Ui) {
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

    // ---- Mail list (left panel inside content area) ------------------------

    fn render_mail_list(&mut self, ui: &mut Ui) {
        let folder = folder_for(self.selected_idx);
        let label = folder_label(self.selected_idx);
        let unread_count = self
            .mails
            .iter()
            .filter(|m| m.folder == folder && !m.is_read)
            .count();

        // Header
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(RichText::new(label).strong().size(16.0));
            if unread_count > 0 {
                ui.label(RichText::new(format!("({unread_count})")).size(13.0).weak());
            }
        });
        ui.add_space(8.0);
        ui.separator();

        let mut clicked_idx: Option<usize> = None;
        ScrollArea::vertical()
            .id_salt("mail_list_scroll")
            .show(ui, |ui| {
                for (global_idx, mail) in self.mails.iter().enumerate() {
                    if mail.folder != folder {
                        continue;
                    }
                    let selected = Some(global_idx) == self.selected_mail;
                    if render_mail_row(ui, mail, selected) {
                        clicked_idx = Some(global_idx);
                    }
                }
            });

        if let Some(idx) = clicked_idx {
            self.selected_mail = Some(idx);
            self.mails[idx].is_read = true;
        }
    }

    // ---- Mail viewer (right panel inside content area) ---------------------

    fn render_mail_viewer(&mut self, ui: &mut Ui) {
        let Some(mail_idx) = self.selected_mail else {
            ui.centered_and_justified(|ui| {
                ui.label(RichText::new("Select a message to read").weak().size(14.0));
            });
            return;
        };

        let mail = self.mails[mail_idx].clone();

        // Header
        egui::Panel::top("mail_header_panel")
            .show_separator_line(true)
            .show(ui, |ui| {
                render_mail_header(ui, &mail);
            });

        // Reply compose bar
        let reply_text = &mut self.reply_text;
        egui::Panel::bottom("mail_reply_panel")
            .show_separator_line(true)
            .show(ui, |ui| {
                render_mail_reply(ui, reply_text);
            });

        // Body
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.inner_margin(16.0))
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .id_salt("mail_body_scroll")
                    .show(ui, |ui| {
                        ui.label(RichText::new(mail.body).size(13.0));
                    });
            });
    }
}

// ---------------------------------------------------------------------------
// Free rendering helpers
// ---------------------------------------------------------------------------

fn render_mail_row(ui: &mut Ui, mail: &Mail, selected: bool) -> bool {
    let row_h = 76.0;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), row_h),
        egui::Sense::click(),
    );

    if ui.is_rect_visible(rect) {
        let painter = ui.painter();

        let bg = if selected {
            ui.visuals().selection.bg_fill.gamma_multiply(0.25)
        } else if response.hovered() {
            ui.visuals().widgets.hovered.bg_fill
        } else {
            egui::Color32::TRANSPARENT
        };
        painter.rect_filled(rect, 4.0, bg);

        let margin = 10.0;
        let avatar_r = 17.0;
        let avatar_center = egui::pos2(rect.min.x + margin + avatar_r, rect.center().y);

        // Avatar
        painter.circle_filled(avatar_center, avatar_r, avatar_color(mail.from_name));
        painter.text(
            avatar_center,
            egui::Align2::CENTER_CENTER,
            initials(mail.from_name),
            egui::FontId::proportional(10.0),
            egui::Color32::WHITE,
        );

        let text_x = avatar_center.x + avatar_r + margin;
        let time_x = rect.max.x - margin;
        let name_y = rect.min.y + 10.0;

        // Name + time
        painter.text(
            egui::pos2(text_x, name_y),
            egui::Align2::LEFT_TOP,
            mail.from_name,
            egui::FontId::proportional(13.0),
            ui.visuals().text_color(),
        );
        painter.text(
            egui::pos2(time_x, name_y),
            egui::Align2::RIGHT_TOP,
            mail.received,
            egui::FontId::proportional(10.0),
            ui.visuals().weak_text_color(),
        );

        // Subject
        let subject_y = name_y + 17.0;
        let subject_color = if mail.is_read {
            ui.visuals().weak_text_color()
        } else {
            ui.visuals().text_color()
        };
        painter.text(
            egui::pos2(text_x, subject_y),
            egui::Align2::LEFT_TOP,
            truncate(mail.subject, 36),
            egui::FontId::proportional(12.0),
            subject_color,
        );

        // Body preview
        let preview_y = subject_y + 16.0;
        painter.text(
            egui::pos2(text_x, preview_y),
            egui::Align2::LEFT_TOP,
            truncate(mail.body.lines().next().unwrap_or(""), 42),
            egui::FontId::proportional(11.0),
            ui.visuals().weak_text_color(),
        );

        // Unread dot
        if !mail.is_read {
            let dot = egui::pos2(time_x - 4.0, subject_y + 7.0);
            painter.circle_filled(dot, 4.5, ui.visuals().selection.bg_fill);
        }

        // Row separator
        painter.line_segment(
            [
                egui::pos2(rect.min.x + margin, rect.max.y),
                egui::pos2(rect.max.x, rect.max.y),
            ],
            Stroke::new(0.5, ui.visuals().widgets.noninteractive.bg_stroke.color),
        );
    }

    response.clicked()
}

fn render_mail_header(ui: &mut Ui, mail: &Mail) {
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.add_space(16.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(mail.subject).strong().size(16.0));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                // Avatar
                let avatar_r = 12.0;
                let (ar, _) = ui.allocate_exact_size(
                    egui::vec2(avatar_r * 2.0 + 4.0, avatar_r * 2.0),
                    egui::Sense::hover(),
                );
                ui.painter()
                    .circle_filled(ar.center(), avatar_r, avatar_color(mail.from_name));
                ui.painter().text(
                    ar.center(),
                    egui::Align2::CENTER_CENTER,
                    initials(mail.from_name),
                    egui::FontId::proportional(8.0),
                    egui::Color32::WHITE,
                );
                ui.label(
                    RichText::new(format!("{} <{}>", mail.from_name, mail.from_email))
                        .size(12.0)
                        .strong(),
                );
                ui.label(
                    RichText::new(format!("· {}", mail.received))
                        .size(11.0)
                        .weak(),
                );
            });
        });
    });
    ui.add_space(8.0);
}

fn render_mail_reply(ui: &mut Ui, reply_text: &mut String) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        let text_w = (ui.available_width() - 100.0).max(80.0);
        ui.add_sized(
            [text_w, 56.0],
            egui::TextEdit::multiline(reply_text)
                .hint_text("Reply…")
                .desired_rows(3),
        );
        ui.add_space(8.0);
        if ui.add(MaterialButton::filled("Send")).clicked() {
            reply_text.clear();
        }
    });
    ui.add_space(8.0);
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
        assert!(w.drawer_expanded);
    }

    #[test]
    fn default_selects_inbox() {
        let w = DrawerWindow::default();
        assert_eq!(w.selected_idx, 0);
    }

    #[test]
    fn default_no_mail_selected() {
        let w = DrawerWindow::default();
        assert!(w.selected_mail.is_none());
    }

    #[test]
    fn sample_mails_non_empty() {
        assert!(!sample_mails().is_empty());
    }

    #[test]
    fn inbox_has_unread() {
        let mails = sample_mails();
        let unread = mails
            .iter()
            .filter(|m| m.folder == MailFolder::Inbox && !m.is_read)
            .count();
        assert!(unread > 0, "inbox should have unread mail");
    }

    #[test]
    fn folder_filter_inbox() {
        let mails = sample_mails();
        let inbox: Vec<_> = mails
            .iter()
            .filter(|m| m.folder == MailFolder::Inbox)
            .collect();
        assert!(!inbox.is_empty());
        for m in &inbox {
            assert_eq!(m.folder, MailFolder::Inbox);
        }
    }

    #[test]
    fn all_folders_covered() {
        let mails = sample_mails();
        for folder in [
            MailFolder::Inbox,
            MailFolder::Sent,
            MailFolder::Favorites,
            MailFolder::Personal,
            MailFolder::Work,
        ] {
            assert!(
                mails.iter().any(|m| m.folder == folder),
                "{folder:?} has no mail"
            );
        }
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
    fn items_count() {
        assert_eq!(ITEMS.len(), 6);
    }

    #[test]
    fn renders_without_panic() {
        let ctx = egui::Context::default();
        crate::MaterialTheme::set(&ctx, crate::MaterialTheme::baseline(false));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 900.0),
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
    fn renders_with_mail_selected() {
        let ctx = egui::Context::default();
        crate::MaterialTheme::set(&ctx, crate::MaterialTheme::baseline(false));
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 900.0),
            )),
            ..Default::default()
        };
        let mut w = DrawerWindow {
            open: true,
            selected_mail: Some(0),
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
                egui::vec2(1400.0, 900.0),
            )),
            ..Default::default()
        };
        let mut w = DrawerWindow {
            open: true,
            drawer_expanded: false,
            ..Default::default()
        };
        ctx.run(input, |ctx| w.show(ctx));
    }

    #[test]
    fn truncate_helper() {
        assert_eq!(truncate("hello world", 5), "hello");
        assert_eq!(truncate("hi", 10), "hi");
    }

    #[test]
    fn initials_helper() {
        assert_eq!(initials("William Smith"), "WS");
        assert_eq!(initials("Alice"), "A");
    }
}
