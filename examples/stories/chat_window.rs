#![doc(hidden)]

//! Chat interface story — two-panel (conversation list + thread) demo.
//! Reference: https://studio-admin.arhamkhnz.com/dashboard/chat

use eframe::egui::{self, Color32, RichText, ScrollArea, Stroke, Window};
use egui_file_dialog::FileDialog;
use egui_material3::{menu, menu_item, MaterialButton};
use std::path::PathBuf;

// ── Data types ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatStatus {
    Open,
    Snoozed,
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatTab {
    All,
    Open,
    Snoozed,
    Closed,
}

#[derive(Clone)]
pub struct Contact {
    pub name: String,
    pub role: String,
    pub phone: String,
}

#[derive(Clone)]
pub struct Message {
    pub id: u32,
    pub is_outbound: bool,
    pub text: String,
    pub time: String,
}

#[derive(Clone)]
pub struct Conversation {
    pub id: u32,
    pub status: ChatStatus,
    pub contact: Contact,
    pub preview: String,
    pub time: String,
    pub unread_count: u32,
    pub is_online: bool,
    pub messages: Vec<Message>,
}

// ── Sample data ───────────────────────────────────────────────────────────────

pub fn sample_conversations() -> Vec<Conversation> {
    vec![
        Conversation {
            id: 1,
            status: ChatStatus::Open,
            contact: Contact {
                name: "Olivia Rhye".into(),
                role: "Senior DevOps Engineer".into(),
                phone: "+1 (415) 555-0123".into(),
            },
            preview: "We're seeing 502 errors after the latest build.".into(),
            time: "Just now".into(),
            unread_count: 4,
            is_online: true,
            messages: vec![
                Message {
                    id: 101,
                    is_outbound: false,
                    text: "We're seeing 502s on staging right after the latest build. We rolled back, but health checks are still red.".into(),
                    time: "10 min ago".into(),
                },
                Message {
                    id: 102,
                    is_outbound: true,
                    text: "Thanks, Olivia. I'm checking the deploy logs and upstream gateway config now.".into(),
                    time: "8 min ago".into(),
                },
                Message {
                    id: 103,
                    is_outbound: false,
                    text: "The weird part is API traffic looks fine, but the web container is failing readiness probes.".into(),
                    time: "5 min ago".into(),
                },
                Message {
                    id: 104,
                    is_outbound: true,
                    text: "Found a mismatch in staging environment variables. Applying fix and will confirm once probes recover.".into(),
                    time: "3 min ago".into(),
                },
            ],
        },
        Conversation {
            id: 2,
            status: ChatStatus::Open,
            contact: Contact {
                name: "Marcus Chen".into(),
                role: "Product Manager".into(),
                phone: "+1 (212) 555-0198".into(),
            },
            preview: "Can we sync on the Q3 roadmap tomorrow?".into(),
            time: "2 h ago".into(),
            unread_count: 1,
            is_online: false,
            messages: vec![
                Message {
                    id: 201,
                    is_outbound: false,
                    text: "Hey, can we sync on the Q3 roadmap tomorrow? I have some updates from stakeholders.".into(),
                    time: "2 h ago".into(),
                },
                Message {
                    id: 202,
                    is_outbound: true,
                    text: "Sure, morning works. I'll send a calendar invite.".into(),
                    time: "1 h ago".into(),
                },
            ],
        },
        Conversation {
            id: 3,
            status: ChatStatus::Snoozed,
            contact: Contact {
                name: "Priya Sharma".into(),
                role: "UX Designer".into(),
                phone: "+44 20 7946 0958".into(),
            },
            preview: "Figma handoff ready for review.".into(),
            time: "Yesterday".into(),
            unread_count: 0,
            is_online: false,
            messages: vec![
                Message {
                    id: 301,
                    is_outbound: false,
                    text: "Figma handoff is ready. All screens, tokens, and annotations are in the shared link.".into(),
                    time: "Yesterday 4:30 PM".into(),
                },
                Message {
                    id: 302,
                    is_outbound: true,
                    text: "Great, I'll review it tomorrow morning and leave comments in Figma.".into(),
                    time: "Yesterday 5:00 PM".into(),
                },
            ],
        },
        Conversation {
            id: 4,
            status: ChatStatus::Closed,
            contact: Contact {
                name: "James Liu".into(),
                role: "Backend Engineer".into(),
                phone: "+1 (650) 555-0177".into(),
            },
            preview: "Migration script ran successfully.".into(),
            time: "Mon".into(),
            unread_count: 0,
            is_online: false,
            messages: vec![
                Message {
                    id: 401,
                    is_outbound: false,
                    text: "Migration script ran successfully on prod. Zero downtime, all rows verified.".into(),
                    time: "Mon 10:15 AM".into(),
                },
                Message {
                    id: 402,
                    is_outbound: true,
                    text: "Excellent work. Closing this thread — feel free to reopen if anything comes up.".into(),
                    time: "Mon 10:30 AM".into(),
                },
            ],
        },
        Conversation {
            id: 5,
            status: ChatStatus::Closed,
            contact: Contact {
                name: "Sofia Morales".into(),
                role: "Account Executive".into(),
                phone: "+34 91 555 0199".into(),
            },
            preview: "Contract signed. Onboarding scheduled for next week.".into(),
            time: "Sun".into(),
            unread_count: 0,
            is_online: false,
            messages: vec![
                Message {
                    id: 501,
                    is_outbound: false,
                    text: "Great news — the contract is signed! Onboarding is scheduled for next Tuesday at 2 PM CET.".into(),
                    time: "Sun 3:00 PM".into(),
                },
                Message {
                    id: 502,
                    is_outbound: true,
                    text: "Fantastic! I'll send the welcome package and account setup instructions today.".into(),
                    time: "Sun 3:20 PM".into(),
                },
                Message {
                    id: 503,
                    is_outbound: false,
                    text: "Perfect, talk then!".into(),
                    time: "Sun 3:21 PM".into(),
                },
            ],
        },
        Conversation {
            id: 6,
            status: ChatStatus::Open,
            contact: Contact {
                name: "Yuki Tanaka".into(),
                role: "Data Engineer".into(),
                phone: "+81 3-5555-0167".into(),
            },
            preview: "Pipeline failed on the nightly ETL run.".into(),
            time: "5 min ago".into(),
            unread_count: 2,
            is_online: true,
            messages: vec![
                Message { id: 601, is_outbound: false, text: "The nightly ETL pipeline failed again at the transformation step. Logs show a schema mismatch in the orders table.".into(), time: "7 min ago".into() },
                Message { id: 602, is_outbound: true, text: "I see it. The upstream team added a nullable column without notifying us. I'll patch the schema check and redeploy.".into(), time: "5 min ago".into() },
            ],
        },
        Conversation {
            id: 7,
            status: ChatStatus::Open,
            contact: Contact {
                name: "Elena Vasquez".into(),
                role: "Security Analyst".into(),
                phone: "+52 55 5555 0142".into(),
            },
            preview: "Suspicious login attempts from an unknown IP.".into(),
            time: "12 min ago".into(),
            unread_count: 3,
            is_online: true,
            messages: vec![
                Message { id: 701, is_outbound: false, text: "We're seeing repeated failed logins from 185.220.x.x. It looks like a credential stuffing attempt targeting the admin panel.".into(), time: "15 min ago".into() },
                Message { id: 702, is_outbound: true, text: "I've temporarily geo-blocked that subnet. Can you pull the full IP list from the WAF logs?".into(), time: "13 min ago".into() },
                Message { id: 703, is_outbound: false, text: "On it. Also recommend enabling MFA enforcement for all admin accounts immediately.".into(), time: "12 min ago".into() },
            ],
        },
        Conversation {
            id: 8,
            status: ChatStatus::Snoozed,
            contact: Contact {
                name: "Raj Patel".into(),
                role: "Frontend Engineer".into(),
                phone: "+91 98765 43210".into(),
            },
            preview: "CLS score is above 0.25 on the product page.".into(),
            time: "1 h ago".into(),
            unread_count: 0,
            is_online: false,
            messages: vec![
                Message { id: 801, is_outbound: false, text: "Lighthouse is flagging a CLS of 0.28 on the product detail page after the image carousel change.".into(), time: "1 h ago".into() },
                Message { id: 802, is_outbound: true, text: "The carousel images don't have explicit dimensions set. Add width/height attributes and set aspect-ratio in CSS to reserve space before load.".into(), time: "50 min ago".into() },
                Message { id: 803, is_outbound: false, text: "Applied the fix locally, CLS dropped to 0.04. Opening a PR now.".into(), time: "45 min ago".into() },
            ],
        },
        Conversation {
            id: 9,
            status: ChatStatus::Open,
            contact: Contact {
                name: "Amara Osei".into(),
                role: "ML Engineer".into(),
                phone: "+233 20 555 0188".into(),
            },
            preview: "Model drift detected in the recommendations engine.".into(),
            time: "30 min ago".into(),
            unread_count: 1,
            is_online: true,
            messages: vec![
                Message { id: 901, is_outbound: false, text: "The recommendation model's precision@10 dropped from 0.72 to 0.58 over the past week. Feature distribution shifted significantly.".into(), time: "35 min ago".into() },
                Message { id: 902, is_outbound: true, text: "Looks like the new product taxonomy rollout changed the category feature distribution. We should retrain with post-rollout data.".into(), time: "30 min ago".into() },
            ],
        },
        Conversation {
            id: 10,
            status: ChatStatus::Closed,
            contact: Contact {
                name: "Lars Eriksson".into(),
                role: "Site Reliability Engineer".into(),
                phone: "+46 8 555 0113".into(),
            },
            preview: "Disk usage on prod-db-02 is at 94%.".into(),
            time: "Fri".into(),
            unread_count: 0,
            is_online: false,
            messages: vec![
                Message { id: 1001, is_outbound: false, text: "prod-db-02 is at 94% disk. Old WAL segments aren't being cleaned up after the archive job change last week.".into(), time: "Fri 9:00 AM".into() },
                Message { id: 1002, is_outbound: true, text: "Running a manual cleanup of WAL segments older than 7 days. Also restoring the archive_cleanup_command config.".into(), time: "Fri 9:15 AM".into() },
                Message { id: 1003, is_outbound: false, text: "Disk is back to 61%. Monitoring for 24 h before closing.".into(), time: "Fri 10:00 AM".into() },
                Message { id: 1004, is_outbound: true, text: "Confirmed stable. Closing this thread.".into(), time: "Fri 10:05 AM".into() },
            ],
        },
        Conversation {
            id: 11,
            status: ChatStatus::Open,
            contact: Contact {
                name: "Nadia Rousseau".into(),
                role: "Technical Writer".into(),
                phone: "+33 1 55 55 01 44".into(),
            },
            preview: "API docs are out of sync with v3 endpoints.".into(),
            time: "3 h ago".into(),
            unread_count: 2,
            is_online: false,
            messages: vec![
                Message { id: 1101, is_outbound: false, text: "Several v3 endpoints are live but missing from the public API docs. Customers are filing support tickets.".into(), time: "3 h ago".into() },
                Message { id: 1102, is_outbound: true, text: "I'll export the OpenAPI spec and push an update to the docs portal by EOD.".into(), time: "2 h ago".into() },
            ],
        },
        Conversation {
            id: 12,
            status: ChatStatus::Snoozed,
            contact: Contact {
                name: "Kwame Asante".into(),
                role: "Infrastructure Engineer".into(),
                phone: "+1 (404) 555-0166".into(),
            },
            preview: "Terraform plan has 47 resources to destroy.".into(),
            time: "Yesterday".into(),
            unread_count: 0,
            is_online: false,
            messages: vec![
                Message { id: 1201, is_outbound: false, text: "The Terraform plan is showing 47 resources marked for destroy. That includes the entire staging VPC. Something is wrong with the state file.".into(), time: "Yesterday 2:00 PM".into() },
                Message { id: 1202, is_outbound: true, text: "Do NOT apply. The state file was corrupted after the backend migration. I'll restore from the backup snapshot.".into(), time: "Yesterday 2:05 PM".into() },
                Message { id: 1203, is_outbound: false, text: "State restored. Plan now shows 3 resources changed, 0 destroyed. Safe to apply when ready.".into(), time: "Yesterday 4:30 PM".into() },
            ],
        },
        Conversation {
            id: 13,
            status: ChatStatus::Open,
            contact: Contact {
                name: "Isabelle Fontaine".into(),
                role: "iOS Engineer".into(),
                phone: "+33 6 55 55 01 77".into(),
            },
            preview: "App Store review rejected the latest build.".into(),
            time: "45 min ago".into(),
            unread_count: 1,
            is_online: true,
            messages: vec![
                Message { id: 1301, is_outbound: false, text: "Build 2.4.1 was rejected by App Store review — Guideline 5.1.1: Data Collection and Storage. They want an explanation for the contacts permission.".into(), time: "50 min ago".into() },
                Message { id: 1302, is_outbound: true, text: "We only request contacts when the user explicitly taps 'Find friends'. Add that context to the permission request string and resubmit with an appeal note.".into(), time: "45 min ago".into() },
            ],
        },
        Conversation {
            id: 14,
            status: ChatStatus::Closed,
            contact: Contact {
                name: "Dimitri Novak".into(),
                role: "QA Lead".into(),
                phone: "+420 2 555 0191".into(),
            },
            preview: "Regression suite is green. Ready for release.".into(),
            time: "Thu".into(),
            unread_count: 0,
            is_online: false,
            messages: vec![
                Message { id: 1401, is_outbound: false, text: "Full regression suite passed on staging. 1,247 tests, 0 failures. Smoke tests on prod candidate also clean.".into(), time: "Thu 11:00 AM".into() },
                Message { id: 1402, is_outbound: true, text: "Perfect. Approving the release. Deployment starts at 2 PM UTC.".into(), time: "Thu 11:10 AM".into() },
            ],
        },
        Conversation {
            id: 15,
            status: ChatStatus::Open,
            contact: Contact {
                name: "Valentina Cruz".into(),
                role: "Android Engineer".into(),
                phone: "+54 11 5555 0133".into(),
            },
            preview: "Memory leak in the video player on Android 14.".into(),
            time: "20 min ago".into(),
            unread_count: 2,
            is_online: true,
            messages: vec![
                Message { id: 1501, is_outbound: false, text: "Profiler is showing a 2MB/min memory leak in the video player on Android 14. SurfaceView is not being released on fragment detach.".into(), time: "25 min ago".into() },
                Message { id: 1502, is_outbound: true, text: "Override onDestroyView and call player.release() there. Also set the surface holder callback to null to break the reference cycle.".into(), time: "20 min ago".into() },
            ],
        },
        Conversation {
            id: 16,
            status: ChatStatus::Snoozed,
            contact: Contact {
                name: "Tobias Müller".into(),
                role: "DevEx Engineer".into(),
                phone: "+49 30 555 0122".into(),
            },
            preview: "CI build times increased from 4 min to 11 min.".into(),
            time: "2 days ago".into(),
            unread_count: 0,
            is_online: false,
            messages: vec![
                Message { id: 1601, is_outbound: false, text: "PR build times jumped from ~4 min to ~11 min after the dependency audit. The cargo fetch step is re-downloading crates every run.".into(), time: "2 days ago 10:00 AM".into() },
                Message { id: 1602, is_outbound: true, text: "The registry cache volume was reset by the runner upgrade. I'll add a cache key based on Cargo.lock hash to restore incremental builds.".into(), time: "2 days ago 10:20 AM".into() },
            ],
        },
        Conversation {
            id: 17,
            status: ChatStatus::Open,
            contact: Contact {
                name: "Fiona O'Brien".into(),
                role: "Platform Engineer".into(),
                phone: "+353 1 555 0188".into(),
            },
            preview: "Rate limiter is blocking legitimate API traffic.".into(),
            time: "8 min ago".into(),
            unread_count: 3,
            is_online: true,
            messages: vec![
                Message { id: 1701, is_outbound: false, text: "The new rate limiter is blocking requests from our own webhook processor. It shares an IP with external traffic.".into(), time: "12 min ago".into() },
                Message { id: 1702, is_outbound: true, text: "Add the webhook processor's IP range to the allowlist in the rate limiter config. I'll open a PR.".into(), time: "10 min ago".into() },
                Message { id: 1703, is_outbound: false, text: "PR looks good. Webhook processor is also on a /26 subnet, should we allowlist the whole range?".into(), time: "8 min ago".into() },
            ],
        },
        Conversation {
            id: 18,
            status: ChatStatus::Closed,
            contact: Contact {
                name: "Han Wei".into(),
                role: "Database Administrator".into(),
                phone: "+86 10 5555 0144".into(),
            },
            preview: "Index rebuild complete. Query times back to normal.".into(),
            time: "Wed".into(),
            unread_count: 0,
            is_online: false,
            messages: vec![
                Message { id: 1801, is_outbound: false, text: "Index rebuild on the transactions table finished. P95 query time dropped from 2.3s back to 42ms.".into(), time: "Wed 8:00 AM".into() },
                Message { id: 1802, is_outbound: true, text: "Great. I'll update the runbook with the REINDEX CONCURRENTLY steps so we don't lose the procedure.".into(), time: "Wed 8:15 AM".into() },
            ],
        },
        Conversation {
            id: 19,
            status: ChatStatus::Open,
            contact: Contact {
                name: "Chiara Romano".into(),
                role: "Solutions Architect".into(),
                phone: "+39 06 555 0177".into(),
            },
            preview: "Client needs a multi-region failover design by Friday.".into(),
            time: "1 h ago".into(),
            unread_count: 1,
            is_online: false,
            messages: vec![
                Message { id: 1901, is_outbound: false, text: "The enterprise client needs a multi-region active-passive failover architecture documented by Friday for their procurement review.".into(), time: "1 h ago".into() },
                Message { id: 1902, is_outbound: true, text: "I'll draft the architecture doc today covering RTO/RPO targets, DNS failover strategy, and data replication topology. Can you share their current SLA requirements?".into(), time: "55 min ago".into() },
            ],
        },
        Conversation {
            id: 20,
            status: ChatStatus::Snoozed,
            contact: Contact {
                name: "Arjun Mehta".into(),
                role: "Platform Security".into(),
                phone: "+1 (650) 555-0199".into(),
            },
            preview: "Dependency audit found 3 critical CVEs.".into(),
            time: "3 days ago".into(),
            unread_count: 0,
            is_online: false,
            messages: vec![
                Message { id: 2001, is_outbound: false, text: "Dependabot flagged 3 critical CVEs in the auth service dependencies: CVE-2024-21501 (jsonwebtoken), CVE-2024-37890 (ws), and CVE-2024-28176 (jose).".into(), time: "3 days ago 2:00 PM".into() },
                Message { id: 2002, is_outbound: true, text: "Upgrading all three now. jsonwebtoken → 9.0.2, ws → 8.17.1, jose → 5.3.0. Will run the full security regression suite after.".into(), time: "3 days ago 2:30 PM".into() },
                Message { id: 2003, is_outbound: false, text: "Upgrades merged. No regressions. Snoozed pending next audit cycle.".into(), time: "3 days ago 5:00 PM".into() },
            ],
        },
    ]
}

// ── ChatWindow ────────────────────────────────────────────────────────────────

#[doc(hidden)]
pub struct ChatWindow {
    pub open: bool,
    conversations: Vec<Conversation>,
    selected_id: u32,
    active_tab: ChatTab,
    compose_text: String,
    hamburger_open: bool,
    hamburger_anchor: Option<egui::Rect>,
    file_dialog: FileDialog,
    #[allow(dead_code)]
    selected_file: Option<PathBuf>,
}

impl Default for ChatWindow {
    fn default() -> Self {
        Self {
            open: false,
            conversations: sample_conversations(),
            selected_id: 1,
            active_tab: ChatTab::All,
            compose_text: String::new(),
            hamburger_open: false,
            hamburger_anchor: None,
            file_dialog: FileDialog::new(),
            selected_file: None,
        }
    }
}

impl ChatWindow {
    pub fn show(&mut self, ctx: &egui::Context) {
        // File dialog — must update every frame
        self.file_dialog.update(ctx);
        if let Some(path) = self.file_dialog.take_picked() {
            self.selected_file = Some(path);
        }

        // Hamburger M3 menu
        let mut hamburger_open = self.hamburger_open;
        menu(egui::Id::unique("chat_hamburger_menu"), &mut hamburger_open)
            .item(menu_item("Assign").leading_icon("person_add"))
            .item(menu_item("Snooze").leading_icon("snooze"))
            .item(menu_item("Mark as read").leading_icon("mark_chat_read"))
            .divider()
            .item(menu_item("Close thread").leading_icon("close"))
            .anchor_rect(self.hamburger_anchor.unwrap_or(egui::Rect::NOTHING))
            .show(ctx);
        self.hamburger_open = hamburger_open;

        let mut open = self.open;
        Window::new("Chat Stories")
            .open(&mut open)
            .default_size([1100.0, 650.0])
            .min_size([800.0, 500.0])
            .resizable(true)
            .show(ctx, |ui| {
                self.render_inner(ui);
            });
        self.open = open;
    }

    fn render_inner(&mut self, ui: &mut egui::Ui) {
        // ── Subject line ──────────────────────────────────────────────────
        egui::Panel::top("chat_subject_bar")
            .show_separator_line(true)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Chat Stories");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(MaterialButton::filled("Reference").small()).clicked() {
                            let _ = webbrowser::open(
                                "https://studio-admin.arhamkhnz.com/dashboard/chat",
                            );
                        }
                    });
                });
            });

        // ── Two-panel body ────────────────────────────────────────────────
        egui::CentralPanel::default().show(ui, |ui| {
            let available = ui.available_size();
            let left_width = 300.0_f32.min(available.x * 0.3);
            let panel_height = available.y - 8.0;

            ui.horizontal(|ui| {
                ui.allocate_ui(egui::vec2(left_width, panel_height), |ui| {
                    self.render_left_panel(ui);
                });
                ui.separator();
                let right_width = ui.available_width();
                ui.allocate_ui(egui::vec2(right_width, panel_height), |ui| {
                    self.render_right_panel(ui);
                });
            });
        });
    }

    // ── Left panel ────────────────────────────────────────────────────────────

    fn render_left_panel(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            // Header
            ui.horizontal(|ui| {
                ui.heading("Inbox");
            });
            ui.add_space(4.0);

            // Tab bar
            self.render_tabs(ui);
            ui.separator();
            ui.add_space(4.0);

            // Conversation list
            let filtered = self.filtered_conversations();
            ScrollArea::vertical()
                .id_salt("chat_left_scroll")
                .show(ui, |ui| {
                    for conv in filtered {
                        let selected = conv.id == self.selected_id;
                        if self.render_conversation_row(ui, &conv, selected) {
                            self.selected_id = conv.id;
                        }
                    }
                });
        });
    }

    fn render_tabs(&mut self, ui: &mut egui::Ui) {
        let all_count = self.conversations.len();
        let open_count = self
            .conversations
            .iter()
            .filter(|c| c.status == ChatStatus::Open)
            .count();
        let snoozed_count = self
            .conversations
            .iter()
            .filter(|c| c.status == ChatStatus::Snoozed)
            .count();
        let closed_count = self
            .conversations
            .iter()
            .filter(|c| c.status == ChatStatus::Closed)
            .count();

        ui.horizontal(|ui| {
            let tabs: &[(ChatTab, &str, usize)] = &[
                (ChatTab::All, "All", all_count),
                (ChatTab::Open, "Open", open_count),
                (ChatTab::Snoozed, "Snoozed", snoozed_count),
                (ChatTab::Closed, "Closed", closed_count),
            ];
            for (tab, label, count) in tabs {
                let is_active = self.active_tab == *tab;
                let text = format!("{label} ({count})");
                let rich = if is_active {
                    RichText::new(text).strong()
                } else {
                    RichText::new(text)
                };
                if ui.selectable_label(is_active, rich).clicked() {
                    self.active_tab = *tab;
                }
            }
        });
    }

    /// Returns true if this row was clicked.
    fn render_conversation_row(
        &self,
        ui: &mut egui::Ui,
        conv: &Conversation,
        selected: bool,
    ) -> bool {
        let row_height = 64.0;
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), row_height),
            egui::Sense::click(),
        );

        if ui.is_rect_visible(rect) {
            let painter = ui.painter();

            // Background
            let bg = if selected {
                ui.visuals().selection.bg_fill.gamma_multiply(0.3)
            } else if response.hovered() {
                ui.visuals().widgets.hovered.bg_fill
            } else {
                Color32::TRANSPARENT
            };
            painter.rect_filled(rect, 4.0, bg);

            let margin = 8.0;
            let avatar_r = 18.0;
            let avatar_center = egui::pos2(rect.min.x + margin + avatar_r, rect.center().y);

            // Avatar circle
            let avatar_color = avatar_color_for_name(&conv.contact.name);
            painter.circle_filled(avatar_center, avatar_r, avatar_color);

            // Online dot
            if conv.is_online {
                let dot_center = egui::pos2(
                    avatar_center.x + avatar_r * 0.7,
                    avatar_center.y + avatar_r * 0.7,
                );
                painter.circle_filled(dot_center, 5.0, Color32::from_rgb(34, 197, 94));
                painter.circle_stroke(dot_center, 5.0, Stroke::new(1.5, ui.visuals().panel_fill));
            }

            // Initials
            let initials = initials(&conv.contact.name);
            painter.text(
                avatar_center,
                egui::Align2::CENTER_CENTER,
                initials,
                egui::FontId::proportional(11.0),
                Color32::WHITE,
            );

            // Name + time row
            let text_x = avatar_center.x + avatar_r + margin;
            let name_y = rect.min.y + 10.0;
            let time_right = rect.max.x - margin;

            painter.text(
                egui::pos2(text_x, name_y),
                egui::Align2::LEFT_TOP,
                &conv.contact.name,
                egui::FontId::proportional(13.0),
                ui.visuals().text_color(),
            );
            painter.text(
                egui::pos2(time_right, name_y),
                egui::Align2::RIGHT_TOP,
                &conv.time,
                egui::FontId::proportional(11.0),
                ui.visuals().weak_text_color(),
            );

            // Preview + badge row
            let preview_y = name_y + 18.0;
            let preview_max_width = time_right - text_x - 24.0;
            let preview_text = truncate(&conv.preview, 38);
            painter.text(
                egui::pos2(text_x, preview_y),
                egui::Align2::LEFT_TOP,
                preview_text,
                egui::FontId::proportional(11.0),
                ui.visuals().weak_text_color(),
            );

            if conv.unread_count > 0 {
                let badge_center = egui::pos2(time_right - 8.0, preview_y + 7.0);
                painter.circle_filled(badge_center, 9.0, ui.visuals().selection.bg_fill);
                painter.text(
                    badge_center,
                    egui::Align2::CENTER_CENTER,
                    conv.unread_count.to_string(),
                    egui::FontId::proportional(10.0),
                    Color32::WHITE,
                );
            }

            // Separator line
            painter.line_segment(
                [
                    egui::pos2(rect.min.x + preview_max_width * 0.0 + margin, rect.max.y),
                    egui::pos2(rect.max.x, rect.max.y),
                ],
                Stroke::new(0.5, ui.visuals().widgets.noninteractive.bg_stroke.color),
            );
        }

        response.clicked()
    }

    fn filtered_conversations(&self) -> Vec<Conversation> {
        self.conversations
            .iter()
            .filter(|c| match self.active_tab {
                ChatTab::All => true,
                ChatTab::Open => c.status == ChatStatus::Open,
                ChatTab::Snoozed => c.status == ChatStatus::Snoozed,
                ChatTab::Closed => c.status == ChatStatus::Closed,
            })
            .cloned()
            .collect()
    }

    // ── Right panel ───────────────────────────────────────────────────────────

    fn render_right_panel(&mut self, ui: &mut egui::Ui) {
        let Some(conv_idx) = self
            .conversations
            .iter()
            .position(|c| c.id == self.selected_id)
        else {
            ui.centered_and_justified(|ui| {
                ui.label("Select a conversation");
            });
            return;
        };

        // Thread header fixed at top
        egui::Panel::top("chat_thread_header_panel")
            .show_separator_line(true)
            .show(ui, |ui| {
                self.render_thread_header(ui, conv_idx);
            });

        // Compose bar fixed at bottom
        egui::Panel::bottom("chat_compose_panel")
            .show_separator_line(true)
            .show(ui, |ui| {
                self.render_compose_bar(ui, conv_idx);
            });

        // Messages fill remaining space
        egui::CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("chat_message_scroll")
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    self.render_messages(ui, conv_idx);
                });
        });
    }

    fn render_thread_header(&mut self, ui: &mut egui::Ui, conv_idx: usize) {
        let conv = &self.conversations[conv_idx];
        ui.horizontal(|ui| {
            // Left: avatar + name + role
            let avatar_r = 16.0;
            let (avatar_rect, _) = ui.allocate_exact_size(
                egui::vec2(avatar_r * 2.0 + 4.0, avatar_r * 2.0 + 4.0),
                egui::Sense::hover(),
            );
            let avatar_center = avatar_rect.center();
            ui.painter().circle_filled(
                avatar_center,
                avatar_r,
                avatar_color_for_name(&conv.contact.name),
            );
            if conv.is_online {
                let dot = egui::pos2(
                    avatar_center.x + avatar_r * 0.7,
                    avatar_center.y + avatar_r * 0.7,
                );
                ui.painter()
                    .circle_filled(dot, 4.0, Color32::from_rgb(34, 197, 94));
                ui.painter()
                    .circle_stroke(dot, 4.0, Stroke::new(1.5, ui.visuals().panel_fill));
            }
            ui.painter().text(
                avatar_center,
                egui::Align2::CENTER_CENTER,
                initials(&conv.contact.name),
                egui::FontId::proportional(10.0),
                Color32::WHITE,
            );

            ui.vertical(|ui| {
                ui.label(RichText::new(&conv.contact.name).strong().size(14.0));
                ui.label(RichText::new(&conv.contact.role).weak().size(11.0));
                ui.label(RichText::new(&conv.contact.phone).weak().size(10.0));
            });

            // Right: action buttons
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
<<<<<<< HEAD
                let hamburger = ui.small_button("≡");
                self.hamburger_anchor = Some(hamburger.rect);
                if hamburger.clicked() {
                    self.hamburger_open = !self.hamburger_open;
=======
                // Hamburger menu (noop)
                let _ = ui.small_button("≡");

                // Snooze (noop)
                let _ = ui.small_button("⏰");

                // Phone (noop)
                let _ = ui.small_button("📞");

                ui.add_space(8.0);

                // Reference link
                if ui
                    .add(MaterialButton::filled("Reference").small())
                    .clicked()
                {
                    let _ = webbrowser::open("https://studio-admin.arhamkhnz.com/dashboard/chat");
>>>>>>> c5dbc8c30d7f29adcfa82a6fbdd86c51180356f2
                }

                let _ = ui.small_button("⏰");
                let _ = ui.small_button("📞");
            });
        });
    }

    fn render_messages(&self, ui: &mut egui::Ui, conv_idx: usize) {
        let messages = self.conversations[conv_idx].messages.clone();
        let available_width = ui.available_width();

        for msg in &messages {
            let bubble_max = available_width * 0.65;
            let time_color = ui.visuals().weak_text_color();

            if msg.is_outbound {
                // Right-aligned outbound bubble
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        let bubble_color = ui.visuals().selection.bg_fill;
                        let text_color = Color32::WHITE;
                        self.render_bubble(ui, &msg.text, bubble_max, bubble_color, text_color);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            ui.label(RichText::new(&msg.time).size(10.0).color(time_color));
                        });
                    });
                });
            } else {
                // Left-aligned inbound bubble
                ui.horizontal(|ui| {
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        let bubble_color = ui.visuals().widgets.noninteractive.bg_fill;
                        let text_color = ui.visuals().text_color();
                        self.render_bubble(ui, &msg.text, bubble_max, bubble_color, text_color);
                        ui.label(RichText::new(&msg.time).size(10.0).color(time_color));
                    });
                });
            }
            ui.add_space(6.0);
        }
    }

    fn render_bubble(
        &self,
        ui: &mut egui::Ui,
        text: &str,
        max_width: f32,
        bg: Color32,
        text_color: Color32,
    ) {
        let padding = egui::vec2(10.0, 7.0);
        let galley = ui.painter().layout(
            text.to_owned(),
            egui::FontId::proportional(13.0),
            text_color,
            max_width - padding.x * 2.0,
        );
        let bubble_size = galley.size() + padding * 2.0;
        let (rect, _) = ui.allocate_exact_size(bubble_size, egui::Sense::hover());
        ui.painter().rect_filled(rect, 10.0, bg);
        ui.painter().galley(rect.min + padding, galley, text_color);
    }

    fn render_compose_bar(&mut self, ui: &mut egui::Ui, conv_idx: usize) {
        ui.horizontal(|ui| {
            // Action icons
            let _ = ui.small_button("😊");
            if ui.small_button("📎").clicked() {
                self.file_dialog.pick_file();
            }
            let _ = ui.small_button("✨");

            ui.add_space(4.0);

            // Text input
            let text_width = ui.available_width() - 80.0;
            ui.add_sized(
                [text_width, 40.0],
                egui::TextEdit::multiline(&mut self.compose_text)
                    .hint_text("Write a message…")
                    .desired_rows(2),
            );

            ui.add_space(4.0);

            // Send button
            let can_send = !self.compose_text.trim().is_empty();
            ui.add_enabled_ui(can_send, |ui| {
                if ui.add(MaterialButton::filled("Send")).clicked() {
                    let text = self.compose_text.trim().to_owned();
                    if !text.is_empty() {
                        let new_id = self.conversations[conv_idx]
                            .messages
                            .last()
                            .map(|m| m.id + 1)
                            .unwrap_or(1);
                        self.conversations[conv_idx].messages.push(Message {
                            id: new_id,
                            is_outbound: true,
                            text,
                            time: "Just now".into(),
                        });
                        self.compose_text.clear();
                    }
                }
            });
        });
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

fn truncate(s: &str, max_chars: usize) -> String {
    let mut chars = s.chars();
    let truncated: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{truncated}…")
    } else {
        truncated
    }
}

/// Deterministic color from name hash.
fn avatar_color_for_name(name: &str) -> Color32 {
    let hash = name
        .bytes()
        .fold(0u32, |acc, b| acc.wrapping_mul(31).wrapping_add(b as u32));
    let palette = [
        Color32::from_rgb(99, 102, 241),
        Color32::from_rgb(14, 165, 233),
        Color32::from_rgb(34, 197, 94),
        Color32::from_rgb(249, 115, 22),
        Color32::from_rgb(236, 72, 153),
        Color32::from_rgb(168, 85, 247),
        Color32::from_rgb(20, 184, 166),
    ];
    palette[(hash as usize) % palette.len()]
}

// ── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_conversations_non_empty() {
        assert!(!sample_conversations().is_empty());
    }

    #[test]
    fn tab_all_shows_all() {
        let mut win = ChatWindow::default();
        win.active_tab = ChatTab::All;
        assert_eq!(win.filtered_conversations().len(), win.conversations.len());
    }

    #[test]
    fn tab_open_filters() {
        let mut win = ChatWindow::default();
        win.active_tab = ChatTab::Open;
        let filtered = win.filtered_conversations();
        assert!(filtered.iter().all(|c| c.status == ChatStatus::Open));
        let expected = win
            .conversations
            .iter()
            .filter(|c| c.status == ChatStatus::Open)
            .count();
        assert_eq!(filtered.len(), expected);
    }

    #[test]
    fn tab_snoozed_filters() {
        let mut win = ChatWindow::default();
        win.active_tab = ChatTab::Snoozed;
        let filtered = win.filtered_conversations();
        assert!(filtered.iter().all(|c| c.status == ChatStatus::Snoozed));
    }

    #[test]
    fn tab_closed_filters() {
        let mut win = ChatWindow::default();
        win.active_tab = ChatTab::Closed;
        let filtered = win.filtered_conversations();
        assert!(filtered.iter().all(|c| c.status == ChatStatus::Closed));
    }

    #[test]
    fn selected_conversation_has_messages() {
        let win = ChatWindow::default();
        let conv = win
            .conversations
            .iter()
            .find(|c| c.id == win.selected_id)
            .unwrap();
        assert!(!conv.messages.is_empty());
    }

    #[test]
    fn initials_two_words() {
        assert_eq!(initials("Olivia Rhye"), "OR");
    }

    #[test]
    fn initials_one_word() {
        assert_eq!(initials("Marcus"), "M");
    }

    #[test]
    fn truncate_short_string_unchanged() {
        assert_eq!(truncate("hello", 10), "hello");
    }

    #[test]
    fn truncate_long_string_ellipsis() {
        let s = truncate("hello world", 5);
        assert!(s.ends_with('…'));
        assert!(s.starts_with("hello"));
    }
}
