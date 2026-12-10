//! Material Design 3 Tooltip Components
//!
//! Both tooltips are built on egui's own [`egui::Tooltip`], so they appear
//! after egui's hover delay (`Style::interaction::tooltip_delay`, 0.5 s by
//! default), hand over to a neighbouring widget without a second delay
//! within `tooltip_grace_time`, show one at a time, and are named in the
//! AccessKit tree.
//!
//! # Plain tooltip
//!
//! From Compose's `PlainTooltipTokens.kt`: container `InverseSurface`,
//! shape `CornerExtraSmall` (4), text `InverseOnSurface` in `BodySmall`,
//! padding 8 × 4 (`PaddingHorizontal` / `PaddingVertical`), minimum 40 × 24,
//! maximum width 320, a 4 dp gap to the anchor (`GapTrigger`), and no
//! shadow (`PlainTooltip`'s `shadowElevation` is 0).
//!
//! # Pointer-anchored tooltips
//!
//! [`MaterialTooltip::anchor`] with [`TooltipAnchor::Pointer`] places the
//! plain tooltip at the pointer instead of beside the widget, and moves it
//! with the pointer, for wide targets where the value depends on where the
//! pointer is: a timeline, a transport, a waveform. The hover delay, the
//! container and the accessible name are those of the widget-anchored
//! tooltip. Compose anchors tooltips to their widget only; the 12 dp
//! pointer gap is egui's (`Response::on_hover_ui_at_pointer`), so the
//! cursor does not cover the text.
//!
//! # Rich tooltip
//!
//! From Compose's `RichTooltipTokens.kt` and `Tooltip.kt`: container
//! `SurfaceContainer`, shape `CornerMedium` (12), elevation `Level2`,
//! subhead `OnSurfaceVariant` in `TitleSmall`, supporting text
//! `OnSurfaceVariant` in `BodyMedium`, actions `Primary` in `LabelLarge`,
//! 16 dp horizontal padding (`RichTooltipHorizontalPadding`), the same
//! 320 dp maximum width, and 36 dp action rows with 8 dp below
//! (`ActionLabelMinHeight`, `ActionLabelBottomPadding`). Rich tooltips are
//! persistent by default: they stay open while the pointer is on them.
//!
//! # Motion
//!
//! Both fade and scale in from 0.8 over `TooltipFadeInDuration` (150 ms)
//! and fade out over `TooltipFadeOutDuration` (75 ms), as `animateTooltip`
//! in Compose's `Tooltip.kt` does (opacity `LinearEasing`, scale
//! `LinearOutSlowInEasing`, about the edge facing the anchor). With reduced
//! motion ([`crate::tokens::motion::reduce_motion`]) they appear and
//! disappear at once.

use crate::paint::{paint_focus_ring_if_focused, paint_state_layer_with_ripple};
use crate::tokens::CubicBezier;
use crate::tokens::{ColorRole, CornerSize, Elevation, InteractionState, Shape, TypeRole};
use crate::transition;
use crate::MaterialTheme;
use std::time::Duration;

use egui::{
    epaint::CornerRadius, AreaState, Frame, Id, Label, Margin, Rect, RectAlign, Response, Sense,
    Tooltip, Ui, Vec2,
};

/// `Tooltip.kt` `TooltipFadeInDuration`: 150 ms.
const FADE_IN: Duration = Duration::from_millis(150);
/// `Tooltip.kt` `TooltipFadeOutDuration`: 75 ms.
const FADE_OUT: Duration = Duration::from_millis(75);
/// `Tooltip.kt` `animateTooltip`: a tooltip grows from 0.8 to 1 as it
/// appears.
const CLOSED_SCALE: f32 = 0.8;

/// How far into its enter transition the tooltip keyed by `key` is, as
/// (opacity, scale). Call while it is showing.
fn tooltip_enter(ctx: &egui::Context, key: Id) -> (f32, f32) {
    let t = transition::enter(ctx, key, FADE_IN);
    let scale = CLOSED_SCALE + (1.0 - CLOSED_SCALE) * CubicBezier::LEGACY_DECELERATE.transform(t);
    (t, scale)
}

/// After a tooltip keyed by `key` was shown (`Some`, with its anchor and
/// response) or not: scales its layer and keeps its shapes, or fades the
/// last shown frame out.
fn tooltip_after(
    ctx: &egui::Context,
    key: Id,
    anchor: Option<Rect>,
    shown: Option<(&Response, f32)>,
) {
    match shown {
        Some((response, scale)) => {
            let anchor = anchor.unwrap_or(response.rect);
            let origin = transition::transform_origin(anchor, response.rect);
            transition::scale_layer(ctx, response.layer_id, origin, scale);
            transition::snapshot(ctx, key, &[response.layer_id]);
        }
        None => {
            transition::paint_exit(ctx, key, FADE_OUT, CubicBezier::LINEAR);
        }
    }
}

/// `PlainTooltipTokens.MaxWidth` and the rich tooltip's maximum width.
const MAX_WIDTH: f32 = 320.0;
/// `PlainTooltipTokens.MinWidth`.
const MIN_WIDTH: f32 = 40.0;
/// `PlainTooltipTokens.MinHeight`.
const MIN_HEIGHT: f32 = 24.0;
/// `PlainTooltipTokens.GapTrigger`: the gap between anchor and tooltip.
const GAP: f32 = 4.0;
/// The gap between the pointer and a pointer-anchored tooltip: egui's
/// `Response::on_hover_ui_at_pointer` gap, room for the cursor. Not a
/// Compose token (Compose has no pointer-anchored tooltip).
const POINTER_GAP: f32 = 12.0;
/// `PlainTooltipTokens.PaddingHorizontal` / `PaddingVertical`.
const PLAIN_PADDING: Vec2 = Vec2::new(8.0, 4.0);
/// `Tooltip.kt` `RichTooltipHorizontalPadding`.
const RICH_HORIZONTAL_PADDING: f32 = 16.0;
/// Distance from a 14/20 text line's top to its baseline: turns Compose's
/// `paddingFromBaseline` values into top paddings.
const BASELINE_FROM_TOP: f32 = 16.0;
/// `Tooltip.kt` `HeightToSubheadFirstLine` (to the baseline).
const HEIGHT_TO_SUBHEAD_FIRST_LINE: f32 = 28.0;
/// `Tooltip.kt` `HeightFromSubheadToTextFirstLine` (to the baseline).
const HEIGHT_FROM_SUBHEAD_TO_TEXT_FIRST_LINE: f32 = 24.0;
/// `Tooltip.kt` `TextBottomPadding`.
const TEXT_BOTTOM_PADDING: f32 = 16.0;
/// `Tooltip.kt` `ActionLabelMinHeight`.
const ACTION_LABEL_MIN_HEIGHT: f32 = 36.0;
/// `Tooltip.kt` `ActionLabelBottomPadding`.
const ACTION_LABEL_BOTTOM_PADDING: f32 = 8.0;
/// A rich tooltip action's horizontal padding (`TextButton` content padding).
const ACTION_PADDING: f32 = 12.0;

/// Tooltip position relative to target element
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TooltipPosition {
    /// Above the target element
    Top,
    /// Below the target element
    Bottom,
    /// To the left of the target element
    Left,
    /// To the right of the target element
    Right,
    /// Automatically choose best position
    Auto,
}

impl TooltipPosition {
    /// The popup alignment, or `None` to let egui choose.
    fn align(self) -> Option<RectAlign> {
        match self {
            TooltipPosition::Top => Some(RectAlign::TOP),
            TooltipPosition::Bottom => Some(RectAlign::BOTTOM),
            TooltipPosition::Left => Some(RectAlign::LEFT),
            TooltipPosition::Right => Some(RectAlign::RIGHT),
            TooltipPosition::Auto => None,
        }
    }
}

/// What a [`MaterialTooltip`] is placed next to.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TooltipAnchor {
    /// The widget's rect, 4 dp away (`PlainTooltipTokens.GapTrigger`).
    #[default]
    Widget,
    /// The pointer, 12 points away, following it while it moves over the
    /// widget: for timelines, transports and other wide targets.
    Pointer,
}

/// Places `tooltip` on the requested side, if any (egui still flips it when
/// there is no room).
fn place(mut tooltip: Tooltip<'_>, position: TooltipPosition) -> Tooltip<'_> {
    if let Some(align) = position.align() {
        tooltip.popup = tooltip.popup.align(align);
    }
    tooltip
}

/// Whether the pointer is over the tooltip `response`'s widget showed last
/// frame.
fn pointer_over_tooltip(response: &Response) -> bool {
    let ctx = &response.ctx;
    if !Tooltip::was_tooltip_open_last_frame(ctx, response.id) {
        return false;
    }
    let Some(area) = AreaState::load(ctx, Tooltip::tooltip_id(response.id, 0)) else {
        return false;
    };
    ctx.input(|i| i.pointer.hover_pos())
        .is_some_and(|pos| area.rect().contains(pos))
}

/// Clamps a padding in points to egui's `i8` margins.
fn margin_i8(v: f32) -> i8 {
    v.round().clamp(0.0, f32::from(i8::MAX)) as i8
}

/// Material Design plain tooltip.
///
/// A short label for a widget, shown on hover after egui's tooltip delay.
///
/// # Example
/// ```rust
/// # egui::__run_test_ui(|ui| {
/// use egui_material3::{MaterialButton, show_tooltip_on_hover, TooltipPosition};
///
/// let button_response = ui.add(MaterialButton::filled("Hover me"));
/// show_tooltip_on_hover(ui, &button_response, "This is a tooltip", TooltipPosition::Top);
/// # });
/// ```
pub struct MaterialTooltip {
    text: String,
    position: TooltipPosition,
    anchor: TooltipAnchor,
    max_width: f32,
    padding: Vec2,
    font_size: Option<f32>,
}

impl MaterialTooltip {
    /// Create a new tooltip
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            position: TooltipPosition::Auto,
            anchor: TooltipAnchor::Widget,
            max_width: MAX_WIDTH,
            padding: PLAIN_PADDING,
            font_size: None,
        }
    }

    /// Set the tooltip position
    pub fn position(mut self, position: TooltipPosition) -> Self {
        self.position = position;
        self
    }

    /// Place the tooltip next to the widget (the default) or at the pointer.
    /// A pointer-anchored tooltip follows the pointer across the widget and
    /// keeps the hover delay, the container and the accessible name; with
    /// [`show_for_with`](Self::show_for_with) its content can show the value
    /// under the pointer. [`show`](Self::show) (always open, at a rect)
    /// ignores the anchor.
    ///
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// use egui_material3::{MaterialTooltip, TooltipAnchor};
    ///
    /// let (rect, timeline) =
    ///     ui.allocate_exact_size(egui::vec2(400.0, 32.0), egui::Sense::hover());
    /// let seconds_per_point = 0.25;
    /// MaterialTooltip::new("Playhead position")
    ///     .anchor(TooltipAnchor::Pointer)
    ///     .show_for_with(&timeline, |ui| {
    ///         if let Some(pos) = timeline.hover_pos() {
    ///             let seconds = (pos.x - rect.left()) * seconds_per_point;
    ///             ui.label(format!("{seconds:.1} s"));
    ///         }
    ///     });
    /// # });
    /// ```
    pub fn anchor(mut self, anchor: TooltipAnchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Set the maximum width (default 320)
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }

    /// Set the padding (default 8 × 4)
    pub fn padding(mut self, padding: Vec2) -> Self {
        self.padding = padding;
        self
    }

    /// Set the font size (default: `BodySmall`, 12)
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = Some(size);
        self
    }

    /// Show the tooltip for `response` when it is hovered, after egui's
    /// tooltip delay. Returns whether it is showing.
    pub fn show_for(&self, response: &Response) -> bool {
        self.show_for_with(response, |ui| self.text_label(ui))
            .is_some()
    }

    /// Show custom content for `response` when it is hovered, after egui's
    /// tooltip delay, in the plain tooltip's container: `InverseSurface`,
    /// 4 dp corners, 8 x 4 padding, 320 dp maximum width, one tooltip at a
    /// time. Text added in `add_contents` defaults to `InverseOnSurface`.
    /// The text this tooltip was made with is its accessible name (screen
    /// readers are not given the custom content). Returns what
    /// `add_contents` returned, if the tooltip is showing.
    ///
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// use egui_material3::MaterialTooltip;
    ///
    /// let response = ui.button("Save");
    /// MaterialTooltip::new("Save (Ctrl+S)").show_for_with(&response, |ui| {
    ///     ui.horizontal(|ui| {
    ///         ui.label("Save");
    ///         ui.label(egui::RichText::new("Ctrl+S").monospace());
    ///     });
    /// });
    /// # });
    /// ```
    pub fn show_for_with<R>(
        &self,
        response: &Response,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        let open = Tooltip::should_show_tooltip(response, false);
        let mut tooltip = Tooltip::for_widget(response);
        tooltip.popup = tooltip.popup.open(open);
        let (tooltip, gap) = match self.anchor {
            TooltipAnchor::Widget => (tooltip, GAP),
            TooltipAnchor::Pointer => (tooltip.at_pointer(), POINTER_GAP),
        };
        self.show_tooltip(tooltip, gap, add_contents)
    }

    /// Show the tooltip at `target_rect` now, with no hover check or delay.
    pub fn show(&self, ui: &mut Ui, target_rect: Rect) {
        let id = ui.next_auto_id().with("material_tooltip");
        let tooltip = Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), id, target_rect);
        // Always open: whether it showed only depends on the anchor existing.
        let _ = self.show_tooltip(tooltip, GAP, |ui| self.text_label(ui));
    }

    /// The tooltip's text as a wrapped `BodySmall` label.
    fn text_label(&self, ui: &mut Ui) {
        let text_color = MaterialTheme::of(ui.ctx()).color(ColorRole::InverseOnSurface);
        let mut job =
            TypeRole::BodySmall
                .style()
                .layout_job(ui.ctx(), self.text.clone(), text_color);
        if let Some(size) = self.font_size {
            if let Some(section) = job.sections.first_mut() {
                section.format.font_id.size = size;
                section.format.line_height = None;
            }
        }
        ui.add(Label::new(job).wrap());
    }

    fn show_tooltip<R>(
        &self,
        tooltip: Tooltip<'_>,
        gap: f32,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        let ctx = tooltip.popup.ctx().clone();
        let theme = MaterialTheme::of(&ctx);
        let text_color = theme.color(ColorRole::InverseOnSurface);
        let frame = Frame {
            fill: theme.color(ColorRole::InverseSurface),
            corner_radius: CornerRadius::same(
                CornerSize::ExtraSmall
                    .value()
                    .map_or(0, |r| r.round().clamp(0.0, 255.0) as u8),
            ),
            inner_margin: Margin::symmetric(margin_i8(self.padding.x), margin_i8(self.padding.y)),
            ..Frame::NONE
        };
        let mut tooltip = place(tooltip, self.position)
            .gap(gap)
            .width(self.max_width)
            .accessible_name(self.text.clone());
        // The frame is drawn inside the content, so it fades with it.
        tooltip.popup = tooltip.popup.frame(Frame::NONE);
        let key = tooltip.popup.get_id();
        let anchor = tooltip.popup.get_anchor_rect();
        let content_max = (self.max_width - 2.0 * self.padding.x).max(1.0);
        let mut scale = 1.0;
        let shown = tooltip.show(|ui| {
            let (opacity, entering) = tooltip_enter(ui.ctx(), key);
            scale = entering;
            ui.multiply_opacity(opacity);
            frame
                .show(ui, |ui| {
                    ui.set_max_width(content_max);
                    ui.set_min_size(Vec2::new(
                        (MIN_WIDTH - 2.0 * self.padding.x).max(0.0),
                        (MIN_HEIGHT - 2.0 * self.padding.y).max(0.0),
                    ));
                    ui.visuals_mut().override_text_color = Some(text_color);
                    add_contents(ui)
                })
                .inner
        });
        tooltip_after(
            &ctx,
            key,
            anchor,
            shown.as_ref().map(|inner| (&inner.response, scale)),
        );
        shown.map(|inner| inner.inner)
    }
}

/// What a rich tooltip did this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RichTooltipResponse {
    /// Whether it is showing.
    pub shown: bool,
    /// The index of the action clicked this frame, if any.
    pub action_clicked: Option<usize>,
}

/// Material Design rich tooltip: an optional subhead, supporting text and
/// optional actions, on a raised surface.
///
/// ```rust
/// # egui::__run_test_ui(|ui| {
/// use egui_material3::RichTooltip;
///
/// let response = ui.button("Storage");
/// let tip = RichTooltip::new("Free up space by deleting old backups.")
///     .subhead("Storage almost full")
///     .action("Manage")
///     .show_for(&response);
/// if tip.action_clicked == Some(0) {
///     // open the storage settings
/// }
/// # });
/// ```
pub struct RichTooltip {
    subhead: Option<String>,
    text: String,
    actions: Vec<String>,
    position: TooltipPosition,
    max_width: f32,
    persistent: bool,
}

impl RichTooltip {
    /// A rich tooltip with supporting `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            subhead: None,
            text: text.into(),
            actions: Vec::new(),
            position: TooltipPosition::Auto,
            max_width: MAX_WIDTH,
            persistent: true,
        }
    }

    /// Add a subhead above the text.
    pub fn subhead(mut self, subhead: impl Into<String>) -> Self {
        self.subhead = Some(subhead.into());
        self
    }

    /// Add an action button. Actions are reported by index, in the order
    /// they were added.
    pub fn action(mut self, label: impl Into<String>) -> Self {
        self.actions.push(label.into());
        self
    }

    /// Set the position.
    pub fn position(mut self, position: TooltipPosition) -> Self {
        self.position = position;
        self
    }

    /// Set the maximum width (default 320).
    pub fn max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }

    /// Whether it stays open while the pointer is over it (default true).
    /// A tooltip with actions always does, so they can be clicked.
    pub fn persistent(mut self, persistent: bool) -> Self {
        self.persistent = persistent;
        self
    }

    /// Show the tooltip for `response` when it is hovered, after egui's
    /// tooltip delay.
    pub fn show_for(&self, response: &Response) -> RichTooltipResponse {
        self.show_for_with(response, |ui| self.text_label(ui)).0
    }

    /// Show the tooltip for `response` when it is hovered, after egui's
    /// tooltip delay, with custom content in place of the supporting text.
    /// The subhead and actions, the `SurfaceContainer` container, 16 dp
    /// padding, 320 dp maximum width and one-at-a-time behaviour stay.
    /// Text added in `add_contents` defaults to `OnSurfaceVariant`. The
    /// subhead and the text this tooltip was made with are its accessible
    /// name. Returns the tooltip's response and what `add_contents`
    /// returned, if it is showing.
    pub fn show_for_with<R>(
        &self,
        response: &Response,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> (RichTooltipResponse, Option<R>) {
        let open = Tooltip::should_show_tooltip(response, true)
            || (self.persistent && pointer_over_tooltip(response));
        let mut tooltip = Tooltip::for_widget(response);
        tooltip.popup = tooltip.popup.open(open);
        self.show_tooltip(tooltip, response.id, add_contents)
    }

    /// Show the tooltip at `target_rect` now, with no hover check or delay.
    pub fn show(&self, ui: &mut Ui, target_rect: Rect) -> RichTooltipResponse {
        let id = ui.next_auto_id().with("material_rich_tooltip");
        let tooltip = Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), id, target_rect);
        self.show_tooltip(tooltip, id, |ui| self.text_label(ui)).0
    }

    /// The supporting text as a wrapped `BodyMedium` label.
    fn text_label(&self, ui: &mut Ui) {
        let color = MaterialTheme::of(ui.ctx()).color(ColorRole::OnSurfaceVariant);
        let mut job = TypeRole::BodyMedium
            .style()
            .layout_job(ui.ctx(), self.text.clone(), color);
        job.wrap.max_width = ui.max_rect().width();
        ui.add(Label::new(job).wrap());
    }

    fn show_tooltip<R>(
        &self,
        tooltip: Tooltip<'_>,
        id: Id,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> (RichTooltipResponse, Option<R>) {
        let mut tooltip = place(tooltip, self.position)
            .gap(GAP)
            .width(self.max_width)
            .accessible_name(match &self.subhead {
                Some(subhead) => format!("{subhead}: {}", self.text),
                None => self.text.clone(),
            });
        tooltip.popup = tooltip.popup.frame(Frame::NONE);
        let ctx = tooltip.popup.ctx().clone();
        let key = tooltip.popup.get_id();
        let anchor = tooltip.popup.get_anchor_rect();
        let mut scale = 1.0;
        let shown = tooltip.show(|ui| {
            let (opacity, entering) = tooltip_enter(ui.ctx(), key);
            scale = entering;
            ui.multiply_opacity(opacity);
            self.content(ui, id, add_contents)
        });
        tooltip_after(
            &ctx,
            key,
            anchor,
            shown.as_ref().map(|inner| (&inner.response, scale)),
        );
        match shown {
            Some(inner) => {
                let (action_clicked, value) = inner.inner;
                (
                    RichTooltipResponse {
                        shown: true,
                        action_clicked,
                    },
                    Some(value),
                )
            }
            None => (RichTooltipResponse::default(), None),
        }
    }

    /// Paints one action button and returns whether it was clicked.
    fn action_button(ui: &mut Ui, id: Id, label: &str, color: egui::Color32) -> bool {
        let galley = ui
            .painter()
            .layout_job(
                TypeRole::LabelLarge
                    .style()
                    .layout_job(ui.ctx(), label.to_owned(), color),
            );
        let size = Vec2::new(
            galley.size().x + 2.0 * ACTION_PADDING,
            ACTION_LABEL_MIN_HEIGHT,
        );
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let response = ui.interact(rect, id, Sense::click());
        crate::a11y::button(&response, true, label);
        let radius = CornerRadius::same((ACTION_LABEL_MIN_HEIGHT / 2.0) as u8);
        paint_state_layer_with_ripple(
            ui.painter(),
            &response,
            rect,
            radius,
            color,
            InteractionState::from_response(&response),
        );
        paint_focus_ring_if_focused(ui.painter(), &response, radius);
        ui.painter()
            .galley(rect.center() - galley.size() / 2.0, galley, color);
        response.clicked()
    }

    fn content<R>(
        &self,
        ui: &mut Ui,
        id: Id,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> (Option<usize>, R) {
        let ctx = ui.ctx().clone();
        let theme = MaterialTheme::of(&ctx);
        let content_color = theme.color(ColorRole::OnSurfaceVariant);
        let action_color = theme.color(ColorRole::Primary);
        // The container goes under the content, sized once the content is laid out.
        let container = ui.painter().add(egui::Shape::Noop);
        let has_extras = self.subhead.is_some() || !self.actions.is_empty();
        let text_max = (self.max_width - 2.0 * RICH_HORIZONTAL_PADDING).max(1.0);

        let inner = Frame::NONE
            .inner_margin(Margin::symmetric(margin_i8(RICH_HORIZONTAL_PADDING), 0))
            .show(ui, |ui| {
                ui.set_max_width(text_max);
                ui.set_min_width((MIN_WIDTH - 2.0 * RICH_HORIZONTAL_PADDING).max(0.0));
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                let wrapped = |role: TypeRole, text: &str| {
                    let mut job = role
                        .style()
                        .layout_job(&ctx, text.to_owned(), content_color);
                    job.wrap.max_width = text_max;
                    Label::new(job).wrap()
                };
                if let Some(subhead) = &self.subhead {
                    ui.add_space(HEIGHT_TO_SUBHEAD_FIRST_LINE - BASELINE_FROM_TOP);
                    ui.add(wrapped(TypeRole::TitleSmall, subhead));
                }
                let (top, bottom) = if has_extras {
                    (
                        HEIGHT_FROM_SUBHEAD_TO_TEXT_FIRST_LINE - BASELINE_FROM_TOP,
                        TEXT_BOTTOM_PADDING,
                    )
                } else {
                    (PLAIN_PADDING.y, PLAIN_PADDING.y)
                };
                ui.add_space(top);
                let value = ui
                    .scope(|ui| {
                        ui.set_max_width(text_max);
                        ui.visuals_mut().override_text_color = Some(content_color);
                        add_contents(ui)
                    })
                    .inner;
                ui.add_space(bottom);
                let mut clicked = None;
                if !self.actions.is_empty() {
                    ui.horizontal(|ui| {
                        for (index, label) in self.actions.iter().enumerate() {
                            let action_id = id.with(("rich_tooltip_action", index));
                            if Self::action_button(ui, action_id, label, action_color) {
                                clicked = Some(index);
                            }
                        }
                    });
                    ui.add_space(ACTION_LABEL_BOTTOM_PADDING);
                }
                (clicked, value)
            });

        let rect = inner.response.rect;
        let corner_radius = Shape::MEDIUM.corner_radius(rect, theme.layout_direction);
        let mut shapes: Vec<egui::Shape> = Elevation::Level2
            .shadows(theme.color(ColorRole::Shadow))
            .into_iter()
            .filter(|shadow| shadow.color != egui::Color32::TRANSPARENT)
            .map(|shadow| shadow.as_shape(rect, corner_radius).into())
            .collect();
        shapes.push(egui::Shape::rect_filled(
            rect,
            corner_radius,
            theme.color(ColorRole::SurfaceContainer),
        ));
        ui.painter().set(container, egui::Shape::Vec(shapes));
        inner.inner
    }
}

/// Convenience function to show a tooltip on hover
///
/// This function shows a tooltip when the user hovers over the target
/// element, after egui's tooltip delay.
///
/// # Example
/// ```rust
/// # egui::__run_test_ui(|ui| {
/// use egui_material3::{MaterialButton, show_tooltip_on_hover, TooltipPosition};
///
/// let response = ui.add(MaterialButton::filled("Hover me"));
/// show_tooltip_on_hover(ui, &response, "Tooltip text", TooltipPosition::Top);
/// # });
/// ```
pub fn show_tooltip_on_hover(
    _ui: &mut Ui,
    target_response: &Response,
    text: impl Into<String>,
    position: TooltipPosition,
) {
    // Whether it is showing is of no use to a fire-and-forget helper.
    MaterialTooltip::new(text)
        .position(position)
        .show_for(target_response);
}

/// Convenience function to show a tooltip with custom styling on hover
pub fn show_tooltip_on_hover_custom(
    _ui: &mut Ui,
    target_response: &Response,
    tooltip: MaterialTooltip,
) {
    // Whether it is showing is of no use to a fire-and-forget helper.
    tooltip.show_for(target_response);
}

/// Add a tooltip to any widget (builder pattern style)
///
/// The tooltip shows when the pointer is over anything `add_contents` adds.
///
/// # Example
/// ```rust
/// # egui::__run_test_ui(|ui| {
/// use egui_material3::{MaterialButton, with_tooltip, TooltipPosition};
///
/// let response = with_tooltip(ui, "Tooltip text", TooltipPosition::Top, |ui| {
///     ui.add(MaterialButton::filled("Button with tooltip"))
/// });
/// # });
/// ```
pub fn with_tooltip<R>(
    ui: &mut Ui,
    text: impl Into<String>,
    position: TooltipPosition,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let inner = ui.scope(add_contents);
    // Whether it is showing is of no use here; the caller gets its own result.
    MaterialTooltip::new(text)
        .position(position)
        .show_for(&inner.response);
    inner.inner
}

/// Create a tooltip component
pub fn tooltip(text: impl Into<String>) -> MaterialTooltip {
    MaterialTooltip::new(text)
}
