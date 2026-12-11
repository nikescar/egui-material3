//! # egui-material3
//!
//! Material Design 3 components for [egui](https://github.com/emilk/egui),
//! with per-context theming, the Material type scale and Material Symbols
//! icons. Token values (colour roles, type scale, shapes, elevation, state
//! layers, motion durations, easings and springs, component sizes) come from
//! the Jetpack Compose `material3` token files; see [`tokens`].
//!
//! ## Features
//!
//! - **Material 3 components**: buttons, icon buttons, FABs and the FAB menu,
//!   chips, selection controls, sliders, text, number and select fields,
//!   search, menus, dialogs, sheets, snackbars, tooltips, banners, lists,
//!   cards, carousels, navigation, app bars, toolbars, pickers, progress and
//!   loading indicators (see [Components](#components)).
//! - **Per-context themes**: each egui context holds its own
//!   [`MaterialTheme`], light or dark, at Normal, Medium or High contrast,
//!   from Compose's baseline scheme or a Material Theme Builder export, with
//!   theme-derived success and warning colours.
//! - **Motion** from Compose's durations, easings and springs, and a
//!   per-context [reduced-motion](tokens::motion#reduced-motion) flag.
//! - **Typography and icons**: bundled Roboto and Material Symbols, installed
//!   with [`fonts::install`]; glyphs from app fonts as icons
//!   ([`Icon::glyph`]); optional SVG icons and emoji collections.
//! - **Desktop density**: dense controls, 28 and 24 dp text fields, a 36 dp
//!   search bar, and virtualised lists and grids.
//! - **Accessibility**: AccessKit roles, names and states, keyboard focus and
//!   the Material focus ring; right-to-left layouts.
//!
//! ## Quick start
//!
//! Add this to your `Cargo.toml`:
//! ```bash
//! $ cargo add egui-material3
//! ```
//!
//! ### Basic Usage
//!
//! ```rust,ignore
//! use eframe::egui;
//! use egui_material3::{fonts, MaterialButton, MaterialCheckbox, MaterialSwitch, MaterialTheme};
//!
//! fn main() -> eframe::Result<()> {
//!     eframe::run_native(
//!         "Material 3",
//!         eframe::NativeOptions::default(),
//!         Box::new(|cc| {
//!             // Roboto at the type scale's weights, Material Symbols, and the
//!             // type scale mapped into egui's text styles.
//!             fonts::install(&cc.egui_ctx);
//!             // Compose's baseline light scheme for this context's widgets.
//!             MaterialTheme::set(&cc.egui_ctx, MaterialTheme::baseline(false));
//!             Ok(Box::<App>::default())
//!         }),
//!     )
//! }
//!
//! #[derive(Default)]
//! struct App {
//!     checked: bool,
//!     wifi: bool,
//! }
//!
//! impl eframe::App for App {
//!     fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
//!         egui::CentralPanel::default().show(ui, |ui| {
//!             if ui.add(MaterialButton::filled("Save")).clicked() {
//!                 // ...
//!             }
//!             ui.add(MaterialCheckbox::new(&mut self.checked, "Remember me"));
//!             ui.add(MaterialSwitch::new(&mut self.wifi).text("Wi-Fi"));
//!         });
//!     }
//! }
//! ```
//!
//! ## Themes
//!
//! [`MaterialTheme::set`] gives a context's widgets their colours.
//! [`theme::apply_theme_context`] also themes egui's visuals and the type
//! scale, and switches light/dark mode and contrast at runtime:
//!
//! ```rust
//! use egui_material3::theme::{
//!     apply_theme_context, theme_context_of, update_window_background, ContrastLevel, ThemeMode,
//! };
//!
//! # let ctx = &egui::Context::default();
//! let mut settings = theme_context_of(ctx);
//! settings.theme_mode = ThemeMode::Dark;
//! settings.contrast_level = ContrastLevel::High;
//! apply_theme_context(ctx, &settings, None::<fn() -> ThemeMode>);
//! update_window_background(ctx);
//! ```
//!
//! A Theme Builder export loads with [`MaterialTheme::from_theme_file`], or
//! through [`theme::setup_local_theme`] and [`theme::load_themes`]. Custom
//! widgets read colours with `MaterialTheme::of(ctx).color(ColorRole::Primary)`
//! and the [`paint`] helpers.
//!
//! ### Reduced motion
//!
//! [`MaterialTheme::set_reduce_motion`] makes every animation in the crate
//! jump to its end state, in that context only:
//!
//! ```rust
//! use egui_material3::MaterialTheme;
//!
//! # egui::__run_test_ctx(|ctx| {
//! MaterialTheme::set_reduce_motion(ctx, true);
//! # });
//! ```
//!
//! ### Migrating from the global theme API
//!
//! Earlier releases kept one process-wide theme. The functions of that API
//! ([`get_global_color`], [`get_global_color_role`], [`get_global_theme`],
//! [`update_global_theme`], and `theme::set_theme_mode`, `get_theme_mode`,
//! `set_contrast_level`, `get_contrast_level`) still compile, deprecated:
//! they read or change the process-wide default, which only contexts without
//! a theme of their own follow. Their replacements:
//!
//! | Before | Now |
//! |---|---|
//! | `get_global_color("primary")`, `get_global_color_role(role)` | `MaterialTheme::of(ctx).color(ColorRole::Primary)` |
//! | `get_global_theme()` | `theme_context_of(ctx)` or `MaterialTheme::of(ctx)` |
//! | `update_global_theme(settings)` | `apply_theme_context(ctx, &settings, ..)`, or `MaterialTheme::set(ctx, theme)` |
//! | `set_theme_mode` / `set_contrast_level` | change `theme_context_of(ctx)` and pass it to `apply_theme_context` |
//! | `get_theme_mode` / `get_contrast_level` | `theme_context_of(ctx).theme_mode` / `.contrast_level` |
//! | `setup_local_fonts` and `load_fonts` for the symbol font | [`fonts::install`] |
//!
//! ## Components
//!
//! | Group | Components |
//! |---|---|
//! | Buttons | [`MaterialButton`], [`MaterialIconButton`], [`MaterialFab`], [`FabMenu`], [`ButtonGroup`], [`SplitButton`], [`SegmentedButton`] |
//! | Selection | [`MaterialCheckbox`], [`MaterialRadio`], [`MaterialRadioGroup`], [`MaterialSwitch`], [`MaterialSlider`], [`MaterialRangeSlider`], [`MaterialChip`] |
//! | Text input | [`MaterialInput`], [`MaterialNumberField`], [`MaterialSelect`], [`search::MaterialSearch`] |
//! | Pickers | [`date_picker::DatePicker`], [`date_picker::DatePickerDialog`], [`date_picker::DockedDatePicker`], [`time_picker::TimePicker`] |
//! | Menus | [`MaterialMenu`] (submenus, custom content, context menus) |
//! | Navigation | [`NavigationBar`], [`NavigationRail`], [`MaterialDrawer`], [`MaterialTabs`], [`MaterialBreadcrumbs`] |
//! | App bars and toolbars | [`MaterialTopAppBar`], [`MaterialBottomAppBar`], [`MaterialToolbar`], [`MaterialFloatingToolbar`] |
//! | Containment | [`MaterialCard2`], [`MaterialDialog`], [`FullScreenDialog`], [`BottomSheet`], [`SideSheet`], [`MaterialActionSheet`], [`MaterialDivider`] |
//! | Communication | [`MaterialSnackbar`], [`SnackbarHost`], [`MaterialTooltip`], [`RichTooltip`], [`MaterialBanner`], [`MaterialNotification`], [`MaterialBadge`], [`MaterialProgress`], [`LoadingIndicator`] |
//! | Lists and data | [`MaterialList`], [`MaterialDataTable`], [`MaterialTreeView`], [`MaterialTimeline`], [`MaterialDashCounter`], `MaterialSpreadsheet` (`spreadsheet` feature) |
//! | Media and layout | [`MaterialCarousel`], [`MaterialImageList`], [`MaterialLayoutGrid`] |
//! | Icons | [`MaterialIcon`], [`Icon`], [`material_symbol`], [`noto_emoji`] |
//!
//! ## Cargo features
//!
//! No feature is on by default.
//!
//! | Feature | What it adds |
//! |---|---|
//! | `svg` | SVG icons rasterised with resvg (`Icon::Svg`, `MaterialIconButton::svg`, `MaterialFab::svg_data`, the `image_utils` SVG functions). Without it an SVG icon paints nothing and those functions return an error. |
//! | `system-theme` | `theme::detect_os_theme` (and `ThemeMode::Auto`) follows the OS light/dark setting. Without it, it returns `ThemeMode::Light`. |
//! | `symbols_rounded`, `symbols_sharp` | Material Symbols Rounded / Sharp besides Outlined. [`fonts::install_outlined`] registers Outlined only. |
//! | `ondemand` | Online images in [`MaterialImageList`] and Google Fonts downloads. |
//! | `spreadsheet` | `MaterialSpreadsheet`, with an SQLite backend. |
//! | `svg_solar`, `svg_noto`, `svg_twemoji`, `svg_emoji` | Embedded SVG icon and emoji collections (each turns on `svg`). |
//!
//! ## Examples
//!
//! ```bash
//! cargo run --example quickstart                                        # the quick start above
//! cargo run --example stories --features spreadsheet,svg,system-theme   # the component gallery
//! cargo run --example widget_gallery_example
//! cargo run --example nobel_prizes_example
//! ```

pub mod a11y;
pub mod actionsheet;
pub mod badge;
pub mod banner;
pub mod bottom_app_bar;
pub mod bottom_sheet;
pub mod breadcrumbs;
pub mod button;
pub mod button_group;
pub mod card2;
pub mod carousel;
pub mod checkbox;
pub mod chips;
pub mod color;
pub mod dashcounter;
pub mod datatable;
pub mod date_picker;
pub mod dialog;
pub mod divider;
pub mod drawer;
#[cfg(feature = "spreadsheet")]
pub mod egui_smol;
pub mod fab;
pub mod fab_menu;
pub mod floating_toolbar;
pub mod fonts;
pub mod icon;
pub mod iconbutton;
pub mod image_utils;
pub mod imagelist;
pub mod input;
pub mod layoutgrid;
pub mod list;
pub mod loading_indicator;
pub mod material_symbol;
pub mod material_theme;
pub mod menu;
pub mod navigation;
pub mod navigation_bar;
pub mod navigation_rail;
pub mod notification;
pub mod noto_emoji;
pub mod number_field;
pub mod paint;
pub mod progress;
pub mod radio;
pub mod scrim;
pub mod search;
pub mod segmented_button;
pub mod select;
pub mod shapes;
pub mod side_sheet;
pub mod slider;
pub mod snackbar;
pub mod split_button;
pub mod spreadsheet;
#[cfg(feature = "svg_emoji")]
pub mod svg_emoji;
pub mod switch;
pub mod tabs;
pub mod theme;
pub mod time_picker;
pub mod timeline;
pub mod tokens;
pub mod toolbar;
pub mod tooltip;
pub mod topappbar;
mod transition;
pub mod treeview;
pub mod wizard;

// MVVM support module
pub mod mvvm;

#[allow(deprecated)]
pub use badge::BadgeSize;

// The process-wide theme shims, kept so existing callers compile; widgets
// read `MaterialTheme::of(ctx)`.
#[expect(
    deprecated,
    reason = "re-exports the deprecated global-theme shims for existing callers"
)]
pub use theme::{get_global_color, get_global_color_role, get_global_theme, update_global_theme};

pub use {
    actionsheet::{action_sheet, ActionButton, ActionGroup, MaterialActionSheet},
    badge::{badge, badge_dot, BadgeColor, BadgePosition, MaterialBadge},
    banner::{BannerExt, BannerResponse, BannerTone, MaterialBanner},
    bottom_app_bar::{bottom_app_bar, MaterialBottomAppBar, BOTTOM_APP_BAR_HEIGHT},
    bottom_sheet::{BottomSheet, BottomSheetKind, BottomSheetResponse, SheetCloseReason},
    breadcrumbs::{breadcrumbs, MaterialBreadcrumbs},
    button::{ButtonShape, ButtonSize, MaterialButton, MaterialButtonVariant},
    button_group::{ButtonGroup, ButtonGroupResponse},
    card2::{elevated_card2, filled_card2, outlined_card2, Card2Variant, MaterialCard2},
    carousel::{
        carousel, CarouselItem, CarouselItemLayout, CarouselMetrics, CarouselResponse,
        CarouselStrategy, MaterialCarousel,
    },
    checkbox::{checkbox, MaterialCheckbox},
    chips::{
        assist_chip, chip_set, filter_chip, input_chip, suggestion_chip, ChipResponse, ChipVariant,
        MaterialChip,
    },
    dashcounter::{dashcounter, CounterCard, MaterialDashCounter},
    datatable::{
        data_table, CellContent, ColumnWidth, DataTableCell, DataTableColumn, DataTableRow,
        DataTableSource, DataTableState, DataTableTheme, HAlign, MaterialDataTable, RowAction,
        SortDirection, VAlign,
    },
    dialog::{
        dialog, DialogCloseReason, DialogContentStyle, DialogResponse, FullScreenDialog,
        MaterialDialog,
    },
    divider::{divider, vertical_divider, DividerOrientation, MaterialDivider},
    drawer::{
        dismissible_drawer, modal_drawer, permanent_drawer, standard_drawer, DrawerAlignment,
        DrawerHeader, DrawerItem, DrawerSection, DrawerThemeData, DrawerVariant, MaterialDrawer,
    },
    egui::TextEdit, // Re-export egui's TextEdit
    fab::{
        fab_primary, fab_primary_container, fab_secondary, fab_secondary_container, fab_surface,
        fab_tertiary, fab_tertiary_container, ExtendedFabMetrics, FabMetrics, FabSize, FabVariant,
        MaterialFab,
    },
    fab_menu::{FabMenu, FabMenuColors, FabMenuResponse},
    floating_toolbar::{
        floating_toolbar, FloatingToolbarOrientation, FloatingToolbarStyle,
        MaterialFloatingToolbar, FLOATING_TOOLBAR_SIZE,
    },
    icon::{icon, paint_icon, Icon, MaterialIcon},
    iconbutton::{
        icon_button_filled, icon_button_filled_tonal, icon_button_outlined, icon_button_standard,
        icon_button_toggle, IconButtonColors, IconButtonMetrics, IconButtonShape, IconButtonSize,
        IconButtonVariant, IconButtonWidth, MaterialIconButton,
    },
    imagelist::{
        image_list, masonry_image_list, woven_image_list, ImageListItem, ImageListVariant,
        MaterialImageList,
    },
    input::{InputVariant, MaterialInput},
    layoutgrid::{
        debug_layout_grid, layout_grid, GridRow, GridRowsResponse, GridTile, GridTileBar,
        GridTileResponse, MaterialLayoutGrid,
    },
    list::{
        list, list_item, ListItem, ListLeading, ListResponse, ListRowsResponse, ListTileStyle,
        ListTileTitleAlignment, MaterialList, MaterialListState, VisualDensity,
    },
    loading_indicator::LoadingIndicator,
    material_theme::{
        Density, MaterialTheme, MAX_TYPE_SCALE, MIN_TYPE_SCALE, SUCCESS_SEED, WARNING_SEED,
    },
    menu::{
        context_menu, menu, menu_item, Corner, FocusState, MaterialMenu, MaterialMenuItem,
        MenuBarThemeData, MenuButtonThemeData, MenuEntry, MenuItem, MenuResponse, MenuStyle,
        MenuThemeData, MenuVariant, Positioning,
    },
    navigation::{NavigationBadge, NavigationItem},
    navigation_bar::{NavigationBar, NavigationBarVariant},
    navigation_rail::{NavigationRail, RailHeader},
    notification::{
        notification, MaterialNotification, MaterialNotificationWithOffset, NotificationAlign,
    },
    number_field::MaterialNumberField,
    progress::{circular_progress, linear_progress, MaterialProgress, ProgressVariant},
    radio::{
        radio, radio_group, radio_list_tile, ListTileControlAffinity, MaterialRadio,
        MaterialRadioGroup, RadioListTile,
    },
    segmented_button::{Segment, SegmentedButton, SegmentedButtonResponse},
    select::{
        select, MaterialSelect, MaterialValueSelect, MenuAlignment, SelectOption, SelectVariant,
    },
    side_sheet::{SideSheet, SideSheetKind, SideSheetResponse},
    slider::{
        range_slider, slider, MaterialRangeSlider, MaterialSlider, RangeValues, SliderInteraction,
        SliderSize, ThumbShape,
    },
    snackbar::{
        snackbar, snackbar_with_action, MaterialSnackbar, MaterialSnackbarWithOffset,
        SnackBarBehavior, SnackbarDuration, SnackbarHost, SnackbarId, SnackbarOutcome,
        SnackbarPosition, SnackbarResult, SnackbarVisuals,
    },
    split_button::{SplitButton, SplitButtonResponse},
    switch::{switch, MaterialSwitch},
    tabs::{tabs_primary, tabs_secondary, MaterialTabs, TabItem, TabLayout, TabVariant},
    theme::{
        apply_theme_context, theme_context_of, ContrastLevel, MaterialThemeContext,
        MaterialThemeFile, ThemeMode,
    },
    timeline::{
        timeline, MaterialTimeline, TimelineDot, TimelineDotColor, TimelineDotVariant,
        TimelineItem, TimelinePosition,
    },
    tokens::{ColorRole, ColorScheme},
    toolbar::{
        docked_toolbar, scroll_area_id, scroll_area_offset, toolbar, MaterialToolbar,
        ToolbarElevation,
    },
    tooltip::{
        show_tooltip_on_hover, show_tooltip_on_hover_custom, tooltip, with_tooltip,
        MaterialTooltip, RichTooltip, RichTooltipResponse, TooltipAnchor, TooltipPosition,
    },
    topappbar::{
        center_aligned_top_app_bar, large_flexible_top_app_bar, large_top_app_bar,
        medium_flexible_top_app_bar, medium_top_app_bar, top_app_bar, MaterialTopAppBar,
        TopAppBarScrollBehavior, TopAppBarVariant,
    },
    treeview::{tree_view, MaterialTreeView, TreeViewItem, TreeViewState},
    wizard::WizardDialog,
};

#[cfg(feature = "spreadsheet")]
pub use spreadsheet::{
    column, integer_column, number_column, text_column, ColumnDef, ColumnType, FileFormat,
    MaterialSpreadsheet, RowData, SpreadsheetAction, SpreadsheetDataModel,
};
