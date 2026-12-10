// ============================================================================
// Module:       navigation
// Description:  Items, badges, icons, keyboard roving and the modal scrim
//               shared by the navigation bar, rail, drawer and tabs.
//
// Dependencies: egui; crate::tokens, crate::a11y, crate::material_symbol
// ============================================================================

//! What the four navigation components share: the [`NavigationItem`] that
//! the bar and rail are built from, [`NavigationBadge`], and the crate's
//! helpers for icons, badges, arrow-key roving between items, the AccessKit
//! selected state, and the modal scrim.
//!
//! Values from the Jetpack Compose material3 token files
//! (`androidx.compose.material3.tokens`, `androidx-main`): `BadgeTokens`,
//! `ScrimTokens`, and the badge offsets in `Badge.kt`.

use egui::epaint::text::VariationCoords;
use egui::text::{LayoutJob, TextFormat};
use egui::{
    Align2, Area, Color32, Context, CornerRadius, EventFilter, FocusDirection, FontId, Id, Key,
    Modifiers, Order, Painter, Pos2, Rect, Response, Role, Sense, Ui, Vec2,
};

use crate::icon::{Icon, SymbolOptions};
use crate::tokens::{ColorRole, TypeRole};
use crate::MaterialTheme;

/// `ScrimTokens.ContainerOpacity`: the scrim is the `scrim` role at 32 %.
pub const SCRIM_OPACITY: f32 = 0.32;

/// `BadgeTokens.Size`: the small (dot) badge diameter.
pub const BADGE_SMALL_SIZE: f32 = 6.0;
/// `BadgeTokens.LargeSize`: the large (text) badge height and minimum width.
pub const BADGE_LARGE_SIZE: f32 = 16.0;
/// `Badge.kt` `BadgeWithContentHorizontalPadding`: text inset in a large badge.
const BADGE_LARGE_PADDING: f32 = 4.0;
/// `Badge.kt` `BadgeWithContentHorizontalOffset`: a large badge starts this far
/// before the anchor's end edge.
const BADGE_LARGE_HORIZONTAL_OFFSET: f32 = 12.0;
/// `Badge.kt` `BadgeWithContentVerticalOffset`: a large badge overlaps the
/// anchor's top by this much.
const BADGE_LARGE_VERTICAL_OFFSET: f32 = 14.0;
/// `Badge.kt` `BadgeOffset`: a small badge's offset from the anchor's top end.
const BADGE_SMALL_OFFSET: f32 = 6.0;

/// A badge on a navigation item or tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NavigationBadge {
    /// A 6 dp dot (`BadgeTokens.Size`), for "something new".
    Small,
    /// A 16 dp pill with a short label (`BadgeTokens.LargeSize`), such as a
    /// count. Keep it to about four characters.
    Large(String),
}

/// One destination in a [`crate::NavigationBar`] or [`crate::NavigationRail`].
#[derive(Clone, Debug, PartialEq)]
pub struct NavigationItem {
    pub(crate) icon: Icon,
    pub(crate) selected_icon: Option<Icon>,
    pub(crate) label: String,
    pub(crate) enabled: bool,
    pub(crate) badge: Option<NavigationBadge>,
}

impl NavigationItem {
    /// A destination with a Material Symbols icon name (such as `"home"`),
    /// a literal glyph, or any [`Icon`] (an app-font [`Icon::glyph`], an
    /// SVG, a texture), and a label.
    pub fn new(icon: impl Into<Icon>, label: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            selected_icon: None,
            label: label.into(),
            enabled: true,
            badge: None,
        }
    }

    /// A different icon while selected. Without one, the icon is drawn
    /// filled (the Material Symbols `FILL` axis at 1) when selected.
    pub fn selected_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.selected_icon = Some(icon.into());
        self
    }

    /// Whether the destination can be chosen. A disabled item is drawn at
    /// 38 % and is skipped by the keyboard.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// A badge on the icon.
    pub fn badge(mut self, badge: NavigationBadge) -> Self {
        self.badge = Some(badge);
        self
    }

    /// The label.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// The icon and whether to fill it, for the selected or unselected state.
    pub(crate) fn icon_for(&self, selected: bool) -> (&Icon, bool) {
        match (&self.selected_icon, selected) {
            (Some(icon), true) => (icon, false),
            (None, true) => (&self.icon, true),
            (Some(_) | None, false) => (&self.icon, false),
        }
    }
}

/// The text to draw for an icon: the Material Symbols glyph for a known
/// name, otherwise the string itself (an emoji or a glyph passed directly).
pub(crate) fn icon_text(icon: &str) -> String {
    crate::material_symbol::get_material_symbol(icon)
        .map(String::from)
        .unwrap_or_else(|| icon.to_owned())
}

/// Paints `icon` centred at `center`, `size` points tall. `filled` sets the
/// Material Symbols `FILL` variation axis to 1 (the selected style); fonts
/// without that axis ignore it.
pub(crate) fn paint_icon(
    painter: &Painter,
    center: Pos2,
    icon: &str,
    size: f32,
    color: Color32,
    filled: bool,
) -> Rect {
    let mut format = TextFormat {
        font_id: FontId::proportional(size),
        color,
        ..Default::default()
    };
    if filled {
        format.coords = VariationCoords::new([(b"FILL", 1.0)]);
    }
    let job = LayoutJob::single_section(icon_text(icon), format);
    let galley = painter.layout_job(job);
    let rect = Align2::CENTER_CENTER.anchor_size(center, galley.size());
    painter.galley(rect.min, galley, color);
    Rect::from_center_size(center, Vec2::splat(size))
}

/// Paints any [`Icon`] centred at `center` in a `size` square: a symbol
/// string as [`paint_icon`] does (names, codepoints and emoji), anything
/// else through [`crate::icon::paint_icon`]. `filled` selects the filled
/// face of a Material Symbol.
pub(crate) fn paint_item_icon(
    painter: &Painter,
    center: Pos2,
    icon: &Icon,
    size: f32,
    color: Color32,
    filled: bool,
) -> Rect {
    match icon {
        Icon::Symbol(name) => paint_icon(painter, center, name, size, color, filled),
        Icon::Svg(_) | Icon::Texture(_) | Icon::Glyph { .. } => {
            let rect = Rect::from_center_size(center, Vec2::splat(size));
            let options = SymbolOptions {
                filled,
                ..SymbolOptions::default()
            };
            crate::icon::paint_icon(painter, rect, icon, &options, color);
            rect
        }
    }
}

/// Lays out `text` in `role`.
pub(crate) fn text_galley(
    painter: &Painter,
    role: TypeRole,
    text: &str,
    color: Color32,
) -> std::sync::Arc<egui::Galley> {
    let job = role.style().layout_job(painter.ctx(), text, color);
    painter.layout_job(job)
}

/// Paints `badge` on the top-end corner of `anchor` (normally the 24 dp
/// icon), placed as Compose's `BadgedBox` does. `end_is_right` is false in
/// right-to-left layouts.
pub(crate) fn paint_badge(
    painter: &Painter,
    theme: &MaterialTheme,
    anchor: Rect,
    badge: &NavigationBadge,
    end_is_right: bool,
) -> Rect {
    // BadgeTokens.Color / LargeColor: error; LargeLabelTextColor: onError.
    let container = theme.color(ColorRole::Error);
    match badge {
        NavigationBadge::Small => {
            let x = if end_is_right {
                anchor.max.x - BADGE_SMALL_OFFSET
            } else {
                anchor.min.x + BADGE_SMALL_OFFSET - BADGE_SMALL_SIZE
            };
            let rect = Rect::from_min_size(
                Pos2::new(x, anchor.min.y - BADGE_SMALL_SIZE + BADGE_SMALL_OFFSET),
                Vec2::splat(BADGE_SMALL_SIZE),
            );
            painter.rect_filled(rect, CornerRadius::same(3), container);
            rect
        }
        NavigationBadge::Large(text) => {
            let galley = text_galley(
                painter,
                TypeRole::LabelSmall,
                text,
                theme.color(ColorRole::OnError),
            );
            let width = (galley.size().x + BADGE_LARGE_PADDING * 2.0).max(BADGE_LARGE_SIZE);
            let x = if end_is_right {
                anchor.max.x - BADGE_LARGE_HORIZONTAL_OFFSET
            } else {
                anchor.min.x + BADGE_LARGE_HORIZONTAL_OFFSET - width
            };
            let rect = Rect::from_min_size(
                Pos2::new(
                    x,
                    anchor.min.y - BADGE_LARGE_SIZE + BADGE_LARGE_VERTICAL_OFFSET,
                ),
                Vec2::new(width, BADGE_LARGE_SIZE),
            );
            painter.rect_filled(rect, CornerRadius::same(8), container);
            let text_pos = Align2::CENTER_CENTER
                .anchor_size(rect.center(), galley.size())
                .min;
            painter.galley(text_pos, galley, theme.color(ColorRole::OnError));
            rect
        }
    }
}

/// Reports a navigation item to AccessKit: role `Tab` (what Compose gives
/// navigation bar, rail and drawer items and tabs), its label, enabled
/// state, and `selected`.
pub(crate) fn describe_item(response: &Response, enabled: bool, label: &str, selected: bool) {
    crate::a11y::describe(response, Role::Tab, enabled, label, Some(selected));
    response.ctx.accesskit_node_builder(response.id, |node| {
        node.set_selected(selected);
    });
}

/// Which arrow keys move between a group's items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RoveAxis {
    /// Left and Right (mirrored in right-to-left layouts).
    Horizontal,
    /// Up and Down.
    Vertical,
}

/// The one Tab stop of a group of items (roving tabindex), given in order
/// with their enabled state: the item that has keyboard focus, else
/// `preferred` (usually the selected item) when it is enabled, else the
/// first enabled item. The other items are reached with the arrow keys
/// ([`rove_focus`]).
pub(crate) fn tab_stop(
    ctx: &Context,
    items: &[(Id, bool)],
    preferred: Option<usize>,
) -> Option<usize> {
    let enabled = |index: usize| items.get(index).is_some_and(|(_, enabled)| *enabled);
    items
        .iter()
        .position(|(id, enabled)| *enabled && ctx.memory(|m| m.has_focus(*id)))
        .or(preferred.filter(|&index| enabled(index)))
        .or_else(|| items.iter().position(|(_, enabled)| *enabled))
}

/// `sense` for one item of a roving group: focusable only when the item is
/// the group's Tab stop ([`tab_stop`]), so Tab enters and leaves the group
/// in one step.
pub(crate) fn roving_sense(sense: Sense, is_tab_stop: bool) -> Sense {
    if is_tab_stop {
        sense
    } else {
        sense.difference(Sense::FOCUSABLE)
    }
}

/// Arrow-key roving within one group of items, given in order with their
/// enabled state: while an item has keyboard focus, the arrows of `axis`
/// move focus to the next or previous enabled item (wrapping), and Home and
/// End to the first and last. Returns the index focus moved to.
pub(crate) fn rove_focus(
    ui: &Ui,
    items: &[(Id, bool)],
    axis: RoveAxis,
    right_to_left: bool,
) -> Option<usize> {
    let focused = items
        .iter()
        .position(|(id, _)| ui.memory(|m| m.has_focus(*id)))?;
    let (focused_id, _) = items.get(focused)?;
    // Keep egui's own arrow-key focus navigation out of the group.
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            *focused_id,
            EventFilter {
                horizontal_arrows: axis == RoveAxis::Horizontal,
                vertical_arrows: axis == RoveAxis::Vertical,
                ..Default::default()
            },
        );
    });
    let (next_key, previous_key) = match (axis, right_to_left) {
        (RoveAxis::Horizontal, false) => (Key::ArrowRight, Key::ArrowLeft),
        (RoveAxis::Horizontal, true) => (Key::ArrowLeft, Key::ArrowRight),
        (RoveAxis::Vertical, false | true) => (Key::ArrowDown, Key::ArrowUp),
    };
    let pressed = |key| ui.ctx().input_mut(|i| i.consume_key(Modifiers::NONE, key));
    let enabled = |index: &usize| items.get(*index).is_some_and(|(_, enabled)| *enabled);
    let count = items.len();
    let target = if pressed(next_key) {
        (1..count)
            .map(|step| (focused + step) % count)
            .find(|index| enabled(index))
    } else if pressed(previous_key) {
        (1..count)
            .map(|step| (focused + count - step) % count)
            .find(|index| enabled(index))
    } else if pressed(Key::Home) {
        (0..count).find(|index| enabled(index))
    } else if pressed(Key::End) {
        (0..count).rev().find(|index| enabled(index))
    } else {
        None
    }?;
    let (target_id, _) = items.get(target)?;
    ui.memory_mut(|m| m.request_focus(*target_id));
    Some(target)
}

/// Arrow-key roving within a grid of items laid out in reading order,
/// `columns` to a row, given with their enabled state: while an item has
/// keyboard focus, Left and Right (mirrored in right-to-left layouts) move
/// to the previous or next enabled item, Up and Down to the enabled item a
/// row before or after, and Home and End to the first and last. Focus does
/// not wrap. Returns the index focus moved to.
pub(crate) fn rove_grid(
    ui: &Ui,
    items: &[(Id, bool)],
    columns: usize,
    right_to_left: bool,
) -> Option<usize> {
    let focused = items
        .iter()
        .position(|(id, _)| ui.memory(|m| m.has_focus(*id)))?;
    let (focused_id, _) = items.get(focused)?;
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            *focused_id,
            EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                ..Default::default()
            },
        );
    });
    let columns = columns.max(1);
    let (next_key, previous_key) = if right_to_left {
        (Key::ArrowLeft, Key::ArrowRight)
    } else {
        (Key::ArrowRight, Key::ArrowLeft)
    };
    let pressed = |key| ui.ctx().input_mut(|i| i.consume_key(Modifiers::NONE, key));
    let enabled = |index: &usize| items.get(*index).is_some_and(|(_, enabled)| *enabled);
    let count = items.len();
    // Steps `step` items at a time from the focused one, forwards or back,
    // to the first enabled item, stopping at the ends.
    let walk = |step: usize, forwards: bool| {
        (1..=count)
            .map_while(|n| {
                let distance = n.checked_mul(step)?;
                if forwards {
                    focused.checked_add(distance).filter(|&i| i < count)
                } else {
                    focused.checked_sub(distance)
                }
            })
            .find(|index| enabled(index))
    };
    let target = if pressed(next_key) {
        walk(1, true)
    } else if pressed(previous_key) {
        walk(1, false)
    } else if pressed(Key::ArrowDown) {
        walk(columns, true)
    } else if pressed(Key::ArrowUp) {
        walk(columns, false)
    } else if pressed(Key::Home) {
        (0..count).find(|index| enabled(index))
    } else if pressed(Key::End) {
        (0..count).rev().find(|index| enabled(index))
    } else {
        None
    }?;
    let (target_id, _) = items.get(target)?;
    ui.memory_mut(|m| m.request_focus(*target_id));
    Some(target)
}

/// What [`focus_group`] remembers between frames.
#[derive(Clone, Debug, Default)]
struct FocusGroupState {
    /// The group's focusable widgets, in Tab order.
    members: Vec<Id>,
    /// The member Tab enters the group on.
    stop: Option<Id>,
    /// Whether a member had keyboard focus at the end of the frame.
    had_focus: bool,
    /// Whether Tab or Shift+Tab was pressed during the frame.
    tab_pressed: bool,
}

/// Which way Tab was pressed this frame, if it was.
pub(crate) fn tab_pressed(ctx: &Context) -> Option<FocusDirection> {
    ctx.input(|i| {
        i.events.iter().find_map(|event| {
            if let egui::Event::Key {
                key: Key::Tab,
                pressed: true,
                modifiers,
                ..
            } = event
            {
                if modifiers.is_none() {
                    return Some(FocusDirection::Next);
                }
                if modifiers.shift_only() {
                    return Some(FocusDirection::Previous);
                }
            }
            None
        })
    })
}

/// Makes the focusable widgets `add_contents` lays out (on `ui`'s layer)
/// one Tab stop, for groups of widgets the crate does not draw itself,
/// such as a toolbar's items: Tab and Shift+Tab enter the group on the
/// member that last had focus (at first the first one) and leave it in one
/// step, and the arrows of `axis` (and Home/End) move between the members
/// in the order they appear on screen.
/// A text field among them keeps its arrow keys for the caret.
///
/// egui has no per-widget Tab index, so the members stay focusable: focus
/// that Tab moves onto the wrong member is moved to the group's stop, and
/// Tab pressed on a member moves focus past the group's last member (or,
/// with Shift, before its first).
pub(crate) fn focus_group<R>(
    ui: &mut Ui,
    id: Id,
    axis: RoveAxis,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let ctx = ui.ctx().clone();
    let key = id.with("egui_material3_focus_group");
    let last: FocusGroupState = ctx.data(|d| d.get_temp(key)).unwrap_or_default();
    let tab = tab_pressed(&ctx);

    // Leaving: park focus on the member at the end the Tab goes out of, so
    // egui's own Tab order moves on from there.
    if ctx
        .memory(|m| m.focused())
        .is_some_and(|f| last.members.contains(&f))
    {
        let edge = match tab {
            Some(FocusDirection::Next) => last.members.last(),
            Some(FocusDirection::Previous) => last.members.first(),
            Some(
                FocusDirection::Up
                | FocusDirection::Right
                | FocusDirection::Down
                | FocusDirection::Left
                | FocusDirection::None,
            )
            | None => None,
        };
        if let Some(&edge) = edge {
            ctx.memory_mut(|m| m.request_focus(edge));
        }
    }

    let layer = ui.layer_id();
    let before = ctx.viewport(|v| v.this_pass.widgets.get_layer(layer).count());
    let inner = add_contents(ui);
    let members: Vec<(Id, Rect)> = ctx.viewport(|v| {
        v.this_pass
            .widgets
            .get_layer(layer)
            .skip(before)
            .filter(|w| w.enabled && w.sense.is_focusable())
            .map(|w| (w.id, w.rect))
            .collect()
    });
    let is_member = |id: &Id| members.iter().any(|(member, _)| member == id);
    let focused = ctx.memory(|m| m.focused()).filter(|f| is_member(f));
    let mut stop = last
        .stop
        .filter(|s| is_member(s))
        .or_else(|| members.first().map(|(member, _)| *member));
    if let Some(focused) = focused {
        let arrived_by_tab = !last.had_focus && (tab.is_some() || last.tab_pressed);
        if arrived_by_tab && stop != Some(focused) {
            if let Some(stop) = stop {
                ctx.memory_mut(|m| m.request_focus(stop));
            }
        } else if tab.is_none() {
            stop = Some(focused);
        }
        let is_text = ctx.viewport(|v| {
            v.this_pass.widgets.info(focused).is_some_and(|info| {
                [Role::TextInput, Role::MultilineTextInput].contains(&info.role)
            })
        });
        if !is_text {
            // Rove in screen order, which the end-aligned items of a
            // toolbar do not share with their Tab order.
            let mut on_screen = members.clone();
            on_screen.sort_by(|(_, a), (_, b)| match axis {
                RoveAxis::Horizontal => a.center().x.total_cmp(&b.center().x),
                RoveAxis::Vertical => a.center().y.total_cmp(&b.center().y),
            });
            let items: Vec<(Id, bool)> = on_screen.iter().map(|(id, _)| (*id, true)).collect();
            if let Some(index) = rove_focus(ui, &items, axis, false) {
                stop = items.get(index).map(|(member, _)| *member);
            }
        }
    }
    let state = FocusGroupState {
        members: members.into_iter().map(|(member, _)| member).collect(),
        stop,
        had_focus: focused.is_some(),
        tab_pressed: tab.is_some(),
    };
    ctx.data_mut(|d| d.insert_temp(key, state));
    inner
}

/// The modal scrim colour at `fraction` of its full strength (for fades).
pub(crate) fn scrim_color(theme: &MaterialTheme, fraction: f32) -> Color32 {
    theme
        .color(ColorRole::Scrim)
        .gamma_multiply(SCRIM_OPACITY * fraction.clamp(0.0, 1.0))
}

/// Shows a scrim over the whole content rect, above panels and windows
/// (`Order::Foreground`), so it dims the page and takes the clicks meant for
/// it. Show the modal surface afterwards, in a foreground area moved to the
/// top. Returns the scrim's response (clicked when the page was clicked).
pub(crate) fn modal_scrim(ctx: &Context, id: Id, color: Color32) -> Response {
    let screen = ctx.content_rect();
    Area::new(id)
        .order(Order::Foreground)
        .fade_in(false)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let response = ui.allocate_response(screen.size(), Sense::click());
            ui.painter().rect_filled(screen, CornerRadius::ZERO, color);
            response
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_item_without_selected_icon_is_filled() {
        let item = NavigationItem::new("home", "Home");
        let home = Icon::from("home");
        assert_eq!(item.icon_for(true), (&home, true), "selected: filled");
        assert_eq!(item.icon_for(false), (&home, false), "unselected: outline");
        let item = item.selected_icon("house");
        assert_eq!(
            item.icon_for(true),
            (&Icon::from("house"), false),
            "a selected icon replaces the fill"
        );
    }

    #[test]
    fn unknown_icon_names_draw_as_given() {
        assert_eq!(icon_text("🏠"), "🏠", "a literal glyph passes through");
        assert_ne!(icon_text("home"), "home", "a symbol name maps to its glyph");
    }

    #[test]
    fn scrim_is_32_percent() {
        let theme = MaterialTheme::baseline(false);
        let scrim = scrim_color(&theme, 1.0);
        let expected = theme
            .color(ColorRole::Scrim)
            .gamma_multiply(SCRIM_OPACITY)
            .a();
        assert_eq!(scrim.a(), expected, "ScrimTokens.ContainerOpacity");
        assert_eq!(expected, 82, "0.32 of an opaque scrim");
    }
}
