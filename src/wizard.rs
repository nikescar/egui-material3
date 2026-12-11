use egui::{Context, Id, Layout, RichText, Ui};

use crate::{
    dialog::{DialogContentStyle, DialogResponse, DialogType},
    tokens::ColorRole,
    MaterialButton, MaterialDialog, MaterialTheme,
};

struct WizardStep<'a> {
    label: String,
    content: Box<dyn FnOnce(&mut Ui) + 'a>,
}

/// A [`MaterialDialog`] wrapper with a step indicator and Back / Next / Finish
/// navigation. Step state is kept in egui memory keyed on the dialog `id`.
///
/// ```rust
/// # egui::__run_test_ctx(|ctx| {
/// use egui_material3::wizard::WizardDialog;
///
/// let mut open = true;
/// let mut current = 0usize;
/// WizardDialog::new(egui::Id::unique("setup"), "Setup", &mut open)
///     .step("Connect", |ui| { ui.label("Step 1"); })
///     .step("Configure", |ui| { ui.label("Step 2"); })
///     .show(ctx);
/// # });
/// ```
pub struct WizardDialog<'a> {
    id: Id,
    title: String,
    open: &'a mut bool,
    steps: Vec<WizardStep<'a>>,
    can_next: bool,
    on_finish: Option<Box<dyn FnOnce() + 'a>>,
}

impl<'a> WizardDialog<'a> {
    /// Create a new wizard dialog. `id` must be unique among open dialogs.
    pub fn new(id: impl Into<Id>, title: impl Into<String>, open: &'a mut bool) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            open,
            steps: Vec::new(),
            can_next: true,
            on_finish: None,
        }
    }

    /// Add a step with a label and a content closure.
    pub fn step<F>(mut self, label: impl Into<String>, content: F) -> Self
    where
        F: FnOnce(&mut Ui) + 'a,
    {
        self.steps.push(WizardStep {
            label: label.into(),
            content: Box::new(content),
        });
        self
    }

    /// Disable Next / Finish when `false` (e.g. required fields empty).
    pub fn can_next(mut self, enabled: bool) -> Self {
        self.can_next = enabled;
        self
    }

    /// Called once when the user clicks Finish and the dialog closes.
    pub fn on_finish<F>(mut self, f: F) -> Self
    where
        F: FnOnce() + 'a,
    {
        self.on_finish = Some(Box::new(f));
        self
    }

    /// Render the wizard. Must be called every frame while `open` might be `true`.
    pub fn show(self, ctx: &Context) -> DialogResponse<()> {
        let Self {
            id,
            title,
            open,
            steps,
            can_next,
            on_finish,
        } = self;

        // Reset to step 0 every frame while closed, so re-open starts fresh.
        if !*open {
            ctx.data_mut(|d| d.insert_temp::<usize>(id.with("step"), 0));
        }

        let step_count = steps.len().max(1);
        let step_id = id.with("step");
        let current = ctx
            .data(|d| d.get_temp::<usize>(step_id).unwrap_or(0))
            .min(step_count - 1);

        let labels: Vec<String> = steps.iter().map(|s| s.label.clone()).collect();
        let h = ctx.content_rect().height() * 0.8;

        MaterialDialog::new(id, title, open)
            .max_height(h)
            .scrollable(true)
            .dialog_type(DialogType::Form)
            .content_style(DialogContentStyle::Inherit)
            .content(move |ui, open_flag| {
                let theme = MaterialTheme::of(ui.ctx());

                // ── Step indicator ──────────────────────────────────────────
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for (i, label) in labels.iter().enumerate() {
                        if i == current {
                            ui.add(MaterialButton::filled(label.as_str()));
                        } else {
                            ui.add(MaterialButton::text(label.as_str()));
                        }
                        if i + 1 < labels.len() {
                            ui.label(
                                RichText::new("›").color(theme.color(ColorRole::OnSurfaceVariant)),
                            );
                        }
                    }
                });
                ui.separator();

                // ── Current step body ───────────────────────────────────────
                let step = {
                    let mut v = steps;
                    // swap_remove is O(1); order after removal doesn't matter
                    // since we immediately drop the vec.
                    v.swap_remove(current)
                };
                (step.content)(ui);

                // ── Navigation row ──────────────────────────────────────────
                ui.separator();
                ui.horizontal(|ui| {
                    let is_first = current == 0;
                    let is_last = current + 1 >= step_count;

                    ui.add_enabled_ui(!is_first, |ui| {
                        if ui.add(MaterialButton::text("Back")).clicked() {
                            ui.ctx().data_mut(|d| d.insert_temp(step_id, current - 1));
                        }
                    });

                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        if is_last {
                            if ui
                                .add_enabled(can_next, MaterialButton::filled("Finish"))
                                .clicked()
                            {
                                if let Some(f) = on_finish {
                                    f();
                                }
                                *open_flag = false;
                                ui.ctx().data_mut(|d| d.insert_temp(step_id, 0usize));
                            }
                        } else if ui
                            .add_enabled(can_next, MaterialButton::filled("Next"))
                            .clicked()
                        {
                            ui.ctx().data_mut(|d| d.insert_temp(step_id, current + 1));
                        }
                    });
                });
            })
            .show(ctx)
    }
}
