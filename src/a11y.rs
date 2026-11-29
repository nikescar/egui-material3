//! Accessibility helpers: what every interactive widget tells AccessKit.
//!
//! A widget that paints its own text and shapes is an unlabeled node to
//! screen readers and UI-test tools unless it reports a role, a label and
//! its state. Components call [`describe`] (or one of the shorthands) right
//! after allocating their response, and allocate with [`sense`] so a
//! disabled widget neither takes focus nor reports `clicked()`.

use egui::{Context, FocusDirection, Id, LayerId, Response, Role, Sense, WidgetInfo};

/// `sense` when enabled; hover only when disabled, so the widget cannot be
/// clicked, focused or dragged.
pub fn sense(enabled: bool, sense: Sense) -> Sense {
    if enabled {
        sense
    } else {
        Sense::hover()
    }
}

/// Reports `role`, `label`, enabled state and, for toggles and selectable
/// items, `selected` (shown as checked/pressed/selected by the platform).
pub fn describe(
    response: &Response,
    role: Role,
    enabled: bool,
    label: &str,
    selected: Option<bool>,
) {
    let label = label.to_owned();
    response.widget_info(move || {
        let mut info = WidgetInfo::labeled(role, enabled, label.clone());
        info.selected = selected;
        info
    });
}

/// A push button.
pub fn button(response: &Response, enabled: bool, label: &str) {
    describe(response, Role::Button, enabled, label, None);
}

/// A two-state control (checkbox, switch, toggle button, filter chip,
/// radio button, tab).
pub fn toggle(response: &Response, role: Role, enabled: bool, label: &str, selected: bool) {
    describe(response, role, enabled, label, Some(selected));
}

/// A slider at `value`.
pub fn slider(response: &Response, enabled: bool, label: &str, value: f64) {
    let label = label.to_owned();
    response.widget_info(move || WidgetInfo::slider(enabled, value, label.clone()));
}

/// The first enabled, focusable widget on `layer` in the frame that is
/// being built (`this_frame`) or the last one: the first stop Tab would
/// reach on a freshly opened surface.
pub(crate) fn first_focusable(ctx: &Context, layer: LayerId, this_frame: bool) -> Option<Id> {
    ctx.viewport(|viewport| {
        let pass = if this_frame {
            &viewport.this_pass
        } else {
            &viewport.prev_pass
        };
        pass.widgets
            .get_layer(layer)
            .find(|w| w.enabled && w.sense.is_focusable())
            .map(|w| w.id)
    })
}

/// The layer widget `id` was on in this frame or the last.
pub(crate) fn widget_layer(ctx: &Context, id: Id) -> Option<LayerId> {
    ctx.read_response(id).map(|r| r.layer_id)
}

/// Where [`move_focus_from`] keeps its request until the next frame.
fn focus_move_key() -> Id {
    Id::unique("egui_material3_focus_move")
}

/// Moves keyboard focus from `from` in `direction` at the start of the next
/// frame, as Tab ([`FocusDirection::Next`]) or Shift+Tab
/// ([`FocusDirection::Previous`]) pressed on `from` would: focus goes to
/// `from` now, and egui's own Tab order takes it on from there when `from`
/// is laid out again. Used when a popup closes on Tab and focus must land
/// on the control after (or before) the one that opened it.
pub(crate) fn move_focus_from(ctx: &Context, from: Id, direction: FocusDirection) {
    ctx.add_plugin(FocusMove);
    ctx.memory_mut(|m| m.request_focus(from));
    ctx.data_mut(|d| d.insert_temp(focus_move_key(), (from, direction)));
}

/// Applies a [`move_focus_from`] request when the next frame begins, before
/// any widget is laid out, so the move follows egui's Tab order.
struct FocusMove;

impl egui::Plugin for FocusMove {
    fn debug_name(&self) -> &'static str {
        "egui_material3::FocusMove"
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        let Some((from, direction)) = ctx.data_mut(|d| {
            let request = d.get_temp::<(Id, FocusDirection)>(focus_move_key());
            d.remove::<(Id, FocusDirection)>(focus_move_key());
            request
        }) else {
            return;
        };
        ctx.memory_mut(|m| {
            if m.focused() == Some(from) {
                m.move_focus(direction);
            }
        });
    }
}
