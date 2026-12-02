//! Material Design 3 menus.
//!
//! A menu shows a list of choices on a temporary surface, anchored to the
//! control that opened it (or to the pointer, for a context menu).
//!
//! # Tokens
//!
//! The default ([`MenuVariant::Baseline`]) follows Compose's `MenuTokens.kt`
//! (`ContainerColor` = `SurfaceContainer`, `ContainerShape` =
//! `CornerExtraSmall`, `ContainerElevation` = `Level2`) and `Menu.kt`
//! (item height `MenuListItemContainerHeight` 48 dp, label `labelLarge`,
//! `DropdownMenuItemHorizontalPadding` 12 dp, `DropdownMenuVerticalPadding`
//! 8 dp, width between `DropdownMenuItemDefaultMinWidth` 112 dp and
//! `DropdownMenuItemDefaultMaxWidth` 280 dp, `MenuVerticalMargin` 48 dp and
//! `MenuHorizontalMargin` 8 dp from the window edges, icons
//! `ListTokens.ItemLeadingIconSize` 24 dp).
//!
//! The M3 Expressive styles ([`MenuVariant::Standard`] and
//! [`MenuVariant::Vibrant`], optionally [`MaterialMenu::segmented`]) follow
//! `StandardMenuTokens.kt`, `VibrantMenuTokens.kt` and
//! `SegmentedMenuTokens.kt`: `CornerLarge` container, `GroupPadding` 4 dp,
//! `Item` height 44 dp, `ItemLeadingSpace` 16 dp, `ItemBetweenSpace` 12 dp,
//! `ItemTopSpace`/`ItemBottomSpace` 8 dp, label `BodyLarge`, supporting
//! text `BodyMedium`, trailing text `LabelSmall`, icons 20 dp, item shape
//! `CornerExtraSmall`, selected item `CornerMedium` in
//! `ItemSelectedContainerColor`, and for segmented menus groups in
//! `CornerSmall` separated by `SegmentedGap` 2 dp.
//!
//! # Behaviour
//!
//! - The menu is as wide as its content needs, within 112–280 dp, and
//!   flips above or to the other side of its anchor when it would not fit.
//! - Items can carry a leading icon, supporting text, trailing text (a
//!   shortcut), a trailing icon, a check mark ([`MenuItem::checked`],
//!   [`MenuItem::toggles`]) or a radio mark ([`MenuItem::radio`]), and a
//!   cascading submenu ([`MenuItem::submenu`]) that opens on hover (after a
//!   short hover-intent delay), on click, or with the Right arrow.
//! - [`MaterialMenu::divider`] and [`MaterialMenu::group`] split items into
//!   groups.
//! - Keyboard: Up/Down (and Home/End) move the highlight, Enter or Space
//!   activates, Right opens a submenu, Left or Escape closes it, Escape on
//!   the top level closes the menu, and typing jumps to the first item
//!   starting with the typed text.
//! - Focus: a menu opened from the keyboard (or with
//!   [`FocusState::FirstItem`]) puts keyboard focus on its first item, or
//!   on the first focusable widget of custom content. However it closes
//!   (an item pick, Escape, an outside click), focus goes back to the
//!   widget that had it when the menu opened. Tab and Shift+Tab close the
//!   whole menu, submenus included, and move focus to the control after
//!   or before that widget, as in the WAI-ARIA menu pattern; they never
//!   step through the menu's items.
//! - Context menus open on a secondary click, and on the Menu key or
//!   Shift+F10 while their widget has focus;
//!   [`MaterialMenu::open_context_for`] and
//!   [`MaterialMenu::open_context_at`] open one from code.
//! - AccessKit sees a `Menu` of `MenuItem`, `MenuItemCheckBox` and
//!   `MenuItemRadio` nodes with their checked state; disabled items are
//!   reported disabled and cannot be clicked.
//! - Ids derive from the id you give the menu, never from its position.
//!
//! # Responses and custom content
//!
//! [`MaterialMenu::show`] and [`MaterialMenu::show_context`] return a
//! [`MenuResponse`] with the menu surface's response, each top-level item's
//! response and the item activated this frame, so an app can attach hover
//! text or read which item was picked without an `on_click` closure.
//!
//! [`MaterialMenu::show_with`] and [`MaterialMenu::show_context_with`]
//! show arbitrary UI on the menu surface instead of items: the same
//! container, anchoring, flipping, outside-click and Escape closing, with
//! the content's own widgets. As in egui's menus, a click on any clickable
//! widget in the content closes the menu by default
//! ([`MaterialMenu::close_behavior`] changes that), and content can close
//! it with `ui.close()`. [`MaterialMenu::content_item`] adds a Material
//! item row to the content, and [`MaterialMenu::submenu`] /
//! [`MaterialMenu::submenu_item`] a row opening a cascading submenu of
//! more custom content: it opens on hover, click or the Right arrow,
//! closes with Left or Escape, and a click on a leaf closes the whole
//! chain.

use std::sync::Arc;

use egui::{
    self, Align2, Color32, Context, CornerRadius, Event, EventFilter, FocusDirection, Galley, Id,
    Key, LayerId, Modifiers, PointerButton, PopupCloseBehavior, Pos2, Rect, Response, Role, Sense,
    Stroke, Ui, UiStackInfo, Vec2,
};

use crate::material_symbol::material_symbol_text;
use crate::material_theme::MaterialTheme;
use crate::paint::{paint_elevation, paint_focus_ring};
use crate::tokens::state::{DISABLED_CONTENT_OPACITY, FOCUS_OPACITY, PRESSED_OPACITY};
use crate::tokens::{
    ColorRole, CubicBezier, Elevation, InteractionState, LayoutDirection, TypeRole,
};
use crate::transition;
use std::time::Duration;

/// `DropdownMenuItemDefaultMinWidth`: 112 dp.
pub const MENU_MIN_WIDTH: f32 = 112.0;
/// `DropdownMenuItemDefaultMaxWidth`: 280 dp.
pub const MENU_MAX_WIDTH: f32 = 280.0;
/// `MenuListItemContainerHeight`: 48 dp, a baseline menu item.
pub const MENU_ITEM_HEIGHT: f32 = 48.0;
/// `SegmentedMenuTokens.Item`: 44 dp, an Expressive menu item.
pub const EXPRESSIVE_MENU_ITEM_HEIGHT: f32 = 44.0;
/// `MenuVerticalMargin`: 48 dp kept free above and below a menu.
const MENU_VERTICAL_MARGIN: f32 = 48.0;
/// `MenuHorizontalMargin`: 8 dp kept free beside a menu.
const MENU_HORIZONTAL_MARGIN: f32 = 8.0;
/// `DropdownMenuItemHorizontalPadding`: 12 dp inside an item and between
/// its icons and its label.
const ITEM_HORIZONTAL_PADDING: f32 = 12.0;
/// `DropdownMenuGroupDefaultMinHeight`: 32 dp, a group label row.
const GROUP_LABEL_HEIGHT: f32 = 32.0;
/// `SegmentedMenuTokens.ItemTopSpace` / `ItemBottomSpace`: 8 dp around an
/// item's text when it has supporting text.
const ITEM_VERTICAL_SPACE: f32 = 8.0;
/// `SegmentedMenuTokens.GroupPadding`: 4 dp around Expressive items.
const GROUP_PADDING: f32 = 4.0;
/// `SegmentedMenuTokens.SegmentedGap`: 2 dp between segmented groups.
const SEGMENTED_GAP: f32 = 2.0;
/// `DividerTokens.Thickness`.
const DIVIDER_THICKNESS: f32 = 1.0;
/// Space above and below a divider (`DropdownMenuVerticalPadding`).
const DIVIDER_SPACE: f32 = 8.0;
/// How long the pointer rests on an item before its submenu opens (or
/// another item's open submenu closes). Not a Compose token: a hover-intent
/// delay, so a submenu does not flash open while the pointer crosses items.
const SUBMENU_HOVER_DELAY: f64 = 0.2;
/// `Menu.kt` `InTransitionDuration`: a menu scales in over 120 ms.
const IN_TRANSITION: Duration = Duration::from_millis(120);
/// `Menu.kt` `OutTransitionDuration`: a menu fades out over 75 ms.
const OUT_TRANSITION: Duration = Duration::from_millis(75);
/// `Menu.kt` `ClosedScaleTarget`: a menu grows from 0.8 to
/// `ExpandedScaleTarget` 1 as it opens.
const CLOSED_SCALE: f32 = 0.8;
/// `Menu.kt`: the opening fade is `tween(durationMillis = 30)`, the first
/// quarter of the 120 ms scale.
const FADE_IN: f32 = 30.0 / 120.0;

/// The enter transition of the menu surface (or submenu) in the layer of
/// Area `key`, at `surface`, opened from `anchor`, as `DropdownMenuContent`
/// in `Menu.kt` animates it: scale from 0.8 over 120 ms with
/// `LinearOutSlowInEasing` about Compose's `calculateTransformOrigin`,
/// opacity from 0 over the first 30 ms with the default
/// `FastOutSlowInEasing` of `tween`. Sets the layer's scale and returns
/// the opacity.
fn menu_enter(ctx: &Context, key: Id, anchor: Rect, surface: Rect) -> f32 {
    let t = transition::enter(ctx, key, IN_TRANSITION);
    let scale = CLOSED_SCALE + (1.0 - CLOSED_SCALE) * CubicBezier::LEGACY_DECELERATE.transform(t);
    transition::scale_layer(
        ctx,
        LayerId::new(egui::Order::Foreground, key),
        transition::transform_origin(anchor, surface),
        scale,
    );
    CubicBezier::LEGACY.transform((t / FADE_IN).min(1.0))
}

/// Fades out the menu rooted at `root` after it closed: the exit in
/// `Menu.kt` is `tween(OutTransitionDuration)` on the opacity (default
/// `FastOutSlowInEasing`), the scale holding at 1 until the end.
fn menu_exit(ctx: &Context, root: Id) {
    transition::paint_exit(ctx, root, OUT_TRANSITION, CubicBezier::LEGACY);
}

/// Corner position for menu positioning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    /// Top-left corner.
    TopLeft,
    /// Top-right corner.
    TopRight,
    /// Bottom-left corner.
    BottomLeft,
    /// Bottom-right corner.
    BottomRight,
}

/// Which item is highlighted when the menu opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusState {
    /// None: the first arrow key press highlights the first item.
    None,
    /// The menu itself; same as `None`.
    ListRoot,
    /// The first enabled item, ready for Enter.
    FirstItem,
}

/// Positioning mode for the menu. Kept for compatibility: every mode
/// places the menu in a foreground layer above the rest of the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Positioning {
    /// Positioned relative to the anchor.
    Absolute,
    /// Positioned relative to the window.
    Fixed,
    /// Positioned relative to the document.
    Document,
    /// A popover layer.
    Popover,
}

/// The colour and shape family of a menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuVariant {
    /// The baseline M3 menu (`MenuTokens`): `surfaceContainer`, 4 dp corners.
    #[default]
    Baseline,
    /// M3 Expressive standard menu (`StandardMenuTokens`):
    /// `surfaceContainerLow`, selected items in `tertiaryContainer`.
    Standard,
    /// M3 Expressive vibrant menu (`VibrantMenuTokens`): `tertiaryContainer`,
    /// selected items in `tertiary`.
    Vibrant,
}

impl MenuVariant {
    fn is_expressive(self) -> bool {
        match self {
            MenuVariant::Baseline => false,
            MenuVariant::Standard | MenuVariant::Vibrant => true,
        }
    }
}

/// The visual properties that menus have in common.
///
/// Properties that are `None` use the Material 3 defaults of the menu's
/// [`MenuVariant`].
///
/// # M3 Defaults (baseline)
/// - `background_color`: `surfaceContainer`
/// - `shadow_color`: `shadow`
/// - `elevation`: `3.0` (`Level2`)
/// - `padding`: `8.0` (vertical)
/// - `corner_radius`: `4.0`
/// - `min_width`: `112.0`
/// - `max_width`: `280.0`
#[derive(Clone, Debug, Default)]
pub struct MenuStyle {
    /// The menu's background fill color.
    pub background_color: Option<Color32>,
    /// The shadow color of the menu's surface.
    pub shadow_color: Option<Color32>,
    /// The surface tint color of the menu. M3 no longer tints surfaces;
    /// kept for compatibility and unused.
    pub surface_tint_color: Option<Color32>,
    /// The elevation of the menu in dp (rounded to the nearest M3 level).
    pub elevation: Option<f32>,
    /// The vertical padding inside the menu.
    pub padding: Option<f32>,
    /// The minimum width of the menu.
    pub min_width: Option<f32>,
    /// The maximum width of the menu.
    pub max_width: Option<f32>,
    /// The corner radius of the menu shape.
    pub corner_radius: Option<f32>,
}

impl MenuStyle {
    /// Returns a copy of this `MenuStyle` where `None` fields are
    /// filled in from `other`.
    pub fn merge(&self, other: &MenuStyle) -> MenuStyle {
        MenuStyle {
            background_color: self.background_color.or(other.background_color),
            shadow_color: self.shadow_color.or(other.shadow_color),
            surface_tint_color: self.surface_tint_color.or(other.surface_tint_color),
            elevation: self.elevation.or(other.elevation),
            padding: self.padding.or(other.padding),
            min_width: self.min_width.or(other.min_width),
            max_width: self.max_width.or(other.max_width),
            corner_radius: self.corner_radius.or(other.corner_radius),
        }
    }

    fn resolve(&self, theme: &MaterialTheme, variant: MenuVariant) -> ResolvedMenuStyle {
        let (container, corner, padding) = match variant {
            // MenuTokens.ContainerColor / ContainerShape; DropdownMenuVerticalPadding.
            MenuVariant::Baseline => (ColorRole::SurfaceContainer, 4.0, 8.0),
            // StandardMenuTokens.ContainerColor; SegmentedMenuTokens.ContainerShape
            // (CornerLarge) and GroupPadding.
            MenuVariant::Standard => (ColorRole::SurfaceContainerLow, 16.0, GROUP_PADDING),
            // VibrantMenuTokens.ContainerColor.
            MenuVariant::Vibrant => (ColorRole::TertiaryContainer, 16.0, GROUP_PADDING),
        };
        let min_width = self.min_width.unwrap_or(MENU_MIN_WIDTH).max(0.0);
        ResolvedMenuStyle {
            background_color: self
                .background_color
                .unwrap_or_else(|| theme.color(container)),
            shadow_color: self
                .shadow_color
                .unwrap_or_else(|| theme.color(ColorRole::Shadow)),
            elevation: elevation_level(self.elevation.unwrap_or(Elevation::Level2.dp())),
            padding: self.padding.unwrap_or(padding).max(0.0),
            min_width,
            max_width: self.max_width.unwrap_or(MENU_MAX_WIDTH).max(min_width),
            corner_radius: self.corner_radius.unwrap_or(corner).max(0.0),
        }
    }
}

/// The M3 elevation level nearest to `dp`.
fn elevation_level(dp: f32) -> Elevation {
    Elevation::ALL
        .into_iter()
        .min_by(|a, b| {
            (a.dp() - dp)
                .abs()
                .partial_cmp(&(b.dp() - dp).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or(Elevation::Level2)
}

/// Fully resolved menu style with no optional values.
struct ResolvedMenuStyle {
    background_color: Color32,
    shadow_color: Color32,
    elevation: Elevation,
    padding: f32,
    min_width: f32,
    max_width: f32,
    corner_radius: f32,
}

/// Theme data for menus created by `MaterialMenu`.
#[derive(Clone, Debug, Default)]
pub struct MenuThemeData {
    /// The `MenuStyle` for submenus.
    pub style: Option<MenuStyle>,
}

/// Theme data for menu bars.
#[derive(Clone, Debug, Default)]
pub struct MenuBarThemeData {
    /// The `MenuStyle` for the menu bar.
    pub style: Option<MenuStyle>,
}

/// Theme data for menu items. `None` fields use the M3 defaults of the
/// menu's [`MenuVariant`].
///
/// # M3 Defaults (baseline)
/// - `foreground_color`: `onSurface`
/// - `icon_color`: `onSurfaceVariant`
/// - `disabled_foreground_color`: `onSurface` at 38% opacity
/// - `disabled_icon_color`: `onSurface` at 38% opacity
/// - `hover_overlay_opacity`: `0.08`
/// - `pressed_overlay_opacity`: `0.10`
/// - `min_height`: `48.0`
/// - `icon_size`: `24.0`
/// - `padding_horizontal`: `12.0`
#[derive(Clone, Debug, Default)]
pub struct MenuButtonThemeData {
    /// Text/foreground color for enabled menu items.
    pub foreground_color: Option<Color32>,
    /// Icon color for enabled menu items.
    pub icon_color: Option<Color32>,
    /// Text/foreground color for disabled menu items.
    pub disabled_foreground_color: Option<Color32>,
    /// Icon color for disabled menu items.
    pub disabled_icon_color: Option<Color32>,
    /// Opacity of hover overlay (0.0 to 1.0).
    pub hover_overlay_opacity: Option<f32>,
    /// Opacity of pressed overlay (0.0 to 1.0).
    pub pressed_overlay_opacity: Option<f32>,
    /// Font for menu item text (the label type role's size by default).
    pub text_font: Option<egui::FontId>,
    /// Minimum height of a menu item.
    pub min_height: Option<f32>,
    /// Size of leading/trailing icons.
    pub icon_size: Option<f32>,
    /// Horizontal padding inside each menu item.
    pub padding_horizontal: Option<f32>,
}

impl MenuButtonThemeData {
    fn resolve(&self, theme: &MaterialTheme, variant: MenuVariant) -> ResolvedItemTheme {
        let on_surface = theme.color(ColorRole::OnSurface);
        // StandardMenuTokens / VibrantMenuTokens Item*Color; Menu.kt colours.
        let (label, icon, supporting, selected_container, selected_content) = match variant {
            MenuVariant::Baseline => (
                ColorRole::OnSurface,
                ColorRole::OnSurfaceVariant,
                ColorRole::OnSurfaceVariant,
                ColorRole::SecondaryContainer,
                ColorRole::OnSecondaryContainer,
            ),
            MenuVariant::Standard => (
                ColorRole::OnSurface,
                ColorRole::OnSurfaceVariant,
                ColorRole::OnSurfaceVariant,
                ColorRole::TertiaryContainer,
                ColorRole::OnTertiaryContainer,
            ),
            MenuVariant::Vibrant => (
                ColorRole::OnTertiaryContainer,
                ColorRole::OnTertiaryContainer,
                ColorRole::OnTertiaryContainer,
                ColorRole::Tertiary,
                ColorRole::OnTertiary,
            ),
        };
        let disabled = on_surface.gamma_multiply(DISABLED_CONTENT_OPACITY);
        let (label_role, default_height, default_icon) = if variant.is_expressive() {
            // SegmentedMenuTokens.ItemLabelTextFont, Item, ItemLeadingIconSize.
            (TypeRole::BodyLarge, EXPRESSIVE_MENU_ITEM_HEIGHT, 20.0)
        } else {
            // Menu.kt labelLarge; MenuListItemContainerHeight; ListTokens.ItemLeadingIconSize.
            (TypeRole::LabelLarge, MENU_ITEM_HEIGHT, 24.0)
        };
        ResolvedItemTheme {
            foreground_color: self.foreground_color.unwrap_or_else(|| theme.color(label)),
            icon_color: self.icon_color.unwrap_or_else(|| theme.color(icon)),
            supporting_color: theme.color(supporting),
            selected_container: theme.color(selected_container),
            selected_content: theme.color(selected_content),
            disabled_foreground_color: self.disabled_foreground_color.unwrap_or(disabled),
            disabled_icon_color: self.disabled_icon_color.unwrap_or(disabled),
            hover_overlay_opacity: self
                .hover_overlay_opacity
                .unwrap_or(crate::tokens::state::HOVER_OPACITY),
            pressed_overlay_opacity: self.pressed_overlay_opacity.unwrap_or(PRESSED_OPACITY),
            text_size: self.text_font.as_ref().map(|font| font.size),
            label_role,
            // Without a `min_height` of its own the item follows the theme's
            // density: 4 dp per step off the 48 dp (or 44 dp) item.
            min_height: self
                .min_height
                .unwrap_or_else(|| {
                    theme
                        .density
                        .shrink(default_height, crate::Density::MIN_CONTROL_HEIGHT)
                })
                .max(0.0),
            type_scale: theme.scale(),
            icon_size: self.icon_size.unwrap_or(default_icon).max(0.0),
            padding_horizontal: self
                .padding_horizontal
                .unwrap_or(ITEM_HORIZONTAL_PADDING)
                .max(0.0),
            expressive: variant.is_expressive(),
        }
    }
}

/// Fully resolved item theme with no optional values.
struct ResolvedItemTheme {
    foreground_color: Color32,
    icon_color: Color32,
    supporting_color: Color32,
    selected_container: Color32,
    selected_content: Color32,
    disabled_foreground_color: Color32,
    disabled_icon_color: Color32,
    hover_overlay_opacity: f32,
    pressed_overlay_opacity: f32,
    text_size: Option<f32>,
    label_role: TypeRole,
    min_height: f32,
    /// The theme's type scale, for the heights that add up line heights.
    type_scale: f32,
    icon_size: f32,
    padding_horizontal: f32,
    expressive: bool,
}

/// What a menu item's leading mark shows.
enum ItemKind<'a> {
    Plain,
    Check(bool),
    BoundCheck(&'a mut bool),
    Radio(bool),
}

/// One row of a menu: an item, a divider or a group label.
pub enum MenuEntry<'a> {
    /// A selectable item.
    Item(MenuItem<'a>),
    /// A divider line (in a segmented menu, a gap between groups).
    Divider,
    /// A group label: a short, non-selectable heading.
    Group(String),
}

/// What showing a [`MaterialMenu`] reports.
#[derive(Debug, Default)]
pub struct MenuResponse {
    /// The menu surface, while the menu is open.
    pub response: Option<Response>,
    /// One slot per top-level entry, index-aligned with the entries added:
    /// the item's response, or `None` for dividers, group labels and every
    /// entry while the menu is closed. Submenu items are not included.
    pub items: Vec<Option<Response>>,
    /// The top-level item activated this frame (clicked, or Enter/Space
    /// while highlighted). An item that opens a submenu is not activated.
    pub activated: Option<usize>,
    /// Whether the menu closed this frame.
    pub closed: bool,
}

impl MenuResponse {
    /// The response of top-level entry `index`, if it is an item and the
    /// menu is open.
    pub fn item(&self, index: usize) -> Option<&Response> {
        self.items.get(index).and_then(Option::as_ref)
    }
}

impl<'a> From<MenuItem<'a>> for MenuEntry<'a> {
    fn from(item: MenuItem<'a>) -> Self {
        MenuEntry::Item(item)
    }
}

/// Material Design menu component.
///
/// # Example
/// ```rust
/// # egui::__run_test_ui(|ui| {
/// use egui_material3::{menu_item, MaterialMenu};
///
/// let mut menu_open = false;
/// let button = ui.button("Edit");
/// if button.clicked() {
///     menu_open = true;
/// }
/// MaterialMenu::new(egui::Id::unique("edit_menu"), &mut menu_open)
///     .anchor_rect(button.rect)
///     .item(menu_item("Cut").leading_icon("content_cut").trailing_text("Ctrl+X"))
///     .item(menu_item("Copy").leading_icon("content_copy").trailing_text("Ctrl+C"))
///     .divider()
///     .item(menu_item("Paste").enabled(false))
///     .show(ui.ctx());
/// # });
/// ```
#[must_use = "Call `.show(ctx)` to display the menu"]
pub struct MaterialMenu<'a> {
    id: Id,
    open: Option<&'a mut bool>,
    anchor_rect: Option<Rect>,
    entries: Vec<MenuEntry<'a>>,
    anchor_corner: Corner,
    menu_corner: Corner,
    default_focus: FocusState,
    stay_open_on_outside_click: bool,
    skip_restore_focus: bool,
    x_offset: f32,
    y_offset: f32,
    no_horizontal_flip: bool,
    no_vertical_flip: bool,
    typeahead_delay: f32,
    variant: MenuVariant,
    segmented: bool,
    menu_style: Option<MenuStyle>,
    button_theme: Option<MenuButtonThemeData>,
    close_behavior: PopupCloseBehavior,
}

/// Individual menu item.
pub struct MenuItem<'a> {
    text: String,
    leading_icon: Option<String>,
    trailing_icon: Option<String>,
    supporting_text: Option<String>,
    trailing_text: Option<String>,
    enabled: bool,
    divider_after: bool,
    keep_open: bool,
    kind: ItemKind<'a>,
    submenu: Vec<MenuEntry<'a>>,
    action: Option<Box<dyn FnMut() + 'a>>,
}

impl<'a> MaterialMenu<'a> {
    /// A menu shown while `*open` is true. Clicking an item, clicking
    /// outside or pressing Escape sets it to false.
    pub fn new(id: impl Into<Id>, open: &'a mut bool) -> Self {
        Self::with_open(id.into(), Some(open))
    }

    /// A context menu: no open flag of its own; call
    /// [`MaterialMenu::show_context`] with the response it belongs to.
    pub fn context(id: impl Into<Id>) -> Self {
        Self::with_open(id.into(), None)
    }

    fn with_open(id: Id, open: Option<&'a mut bool>) -> Self {
        Self {
            id,
            open,
            anchor_rect: None,
            entries: Vec::new(),
            anchor_corner: Corner::BottomLeft,
            menu_corner: Corner::TopLeft,
            default_focus: FocusState::None,
            stay_open_on_outside_click: false,
            skip_restore_focus: false,
            x_offset: 0.0,
            y_offset: 0.0,
            no_horizontal_flip: false,
            no_vertical_flip: false,
            typeahead_delay: 200.0,
            variant: MenuVariant::Baseline,
            segmented: false,
            menu_style: None,
            button_theme: None,
            close_behavior: PopupCloseBehavior::CloseOnClick,
        }
    }

    /// The rectangle the menu is anchored to (usually the button that
    /// opened it). Without one the menu is centred in the window.
    pub fn anchor_rect(mut self, rect: Rect) -> Self {
        self.anchor_rect = Some(rect);
        self
    }

    /// Adds an item.
    pub fn item(mut self, item: MenuItem<'a>) -> Self {
        self.entries.push(MenuEntry::Item(item));
        self
    }

    /// Adds a divider: a line between groups of items (a gap in a
    /// segmented menu).
    pub fn divider(mut self) -> Self {
        self.entries.push(MenuEntry::Divider);
        self
    }

    /// Starts a new group with a label row. Groups after the first are
    /// separated from the one before by a divider (or a gap when segmented).
    pub fn group(mut self, label: impl Into<String>) -> Self {
        if self.entries.iter().any(|e| matches!(e, MenuEntry::Item(_))) {
            self.entries.push(MenuEntry::Divider);
        }
        self.entries.push(MenuEntry::Group(label.into()));
        self
    }

    /// Adds any entry.
    pub fn entry(mut self, entry: impl Into<MenuEntry<'a>>) -> Self {
        self.entries.push(entry.into());
        self
    }

    /// The colour and shape family. Default [`MenuVariant::Baseline`].
    pub fn variant(mut self, variant: MenuVariant) -> Self {
        self.variant = variant;
        self
    }

    /// M3 Expressive segmented menu: every group sits in its own container,
    /// separated by a 2 dp gap. Implies [`MenuVariant::Standard`] when the
    /// variant is still baseline.
    pub fn segmented(mut self, segmented: bool) -> Self {
        self.segmented = segmented;
        if segmented && self.variant == MenuVariant::Baseline {
            self.variant = MenuVariant::Standard;
        }
        self
    }

    /// Set the menu style, overriding Material Design 3 defaults.
    pub fn style(mut self, style: MenuStyle) -> Self {
        self.menu_style = Some(style);
        self
    }

    /// Set the item theme, overriding Material Design 3 defaults.
    pub fn button_theme(mut self, theme: MenuButtonThemeData) -> Self {
        self.button_theme = Some(theme);
        self
    }

    /// Set the elevation (shadow) of the menu, in dp; rounded to the
    /// nearest M3 elevation level.
    pub fn elevation(mut self, elevation: f32) -> Self {
        let style = self.menu_style.get_or_insert_with(MenuStyle::default);
        style.elevation = Some(elevation);
        self
    }

    /// The corner of the anchor the menu attaches to. Default bottom-left.
    pub fn anchor_corner(mut self, corner: Corner) -> Self {
        self.anchor_corner = corner;
        self
    }

    /// The corner of the menu placed at the anchor corner. Default top-left.
    pub fn menu_corner(mut self, corner: Corner) -> Self {
        self.menu_corner = corner;
        self
    }

    /// Which item is highlighted (and focused) when the menu opens.
    ///
    /// A menu opened from the keyboard (a widget had keyboard focus and no
    /// pointer button was involved) always starts on its first enabled
    /// item, as the WAI-ARIA menu button pattern asks. This option decides
    /// what a menu opened with the pointer does: [`FocusState::FirstItem`]
    /// highlights the first item of an item menu, and gives keyboard focus
    /// to the first focusable widget of custom content
    /// ([`show_with`](Self::show_with)).
    pub fn default_focus(mut self, focus: FocusState) -> Self {
        self.default_focus = focus;
        self
    }

    /// Kept for compatibility; every mode draws the menu in a foreground
    /// layer.
    pub fn positioning(self, _positioning: Positioning) -> Self {
        self
    }

    /// Kept for compatibility; the menu does not animate.
    pub fn quick(self, _quick: bool) -> Self {
        self
    }

    /// Kept for compatibility; a menu taller than the window always
    /// scrolls.
    pub fn has_overflow(self, _has_overflow: bool) -> Self {
        self
    }

    /// Keep the menu open when clicking outside of it.
    pub fn stay_open_on_outside_click(mut self, stay_open: bool) -> Self {
        self.stay_open_on_outside_click = stay_open;
        self
    }

    /// Kept for compatibility; the menu closes on outside clicks and
    /// Escape, not on focus changes.
    pub fn stay_open_on_focusout(self, _stay_open: bool) -> Self {
        self
    }

    /// Do not give keyboard focus back to the previously focused widget
    /// when the menu closes.
    pub fn skip_restore_focus(mut self, skip: bool) -> Self {
        self.skip_restore_focus = skip;
        self
    }

    /// Horizontal offset from the anchor.
    pub fn x_offset(mut self, offset: f32) -> Self {
        self.x_offset = offset;
        self
    }

    /// Vertical offset from the anchor.
    pub fn y_offset(mut self, offset: f32) -> Self {
        self.y_offset = offset;
        self
    }

    /// Never flip to the other side of the anchor horizontally.
    pub fn no_horizontal_flip(mut self, no_flip: bool) -> Self {
        self.no_horizontal_flip = no_flip;
        self
    }

    /// Never flip above the anchor.
    pub fn no_vertical_flip(mut self, no_flip: bool) -> Self {
        self.no_vertical_flip = no_flip;
        self
    }

    /// How long typed characters accumulate for typeahead, in milliseconds.
    pub fn typeahead_delay(mut self, delay: f32) -> Self {
        self.typeahead_delay = delay.max(0.0);
        self
    }

    /// What a click does to a menu showing custom content
    /// ([`show_with`](Self::show_with),
    /// [`show_context_with`](Self::show_context_with)).
    ///
    /// - [`PopupCloseBehavior::CloseOnClick`] (the default, as in egui's own
    ///   menus): a click on any clickable widget in the content, or in one
    ///   of its [`submenu`](Self::submenu)s, closes the whole menu, and so
    ///   does a click outside. Submenu openers and
    ///   [`content_item`](Self::content_item)s marked
    ///   [`MenuItem::keep_open`] do not close it; nor does Enter or Space
    ///   typed into a focused text field.
    /// - [`PopupCloseBehavior::CloseOnClickOutside`]: only a click outside
    ///   closes it; the content closes it with `ui.close()`.
    /// - [`PopupCloseBehavior::IgnoreClicks`]: clicks never close it, outside
    ///   or in; Escape and `ui.close()` still do.
    ///
    /// The default follows egui, so content moved from an egui menu keeps
    /// closing when an entry is picked. Item menus ([`show`](Self::show))
    /// close per item ([`MenuItem::keep_open`]); for them only
    /// `IgnoreClicks` changes anything, keeping them open on outside
    /// clicks like [`stay_open_on_outside_click`](Self::stay_open_on_outside_click).
    pub fn close_behavior(mut self, behavior: PopupCloseBehavior) -> Self {
        self.close_behavior = behavior;
        self
    }

    /// Kept for compatibility; menu items are reached with the arrow keys,
    /// and Tab closes the menu.
    pub fn list_tab_index(self, _index: i32) -> Self {
        self
    }

    /// Shows the menu, if open, and reports its item responses and the
    /// item activated this frame.
    pub fn show(mut self, ctx: &Context) -> MenuResponse {
        let Some(open) = self.open.take() else {
            return MenuResponse::default();
        };
        if !*open {
            menu_exit(ctx, root_id(self.id));
            reset_state(ctx, self.id);
            self.refocus(ctx);
            return MenuResponse::default();
        }
        self.show_open(ctx, open)
    }

    /// Shows `add_contents` on the menu surface, if open, instead of the
    /// menu's items (any added items are ignored). The surface keeps the
    /// menu's container colour, shape, elevation, vertical padding and
    /// width limits, adds 12 dp (`DropdownMenuItemHorizontalPadding`) at
    /// each side, and closes on an outside click, on Escape, or when the
    /// content calls `ui.close()`. By default a click on any clickable
    /// widget in the content closes it too, as in egui's menus; see
    /// [`close_behavior`](Self::close_behavior). Returns `None` while the
    /// menu is closed.
    ///
    /// [`MaterialMenu::content_item`] adds a Material menu item row to the
    /// content and [`MaterialMenu::submenu`] a row that opens a cascading
    /// submenu of more custom content.
    ///
    /// The content applies no text style of its own: it inherits the
    /// surrounding `Ui` style, so use Material widgets or set one.
    ///
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// use egui_material3::MaterialMenu;
    ///
    /// let mut open = true;
    /// let shown = MaterialMenu::new(egui::Id::new("zoom_menu"), &mut open)
    ///     .show_with(ui.ctx(), |ui| {
    ///         ui.label("Zoom");
    ///         if ui.button("Fit").clicked() {
    ///             ui.close();
    ///         }
    ///     });
    /// let _surface = shown.map(|inner| inner.response);
    /// # });
    /// ```
    pub fn show_with<R>(
        mut self,
        ctx: &Context,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<egui::InnerResponse<R>> {
        let open = self.open.take()?;
        if !*open {
            menu_exit(ctx, root_id(self.id));
            reset_state(ctx, self.id);
            self.refocus(ctx);
            return None;
        }
        self.show_open_with(ctx, open, add_contents)
    }

    /// Shows this menu as the context menu of `response`, with custom
    /// content as in [`show_with`](Self::show_with).
    pub fn show_context_with<R>(
        mut self,
        response: &Response,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<egui::InnerResponse<R>> {
        let ctx = response.ctx.clone();
        let Some(key) = self.open_context(response) else {
            menu_exit(&ctx, root_id(self.id));
            self.refocus(&ctx);
            return None;
        };
        let mut open = true;
        let id = self.id;
        let shown = self.show_open_with(&ctx, &mut open, add_contents);
        if !open {
            ctx.data_mut(|d| d.remove::<Pos2>(key));
            reset_state(&ctx, id);
        }
        shown
    }

    /// Shows this menu as the context menu of `response`: it opens at the
    /// pointer on a secondary click, or at the widget's bottom-left corner
    /// on the Menu key or Shift+F10 while the widget has focus (or after
    /// [`open_context_for`](Self::open_context_for)), and closes like any
    /// menu.
    pub fn show_context(mut self, response: &Response) -> MenuResponse {
        let ctx = response.ctx.clone();
        let Some(key) = self.open_context(response) else {
            menu_exit(&ctx, root_id(self.id));
            self.refocus(&ctx);
            return MenuResponse::default();
        };
        let mut open = true;
        let id = self.id;
        let shown = self.show_open(&ctx, &mut open);
        if !open {
            ctx.data_mut(|d| d.remove::<Pos2>(key));
            reset_state(&ctx, id);
        }
        shown
    }

    /// Opens the context menu `id` (the id given to
    /// [`MaterialMenu::context`]) with its top-left corner at `pos`. It
    /// shows on the next [`show_context`](Self::show_context) or
    /// [`show_context_with`](Self::show_context_with) call for that id
    /// (this frame, when that call comes later in it), starting closed
    /// submenus and no highlight. If a widget has keyboard focus and no
    /// pointer button is involved, the menu takes focus on its first item
    /// and gives it back to that widget when it closes.
    ///
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// use egui_material3::{menu_item, MaterialMenu};
    ///
    /// let id = egui::Id::new("canvas_menu");
    /// let canvas = ui.label("Canvas");
    /// if ui.button("More").clicked() {
    ///     MaterialMenu::open_context_at(ui.ctx(), id, canvas.rect.center());
    /// }
    /// MaterialMenu::context(id).item(menu_item("Paste")).show_context(&canvas);
    /// # });
    /// ```
    pub fn open_context_at(ctx: &Context, id: impl Into<Id>, pos: Pos2) {
        let id = id.into();
        reset_state(ctx, id);
        ctx.data_mut(|d| d.insert_temp(context_key(id), pos));
    }

    /// Opens the context menu `id` for `response` as the Menu key or
    /// Shift+F10 would: at the widget's bottom-left corner, taking focus on
    /// its first item when the widget has keyboard focus. See
    /// [`open_context_at`](Self::open_context_at).
    pub fn open_context_for(response: &Response, id: impl Into<Id>) {
        Self::open_context_at(&response.ctx, id, response.rect.left_bottom());
    }

    /// Closes the context menu `id` if it is open (no focus is moved).
    pub fn close_context(ctx: &Context, id: impl Into<Id>) {
        let id = id.into();
        ctx.data_mut(|d| d.remove::<Pos2>(context_key(id)));
        reset_state(ctx, id);
    }

    /// Whether the context menu `id` is open.
    pub fn is_context_open(ctx: &Context, id: impl Into<Id>) -> bool {
        let id = id.into();
        ctx.data(|d| d.get_temp::<Pos2>(context_key(id)).is_some())
    }

    /// Opens the context menu on a secondary click or the menu key, and
    /// anchors it at the remembered position. Returns the memory key of
    /// that position while the context menu is open.
    fn open_context(&mut self, response: &Response) -> Option<Id> {
        let ctx = response.ctx.clone();
        let key = context_key(self.id);
        let menu_key = response.has_focus()
            && ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::Menu)
                    || i.consume_key(Modifiers::SHIFT, Key::F10)
            });
        if response.secondary_clicked() {
            let pos = ctx
                .input(|i| i.pointer.interact_pos())
                .unwrap_or(response.rect.center());
            Self::open_context_at(&ctx, self.id, pos);
        } else if menu_key {
            Self::open_context_for(response, self.id);
        }
        let pos = ctx.data(|d| d.get_temp::<Pos2>(key))?;
        self.anchor_rect = Some(Rect::from_min_size(pos, Vec2::ZERO));
        self.anchor_corner = Corner::TopLeft;
        self.menu_corner = Corner::TopLeft;
        self.open = None;
        Some(key)
    }

    /// On the frame after closing, gives focus back to the opener again if
    /// nothing has it (see [`finish`](Self::finish)).
    fn refocus(&self, ctx: &Context) {
        let key = root_id(self.id).with("refocus");
        let Some(previous) = ctx.data_mut(|d| {
            let previous = d.get_temp::<Id>(key);
            d.remove::<Id>(key);
            previous
        }) else {
            return;
        };
        if ctx.memory(|m| m.focused()).is_none() {
            ctx.memory_mut(|m| m.request_focus(previous));
        }
    }

    /// Frames-since-open bookkeeping shared by both content modes.
    fn open_top_state(&self, ctx: &Context, root: Id) -> TopState {
        let mut top: TopState = ctx
            .data(|d| d.get_temp(root.with("top")))
            .unwrap_or_default();
        if top.frames_open == 0 {
            top.restore_focus = ctx.memory(|m| m.focused());
            // Opened from the keyboard: a widget had focus and no pointer
            // button was pressed or released (egui does not focus a widget
            // on a click, so a pointer-opened menu finds nothing focused).
            let pointer = ctx.input(|i| i.pointer.any_pressed() || i.pointer.any_released());
            let from_keyboard = top.restore_focus.is_some() && !pointer;
            let first = from_keyboard || self.default_focus == FocusState::FirstItem;
            top.focus_first = first;
            let mut level = LevelState::default();
            if first {
                level.active = next_enabled(&self.entries, None, 1);
            }
            ctx.data_mut(|d| d.insert_temp(level_id(root, &[]), level));
        }
        top.frames_open = top.frames_open.saturating_add(1);
        top
    }

    /// Where a menu of `size` goes: at the anchor, or centred.
    fn placement(&self, ctx: &Context, size: Vec2) -> Rect {
        let screen = ctx.content_rect();
        match self.anchor_rect {
            Some(anchor) => place_at_anchor(
                anchor,
                size,
                AnchorSpec {
                    anchor_corner: self.anchor_corner,
                    menu_corner: self.menu_corner,
                    offset: Vec2::new(self.x_offset, self.y_offset),
                    no_horizontal_flip: self.no_horizontal_flip,
                    no_vertical_flip: self.no_vertical_flip,
                },
                screen,
            ),
            None => Rect::from_center_size(screen.center(), size),
        }
    }

    /// Whether a press landed outside every menu rect and the anchor.
    fn clicked_outside(&self, ctx: &Context, top: &TopState, rects: &[Rect]) -> bool {
        let ignore = match self.close_behavior {
            PopupCloseBehavior::IgnoreClicks => true,
            PopupCloseBehavior::CloseOnClick | PopupCloseBehavior::CloseOnClickOutside => false,
        };
        if ignore || self.stay_open_on_outside_click || top.frames_open <= 2 {
            return false;
        }
        let clicked_at = ctx.input(|i| {
            if i.pointer.any_pressed() {
                i.pointer.interact_pos()
            } else {
                None
            }
        });
        clicked_at.is_some_and(|pos| {
            !rects.iter().any(|r| r.contains(pos))
                && !self.anchor_rect.is_some_and(|a| a.contains(pos))
        })
    }

    /// Closes (restoring focus) or keeps the frame count for next frame.
    ///
    /// On closing, focus goes back to the widget that had it when the menu
    /// opened, unless focus has meanwhile moved to a widget outside the
    /// menu (an outside click on a text field, say). Closing on Tab moves
    /// it on from there, to the control after (Shift+Tab: before) that
    /// widget.
    fn finish(&self, ctx: &Context, root: Id, top: TopState, close: Close, open: &mut bool) {
        if close.close {
            *open = false;
            if !self.skip_restore_focus {
                if let Some(previous) = top.restore_focus {
                    let focused = ctx.memory(|m| m.focused());
                    let free = focused.is_none_or(|f| {
                        f == previous
                            || crate::a11y::widget_layer(ctx, f)
                                .is_some_and(|layer| close.layers.contains(&layer))
                    });
                    match close.tab {
                        Some(direction) => {
                            crate::a11y::move_focus_from(ctx, previous, direction);
                        }
                        None if free => {
                            ctx.memory_mut(|m| m.request_focus(previous));
                            // Again next frame: the release of an outside
                            // click can arrive then and take focus away.
                            ctx.data_mut(|d| d.insert_temp(root.with("refocus"), previous));
                        }
                        None => {}
                    }
                }
            }
            reset_state(ctx, self.id);
        } else {
            ctx.data_mut(|d| d.insert_temp(root.with("top"), top));
        }
    }

    fn show_open_with<R>(
        self,
        ctx: &Context,
        open: &mut bool,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<egui::InnerResponse<R>> {
        let theme = MaterialTheme::of(ctx);
        let style = self
            .menu_style
            .clone()
            .unwrap_or_default()
            .resolve(&theme, self.variant);
        let root = root_id(self.id);
        let top = self.open_top_state(ctx, root);
        let area_id = root.with("custom");
        // The content's size is known only after it is laid out, so place
        // it with last frame's size (egui hides an area's first frame).
        let last = ctx.memory(|m| m.area_rect(area_id));
        let size = last.map_or(Vec2::new(style.min_width, 0.0), |r| r.size());
        let placement = self.placement(ctx, size);
        let level_key = content_level_id(root);
        let level_state: ContentLevelState =
            ctx.data(|d| d.get_temp(level_key)).unwrap_or_default();
        // With a submenu open, Escape belongs to the deepest submenu (which
        // takes it while the content runs); otherwise it closes the menu.
        let escape_first = level_state.open.is_none()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        // Tab with focus in the menu (or nowhere) closes the whole menu and
        // moves on from the opener (the WAI-ARIA menu pattern). Taken before
        // the content runs, and egui's own Tab move cancelled, so focus
        // does not step through the content first.
        let last_layers: Vec<LayerId> = ctx
            .data(|d| d.get_temp::<ContentFrame>(content_frame_id(root)))
            .map(|f| f.layers)
            .unwrap_or_default();
        let tab = menu_tab(ctx, &last_layers);
        ctx.data_mut(|d| d.insert_temp(content_frame_id(root), ContentFrame::default()));
        let focused = ctx.memory(|m| m.focused());
        let level = ContentLevel {
            root,
            level: level_key,
            surface: placement,
            content_width: last.map_or(0.0, |r| {
                (r.width() - 2.0 * ITEM_HORIZONTAL_PADDING).max(0.0)
            }),
            variant: self.variant,
            style: self.menu_style.clone(),
            button_theme: self.button_theme.clone(),
        };

        let anchor = self
            .anchor_rect
            .unwrap_or(Rect::from_center_size(placement.center(), Vec2::ZERO));
        let opacity = menu_enter(ctx, area_id, anchor, placement);
        let shown = egui::Area::new(area_id)
            // The crate animates this surface itself (and honours reduced
            // motion), so egui's own fade-in stays off.
            .fade_in(false)
            .order(egui::Order::Foreground)
            .fixed_pos(placement.min)
            .constrain(false)
            .interactable(true)
            // The surface itself is not clickable, so a click on it is not
            // a click on a widget.
            .sense(Sense::hover())
            .show(ctx, |ui| {
                ui.multiply_opacity(opacity);
                content_surface(ui, &style, level, add_contents)
            });
        let (inner, response, should_close) = shown.inner;

        let mut frame: ContentFrame = ctx
            .data(|d| d.get_temp(content_frame_id(root)))
            .unwrap_or_default();
        frame.layers.push(response.layer_id);
        frame.rects.push(response.rect);
        drop_stale_open(ctx, level_key, &frame);
        let escape = escape_first || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
        let clicked_inside = match self.close_behavior {
            PopupCloseBehavior::CloseOnClick => content_widget_clicked(ctx, &frame, focused),
            PopupCloseBehavior::CloseOnClickOutside | PopupCloseBehavior::IgnoreClicks => false,
        };
        let close = tab.is_some()
            || escape
            || should_close
            || clicked_inside
            || self.clicked_outside(ctx, &top, &frame.rects);
        let mut top = top;
        if top.focus_first && !close {
            // Into the content's first focusable widget, once it is laid
            // out enabled (an area's first frame is an invisible sizing
            // pass).
            if let Some(first) = crate::a11y::first_focusable(ctx, response.layer_id, true) {
                ctx.memory_mut(|m| m.request_focus(first));
                top.focus_first = false;
            }
        }
        // Kept every open frame, so the menu fades out however it closes
        // (here, or by the app clearing its open flag).
        transition::snapshot(ctx, root, &frame.layers);
        let mut layers = frame.layers.clone();
        layers.extend(last_layers);
        let close = Close {
            close,
            tab,
            layers: &layers,
        };
        self.finish(ctx, root, top, close, open);
        Some(egui::InnerResponse::new(inner, response))
    }

    fn show_open(mut self, ctx: &Context, open: &mut bool) -> MenuResponse {
        let theme = MaterialTheme::of(ctx);
        let style = self
            .menu_style
            .clone()
            .unwrap_or_default()
            .resolve(&theme, self.variant);
        let items = self
            .button_theme
            .clone()
            .unwrap_or_default()
            .resolve(&theme, self.variant);
        let root = root_id(self.id);

        // Frames since opening: a click spans two frames, so outside-click
        // detection waits until the opening click is over.
        let now = ctx.input(|i| i.time);
        let top = self.open_top_state(ctx, root);

        let config = LevelConfig {
            style: &style,
            items: &items,
            theme: &theme,
            segmented: self.segmented,
            typeahead_delay: f64::from(self.typeahead_delay) / 1000.0,
            now,
            keys: top.frames_open > 1,
        };
        let size = level_size(ctx, &self.entries, &config);
        let placement = self.placement(ctx, size);
        let mut outcome = Outcome {
            items: vec![None; self.entries.len()],
            ..Outcome::default()
        };
        let anchor = self
            .anchor_rect
            .unwrap_or(Rect::from_center_size(placement.center(), Vec2::ZERO));
        let close_self = show_level(
            ctx,
            root,
            &[],
            &mut self.entries,
            (anchor, placement),
            &config,
            &mut outcome,
        );

        // Tab or Shift+Tab closes the menu (items keep egui's Tab move out
        // with their focus lock filter).
        let tab = menu_tab(ctx, &outcome.layers);
        let close = tab.is_some()
            || outcome.close_all
            || close_self
            || self.clicked_outside(ctx, &top, &outcome.rects);
        // Kept every open frame, so the menu fades out however it closes.
        transition::snapshot(ctx, root, &outcome.layers);
        let close = Close {
            close,
            tab,
            layers: &outcome.layers,
        };
        let closed = close.close;
        self.finish(ctx, root, top, close, open);
        MenuResponse {
            response: outcome.surface,
            items: outcome.items,
            activated: outcome.activated,
            closed,
        }
    }
}

fn root_id(id: Id) -> Id {
    id.with("material_menu")
}

/// Where an open context menu keeps the position it opened at.
fn context_key(id: Id) -> Id {
    id.with("context_menu_at")
}

fn level_id(root: Id, path: &[usize]) -> Id {
    root.with(("level", path.to_vec()))
}

/// Forgets a menu's highlight, open submenus and frame count.
fn reset_state(ctx: &Context, id: Id) {
    let root = root_id(id);
    ctx.data_mut(|d| {
        d.remove::<TopState>(root.with("top"));
        d.remove::<LevelState>(level_id(root, &[]));
        d.remove::<ContentLevelState>(content_level_id(root));
        d.remove::<ContentFrame>(content_frame_id(root));
    });
}

// ---------------------------------------------------------------------------
// Custom content: submenus, item rows and closing on a click.

/// The `UiStackInfo` tag under which a custom content `Ui` carries its
/// [`ContentLevel`].
const CONTENT_TAG: &str = "egui_material3::menu::content";

fn content_level_id(root: Id) -> Id {
    root.with("content_level")
}

fn content_frame_id(root: Id) -> Id {
    root.with("content_frame")
}

/// What a `Ui` inside custom menu content knows about the menu it is on.
#[derive(Clone, Debug)]
struct ContentLevel {
    /// The menu's root id.
    root: Id,
    /// Where this level's [`ContentLevelState`] lives.
    level: Id,
    /// This level's surface, as placed this frame from last frame's size.
    surface: Rect,
    /// Last frame's content width (between the 12 dp side paddings).
    content_width: f32,
    variant: MenuVariant,
    style: Option<MenuStyle>,
    button_theme: Option<MenuButtonThemeData>,
}

impl ContentLevel {
    /// The level `ui` is on, and whether it is inside custom menu content
    /// at all (if not, a stand-alone level with no menu to close).
    fn of(ui: &Ui) -> (Self, bool) {
        let found = ui.stack().iter().find_map(|stack| {
            stack
                .info
                .tags
                .get_downcast::<ContentLevel>(CONTENT_TAG)
                .cloned()
        });
        match found {
            Some(level) => (level, true),
            None => {
                let root = ui.scope_id().with("material_menu_standalone");
                (
                    Self {
                        root,
                        level: content_level_id(root),
                        surface: ui.max_rect(),
                        content_width: 0.0,
                        variant: MenuVariant::Baseline,
                        style: None,
                        button_theme: None,
                    },
                    false,
                )
            }
        }
    }
}

/// One level of custom content: which submenu is open, and hover intent.
#[derive(Clone, Debug, Default)]
struct ContentLevelState {
    /// The opener row whose submenu is open.
    open: Option<Id>,
    /// The opener row the pointer rests on, and since when.
    hover: Option<(Id, f64)>,
    /// Since when the pointer has rested elsewhere on this level while a
    /// submenu is open.
    away_since: Option<f64>,
    /// Focus this level's first focusable widget once it is laid out
    /// (the submenu was opened from the keyboard).
    focus_first: bool,
}

/// What custom content and its submenus registered this frame.
#[derive(Clone, Debug, Default)]
struct ContentFrame {
    /// Every surface's layer, so a click on a widget in any of them counts
    /// as a click inside the menu.
    layers: Vec<LayerId>,
    /// Every surface's rect, for outside-click detection.
    rects: Vec<Rect>,
    /// Widgets whose click must not close the menu (submenu openers,
    /// `keep_open` items).
    keep_open: Vec<Id>,
    /// Submenu openers shown this frame.
    openers: Vec<Id>,
}

fn update_frame(ctx: &Context, root: Id, f: impl FnOnce(&mut ContentFrame)) {
    ctx.data_mut(|d| f(d.get_temp_mut_or_default::<ContentFrame>(content_frame_id(root))));
}

/// Forgets a level's open submenu when its opener was not shown this frame.
fn drop_stale_open(ctx: &Context, level: Id, frame: &ContentFrame) {
    ctx.data_mut(|d| {
        let state = d.get_temp_mut_or_default::<ContentLevelState>(level);
        if state.open.is_some_and(|id| !frame.openers.contains(&id)) {
            state.open = None;
            state.away_since = None;
        }
    });
}

/// Whether a clickable widget on one of the menu's surfaces was clicked
/// this frame (pointer, Enter/Space while it had focus, or an AccessKit
/// click), other than the ones that keep the menu open. `focused` is the
/// focus before the content ran: a submenu opened with Enter moves focus
/// into itself during the frame, and that Enter is not a click there.
fn content_widget_clicked(ctx: &Context, frame: &ContentFrame, focused: Option<Id>) -> bool {
    let candidates: Vec<Id> = ctx.viewport(|viewport| {
        frame
            .layers
            .iter()
            .flat_map(|layer| viewport.this_pass.widgets.get_layer(*layer))
            .filter(|w| w.enabled && w.sense.senses_click() && !frame.keep_open.contains(&w.id))
            .map(|w| w.id)
            .collect()
    });
    if candidates.is_empty() {
        return false;
    }
    let pointer = ctx.interaction_snapshot(|s| s.clicked);
    let typing = ctx.text_edit_focused();
    ctx.input(|i| {
        let key = !typing && (i.key_pressed(Key::Enter) || i.key_pressed(Key::Space));
        candidates.iter().any(|id| {
            pointer == Some(*id)
                || (key && focused == Some(*id))
                || i.has_accesskit_action_request(*id, egui::accesskit::Action::Click)
        })
    })
}

/// Paints a menu surface (container, elevation, 12 dp side padding) around
/// `add_contents`, shown in `ui` (an `Area`'s `Ui`) with `level` tagged on
/// the content. Returns the content's value, the surface's response and
/// whether the content asked to close.
fn content_surface<R>(
    ui: &mut Ui,
    style: &ResolvedMenuStyle,
    level: ContentLevel,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> (R, Response, bool) {
    let corner = CornerRadius::same(style.corner_radius.round().clamp(0.0, 255.0) as u8);
    let painter = ui.painter().clone();
    let shadow_slots = style
        .elevation
        .shadows(style.shadow_color)
        .map(|_| painter.add(egui::Shape::Noop));
    let background_slot = painter.add(egui::Shape::Noop);
    let margin = egui::Margin::symmetric(
        ITEM_HORIZONTAL_PADDING.round().clamp(0.0, 127.0) as i8,
        style.padding.round().clamp(0.0, 127.0) as i8,
    );
    let mut content = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_size(
                ui.max_rect().min + margin.left_top(),
                Vec2::new((style.max_width - margin.sum().x).max(0.0), f32::INFINITY),
            ))
            .layout(egui::Layout::top_down(egui::Align::Min))
            .ui_stack_info(UiStackInfo::default().with_tag_value(CONTENT_TAG, level))
            .closable(),
    );
    content.set_min_width((style.min_width - margin.sum().x).max(0.0));
    let inner = add_contents(&mut content);
    let should_close = content.should_close();
    let surface = Rect::from_min_max(
        content.min_rect().min - margin.left_top(),
        content.min_rect().max + margin.right_bottom(),
    );
    let response = ui.allocate_rect(surface, Sense::hover());
    crate::a11y::describe(&response, Role::Menu, true, "", None);
    for (slot, shadow) in shadow_slots
        .into_iter()
        .zip(style.elevation.shadows(style.shadow_color))
    {
        if shadow.color != Color32::TRANSPARENT {
            painter.set(slot, shadow.as_shape(surface, corner));
        }
    }
    painter.set(
        background_slot,
        egui::epaint::RectShape::filled(surface, corner, style.background_color),
    );
    (inner, response, should_close)
}

/// A menu item row in custom content: allocated across the content width
/// (its state layer reaching the item inset from the surface edges),
/// painted like an item of an item menu, and described to AccessKit.
fn content_row(
    ui: &mut Ui,
    level: &ContentLevel,
    item: &MenuItem<'_>,
    submenu_open: impl FnOnce(Id) -> bool,
) -> Response {
    let ctx = ui.ctx().clone();
    let theme = MaterialTheme::of(&ctx);
    let style = level
        .style
        .clone()
        .unwrap_or_default()
        .resolve(&theme, level.variant);
    let items = level
        .button_theme
        .clone()
        .unwrap_or_default()
        .resolve(&theme, level.variant);
    let config = LevelConfig {
        style: &style,
        items: &items,
        theme: &theme,
        segmented: false,
        typeahead_delay: 0.0,
        now: ctx.input(|i| i.time),
        keys: false,
    };
    let text = item_text(&ctx, item, &items);
    let lead = has_leading(item);
    // The row's own edges sit `reach` beyond the content, at the item inset
    // from the surface edge.
    let reach = (ITEM_HORIZONTAL_PADDING - item_inset(&config)).max(0.0);
    let needed = item_width(item, &text, &items, lead) - 2.0 * reach;
    let width = needed
        .max(level.content_width)
        .max(ui.min_rect().width())
        .min(ui.available_width().max(0.0));
    let (id, rect) = ui.allocate_space(Vec2::new(width, item_height(item, &items)));
    let item_rect = rect.expand2(Vec2::new(reach, 0.0));
    let submenu_open = submenu_open(id);
    let response = ui.interact(
        item_rect,
        id,
        crate::a11y::sense(item.enabled, Sense::click()),
    );
    let (role, checked) = match &item.kind {
        ItemKind::Plain => (Role::MenuItem, None),
        ItemKind::Check(on) => (Role::MenuItemCheckBox, Some(*on)),
        ItemKind::BoundCheck(on) => (Role::MenuItemCheckBox, Some(**on)),
        ItemKind::Radio(on) => (Role::MenuItemRadio, Some(*on)),
    };
    crate::a11y::describe(&response, role, item.enabled, &item.text, checked);
    paint_item(
        ui,
        item,
        &text,
        item_rect,
        &response,
        false,
        submenu_open,
        lead,
        &config,
    );
    response
}

impl MaterialMenu<'_> {
    /// Adds a Material menu item row to custom menu content (inside
    /// [`show_with`](Self::show_with), [`show_context_with`](Self::show_context_with)
    /// or a [`submenu`](Self::submenu)) and returns its response.
    ///
    /// The row looks and behaves like an item of an item menu: leading
    /// icon, check or radio mark, supporting and trailing text, state
    /// layer and focus ring; a click toggles a [`MenuItem::toggles`] flag
    /// and runs its [`MenuItem::on_click`] action. Under the default
    /// [`close_behavior`](Self::close_behavior) the click also closes the
    /// whole menu, unless the item is [`MenuItem::keep_open`]. Submenus
    /// set with [`MenuItem::submenu`] are ignored here; use
    /// [`submenu_item`](Self::submenu_item).
    ///
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// use egui_material3::{menu_item, MaterialMenu};
    ///
    /// let mut open = true;
    /// MaterialMenu::new(egui::Id::unique("file_menu"), &mut open).show_with(ui.ctx(), |ui| {
    ///     if MaterialMenu::content_item(ui, menu_item("Open").leading_icon("folder_open"))
    ///         .clicked()
    ///     {
    ///         // open a file; the menu closes on its own
    ///     }
    /// });
    /// # });
    /// ```
    pub fn content_item(ui: &mut Ui, mut item: MenuItem<'_>) -> Response {
        let (level, in_menu) = ContentLevel::of(ui);
        item.submenu.clear();
        let response = content_row(ui, &level, &item, |_| false);
        if in_menu && item.keep_open {
            update_frame(ui.ctx(), level.root, |f| f.keep_open.push(response.id));
        }
        if response.clicked() && item.enabled {
            match &mut item.kind {
                ItemKind::BoundCheck(on) => **on = !**on,
                ItemKind::Plain | ItemKind::Check(_) | ItemKind::Radio(_) => {}
            }
            if let Some(action) = item.action.as_mut() {
                action();
            }
        }
        response
    }

    /// Adds a row labelled `label` to custom menu content that opens a
    /// cascading submenu showing `add_contents`. See
    /// [`submenu_item`](Self::submenu_item).
    ///
    /// ```rust
    /// # egui::__run_test_ui(|ui| {
    /// use egui_material3::{menu_item, MaterialMenu};
    ///
    /// let mut open = true;
    /// MaterialMenu::new(egui::Id::unique("edit_menu"), &mut open).show_with(ui.ctx(), |ui| {
    ///     MaterialMenu::content_item(ui, menu_item("Undo"));
    ///     MaterialMenu::submenu(ui, "Export", |ui| {
    ///         MaterialMenu::content_item(ui, menu_item("PNG"));
    ///         MaterialMenu::content_item(ui, menu_item("SVG"));
    ///     });
    /// });
    /// # });
    /// ```
    pub fn submenu<R>(
        ui: &mut Ui,
        label: impl Into<String>,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> (Response, Option<egui::InnerResponse<R>>) {
        Self::submenu_item(ui, MenuItem::new(label), add_contents)
    }

    /// Adds `item` as a row to custom menu content that opens a cascading
    /// submenu showing `add_contents` (any UI, including more
    /// [`content_item`](Self::content_item)s and nested submenus) on a
    /// Material menu surface beside the row.
    ///
    /// The row shows a trailing arrow. The submenu opens when the pointer
    /// rests on the row (after the same hover-intent delay as item menus),
    /// on a click, on Enter/Space, or on the Right arrow while the row has
    /// focus (focusing the submenu's first widget). Left or Escape inside
    /// the submenu closes it and returns focus to the row; resting the
    /// pointer on another entry of this level closes it too. A click on a
    /// widget anywhere in the chain closes the whole menu under the
    /// default [`close_behavior`](Self::close_behavior), and `ui.close()`
    /// in the submenu closes the whole menu as well. Clicking the row
    /// itself does not close anything.
    ///
    /// Returns the row's response and, while the submenu is open, its
    /// content's value and surface response. Outside custom menu content
    /// the row still opens its submenu but there is no menu to close.
    pub fn submenu_item<R>(
        ui: &mut Ui,
        mut item: MenuItem<'_>,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> (Response, Option<egui::InnerResponse<R>>) {
        let ctx = ui.ctx().clone();
        let (level, in_menu) = ContentLevel::of(ui);
        let now = ctx.input(|i| i.time);
        let mut state: ContentLevelState =
            ctx.data(|d| d.get_temp(level.level)).unwrap_or_default();
        // A non-empty submenu list gives the row its trailing arrow.
        item.submenu = vec![MenuEntry::Divider];
        let open_row = state.open;
        let response = content_row(ui, &level, &item, |id| open_row == Some(id));
        let id = response.id;
        let child_level = id.with("material_submenu");
        if in_menu {
            update_frame(&ctx, level.root, |f| {
                f.keep_open.push(id);
                f.openers.push(id);
            });
        }

        let mut opened = false;
        let mut focus_child = false;
        if item.enabled {
            // Hover intent.
            if response.hovered() {
                let since = match state.hover {
                    Some((row, since)) if row == id => since,
                    Some(_) | None => {
                        state.hover = Some((id, now));
                        now
                    }
                };
                if state.open != Some(id) {
                    if now - since >= SUBMENU_HOVER_DELAY {
                        opened = true;
                    } else {
                        ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                            SUBMENU_HOVER_DELAY - (now - since),
                        ));
                    }
                }
            } else if state.hover.is_some_and(|(row, _)| row == id) {
                state.hover = None;
            }
            let from_keyboard = response.clicked() && !response.clicked_by(PointerButton::Primary);
            let arrow_right = response.has_focus()
                && !ctx.text_edit_focused()
                && ctx.input(|i| i.modifiers.is_none() && i.key_pressed(Key::ArrowRight));
            if arrow_right {
                ctx.memory_mut(|m| m.move_focus(FocusDirection::None));
            }
            if response.clicked() || arrow_right {
                opened = true;
                focus_child = from_keyboard || arrow_right;
            }
        } else if state.open == Some(id) {
            state.open = None;
        }
        if opened && state.open != Some(id) {
            state.open = Some(id);
            state.away_since = None;
            ctx.data_mut(|d| d.insert_temp(child_level, ContentLevelState::default()));
        }
        if focus_child {
            ctx.data_mut(|d| {
                d.get_temp_mut_or_default::<ContentLevelState>(child_level)
                    .focus_first = true;
            });
        }

        let mut shown = None;
        if state.open == Some(id) {
            let theme = MaterialTheme::of(&ctx);
            let style = level
                .style
                .clone()
                .unwrap_or_default()
                .resolve(&theme, level.variant);
            let area_id = child_level.with("area");
            let last = ctx.memory(|m| m.area_rect(area_id));
            let size = last.map_or(Vec2::new(style.min_width, 0.0), |r| r.size());
            let row = response.rect;
            let parent = Rect::from_x_y_ranges(level.surface.x_range(), row.y_range());
            let sub_rect = place_submenu(
                parent,
                row,
                size,
                ctx.content_rect(),
                theme.layout_direction,
                style.padding,
            );
            let child = ContentLevel {
                root: level.root,
                level: child_level,
                surface: sub_rect,
                content_width: last.map_or(0.0, |r| {
                    (r.width() - 2.0 * ITEM_HORIZONTAL_PADDING).max(0.0)
                }),
                variant: level.variant,
                style: level.style.clone(),
                button_theme: level.button_theme.clone(),
            };
            let opacity = menu_enter(&ctx, area_id, row, sub_rect);
            let area = egui::Area::new(area_id)
                // The crate animates this surface itself (and honours reduced
                // motion), so egui's own fade-in stays off.
                .fade_in(false)
                .order(egui::Order::Foreground)
                .fixed_pos(sub_rect.min)
                .constrain(false)
                .interactable(true)
                .sense(Sense::hover())
                .show(&ctx, |ui| {
                    ui.multiply_opacity(opacity);
                    content_surface(ui, &style, child, add_contents)
                });
            let (inner, surface, should_close) = area.inner;
            let layer = surface.layer_id;
            let child_rect = surface.rect;
            let mut openers = Vec::new();
            if in_menu {
                update_frame(&ctx, level.root, |f| {
                    f.layers.push(layer);
                    f.rects.push(child_rect);
                    openers.clone_from(&f.openers);
                });
            }
            if should_close {
                ui.close();
            }

            let mut child_state: ContentLevelState =
                ctx.data(|d| d.get_temp(child_level)).unwrap_or_default();
            if child_state
                .open
                .is_some_and(|open| !openers.contains(&open))
            {
                child_state.open = None;
            }
            if child_state.focus_first {
                if let Some(first) = crate::a11y::first_focusable(&ctx, layer, true) {
                    ctx.memory_mut(|m| m.request_focus(first));
                    child_state.focus_first = false;
                }
            }
            ctx.data_mut(|d| d.insert_temp(child_level, child_state.clone()));

            // Keyboard: Escape, or Left with focus in this submenu, closes
            // the deepest open submenu and returns focus to its row.
            let deepest = child_state.open.is_none();
            let focus_inside = ctx
                .memory(|m| m.focused())
                .and_then(|f| crate::a11y::widget_layer(&ctx, f))
                == Some(layer);
            let escape = deepest && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            let left = deepest
                && focus_inside
                && !ctx.text_edit_focused()
                && ctx.input(|i| i.modifiers.is_none() && i.key_pressed(Key::ArrowLeft));
            let mut close_child = escape || left;

            // Pointer: resting elsewhere on this level closes the submenu,
            // unless the pointer is on its way to it.
            let pointer = ctx.input(|i| {
                (
                    i.pointer.hover_pos(),
                    i.pointer.delta() != Vec2::ZERO,
                    i.pointer.is_moving_towards_rect(&child_rect),
                )
            });
            let (hover, moved, towards) = pointer;
            let elsewhere = hover.is_some_and(|p| {
                level.surface.contains(p) && !response.rect.contains(p) && !child_rect.contains(p)
            });
            if elsewhere && !towards && (moved || state.away_since.is_some()) {
                let since = *state.away_since.get_or_insert(now);
                if now - since >= SUBMENU_HOVER_DELAY {
                    close_child = true;
                } else {
                    ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                        SUBMENU_HOVER_DELAY - (now - since),
                    ));
                }
            } else {
                state.away_since = None;
                if towards {
                    ctx.request_repaint();
                }
            }

            if close_child {
                state.open = None;
                state.away_since = None;
                if escape || left {
                    ctx.memory_mut(|m| {
                        m.move_focus(FocusDirection::None);
                        m.request_focus(id);
                    });
                }
            }
            shown = Some(egui::InnerResponse::new(inner, surface));
        }
        ctx.data_mut(|d| d.insert_temp(level.level, state));
        (response, shown)
    }
}

#[derive(Clone, Debug, Default)]
struct TopState {
    frames_open: u32,
    restore_focus: Option<Id>,
    /// Custom content still has to give focus to its first focusable
    /// widget (opened from the keyboard, or `FocusState::FirstItem`).
    focus_first: bool,
}

/// How a menu ends its frame: whether it closes, whether Tab (or
/// Shift+Tab) closed it, and the layers of its surfaces (focus on a widget
/// there counts as focus still in the menu).
struct Close<'l> {
    close: bool,
    tab: Option<FocusDirection>,
    layers: &'l [LayerId],
}

/// Takes a Tab or Shift+Tab press (an open menu closes on either, wherever
/// focus is) and returns the direction it asked for. With focus in one of
/// the menu's `layers`, egui's own focus move is cancelled, so focus does
/// not step through the menu's widgets first.
fn menu_tab(ctx: &Context, layers: &[LayerId]) -> Option<FocusDirection> {
    let direction = ctx.input_mut(|i| {
        // Shift+Tab first: a pattern without Shift also matches with it.
        if i.consume_key(Modifiers::SHIFT, Key::Tab) {
            Some(FocusDirection::Previous)
        } else if i.consume_key(Modifiers::NONE, Key::Tab) {
            Some(FocusDirection::Next)
        } else {
            None
        }
    })?;
    let focus_in_menu = ctx.memory(|m| m.focused()).is_some_and(|f| {
        crate::a11y::widget_layer(ctx, f).is_some_and(|layer| layers.contains(&layer))
    });
    if focus_in_menu {
        ctx.memory_mut(|m| m.move_focus(FocusDirection::None));
    }
    Some(direction)
}

#[derive(Clone, Debug, Default)]
struct LevelState {
    /// Highlighted entry (keyboard or hover).
    active: Option<usize>,
    /// Entry whose submenu is open.
    open_sub: Option<usize>,
    /// Entry the pointer rests on, and since when.
    hover_since: Option<(usize, f64)>,
    typeahead: String,
    typeahead_at: f64,
}

#[derive(Default)]
struct Outcome {
    rects: Vec<Rect>,
    /// The layers of every level shown this frame.
    layers: Vec<LayerId>,
    close_all: bool,
    /// The top-level surface's response.
    surface: Option<Response>,
    /// The top-level items' responses, index-aligned with the entries.
    items: Vec<Option<Response>>,
    /// The top-level item activated this frame.
    activated: Option<usize>,
}

struct LevelConfig<'t> {
    style: &'t ResolvedMenuStyle,
    items: &'t ResolvedItemTheme,
    theme: &'t MaterialTheme,
    segmented: bool,
    typeahead_delay: f64,
    now: f64,
    /// Whether the deepest level reads keys this frame: not on the frame
    /// the menu opens, whose Enter or Space opened it.
    keys: bool,
}

struct AnchorSpec {
    anchor_corner: Corner,
    menu_corner: Corner,
    offset: Vec2,
    no_horizontal_flip: bool,
    no_vertical_flip: bool,
}

fn corner_point(rect: Rect, corner: Corner) -> Pos2 {
    match corner {
        Corner::TopLeft => rect.left_top(),
        Corner::TopRight => rect.right_top(),
        Corner::BottomLeft => rect.left_bottom(),
        Corner::BottomRight => rect.right_bottom(),
    }
}

fn flip_vertical(corner: Corner) -> Corner {
    match corner {
        Corner::TopLeft => Corner::BottomLeft,
        Corner::TopRight => Corner::BottomRight,
        Corner::BottomLeft => Corner::TopLeft,
        Corner::BottomRight => Corner::TopRight,
    }
}

fn flip_horizontal(corner: Corner) -> Corner {
    match corner {
        Corner::TopLeft => Corner::TopRight,
        Corner::TopRight => Corner::TopLeft,
        Corner::BottomLeft => Corner::BottomRight,
        Corner::BottomRight => Corner::BottomLeft,
    }
}

/// The menu rect for `size` attached to `anchor`, flipped to the other
/// side of the anchor when it would leave `screen`, then kept inside the
/// window margins.
fn place_at_anchor(anchor: Rect, size: Vec2, spec: AnchorSpec, screen: Rect) -> Rect {
    let rect_for = |anchor_corner: Corner, menu_corner: Corner| {
        let point = corner_point(anchor, anchor_corner);
        let origin = match menu_corner {
            Corner::TopLeft => point,
            Corner::TopRight => point - Vec2::new(size.x, 0.0),
            Corner::BottomLeft => point - Vec2::new(0.0, size.y),
            Corner::BottomRight => point - size,
        };
        Rect::from_min_size(origin + spec.offset, size)
    };
    let bounds = screen.shrink2(Vec2::new(MENU_HORIZONTAL_MARGIN, 0.0));
    let (mut anchor_corner, mut menu_corner) = (spec.anchor_corner, spec.menu_corner);
    let mut rect = rect_for(anchor_corner, menu_corner);
    let overflow_y =
        |r: Rect| (r.max.y - bounds.max.y).max(0.0) + (bounds.min.y - r.min.y).max(0.0);
    let overflow_x =
        |r: Rect| (r.max.x - bounds.max.x).max(0.0) + (bounds.min.x - r.min.x).max(0.0);
    if !spec.no_vertical_flip && overflow_y(rect) > 0.0 {
        let flipped = rect_for(flip_vertical(anchor_corner), flip_vertical(menu_corner));
        if overflow_y(flipped) < overflow_y(rect) {
            anchor_corner = flip_vertical(anchor_corner);
            menu_corner = flip_vertical(menu_corner);
            rect = flipped;
        }
    }
    if !spec.no_horizontal_flip && overflow_x(rect) > 0.0 {
        let flipped = rect_for(flip_horizontal(anchor_corner), flip_horizontal(menu_corner));
        if overflow_x(flipped) < overflow_x(rect) {
            rect = flipped;
        }
    }
    keep_inside(rect, screen)
}

/// Moves `rect` inside the window margins (shrinking its height when the
/// window is too short; the menu then scrolls).
fn keep_inside(rect: Rect, screen: Rect) -> Rect {
    let vertical_margin = if screen.height() > 4.0 * MENU_VERTICAL_MARGIN {
        MENU_VERTICAL_MARGIN
    } else {
        0.0
    };
    let bounds = screen.shrink2(Vec2::new(MENU_HORIZONTAL_MARGIN, vertical_margin));
    let height = rect.height().min(bounds.height().max(0.0));
    let width = rect.width();
    let x = rect
        .min
        .x
        .min(bounds.max.x - width)
        .max(bounds.min.x.min(rect.min.x));
    let y = rect.min.y.min(bounds.max.y - height).max(bounds.min.y);
    Rect::from_min_size(Pos2::new(x, y), Vec2::new(width, height))
}

/// Laid-out text of one item.
struct ItemText {
    label: Arc<Galley>,
    supporting: Option<Arc<Galley>>,
    trailing: Option<Arc<Galley>>,
}

fn label_style(items: &ResolvedItemTheme) -> crate::tokens::TypeStyle {
    let mut style = items.label_role.style();
    if let Some(size) = items.text_size {
        style.size = size;
    }
    style
}

fn layout_text(ctx: &Context, text: &str, role: crate::tokens::TypeStyle) -> Arc<Galley> {
    let job = role.layout_job(ctx, text, Color32::PLACEHOLDER);
    ctx.fonts_mut(|f| f.layout_job(job))
}

fn item_text(ctx: &Context, item: &MenuItem<'_>, items: &ResolvedItemTheme) -> ItemText {
    let trailing_role = if items.expressive {
        // SegmentedMenuTokens.ItemTrailingSupportingTextFont.
        TypeRole::LabelSmall
    } else {
        items.label_role
    };
    ItemText {
        label: layout_text(ctx, &item.text, label_style(items)),
        supporting: item
            .supporting_text
            .as_deref()
            // SegmentedMenuTokens.ItemSupportingTextFont.
            .map(|t| layout_text(ctx, t, TypeRole::BodyMedium.style())),
        trailing: item
            .trailing_text
            .as_deref()
            .map(|t| layout_text(ctx, t, trailing_role.style())),
    }
}

fn has_leading(item: &MenuItem<'_>) -> bool {
    item.leading_icon.is_some()
        || match item.kind {
            ItemKind::Plain => false,
            ItemKind::Check(_) | ItemKind::BoundCheck(_) | ItemKind::Radio(_) => true,
        }
}

fn has_trailing_icon(item: &MenuItem<'_>) -> bool {
    item.trailing_icon.is_some() || !item.submenu.is_empty()
}

fn item_height(item: &MenuItem<'_>, items: &ResolvedItemTheme) -> f32 {
    if item.supporting_text.is_some() {
        let label = label_style(items).line_height * items.type_scale;
        let supporting = TypeRole::BodyMedium.style().line_height * items.type_scale;
        (ITEM_VERTICAL_SPACE * 2.0 + label + supporting).max(items.min_height)
    } else {
        items.min_height
    }
}

/// Heights of every row, in entry order.
fn row_heights(entries: &[MenuEntry<'_>], items: &ResolvedItemTheme, segmented: bool) -> Vec<f32> {
    entries
        .iter()
        .map(|entry| match entry {
            MenuEntry::Item(item) => {
                item_height(item, items)
                    + if item.divider_after {
                        divider_height(segmented)
                    } else {
                        0.0
                    }
            }
            MenuEntry::Divider => divider_height(segmented),
            MenuEntry::Group(_) => GROUP_LABEL_HEIGHT,
        })
        .collect()
}

fn divider_height(segmented: bool) -> f32 {
    if segmented {
        SEGMENTED_GAP + 2.0 * GROUP_PADDING
    } else {
        DIVIDER_THICKNESS + 2.0 * DIVIDER_SPACE
    }
}

/// The content width an item needs (between the item's own edges).
fn item_width(item: &MenuItem<'_>, text: &ItemText, items: &ResolvedItemTheme, lead: bool) -> f32 {
    let pad = items.padding_horizontal;
    let mut width = pad * 2.0;
    if lead {
        width += items.icon_size + ITEM_HORIZONTAL_PADDING;
    }
    let supporting = text.supporting.as_ref().map_or(0.0, |g| g.size().x);
    width += text.label.size().x.max(supporting);
    if let Some(trailing) = &text.trailing {
        width += ITEM_HORIZONTAL_PADDING + trailing.size().x;
    }
    if has_trailing_icon(item) {
        width += ITEM_HORIZONTAL_PADDING + items.icon_size;
    }
    width
}

/// Horizontal inset of items from the container edge.
fn item_inset(config: &LevelConfig<'_>) -> f32 {
    if config.items.expressive {
        GROUP_PADDING
    } else {
        0.0
    }
}

fn level_size(ctx: &Context, entries: &[MenuEntry<'_>], config: &LevelConfig<'_>) -> Vec2 {
    let lead = entries.iter().any(|e| match e {
        MenuEntry::Item(item) => has_leading(item),
        MenuEntry::Divider | MenuEntry::Group(_) => false,
    });
    let content = entries
        .iter()
        .map(|entry| match entry {
            MenuEntry::Item(item) => item_width(
                item,
                &item_text(ctx, item, config.items),
                config.items,
                lead,
            ),
            MenuEntry::Group(label) => {
                layout_text(ctx, label, TypeRole::LabelMedium.style())
                    .size()
                    .x
                    + 2.0 * config.items.padding_horizontal
            }
            MenuEntry::Divider => 0.0,
        })
        .fold(0.0, f32::max);
    let width =
        (content + 2.0 * item_inset(config)).clamp(config.style.min_width, config.style.max_width);
    let height = row_heights(entries, config.items, config.segmented)
        .iter()
        .sum::<f32>()
        + 2.0 * config.style.padding;
    Vec2::new(width, height)
}

/// Index of the next enabled item after `from` (or the first, when `from`
/// is `None`), stepping by `step` (+1 or -1) and wrapping.
fn next_enabled(entries: &[MenuEntry<'_>], from: Option<usize>, step: isize) -> Option<usize> {
    let count = entries.len();
    if count == 0 {
        return None;
    }
    let len = count as isize;
    let start = match from {
        Some(index) => index as isize,
        None if step > 0 => -1,
        None => len,
    };
    (1..=len)
        .map(|k| (start + k * step).rem_euclid(len) as usize)
        .find(|&i| is_enabled_item(entries, i))
}

fn is_enabled_item(entries: &[MenuEntry<'_>], index: usize) -> bool {
    matches!(entries.get(index), Some(MenuEntry::Item(item)) if item.enabled)
}

/// Mirrors `rect` within `row` for right-to-left layouts.
fn mirror(rect: Rect, row: Rect, direction: LayoutDirection) -> Rect {
    match direction {
        LayoutDirection::Ltr => rect,
        LayoutDirection::Rtl => {
            let min_x = row.min.x + row.max.x - rect.max.x;
            Rect::from_min_size(Pos2::new(min_x, rect.min.y), rect.size())
        }
    }
}

fn paint_radio(painter: &egui::Painter, rect: Rect, selected: bool, color: Color32) {
    // The radio_button glyph: a 20-unit ring of 2 units around a 10-unit dot.
    let center = rect.center();
    let scale = rect.width() / 24.0;
    painter.circle_stroke(center, 9.0 * scale, Stroke::new(2.0 * scale, color));
    if selected {
        painter.circle_filled(center, 5.0 * scale, color);
    }
}

/// What the keyboard asked the level to do this frame.
#[derive(Default)]
struct Keys {
    activate: bool,
    open_sub: bool,
    close_sub: bool,
    escape: bool,
}

/// Reads this level's keys (only the deepest open level does).
fn handle_keys(
    ctx: &Context,
    entries: &[MenuEntry<'_>],
    state: &mut LevelState,
    config: &LevelConfig<'_>,
) -> Keys {
    let none = Modifiers::NONE;
    let (open_key, close_key) = match config.theme.layout_direction {
        LayoutDirection::Ltr => (Key::ArrowRight, Key::ArrowLeft),
        LayoutDirection::Rtl => (Key::ArrowLeft, Key::ArrowRight),
    };
    let mut keys = Keys::default();
    let mut typed = String::new();
    ctx.input_mut(|i| {
        if i.consume_key(none, Key::ArrowDown) {
            state.active = next_enabled(entries, state.active, 1);
        }
        if i.consume_key(none, Key::ArrowUp) {
            state.active = next_enabled(entries, state.active, -1);
        }
        if i.consume_key(none, Key::Home) {
            state.active = next_enabled(entries, None, 1);
        }
        if i.consume_key(none, Key::End) {
            state.active = next_enabled(entries, None, -1);
        }
        keys.activate = i.consume_key(none, Key::Enter) || i.consume_key(none, Key::Space);
        keys.open_sub = i.consume_key(none, open_key);
        keys.close_sub = i.consume_key(none, close_key);
        keys.escape = i.consume_key(none, Key::Escape);
        i.events.retain(|event| {
            if let Event::Text(text) = event {
                typed.push_str(text);
                false
            } else {
                true
            }
        });
    });
    let typed = typed.trim().to_lowercase();
    if !typed.is_empty() {
        if config.now - state.typeahead_at > config.typeahead_delay {
            state.typeahead.clear();
        }
        state.typeahead.push_str(&typed);
        state.typeahead_at = config.now;
        // A repeated single letter cycles through the items starting with it.
        let cycling = state.typeahead.chars().count() == 1;
        let start = if cycling {
            state.active
        } else {
            state.active.map(|a| a.saturating_sub(1))
        };
        let count = entries.len();
        let begin = start.map_or(0, |s| s + 1);
        let found = (0..count).map(|k| (begin + k) % count.max(1)).find(|&i| {
            matches!(entries.get(i), Some(MenuEntry::Item(item))
                if item.enabled && item.text.to_lowercase().starts_with(state.typeahead.as_str()))
        });
        if found.is_some() {
            state.active = found;
        }
    }
    keys
}

/// Draws one menu level (and its open submenu, recursively). Returns
/// whether this level asks to close itself (Left/Escape in a submenu, or
/// Escape at the top).
fn show_level(
    ctx: &Context,
    root: Id,
    path: &[usize],
    entries: &mut [MenuEntry<'_>],
    (anchor, rect): (Rect, Rect),
    config: &LevelConfig<'_>,
    outcome: &mut Outcome,
) -> bool {
    let id = level_id(root, path);
    let opacity = menu_enter(ctx, id, anchor, rect);
    outcome
        .layers
        .push(LayerId::new(egui::Order::Foreground, id));
    let mut state: LevelState = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
    let direction = config.theme.layout_direction;
    let is_deepest = state.open_sub.is_none();
    let keys = if is_deepest && config.keys {
        handle_keys(ctx, entries, &mut state, config)
    } else {
        Keys::default()
    };
    let mut close_self = keys.escape || (keys.close_sub && !path.is_empty());

    let heights = row_heights(entries, config.items, config.segmented);
    let lead = entries.iter().any(|e| match e {
        MenuEntry::Item(item) => has_leading(item),
        MenuEntry::Divider | MenuEntry::Group(_) => false,
    });
    let texts: Vec<Option<ItemText>> = entries
        .iter()
        .map(|entry| match entry {
            MenuEntry::Item(item) => Some(item_text(ctx, item, config.items)),
            MenuEntry::Divider | MenuEntry::Group(_) => None,
        })
        .collect();

    let style = config.style;
    let items = config.items;
    let pad = style.padding;
    let inset = item_inset(config);
    let mut clicked: Option<usize> = None;
    let mut hovered_row: Option<usize> = None;
    let mut row_rects: Vec<Rect> = Vec::with_capacity(entries.len());

    egui::Area::new(id)
        // The crate animates this surface itself (and honours reduced
        // motion), so egui's own fade-in stays off.
        .fade_in(false)
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
        .interactable(true)
        .show(ctx, |ui| {
            ui.multiply_opacity(opacity);
            let container = rect;
            let content_height: f32 = heights.iter().sum::<f32>() + 2.0 * pad;
            let corner = CornerRadius::same(style.corner_radius.round().clamp(0.0, 255.0) as u8);
            let painter = ui.painter().clone();
            if config.segmented {
                // One container per group, separated by gaps: painted per
                // group below.
            } else {
                paint_elevation(
                    &painter,
                    container,
                    corner,
                    style.elevation,
                    style.shadow_color,
                );
                painter.rect_filled(container, corner, style.background_color);
            }
            let (menu_rect, menu_response) =
                ui.allocate_exact_size(container.size(), Sense::hover());
            crate::a11y::describe(&menu_response, Role::Menu, true, "", None);
            if path.is_empty() {
                outcome.surface = Some(menu_response.clone());
            }

            if config.segmented {
                paint_segment_groups(&painter, entries, &heights, menu_rect, config);
            }

            let scroll = content_height > container.height() + 0.5;
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(menu_rect)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            child.set_clip_rect(menu_rect.intersect(ui.clip_rect()));
            let mut draw_rows = |ui: &mut Ui| {
                ui.spacing_mut().item_spacing = Vec2::ZERO;
                ui.add_space(pad);
                for (index, entry) in entries.iter_mut().enumerate() {
                    let height = heights.get(index).copied().unwrap_or(0.0);
                    let (row, _) = ui
                        .allocate_exact_size(Vec2::new(menu_rect.width(), height), Sense::hover());
                    row_rects.push(row);
                    match entry {
                        MenuEntry::Divider => {
                            if !config.segmented {
                                let y = row.center().y;
                                let line = Rect::from_min_max(
                                    Pos2::new(row.min.x, y - DIVIDER_THICKNESS / 2.0),
                                    Pos2::new(row.max.x, y + DIVIDER_THICKNESS / 2.0),
                                );
                                ui.painter().rect_filled(
                                    line,
                                    0.0,
                                    config.theme.color(ColorRole::OutlineVariant),
                                );
                            }
                        }
                        MenuEntry::Group(label) => {
                            let galley = layout_text(ctx, label, TypeRole::LabelMedium.style());
                            let text_rect = Rect::from_min_size(
                                Pos2::new(
                                    row.min.x + inset + items.padding_horizontal,
                                    row.center().y - galley.size().y / 2.0,
                                ),
                                galley.size(),
                            );
                            let text_rect = mirror(text_rect, row, direction);
                            ui.painter()
                                .galley(text_rect.min, galley, items.supporting_color);
                        }
                        MenuEntry::Item(item) => {
                            let Some(Some(text)) = texts.get(index) else {
                                continue;
                            };
                            let item_rect = Rect::from_min_size(
                                Pos2::new(row.min.x + inset, row.min.y),
                                Vec2::new(row.width() - 2.0 * inset, item_height(item, items)),
                            );
                            let response = ui.interact(
                                item_rect,
                                id.with(("item", index)),
                                crate::a11y::sense(item.enabled, Sense::click()),
                            );
                            let (role, checked) = match &item.kind {
                                ItemKind::Plain => (Role::MenuItem, None),
                                ItemKind::Check(on) => (Role::MenuItemCheckBox, Some(*on)),
                                ItemKind::BoundCheck(on) => (Role::MenuItemCheckBox, Some(**on)),
                                ItemKind::Radio(on) => (Role::MenuItemRadio, Some(*on)),
                            };
                            crate::a11y::describe(
                                &response,
                                role,
                                item.enabled,
                                &item.text,
                                checked,
                            );
                            if response.hovered() && item.enabled {
                                hovered_row = Some(index);
                            }
                            if response.clicked() {
                                clicked = Some(index);
                            }
                            if path.is_empty() {
                                if let Some(slot) = outcome.items.get_mut(index) {
                                    *slot = Some(response.clone());
                                }
                            }
                            let active = state.active == Some(index);
                            if active && scroll && is_deepest {
                                response.scroll_to_me(None);
                            }
                            paint_item(
                                ui,
                                item,
                                text,
                                item_rect,
                                &response,
                                active,
                                state.open_sub == Some(index),
                                lead,
                                config,
                            );
                            if active && is_deepest {
                                // Keyboard focus follows the highlight, so
                                // screen readers announce it; the arrow keys
                                // stay with the menu.
                                let item_id = response.id;
                                ctx.memory_mut(|m| {
                                    m.request_focus(item_id);
                                    m.set_focus_lock_filter(
                                        item_id,
                                        EventFilter {
                                            tab: true,
                                            horizontal_arrows: true,
                                            vertical_arrows: true,
                                            escape: true,
                                        },
                                    );
                                });
                            }
                            if item.divider_after {
                                let y = item_rect.max.y + divider_height(config.segmented) / 2.0;
                                if !config.segmented {
                                    let line = Rect::from_min_max(
                                        Pos2::new(row.min.x, y - DIVIDER_THICKNESS / 2.0),
                                        Pos2::new(row.max.x, y + DIVIDER_THICKNESS / 2.0),
                                    );
                                    ui.painter().rect_filled(
                                        line,
                                        0.0,
                                        config.theme.color(ColorRole::OutlineVariant),
                                    );
                                }
                            }
                        }
                    }
                }
                ui.add_space(pad);
            };
            if scroll {
                egui::ScrollArea::vertical()
                    .id_salt(id.with("scroll"))
                    .max_height(menu_rect.height())
                    .auto_shrink([false, false])
                    .show(&mut child, |ui| draw_rows(ui));
            } else {
                draw_rows(&mut child);
            }
        });
    outcome.rects.push(rect);

    // Pointer: hovering highlights; resting opens a submenu (hover intent).
    if let Some(index) = hovered_row {
        state.active = Some(index);
        match state.hover_since {
            Some((row, _)) if row == index => {}
            Some(_) | None => state.hover_since = Some((index, config.now)),
        }
    } else {
        state.hover_since = None;
    }
    if let Some((row, since)) = state.hover_since {
        if config.now - since >= SUBMENU_HOVER_DELAY && state.open_sub != Some(row) {
            let has_sub =
                matches!(entries.get(row), Some(MenuEntry::Item(item)) if !item.submenu.is_empty());
            state.open_sub = if has_sub { Some(row) } else { None };
            if has_sub {
                reset_level(ctx, root, path, row);
            }
        } else if state.open_sub != Some(row) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(SUBMENU_HOVER_DELAY));
        }
    }

    // Keyboard and click activation.
    let keyboard_target = if keys.activate || keys.open_sub {
        state.active
    } else {
        None
    };
    for (index, from_keyboard) in [(clicked, false), (keyboard_target, true)]
        .into_iter()
        .filter_map(|(i, k)| i.map(|i| (i, k)))
    {
        let Some(MenuEntry::Item(item)) = entries.get_mut(index) else {
            continue;
        };
        if !item.enabled {
            continue;
        }
        if !item.submenu.is_empty() {
            if state.open_sub != Some(index) {
                state.open_sub = Some(index);
                reset_level(ctx, root, path, index);
            }
            if from_keyboard {
                let child_id = level_id(root, &child_path(path, index));
                let first = next_enabled(&item.submenu, None, 1);
                ctx.data_mut(|d| {
                    d.insert_temp(
                        child_id,
                        LevelState {
                            active: first,
                            ..LevelState::default()
                        },
                    );
                });
            }
            continue;
        }
        if from_keyboard && !keys.activate {
            // Right arrow on an item without a submenu does nothing.
            continue;
        }
        match &mut item.kind {
            ItemKind::BoundCheck(on) => **on = !**on,
            ItemKind::Plain | ItemKind::Check(_) | ItemKind::Radio(_) => {}
        }
        if let Some(action) = item.action.as_mut() {
            action();
        }
        if path.is_empty() {
            outcome.activated = Some(index);
        }
        if !item.keep_open {
            outcome.close_all = true;
        }
    }

    // The open submenu, beside its item.
    if let Some(sub_index) = state.open_sub {
        let anchor_row = row_rects.get(sub_index).copied();
        match (entries.get_mut(sub_index), anchor_row) {
            (Some(MenuEntry::Item(item)), Some(row)) if !item.submenu.is_empty() => {
                let sub_path = child_path(path, sub_index);
                let size = level_size(ctx, &item.submenu, config);
                let sub_rect = place_submenu(rect, row, size, ctx.content_rect(), direction, pad);
                if show_level(
                    ctx,
                    root,
                    &sub_path,
                    &mut item.submenu,
                    (row, sub_rect),
                    config,
                    outcome,
                ) {
                    state.open_sub = None;
                    state.active = Some(sub_index);
                }
            }
            (Some(_) | None, _) => state.open_sub = None,
        }
    }

    if keys.escape && path.is_empty() {
        close_self = true;
    }
    ctx.data_mut(|d| d.insert_temp(id, state));
    close_self
}

fn child_path(path: &[usize], index: usize) -> Vec<usize> {
    let mut child = path.to_vec();
    child.push(index);
    child
}

/// Clears the state of the submenu at `index`, and below it.
fn reset_level(ctx: &Context, root: Id, path: &[usize], index: usize) {
    let child = level_id(root, &child_path(path, index));
    ctx.data_mut(|d| d.remove::<LevelState>(child));
}

/// Places a submenu beside `row` of the parent menu at `parent`, on the
/// end side, or the start side when it would not fit.
fn place_submenu(
    parent: Rect,
    row: Rect,
    size: Vec2,
    screen: Rect,
    direction: LayoutDirection,
    pad: f32,
) -> Rect {
    let top = row.min.y - pad;
    let after = Rect::from_min_size(Pos2::new(parent.max.x, top), size);
    let before = Rect::from_min_size(Pos2::new(parent.min.x - size.x, top), size);
    let (preferred, other) = match direction {
        LayoutDirection::Ltr => (after, before),
        LayoutDirection::Rtl => (before, after),
    };
    let fits = |r: Rect| r.min.x >= screen.min.x && r.max.x <= screen.max.x;
    let chosen = if fits(preferred) || !fits(other) {
        preferred
    } else {
        other
    };
    keep_inside(chosen, screen)
}

/// The vertical extent of each group container in a segmented menu.
fn group_spans(
    entries: &[MenuEntry<'_>],
    heights: &[f32],
    menu_rect: Rect,
    pad: f32,
    items: &ResolvedItemTheme,
) -> Vec<(f32, f32)> {
    // Group spans [top, bottom) between dividers. A divider row is
    // GROUP_PADDING + SEGMENTED_GAP + GROUP_PADDING tall: the end of one
    // group's padding, the gap, the start of the next group's padding.
    let mut spans: Vec<(f32, f32)> = Vec::new();
    let mut y = menu_rect.min.y + pad;
    let mut start = menu_rect.min.y;
    let mut has_rows = false;
    for (entry, height) in entries.iter().zip(heights) {
        let break_at = match entry {
            MenuEntry::Divider => Some(y),
            MenuEntry::Item(item) if item.divider_after => Some(y + item_height(item, items)),
            MenuEntry::Item(_) | MenuEntry::Group(_) => None,
        };
        let is_item_break = matches!(entry, MenuEntry::Item(_));
        y += height;
        match break_at {
            Some(at) => {
                if has_rows || is_item_break {
                    spans.push((start, at + GROUP_PADDING));
                }
                start = at + GROUP_PADDING + SEGMENTED_GAP;
                has_rows = false;
            }
            None => has_rows = true,
        }
    }
    if has_rows {
        spans.push((start, y + pad));
    }
    spans
}

/// Paints the per-group containers of a segmented menu.
fn paint_segment_groups(
    painter: &egui::Painter,
    entries: &[MenuEntry<'_>],
    heights: &[f32],
    menu_rect: Rect,
    config: &LevelConfig<'_>,
) {
    let spans = group_spans(
        entries,
        heights,
        menu_rect,
        config.style.padding,
        config.items,
    );
    // SegmentedMenuTokens.ContainerShape (outer corners, CornerLarge) and
    // GroupShape (inner corners, CornerSmall).
    let outer = config.style.corner_radius.round().clamp(0.0, 255.0) as u8;
    let inner = 8;
    let count = spans.len();
    for (i, (top, bottom)) in spans.into_iter().enumerate() {
        let rect = Rect::from_min_max(
            Pos2::new(menu_rect.min.x, top.max(menu_rect.min.y)),
            Pos2::new(menu_rect.max.x, bottom.min(menu_rect.max.y)),
        );
        let first = i == 0;
        let last = i + 1 == count;
        let corners = CornerRadius {
            nw: if first { outer } else { inner },
            ne: if first { outer } else { inner },
            sw: if last { outer } else { inner },
            se: if last { outer } else { inner },
        };
        paint_elevation(
            painter,
            rect,
            corners,
            config.style.elevation,
            config.style.shadow_color,
        );
        painter.rect_filled(rect, corners, config.style.background_color);
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "private painter; every input is used"
)]
fn paint_item(
    ui: &Ui,
    item: &MenuItem<'_>,
    text: &ItemText,
    rect: Rect,
    response: &Response,
    active: bool,
    submenu_open: bool,
    lead: bool,
    config: &LevelConfig<'_>,
) {
    let items = config.items;
    let painter = ui.painter();
    let direction = config.theme.layout_direction;
    let selected = match &item.kind {
        ItemKind::Plain => false,
        ItemKind::Check(on) | ItemKind::Radio(on) => *on,
        ItemKind::BoundCheck(on) => **on,
    };
    // Expressive menus fill selected items; the baseline menu marks them
    // with the check or radio only.
    let filled = selected && items.expressive;
    let (label_color, icon_color, supporting_color) = if !item.enabled {
        (
            items.disabled_foreground_color,
            items.disabled_icon_color,
            items.disabled_foreground_color,
        )
    } else if filled {
        (
            items.selected_content,
            items.selected_content,
            items.selected_content,
        )
    } else {
        (
            items.foreground_color,
            items.icon_color,
            items.supporting_color,
        )
    };
    // SegmentedMenuTokens.ItemShape (CornerExtraSmall) and ItemSelectedShape
    // (CornerMedium); baseline items are square.
    let corner = if !items.expressive {
        CornerRadius::ZERO
    } else if filled {
        CornerRadius::same(12)
    } else {
        CornerRadius::same(4)
    };
    if filled {
        let container = if item.enabled {
            items.selected_container
        } else {
            items
                .selected_container
                .gamma_multiply(DISABLED_CONTENT_OPACITY)
        };
        painter.rect_filled(rect, corner, container);
    }
    if item.enabled {
        let state = InteractionState::from_response(response);
        // The ripple shows the press, except under reduced motion.
        let pressed_layer = state.pressed && crate::tokens::motion::reduce_motion(&response.ctx);
        let target = if pressed_layer {
            items.pressed_overlay_opacity
        } else if active || submenu_open {
            FOCUS_OPACITY.max(if state.hovered {
                items.hover_overlay_opacity
            } else {
                0.0
            })
        } else if state.hovered {
            items.hover_overlay_opacity
        } else {
            0.0
        };
        let layer_state = InteractionState {
            focused: state.focused || active || submenu_open,
            pressed: pressed_layer,
            ..state
        };
        let opacity = crate::tokens::state::animate_state_layer_to(
            &response.ctx,
            response.id,
            layer_state,
            target,
        );
        if opacity > 0.0 {
            painter.rect_filled(rect, corner, label_color.gamma_multiply(opacity));
        }
        painter.extend(crate::paint::ripple_shapes_at(
            &response.ctx,
            response.id,
            (rect, corner),
            label_color,
            items.pressed_overlay_opacity,
            state.pressed,
            response.interact_pointer_pos(),
        ));
        if response.has_focus() && response.ctx.memory(|m| m.focused()) == Some(response.id) {
            let ring =
                rect.shrink(crate::paint::FOCUS_RING_OFFSET + crate::paint::FOCUS_RING_WIDTH);
            paint_focus_ring(
                painter,
                ring,
                corner,
                config.theme.color(ColorRole::Secondary),
            );
        }
    }

    let pad = items.padding_horizontal;
    let icon = items.icon_size;
    let mut x = rect.min.x + pad;
    let center_y = rect.center().y;
    let icon_rect =
        |x: f32| Rect::from_min_size(Pos2::new(x, center_y - icon / 2.0), Vec2::splat(icon));
    if lead {
        let slot = mirror(icon_rect(x), rect, direction);
        match &item.kind {
            ItemKind::Check(on) if *on => {
                crate::segmented_button::paint_check(painter, slot, icon_color)
            }
            ItemKind::BoundCheck(on) if **on => {
                crate::segmented_button::paint_check(painter, slot, icon_color);
            }
            ItemKind::Radio(on) => paint_radio(painter, slot, *on, icon_color),
            ItemKind::Plain | ItemKind::Check(_) | ItemKind::BoundCheck(_) => {
                if let Some(name) = &item.leading_icon {
                    painter.text(
                        slot.center(),
                        Align2::CENTER_CENTER,
                        material_symbol_text(name),
                        egui::FontId::proportional(icon),
                        icon_color,
                    );
                }
            }
        }
        x += icon + ITEM_HORIZONTAL_PADDING;
    }

    // Trailing elements, from the end inwards.
    let mut end = rect.max.x - pad;
    let trailing_icon = if item.submenu.is_empty() {
        item.trailing_icon.clone()
    } else {
        Some(
            match direction {
                LayoutDirection::Ltr => "arrow_right",
                LayoutDirection::Rtl => "arrow_left",
            }
            .to_owned(),
        )
    };
    if let Some(name) = trailing_icon {
        let slot = mirror(icon_rect(end - icon), rect, direction);
        painter.text(
            slot.center(),
            Align2::CENTER_CENTER,
            material_symbol_text(&name),
            egui::FontId::proportional(icon),
            icon_color,
        );
        end -= icon + ITEM_HORIZONTAL_PADDING;
    }
    if let Some(trailing) = &text.trailing {
        let size = trailing.size();
        let slot = Rect::from_min_size(Pos2::new(end - size.x, center_y - size.y / 2.0), size);
        let slot = mirror(slot, rect, direction);
        painter.galley(slot.min, trailing.clone(), supporting_color);
        end -= size.x + ITEM_HORIZONTAL_PADDING;
    }

    // Label (and supporting text below it).
    let available = (end - x).max(0.0);
    let label_size = text.label.size();
    let supporting_size = text.supporting.as_ref().map_or(Vec2::ZERO, |g| g.size());
    let block = label_size.y + supporting_size.y;
    let top = center_y - block / 2.0;
    let clip = Rect::from_min_max(
        Pos2::new(x, rect.min.y),
        Pos2::new(x + available, rect.max.y),
    );
    let clip = mirror(clip, rect, direction);
    let text_painter = painter.with_clip_rect(clip.intersect(painter.clip_rect()));
    let label_rect = mirror(
        Rect::from_min_size(Pos2::new(x, top), label_size),
        rect,
        direction,
    );
    text_painter.galley(label_rect.min, text.label.clone(), label_color);
    if let Some(supporting) = &text.supporting {
        let supporting_rect = mirror(
            Rect::from_min_size(Pos2::new(x, top + label_size.y), supporting_size),
            rect,
            direction,
        );
        text_painter.galley(supporting_rect.min, supporting.clone(), supporting_color);
    }
}

impl<'a> MenuItem<'a> {
    /// A menu item showing `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            leading_icon: None,
            trailing_icon: None,
            supporting_text: None,
            trailing_text: None,
            enabled: true,
            divider_after: false,
            keep_open: false,
            kind: ItemKind::Plain,
            submenu: Vec::new(),
            action: None,
        }
    }

    /// A leading icon (a Material Symbols name, e.g. `"content_copy"`).
    pub fn leading_icon(mut self, icon: impl Into<String>) -> Self {
        self.leading_icon = Some(icon.into());
        self
    }

    /// A trailing icon (a Material Symbols name). An item with a submenu
    /// shows the submenu arrow instead.
    pub fn trailing_icon(mut self, icon: impl Into<String>) -> Self {
        self.trailing_icon = Some(icon.into());
        self
    }

    /// A second line of smaller text below the label.
    pub fn supporting_text(mut self, text: impl Into<String>) -> Self {
        self.supporting_text = Some(text.into());
        self
    }

    /// Text at the end of the item, usually a keyboard shortcut.
    pub fn trailing_text(mut self, text: impl Into<String>) -> Self {
        self.trailing_text = Some(text.into());
        self
    }

    /// Enable or disable the menu item. A disabled item cannot be clicked
    /// or highlighted.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Draw a divider after this item.
    pub fn divider_after(mut self, divider: bool) -> Self {
        self.divider_after = divider;
        self
    }

    /// Keep the menu open after this item is activated (for check and
    /// radio items toggled several times in a row).
    pub fn keep_open(mut self, keep_open: bool) -> Self {
        self.keep_open = keep_open;
        self
    }

    /// A check item showing `checked`. Update your state in
    /// [`MenuItem::on_click`], or use [`MenuItem::toggles`].
    pub fn checked(mut self, checked: bool) -> Self {
        self.kind = ItemKind::Check(checked);
        self
    }

    /// A check item bound to `value`: activating it flips the flag.
    pub fn toggles(mut self, value: &'a mut bool) -> Self {
        self.kind = ItemKind::BoundCheck(value);
        self
    }

    /// A radio item showing `selected`. Update your state in
    /// [`MenuItem::on_click`].
    pub fn radio(mut self, selected: bool) -> Self {
        self.kind = ItemKind::Radio(selected);
        self
    }

    /// A cascading submenu, opened on hover, click or the Right arrow.
    pub fn submenu<I>(mut self, items: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<MenuEntry<'a>>,
    {
        self.submenu = items.into_iter().map(Into::into).collect();
        self
    }

    /// The action run when the item is activated (click, Enter or Space).
    pub fn on_click<F>(mut self, f: F) -> Self
    where
        F: FnMut() + 'a,
    {
        self.action = Some(Box::new(f));
        self
    }
}

/// Shorthand for [`MaterialMenu::new`].
///
/// ```rust
/// # egui::__run_test_ui(|ui| {
/// let mut menu_open = false;
/// egui_material3::menu(egui::Id::unique("context_menu"), &mut menu_open).show(ui.ctx());
/// # });
/// ```
pub fn menu(id: impl Into<egui::Id>, open: &mut bool) -> MaterialMenu<'_> {
    MaterialMenu::new(id, open)
}

/// Shorthand for [`MenuItem::new`].
///
/// ```rust
/// let item = egui_material3::menu_item("Copy")
///     .leading_icon("content_copy")
///     .on_click(|| println!("Copy action"));
/// ```
pub fn menu_item<'a>(text: impl Into<String>) -> MenuItem<'a> {
    MenuItem::new(text)
}

/// A full-width Material menu row for egui's own menus and popups
/// (`ui.menu_button`, `response.context_menu`, `egui::Popup::menu`), where
/// the surface and its closing are egui's and only the rows are ours.
///
/// It looks like an item of a [`MaterialMenu`]: leading icon, label,
/// trailing text (a shortcut), state layer, ripple and focus ring, in a
/// 48 dp row (less under a compact theme density, as
/// [`MenuButtonThemeData::min_height`] resolves it) that fills
/// `ui.available_width()`. It is focusable and reports AccessKit's
/// `MenuItem` role. A disabled item paints its content at 38% opacity,
/// has no hover or press state and cannot be clicked. A destructive item
/// paints in the theme's error colour.
///
/// **It never closes the menu.** Clicking it returns a [`Response`] whose
/// `.clicked()` is true; the caller decides, usually with `ui.close()`.
///
/// ```rust
/// # egui::__run_test_ui(|ui| {
/// use egui_material3::MaterialMenuItem;
///
/// ui.menu_button("Edit", |ui| {
///     if ui
///         .add(
///             MaterialMenuItem::new("Delete")
///                 .leading_icon("delete")
///                 .trailing_text("Del")
///                 .destructive(true),
///         )
///         .clicked()
///     {
///         // delete something
///         ui.close();
///     }
/// });
/// # });
/// ```
#[must_use = "Add it to a `Ui` with `ui.add(item)`"]
pub struct MaterialMenuItem {
    text: String,
    leading_icon: Option<String>,
    trailing_text: Option<String>,
    enabled: bool,
    destructive: bool,
}

impl MaterialMenuItem {
    /// A menu row labelled `text`.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            leading_icon: None,
            trailing_text: None,
            enabled: true,
            destructive: false,
        }
    }

    /// A leading icon (a Material Symbols name, e.g. `"content_copy"`).
    pub fn leading_icon(mut self, icon: impl Into<String>) -> Self {
        self.leading_icon = Some(icon.into());
        self
    }

    /// Text at the trailing edge, such as a keyboard shortcut.
    pub fn trailing_text(mut self, text: impl Into<String>) -> Self {
        self.trailing_text = Some(text.into());
        self
    }

    /// Whether the row can be used (default `true`). A disabled row shows
    /// its content at 38% opacity, has no hover state and never reports a
    /// click.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Paints the row in the theme's error colour, for an action that
    /// destroys something (default `false`).
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.destructive = destructive;
        self
    }
}

impl egui::Widget for MaterialMenuItem {
    fn ui(self, ui: &mut Ui) -> Response {
        let ctx = ui.ctx().clone();
        let theme = MaterialTheme::of(&ctx);
        let style = MenuStyle::default().resolve(&theme, MenuVariant::Baseline);
        let mut items = MenuButtonThemeData::default().resolve(&theme, MenuVariant::Baseline);
        if self.destructive {
            let error = theme.color(ColorRole::Error);
            items.foreground_color = error;
            items.icon_color = error;
            items.supporting_color = error;
            let disabled = error.gamma_multiply(DISABLED_CONTENT_OPACITY);
            items.disabled_foreground_color = disabled;
            items.disabled_icon_color = disabled;
        }
        let config = LevelConfig {
            style: &style,
            items: &items,
            theme: &theme,
            segmented: false,
            typeahead_delay: 0.0,
            now: ctx.input(|i| i.time),
            keys: false,
        };
        let mut item = MenuItem::new(self.text).enabled(self.enabled);
        item.leading_icon = self.leading_icon;
        item.trailing_text = self.trailing_text;
        let text = item_text(&ctx, &item, &items);
        let lead = has_leading(&item);
        let width = ui.available_width().max(0.0);
        let (id, rect) = ui.allocate_space(Vec2::new(width, item_height(&item, &items)));
        let response = ui.interact(rect, id, crate::a11y::sense(item.enabled, Sense::click()));
        crate::a11y::describe(&response, Role::MenuItem, item.enabled, &item.text, None);
        paint_item(
            ui, &item, &text, rect, &response, false, false, lead, &config,
        );
        response
    }
}

/// Shows `menu` as the context menu of `response` (secondary click, or
/// the Menu key or Shift+F10 while it has focus). Shorthand for
/// [`MaterialMenu::show_context`].
///
/// ```rust
/// # egui::__run_test_ui(|ui| {
/// use egui_material3::{context_menu, menu_item, MaterialMenu};
///
/// let response = ui.label("Right-click me");
/// context_menu(
///     &response,
///     MaterialMenu::context(egui::Id::unique("label_menu")).item(menu_item("Copy")),
/// );
/// # });
/// ```
pub fn context_menu(response: &Response, menu: MaterialMenu<'_>) -> MenuResponse {
    menu.show_context(response)
}

#[cfg(test)]
mod id_tests {
    use super::*;
    use std::cell::Cell;

    /// Regression test for nikescar/egui-material3#16: two menus at the same
    /// x do not share item ids, so clicking an item of one does not click
    /// the other's.
    #[test]
    fn test_menus_at_same_x_have_distinct_item_ids() {
        let ctx = egui::Context::default();
        let a_clicks = Cell::new(0);
        let b_clicks = Cell::new(0);
        let anchor_a = Rect::from_min_size(Pos2::new(100.0, 50.0), Vec2::new(10.0, 10.0));
        let anchor_b = Rect::from_min_size(Pos2::new(100.0, 400.0), Vec2::new(10.0, 10.0));
        let frame = |events: Vec<egui::Event>| {
            let mut open_a = true;
            let mut open_b = true;
            let input = egui::RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 1200.0))),
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                menu(egui::Id::unique("menu_a"), &mut open_a)
                    .anchor_rect(anchor_a)
                    .stay_open_on_outside_click(true)
                    .item(menu_item("A").on_click(|| a_clicks.set(a_clicks.get() + 1)))
                    .show(ui.ctx());
                menu(egui::Id::unique("menu_b"), &mut open_b)
                    .anchor_rect(anchor_b)
                    .stay_open_on_outside_click(true)
                    .item(menu_item("B").on_click(|| b_clicks.set(b_clicks.get() + 1)))
                    .show(ui.ctx());
            })
            .textures_delta
            .clear();
        };
        // Inside menu A's first item: below the anchor, past the padding.
        let pos = Pos2::new(anchor_a.min.x + 40.0, anchor_a.max.y + 28.0);
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(Vec::new());
        frame(Vec::new());
        frame(vec![egui::Event::PointerMoved(pos), button(true)]);
        frame(vec![button(false)]);
        assert_eq!(a_clicks.get(), 1, "clicking menu A's item should click it");
        assert_eq!(b_clicks.get(), 0, "menu B's item must not be clicked too");
    }

    #[test]
    fn width_is_clamped_to_the_m3_range() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 1000.0));
        let anchor = Rect::from_min_size(Pos2::new(950.0, 100.0), Vec2::new(40.0, 20.0));
        let spec = AnchorSpec {
            anchor_corner: Corner::BottomLeft,
            menu_corner: Corner::TopLeft,
            offset: Vec2::ZERO,
            no_horizontal_flip: false,
            no_vertical_flip: false,
        };
        let rect = place_at_anchor(anchor, Vec2::new(200.0, 100.0), spec, screen);
        assert!(
            rect.max.x <= 1000.0 - MENU_HORIZONTAL_MARGIN,
            "flipped to stay on screen: {rect:?}"
        );
        assert_eq!(
            rect.max.x, anchor.max.x,
            "flipped menu ends at the anchor's right edge"
        );
    }

    #[test]
    fn menu_flips_above_an_anchor_near_the_bottom() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1000.0, 1000.0));
        let anchor = Rect::from_min_size(Pos2::new(100.0, 900.0), Vec2::new(40.0, 20.0));
        let spec = AnchorSpec {
            anchor_corner: Corner::BottomLeft,
            menu_corner: Corner::TopLeft,
            offset: Vec2::ZERO,
            no_horizontal_flip: false,
            no_vertical_flip: false,
        };
        let rect = place_at_anchor(anchor, Vec2::new(200.0, 300.0), spec, screen);
        assert_eq!(
            rect.max.y, anchor.min.y,
            "the menu sits above the anchor: {rect:?}"
        );
    }

    #[test]
    fn next_enabled_skips_disabled_items_and_wraps() {
        let entries: Vec<MenuEntry<'_>> = vec![
            menu_item("a").into(),
            MenuEntry::Divider,
            menu_item("b").enabled(false).into(),
            menu_item("c").into(),
        ];
        assert_eq!(next_enabled(&entries, None, 1), Some(0), "first enabled");
        assert_eq!(
            next_enabled(&entries, Some(0), 1),
            Some(3),
            "skips divider and disabled"
        );
        assert_eq!(next_enabled(&entries, Some(3), 1), Some(0), "wraps forward");
        assert_eq!(
            next_enabled(&entries, Some(0), -1),
            Some(3),
            "wraps backward"
        );
        assert_eq!(next_enabled(&entries, None, -1), Some(3), "last enabled");
    }

    #[test]
    fn item_height_follows_the_theme_density() {
        use crate::Density;
        for (steps, want) in [(0, 48.0), (-2, 40.0), (-4, 32.0), (-5, 28.0)] {
            let theme = MaterialTheme::baseline(false).with_density(Density::new(steps));
            let items = MenuButtonThemeData::default().resolve(&theme, MenuVariant::Baseline);
            let entries: Vec<MenuEntry<'_>> = vec![menu_item("a").into()];
            assert_eq!(
                row_heights(&entries, &items, false),
                vec![want],
                "a menu item at theme density {steps}"
            );
        }
        // An explicit min_height beats the theme.
        let theme = MaterialTheme::baseline(false).with_density(Density::new(-4));
        let data = MenuButtonThemeData {
            min_height: Some(48.0),
            ..Default::default()
        };
        let items = data.resolve(&theme, MenuVariant::Baseline);
        let entries: Vec<MenuEntry<'_>> = vec![menu_item("a").into()];
        assert_eq!(
            row_heights(&entries, &items, false),
            vec![48.0],
            "an explicit min_height wins"
        );
    }

    #[test]
    fn segmented_groups_are_two_dp_apart() {
        let theme = MaterialTheme::baseline(false);
        let items = MenuButtonThemeData::default().resolve(&theme, MenuVariant::Standard);
        let entries: Vec<MenuEntry<'_>> = vec![
            menu_item("a").into(),
            menu_item("b").divider_after(true).into(),
            menu_item("c").into(),
            MenuEntry::Divider,
            menu_item("d").into(),
        ];
        let heights = row_heights(&entries, &items, true);
        let rect = Rect::from_min_size(
            Pos2::ZERO,
            Vec2::new(200.0, heights.iter().sum::<f32>() + 8.0),
        );
        let spans = group_spans(&entries, &heights, rect, GROUP_PADDING, &items);
        assert_eq!(spans.len(), 3, "three groups: {spans:?}");
        for pair in spans.windows(2) {
            if let [(_, end), (start, _)] = pair {
                assert_eq!(start - end, SEGMENTED_GAP, "2 dp between groups: {spans:?}");
            }
        }
        assert_eq!(
            spans.first().map(|s| s.0),
            Some(0.0),
            "first group starts at the top"
        );
        assert_eq!(
            spans.last().map(|s| s.1),
            Some(rect.max.y),
            "last group ends at the bottom"
        );
    }

    #[test]
    fn elevation_rounds_to_the_nearest_level() {
        assert_eq!(elevation_level(3.0), Elevation::Level2, "3 dp is Level2");
        assert_eq!(
            elevation_level(7.0),
            Elevation::Level3,
            "7 dp is nearest Level3"
        );
        assert_eq!(
            elevation_level(40.0),
            Elevation::Level5,
            "large values cap at Level5"
        );
    }
}
