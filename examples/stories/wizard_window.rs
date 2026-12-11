#![doc(hidden)]
#![allow(dead_code)]

use crate::{wizard::WizardDialog, MaterialButton, MaterialCheckbox, MaterialInput};
use eframe::egui::{self, Window};

#[doc(hidden)]
pub struct WizardWindow {
    pub open: bool,
    // Story: simple 3-step tour
    simple_open: bool,
    // Story: account setup (4 steps, field validation)
    account_open: bool,
    account_name: String,
    account_email: String,
    account_plan: usize,
    // Story: install with global can_next gate
    install_open: bool,
    install_agreed: bool,
    install_logs: bool,
    install_shortcuts: bool,
    // Story: single-step (shows only Finish)
    single_open: bool,
    // Story: many steps (5-step indicator)
    many_open: bool,
    // Feedback
    last_finish: String,
}

impl Default for WizardWindow {
    fn default() -> Self {
        Self {
            open: false,
            simple_open: false,
            account_open: false,
            account_name: String::new(),
            account_email: String::new(),
            account_plan: 0,
            install_open: false,
            install_agreed: false,
            install_logs: true,
            install_shortcuts: true,
            single_open: false,
            many_open: false,
            last_finish: String::new(),
        }
    }
}

impl WizardWindow {
    pub fn show(&mut self, ctx: &egui::Context) {
        let mut open = self.open;
        Window::new("Wizard Stories")
            .open(&mut open)
            .default_size([600.0, 400.0])
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.render_controls(ui);
                    ui.add_space(20.0);
                    self.render_stories(ui);
                });
            });
        self.open = open;
        self.show_wizards(ctx);
    }

    fn render_controls(&self, ui: &mut egui::Ui) {
        ui.heading("Wizard Dialog Stories");
        ui.label("WizardDialog wraps MaterialDialog with a step indicator and Back / Next / Finish navigation.");
        ui.label("Step state is stored in egui memory — no usize field needed from the caller.");
    }

    fn render_stories(&mut self, ui: &mut egui::Ui) {
        ui.heading("Examples");

        ui.horizontal_wrapped(|ui| {
            if ui.add(MaterialButton::filled("Simple 3-Step")).clicked() {
                self.simple_open = true;
            }

            if ui
                .add(MaterialButton::filled("Account Setup (validation)"))
                .clicked()
            {
                self.account_name.clear();
                self.account_email.clear();
                self.account_plan = 0;
                self.account_open = true;
            }

            if ui
                .add(MaterialButton::filled("Install (can_next gate)"))
                .clicked()
            {
                self.install_agreed = false;
                self.install_logs = true;
                self.install_shortcuts = true;
                self.install_open = true;
            }

            if ui.add(MaterialButton::filled("Single Step")).clicked() {
                self.single_open = true;
            }

            if ui.add(MaterialButton::filled("5-Step")).clicked() {
                self.many_open = true;
            }
        });

        if !self.last_finish.is_empty() {
            ui.add_space(8.0);
            ui.label(format!("Finished: {}", self.last_finish));
        }
    }

    fn show_wizards(&mut self, ctx: &egui::Context) {
        // ── 1. Simple 3-step tour ────────────────────────────────────────────
        WizardDialog::new(
            egui::Id::unique("wiz_simple"),
            "Quick Tour",
            &mut self.simple_open,
        )
        .step("Welcome", |ui| {
            ui.label("Welcome to the WizardDialog widget.");
            ui.add_space(8.0);
            ui.label("This widget provides a Material Design multi-step dialog with:");
            ui.label("  • A step indicator with filled / text button styles");
            ui.label("  • Back, Next, and Finish navigation");
            ui.label("  • Fixed 80 % viewport height with scrollable content");
            ui.label("  • Optional can_next gating");
        })
        .step("API", |ui| {
            ui.label("Build with the builder pattern:");
            ui.add_space(4.0);
            ui.code(
                "WizardDialog::new(id, \"Title\", &mut open)\n\
                    .step(\"Step 1\", |ui| { ... })\n\
                    .step(\"Step 2\", |ui| { ... })\n\
                    .can_next(condition)\n\
                    .on_finish(|| { ... })\n\
                    .show(ctx);",
            );
        })
        .step("Done", |ui| {
            ui.label("That's it! Click Finish to close.");
        })
        .on_finish(|| {})
        .show(ctx);

        // ── 2. Account Setup — per-step validation via egui memory read ──────
        //
        // Read the wizard's current step from egui memory so we can gate
        // Next on the right condition for each step.
        let acct_step = ctx.data(|d| {
            d.get_temp::<usize>(egui::Id::unique("wiz_account").with("step"))
                .unwrap_or(0)
        });
        let acct_can_next = match acct_step {
            0 => !self.account_name.is_empty(),
            1 => self.account_email.contains('@'),
            _ => true,
        };
        // Snapshot for display-only use in the Review step (closures own their data).
        let name_snap = self.account_name.clone();
        let email_snap = self.account_email.clone();
        let plan_snap = self.account_plan;
        let plans = ["Free", "Pro ($9/mo)", "Enterprise ($49/mo)"];
        // Split borrows — Rust allows simultaneous &mut to different fields.
        let acct_name = &mut self.account_name;
        let acct_email = &mut self.account_email;
        let acct_plan = &mut self.account_plan;
        let was_open = self.account_open;
        WizardDialog::new(
            egui::Id::unique("wiz_account"),
            "Account Setup",
            &mut self.account_open,
        )
        .step("Profile", move |ui| {
            ui.label("Enter your name. (Next is disabled while this field is empty.)");
            ui.add_space(8.0);
            ui.add(MaterialInput::outlined(acct_name).label("Full Name"));
        })
        .step("Contact", move |ui| {
            ui.label("Enter a valid email address. (Next requires an '@' sign.)");
            ui.add_space(8.0);
            ui.add(MaterialInput::outlined(acct_email).label("Email"));
        })
        .step("Plan", move |ui| {
            ui.label("Choose your plan:");
            ui.add_space(8.0);
            for (i, label) in plans.iter().enumerate() {
                ui.radio_value(acct_plan, i, *label);
            }
        })
        .step("Review", move |ui| {
            ui.label("Review before finishing:");
            ui.add_space(8.0);
            ui.label(format!("Name:  {}", name_snap));
            ui.label(format!("Email: {}", email_snap));
            ui.label(format!("Plan:  {}", plans[plan_snap.min(plans.len() - 1)]));
        })
        .can_next(acct_can_next)
        .show(ctx);
        if was_open && !self.account_open {
            self.last_finish = format!(
                "Account — name: «{}», email: «{}», plan: {}",
                self.account_name,
                self.account_email,
                plans[self.account_plan.min(plans.len() - 1)],
            );
        }

        // ── 3. Install — global can_next gate ───────────────────────────────
        //
        // The user must accept the license before Next becomes active on any step.
        let install_agreed = self.install_agreed;
        let agreed = &mut self.install_agreed;
        let logs = &mut self.install_logs;
        let shortcuts = &mut self.install_shortcuts;
        WizardDialog::new(
            egui::Id::unique("wiz_install"),
            "Install Widget",
            &mut self.install_open,
        )
        .step("License", move |ui| {
            ui.label("License Agreement (shortened for the demo):");
            ui.add_space(4.0);
            ui.group(|ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    "Permission is hereby granted, free of charge, to any person obtaining\n\
                        a copy of this software to use it without restriction, subject to the\n\
                        following conditions: the above copyright notice shall be included in\n\
                        all copies or substantial portions of the software.",
                );
            });
            ui.add_space(8.0);
            ui.add(MaterialCheckbox::new(agreed, "I accept the license terms"));
            ui.add_space(4.0);
            ui.label("(Next/Finish stays disabled until you accept.)");
        })
        .step("Options", move |ui| {
            ui.label("Choose install options:");
            ui.add_space(8.0);
            ui.add(MaterialCheckbox::new(logs, "Enable diagnostic logging"));
            ui.add(MaterialCheckbox::new(shortcuts, "Create desktop shortcuts"));
        })
        .step("Install", move |ui| {
            ui.label("Ready to install!");
            ui.add_space(8.0);
            ui.label("Click Finish to complete the installation.");
        })
        .can_next(install_agreed)
        .on_finish(|| {})
        .show(ctx);

        // ── 4. Single-step — only Finish shown ──────────────────────────────
        WizardDialog::new(
            egui::Id::unique("wiz_single"),
            "Quick Confirm",
            &mut self.single_open,
        )
        .step("Confirm", |ui| {
            ui.label("A single-step wizard shows only the Finish button — no Back or Next.");
            ui.add_space(8.0);
            ui.label("Useful for a final confirmation that fits in one screen.");
        })
        .show(ctx);

        // ── 5. Many steps — wide step indicator ─────────────────────────────
        WizardDialog::new(
            egui::Id::unique("wiz_many"),
            "5-Step Demo",
            &mut self.many_open,
        )
        .step("Intro", |ui| {
            ui.label("Step 1 of 5 — the indicator stretches across the top.");
        })
        .step("Details", |ui| {
            ui.label("Step 2 of 5 — the current step label is filled, others are text.");
        })
        .step("Review", |ui| {
            ui.label("Step 3 of 5 — mid-point.");
        })
        .step("Confirm", |ui| {
            ui.label("Step 4 of 5 — almost there.");
        })
        .step("Done", |ui| {
            ui.label("Step 5 of 5 — Finish is shown here.");
        })
        .show(ctx);
    }
}
