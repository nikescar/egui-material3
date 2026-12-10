#![doc(hidden)]

use eframe::egui::{self};
use egui_file_dialog::FileDialog;
use egui_material3::theme::{
    load_fonts, load_themes, setup_google_fonts, setup_local_fonts_from_bytes, setup_local_theme,
};
use egui_material3::*;
use std::collections::HashMap;
use std::path::PathBuf;

// Import window modules - reorganized from src/ to examples/stories/ directory structure
mod actionsheet_window;
mod badge_window;
mod bing_wallpaper;
mod breadcrumbs_window;
mod button_window;
mod card2_window;
mod carousel_window;
mod chat_window;
mod checkbox_window;
mod chips_window;
mod dashcounter_window;
mod datatable_window;
mod dialog_window;
mod drawer_window;
mod egui_window;
mod fab_window;
mod iconbutton_window;
mod imagelist_window;
mod input_window;
mod layoutgrid_window;
mod list_window;
mod menu_window;
mod notification_window;
mod pickers_window;
mod progress_window;
mod radio_window;
mod search_window;
mod select_window;
mod slider_window;
mod snackbar_window;
mod spreadsheet_window;
mod svgemoji_window;
mod switch_window;
mod symbol_window;
mod tabs_window;
mod timeline_window;
mod toolbar_window;
mod tooltip_window;
mod topappbar_window;
mod treeview_window;

use actionsheet_window::ActionSheetWindow;
use badge_window::BadgeWindow;
use breadcrumbs_window::BreadcrumbsWindow;
use button_window::ButtonWindow;
use card2_window::Card2Window;
use carousel_window::CarouselWindow;
use chat_window::ChatWindow;
use checkbox_window::CheckboxWindow;
use chips_window::ChipsWindow;
use dashcounter_window::DashCounterWindow;
use datatable_window::DataTableWindow;
use dialog_window::DialogWindow;
use drawer_window::DrawerWindow;
use egui_window::EguiWindow;
use fab_window::FabWindow;
use iconbutton_window::IconButtonWindow;
use imagelist_window::ImageListWindow;
use input_window::InputWindow;
use layoutgrid_window::LayoutGridWindow;
use list_window::ListWindow;
use menu_window::MenuWindow;
use notification_window::NotificationWindow;
use pickers_window::PickersWindow;
use progress_window::ProgressWindow;
use radio_window::RadioWindow;
use search_window::SearchWindow;
use select_window::SelectWindow;
use slider_window::SliderWindow;
use snackbar_window::SnackbarWindow;
use spreadsheet_window::SpreadsheetWindow;
use svgemoji_window::SvgEmojiWindow;
use switch_window::SwitchWindow;
use symbol_window::SymbolWindow;
use tabs_window::TabsWindow;
use timeline_window::TimelineWindow;
use toolbar_window::ToolbarWindow;
use tooltip_window::TooltipWindow;
use topappbar_window::TopAppBarWindow;
use treeview_window::TreeViewWindow;

fn main() -> Result<(), eframe::Error> {
    // Note: smol async runtime doesn't require explicit initialization
    // The spreadsheet feature will use smol::block_on or smol::spawn as needed

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 1200.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Material Design Components Demo 고",
        options,
        Box::new(|cc| {
            // Prepare local fonts including Material Symbols (using include_bytes!)
            setup_local_fonts_from_bytes(
                "MaterialSymbolsOutlined",
                include_bytes!("../../resources/MaterialSymbolsOutlined[FILL,GRAD,opsz,wght].ttf"),
            );
            // Prepare Google Sans Code font for Material Design (default)
            setup_google_fonts(Some("Google Sans Code"));
            // Prepare themes from build-time constants
            setup_local_theme(None);
            // Install image loaders
            egui_extras::install_image_loaders(&cc.egui_ctx);
            // Load all prepared fonts and themes
            load_fonts(&cc.egui_ctx);
            load_themes();
            // Give this window its own theme, starting from the loaded default.
            apply_story_theme(&cc.egui_ctx, &theme::theme_context_of(&cc.egui_ctx));
            Ok(Box::<MaterialApp>::default())
        }),
    )
}

struct MaterialApp {
    // Theme changer controls
    selected_file_path: Option<PathBuf>,
    file_dialog: FileDialog,
    color_pickers_open: HashMap<String, bool>,
    // Demo windows
    actionsheet_window: ActionSheetWindow,
    badge_window: BadgeWindow,
    breadcrumbs_window: BreadcrumbsWindow,
    button_window: ButtonWindow,
    checkbox_window: CheckboxWindow,
    chips_window: ChipsWindow,
    dashcounter_window: DashCounterWindow,
    dialog_window: DialogWindow,
    egui_window: EguiWindow,
    fab_window: FabWindow,
    iconbutton_window: IconButtonWindow,
    input_window: InputWindow,
    list_window: ListWindow,
    menu_window: MenuWindow,
    pickers_window: PickersWindow,
    notification_window: NotificationWindow,
    progress_window: ProgressWindow,
    radio_window: RadioWindow,
    select_window: SelectWindow,
    slider_window: SliderWindow,
    switch_window: SwitchWindow,
    tabs_window: TabsWindow,
    datatable_window: DataTableWindow,
    drawer_window: DrawerWindow,
    imagelist_window: ImageListWindow,
    layoutgrid_window: LayoutGridWindow,
    snackbar_window: SnackbarWindow,
    spreadsheet_window: SpreadsheetWindow,
    topappbar_window: TopAppBarWindow,
    card2_window: Card2Window,
    carousel_window: CarouselWindow,
    chat_window: ChatWindow,
    symbol_window: SymbolWindow,
    timeline_window: TimelineWindow,
    toolbar_window: ToolbarWindow,
    search_window: SearchWindow,
    tooltip_window: TooltipWindow,
    treeview_window: TreeViewWindow,
    svgemoji_window: SvgEmojiWindow,
}

impl Default for MaterialApp {
    fn default() -> Self {
        Self {
            selected_file_path: None,
            file_dialog: FileDialog::default(),
            color_pickers_open: HashMap::new(),
            actionsheet_window: ActionSheetWindow::default(),
            badge_window: BadgeWindow::default(),
            breadcrumbs_window: BreadcrumbsWindow::default(),
            button_window: ButtonWindow::default(),
            checkbox_window: CheckboxWindow::default(),
            chips_window: ChipsWindow::default(),
            dashcounter_window: DashCounterWindow::default(),
            dialog_window: DialogWindow::default(),
            egui_window: EguiWindow::default(),
            fab_window: FabWindow::default(),
            iconbutton_window: IconButtonWindow::default(),
            input_window: InputWindow::default(),
            list_window: ListWindow::default(),
            menu_window: MenuWindow::default(),
            pickers_window: PickersWindow::default(),
            notification_window: NotificationWindow::default(),
            progress_window: ProgressWindow::default(),
            radio_window: RadioWindow::default(),
            select_window: SelectWindow::default(),
            slider_window: SliderWindow::default(),
            switch_window: SwitchWindow::default(),
            tabs_window: TabsWindow::default(),
            datatable_window: DataTableWindow::default(),
            drawer_window: DrawerWindow::default(),
            imagelist_window: ImageListWindow::default(),
            layoutgrid_window: LayoutGridWindow::default(),
            snackbar_window: SnackbarWindow::default(),
            spreadsheet_window: SpreadsheetWindow::default(),
            topappbar_window: TopAppBarWindow::default(),
            card2_window: Card2Window::default(),
            carousel_window: CarouselWindow::default(),
            chat_window: ChatWindow::default(),
            symbol_window: SymbolWindow::default(),
            timeline_window: TimelineWindow::default(),
            toolbar_window: ToolbarWindow::default(),
            search_window: SearchWindow::default(),
            tooltip_window: TooltipWindow::default(),
            treeview_window: TreeViewWindow::default(),
            svgemoji_window: SvgEmojiWindow::default(),
        }
    }
}

impl MaterialApp {
    /// The theme settings of `ctx` (this window's own, not the process-wide
    /// default).
    fn get_theme(&self, ctx: &egui::Context) -> MaterialThemeContext {
        theme::theme_context_of(ctx)
    }

    /// Changes the theme settings of `ctx` and applies them to it alone.
    fn update_theme<F>(&self, ctx: &egui::Context, update_fn: F)
    where
        F: FnOnce(&mut MaterialThemeContext),
    {
        let mut theme = theme::theme_context_of(ctx);
        update_fn(&mut theme);
        apply_story_theme(ctx, &theme);
    }

    fn load_theme_file(&mut self) {
        self.file_dialog.pick_file();
    }

    fn load_theme_from_file(
        &self,
        file_path: &std::path::PathBuf,
    ) -> Result<egui_material3::theme::MaterialThemeFile, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(file_path)?;
        let theme: egui_material3::theme::MaterialThemeFile = serde_json::from_str(&content)?;
        Ok(theme)
    }

    /// Apply Material Design 3 theme colors to egui context
    ///
    /// # Material Design 3 Color System
    ///
    /// Colors are organized into semantic groups following M3 specifications:
    ///
    /// ## 1. Accent & Utility Colors
    /// Drive core branding, actions, and states:
    /// - **[Key]**: High-emphasis fill (e.g., `primary` for FABs, key actions)
    /// - **on[Key]**: Text/icon on key color ensuring readable contrast
    /// - **[Key]Container**: Lower-intensity container for cards, buttons, chips
    /// - **on[Key]Container**: Text/icon on container color
    ///
    /// ## 2. Surfaces & Structural Hierarchy
    /// Color-based tonal shifts indicate depth (replacing shadows):
    /// - **surface/onSurface**: Baseline for cards, dialogs, sheets
    /// - **surfaceContainer[Lowest→Highest]**: 5-tier depth system
    /// - **outline/outlineVariant**: High/low contrast borders and dividers
    /// - **surfaceTint**: Transparent primary layer indicating altitude
    ///
    /// ## 3. Inverse & Fixed Schemes
    /// Maintain visual stability across themes:
    /// - **inverse***: High-contrast snippets (dark snackbars on light theme)
    /// - **\*Fixed**: Constants across light/dark mode switches
    ///
    /// # Light and dark
    ///
    /// The colours come from this window's own theme
    /// (`MaterialTheme::of(ctx)`), which already holds the light or dark
    /// scheme the settings ask for: no token swapping happens here.
    fn apply_theme(&self, ctx: &egui::Context) {
        let m3 = MaterialTheme::of(ctx);
        let mut visuals = if m3.is_dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };

        // ============================================================================
        // FETCH MATERIAL DESIGN 3 COLOR TOKENS (grouped by semantic purpose)
        // ============================================================================

        // === 1. ACCENT & UTILITY COLORS ===
        let primary = m3.color(ColorRole::Primary);
        let primary_container = m3.color(ColorRole::PrimaryContainer);
        let tertiary = m3.color(ColorRole::Tertiary);
        let error = m3.color(ColorRole::Error);
        let secondary_container = m3.color(ColorRole::SecondaryContainer);

        // === 2. SURFACES & STRUCTURAL HIERARCHY ===
        let surface = m3.color(ColorRole::Surface);
        let on_surface = m3.color(ColorRole::OnSurface);
        let on_surface_variant = m3.color(ColorRole::OnSurfaceVariant);
        let surface_variant = m3.color(ColorRole::SurfaceVariant);
        let surface_container_lowest = m3.color(ColorRole::SurfaceContainerLowest);
        let surface_container_low = m3.color(ColorRole::SurfaceContainerLow);
        let surface_container = m3.color(ColorRole::SurfaceContainer);
        let surface_container_high = m3.color(ColorRole::SurfaceContainerHigh);
        let surface_container_highest = m3.color(ColorRole::SurfaceContainerHighest);

        // === 3. BORDERS & SHADOWS ===
        let outline = m3.color(ColorRole::Outline);
        let outline_variant = m3.color(ColorRole::OutlineVariant);
        let shadow = m3.color(ColorRole::Shadow);

        // === 3. BORDERS & SHADOWS ===
        let outline = egui_material3::get_global_color("outline");
        let outline_variant = egui_material3::get_global_color("outlineVariant");
        let shadow = egui_material3::get_global_color("shadow");

        // === 3. BORDERS & SHADOWS ===
        let outline = egui_material3::get_global_color("outline");
        let outline_variant = egui_material3::get_global_color("outlineVariant");
        let shadow = egui_material3::get_global_color("shadow");

        // ============================================================================
        // APPLY COLORS TO EGUI VISUALS (grouped by UI element type)
        // ============================================================================

        // --- Selection & Hyperlinks ---
        visuals.selection.bg_fill = secondary_container;
        visuals.selection.stroke = egui::Stroke::new(1.0, on_surface);
        visuals.hyperlink_color = primary;

        // --- Text ---
        // override_text_color intentionally unset: M3 custom widgets manage their own text color
        visuals.weak_text_color = Some(on_surface_variant);
        visuals.warn_fg_color = tertiary;
        visuals.error_fg_color = error;

        // --- Widget: noninteractive (disabled / static) ---
        visuals.widgets.noninteractive.bg_fill = surface;
        visuals.widgets.noninteractive.weak_bg_fill = surface_variant;
        visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, outline_variant);
        visuals.widgets.noninteractive.fg_stroke.color = on_surface;

        // --- Widget: inactive (default resting state) ---
        visuals.widgets.inactive.bg_fill = surface_container_highest;
        visuals.widgets.inactive.weak_bg_fill = surface_container;
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, outline);
        visuals.widgets.inactive.fg_stroke.color = on_surface;

        // --- Widget: hovered ---
        visuals.widgets.hovered.bg_fill = surface_container_high;
        visuals.widgets.hovered.weak_bg_fill = surface_container_high;
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, outline);
        visuals.widgets.hovered.fg_stroke.color = on_surface;

        // --- Widget: active (pressed / selected) ---
        visuals.widgets.active.bg_fill = primary;
        visuals.widgets.active.weak_bg_fill = primary_container;
        visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, primary);
        visuals.widgets.active.fg_stroke.color = on_surface;

        // --- Widget: open (expanded menus / combo boxes) ---
        visuals.widgets.open.bg_fill = surface_container_low;
        visuals.widgets.open.weak_bg_fill = surface_container_low;
        visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0, outline);
        visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0, on_surface);

        // --- Backgrounds ---
        visuals.window_fill = surface;
        visuals.panel_fill = surface_container;
        visuals.faint_bg_color = surface_container_low;
        visuals.extreme_bg_color = surface_container_lowest;
        visuals.code.bg_color = surface_container_highest;

        // --- Windows & popups ---
        visuals.window_stroke = egui::Stroke::new(1.0, outline_variant);
        visuals.window_shadow.color = shadow;
        visuals.popup_shadow.color = shadow;

        // --- Cursor & input ---
        visuals.text_cursor.stroke = egui::Stroke::new(2.0, primary);
        visuals.slider_trailing_fill = true;

        // --- Windows & popups ---
        visuals.window_stroke = egui::Stroke::new(1.0, outline_variant);
        visuals.window_shadow.color = shadow;
        visuals.popup_shadow.color = shadow;

        // --- Cursor & input ---
        visuals.text_cursor.stroke = egui::Stroke::new(2.0, primary);
        visuals.slider_trailing_fill = true;

        ctx.set_visuals(visuals);
    }

    /// Close all open demo windows
    fn close_all_windows(&mut self) {
        self.actionsheet_window.open = false;
        self.badge_window.open = false;
        self.breadcrumbs_window.open = false;
        self.button_window.open = false;
        self.checkbox_window.open = false;
        self.chips_window.open = false;
        self.dashcounter_window.open = false;
        self.dialog_window.open = false;
        self.egui_window.open = false;
        self.fab_window.open = false;
        self.iconbutton_window.open = false;
        self.input_window.open = false;
        self.list_window.open = false;
        self.menu_window.open = false;
        self.pickers_window.open = false;
        self.progress_window.open = false;
        self.radio_window.open = false;
        self.select_window.open = false;
        self.slider_window.open = false;
        self.switch_window.open = false;
        self.tabs_window.open = false;
        self.datatable_window.open = false;
        self.drawer_window.open = false;
        self.imagelist_window.open = false;
        self.layoutgrid_window.open = false;
        self.snackbar_window.open = false;
        self.spreadsheet_window.open = false;
        self.topappbar_window.open = false;
        self.card2_window.open = false;
        self.carousel_window.open = false;
        self.chat_window.open = false;
        self.timeline_window.open = false;
        self.toolbar_window.open = false;
        self.search_window.open = false;
        self.svgemoji_window.open = false;
        self.symbol_window.open = false;
        self.color_pickers_open.clear(); // Also close all color pickers
    }
}

impl eframe::App for MaterialApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &ui.ctx().clone();
        // Apply theme based on settings
        self.apply_theme(ctx);

        // Global ESC key handler to close all sub windows
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.close_all_windows();
        }

        // Update file dialog
        self.file_dialog.update(ctx);
        if let Some(path) = self.file_dialog.take_picked() {
            match self.load_theme_from_file(&path) {
                Ok(theme) => {
                    self.selected_file_path = Some(path);
                    self.update_theme(ctx, |settings| {
                        settings.material_theme = Some(theme);
                        settings.selected_colors.clear();
                    });
                }
                Err(e) => {
                    eprintln!("Failed to load theme file: {}", e);
                }
            }
        }

        // Update the file dialog

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let theme = self.get_theme(ctx);

                ui.heading("Material Design Components Demo 테스트");
                ui.add_space(10.0);

                // Material Design 3 Theme Controls
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.heading("Material Theme Controls");

                        if ui
                            .add(MaterialButton::filled("Theme Builder").small())
                            .clicked()
                        {
                            let _ = webbrowser::open(
                                "https://material-foundation.github.io/material-theme-builder/",
                            );
                        }

                        if ui
                            .add(MaterialButton::filled("Google Fonts").small())
                            .clicked()
                        {
                            let _ = webbrowser::open(
                            "https://fonts.google.com/specimen/Google+Sans+Code?query=google+sans",
                        );
                        }
                    });

                    ui.add_space(8.0);

                    // File Upload Section
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.label("Theme File:");

                            if ui
                                .add(MaterialButton::filled("📁 Load JSON Theme").small())
                                .clicked()
                            {
                                self.load_theme_file();
                            }

                            if let Some(ref path) = self.selected_file_path {
                                ui.label(format!(
                                    "Loaded: {}",
                                    path.file_name().unwrap_or_default().to_string_lossy()
                                ));
                            } else {
                                ui.label("No theme loaded");
                            }
                        });
                    });

                    ui.add_space(8.0);

                    // Reduced motion: every Material animation jumps to its end state.
                    ui.horizontal(|ui| {
                        let mut reduce = MaterialTheme::reduce_motion(ctx);
                        if ui
                            .checkbox(&mut reduce, "Reduce motion")
                            .on_hover_text("MaterialTheme::set_reduce_motion: animations jump to their end state")
                            .changed()
                        {
                            MaterialTheme::set_reduce_motion(ctx, reduce);
                        }
                    });

                    ui.add_space(8.0);

                    // Theme Mode Selector
                    ui.horizontal(|ui| {
                        ui.label("Color Mode:");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.horizontal(|ui| {
                                // Light mode button
                                let light_selected = theme.theme_mode == ThemeMode::Light;
                                let light_button = ui.selectable_label(light_selected, "☀️ Light");
                                if light_button.clicked() {
                                    self.update_theme(ctx, |theme| {
                                        theme.theme_mode = ThemeMode::Light;
                                    });
                                }

                                // Auto mode button
                                let auto_selected = theme.theme_mode == ThemeMode::Auto;
                                let auto_button = ui.selectable_label(auto_selected, "🌗 Auto");
                                if auto_button.clicked() {
                                    self.update_theme(ctx, |theme| {
                                        theme.theme_mode = ThemeMode::Auto;
                                    });
                                }

                                // Dark mode button
                                let dark_selected = theme.theme_mode == ThemeMode::Dark;
                                let dark_button = ui.selectable_label(dark_selected, "🌙 Dark");
                                if dark_button.clicked() {
                                    self.update_theme(ctx, |theme| {
                                        theme.theme_mode = ThemeMode::Dark;
                                    });
                                }
                            });
                        });
                    });

                    ui.add_space(8.0);

                    // Contrast Level Selection
                    ui.horizontal(|ui| {
                        ui.label("Contrast:");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.horizontal(|ui| {
                                let normal_selected = theme.contrast_level == ContrastLevel::Normal;
                                let normal_button = ui.selectable_label(normal_selected, "Normal");
                                if normal_button.clicked() {
                                    self.update_theme(ctx, |theme| {
                                        theme.contrast_level = ContrastLevel::Normal;
                                    });
                                }

                                let medium_selected = theme.contrast_level == ContrastLevel::Medium;
                                let medium_button = ui.selectable_label(medium_selected, "Medium");
                                if medium_button.clicked() {
                                    self.update_theme(ctx, |theme| {
                                        theme.contrast_level = ContrastLevel::Medium;
                                    });
                                }

                                let high_selected = theme.contrast_level == ContrastLevel::High;
                                let high_button = ui.selectable_label(high_selected, "High");
                                if high_button.clicked() {
                                    self.update_theme(ctx, |theme| {
                                        theme.contrast_level = ContrastLevel::High;
                                    });
                                }
                            });
                        });
                    });

                    ui.add_space(8.0);

                    // 49 Color Selectors - always show since we have default theme
                    {
                        ui.group(|ui| {
                            ui.label("Material Color Tokens:");
                            ui.add_space(4.0);

                            let color_names = [
                                "primary",
                                "surfaceTint",
                                "onPrimary",
                                "primaryContainer",
                                "onPrimaryContainer",
                                "secondary",
                                "onSecondary",
                                "secondaryContainer",
                                "onSecondaryContainer",
                                "tertiary",
                                "onTertiary",
                                "tertiaryContainer",
                                "onTertiaryContainer",
                                "error",
                                "onError",
                                "errorContainer",
                                "onErrorContainer",
                                "background",
                                "onBackground",
                                "surface",
                                "onSurface",
                                "surfaceVariant",
                                "onSurfaceVariant",
                                "outline",
                                "outlineVariant",
                                "shadow",
                                "scrim",
                                "inverseSurface",
                                "inverseOnSurface",
                                "inversePrimary",
                                "primaryFixed",
                                "onPrimaryFixed",
                                "primaryFixedDim",
                                "onPrimaryFixedVariant",
                                "secondaryFixed",
                                "onSecondaryFixed",
                                "secondaryFixedDim",
                                "onSecondaryFixedVariant",
                                "tertiaryFixed",
                                "onTertiaryFixed",
                                "tertiaryFixedDim",
                                "onTertiaryFixedVariant",
                                "surfaceDim",
                                "surfaceBright",
                                "surfaceContainerLowest",
                                "surfaceContainerLow",
                                "surfaceContainer",
                                "surfaceContainerHigh",
                                "surfaceContainerHighest",
                            ];

                            ui.horizontal_wrapped(|ui| {
                                for color_name in &color_names {
                                    let current_color = theme.get_color_by_name(color_name);

                                    // Color name label
                                    ui.label(*color_name);

                                    let mut temp_color = current_color;
                                    let color_changed =
                                        ui.color_edit_button_srgba(&mut temp_color).changed();
                                    if color_changed {
                                        self.update_theme(ctx, |theme| {
                                            theme
                                                .selected_colors
                                                .insert(color_name.to_string(), temp_color);
                                        });
                                    }
                                    ui.separator();
                                }
                            });
                        });
                    }
                });

                ui.add_space(15.0);
                ui.label("Demo Windows:");
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add(MaterialButton::filled("Action Sheet Stories"))
                        .clicked()
                    {
                        self.actionsheet_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Badge Stories")).clicked() {
                        self.badge_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("Breadcrumbs Stories"))
                        .clicked()
                    {
                        self.breadcrumbs_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Button Stories")).clicked() {
                        self.button_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Checkbox Stories")).clicked() {
                        self.checkbox_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Chat Stories")).clicked() {
                        self.chat_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Chips Stories")).clicked() {
                        self.chips_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("Data Table Stories"))
                        .clicked()
                    {
                        self.datatable_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Dialog Stories")).clicked() {
                        self.dialog_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("Navigation Drawer Stories"))
                        .clicked()
                    {
                        self.drawer_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("Egui Widget Gallery"))
                        .clicked()
                    {
                        self.egui_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("Enhanced Card (Card2) Stories"))
                        .clicked()
                    {
                        self.card2_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Carousel Stories")).clicked() {
                        self.carousel_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("Dashboard Counter Stories"))
                        .clicked()
                    {
                        self.dashcounter_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("FAB Stories")).clicked() {
                        self.fab_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("Icon Button Stories"))
                        .clicked()
                    {
                        self.iconbutton_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Input Stories")).clicked() {
                        self.input_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("Image List Stories"))
                        .clicked()
                    {
                        self.imagelist_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("Layout Grid Stories"))
                        .clicked()
                    {
                        self.layoutgrid_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("List Stories")).clicked() {
                        self.list_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Menu Stories")).clicked() {
                        self.menu_window.open = true;
                    }
                    if ui
                        .add(MaterialButton::filled("Date & Time Picker Stories"))
                        .clicked()
                    {
                        self.pickers_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("Notification Stories"))
                        .clicked()
                    {
                        self.notification_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Progress Stories")).clicked() {
                        self.progress_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Radio Stories")).clicked() {
                        self.radio_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Select Stories")).clicked() {
                        self.select_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Search Stories")).clicked() {
                        self.search_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Slider Stories")).clicked() {
                        self.slider_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Snackbar Stories")).clicked() {
                        self.snackbar_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("Spreadsheet Stories"))
                        .clicked()
                    {
                        self.spreadsheet_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Switch Stories")).clicked() {
                        self.switch_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("SVG Emoji Stories"))
                        .clicked()
                    {
                        self.svgemoji_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Symbol Stories")).clicked() {
                        self.symbol_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Tabs Stories")).clicked() {
                        self.tabs_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Timeline Stories")).clicked() {
                        self.timeline_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Toolbar Stories")).clicked() {
                        self.toolbar_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("Tooltip Stories")).clicked() {
                        self.tooltip_window.open = true;
                    }

                    if ui.add(MaterialButton::filled("TreeView Stories")).clicked() {
                        self.treeview_window.open = true;
                    }

                    if ui
                        .add(MaterialButton::filled("Top App Bar Stories"))
                        .clicked()
                    {
                        self.topappbar_window.open = true;
                    }
                });

                ui.add_space(15.0);
            });
        });

        // Show demo windows
        self.actionsheet_window.show(ctx);
        self.badge_window.show(ctx);
        self.breadcrumbs_window.show(ctx);
        self.button_window.show(ctx);
        self.checkbox_window.show(ctx);
        self.chips_window.show(ctx);
        self.dialog_window.show(ctx);
        self.fab_window.show(ctx);
        self.iconbutton_window.show(ctx);
        self.input_window.show(ctx);
        self.list_window.show(ctx);
        self.menu_window.show(ctx);
        self.pickers_window.show(ctx);
        self.notification_window.show(ctx);
        self.progress_window.show(ctx);
        self.radio_window.show(ctx);
        self.select_window.show(ctx);
        self.slider_window.show(ctx);
        self.switch_window.show(ctx);
        self.tabs_window.show(ctx);
        self.datatable_window.show(ctx);
        self.drawer_window.show(ctx);
        self.egui_window.show(ctx);
        self.imagelist_window.show(ctx);
        self.layoutgrid_window.show(ctx);
        self.snackbar_window.show(ctx);
        self.spreadsheet_window.show(ctx);
        self.topappbar_window.show(ctx);
        self.card2_window.show(ctx);
        self.carousel_window.show(ctx);
        self.dashcounter_window.show(ctx);
        self.timeline_window.show(ctx);
        self.toolbar_window.show(ctx);
        self.search_window.show(ctx);
        self.tooltip_window.show(ctx);
        self.treeview_window.show(ctx);
        self.svgemoji_window.show(ctx);
        self.symbol_window.show(ctx);
        self.chat_window.show(ctx);

        // let image_bytes = include_bytes!("../../resources/imgur_image.png");
        // egui::Window::new("Test egui::Image")
        //     .open(&mut true)
        //     .default_size([640.0, 400.0])
        //     .show(ctx, |ui| {
        //         let available_width = ui.available_width();
        //         let target_height = available_width * 9.0 / 16.0; // Force 16:9 aspect ratio
        //         let image_widget = egui::Image::from_bytes("bytes://main_panel_image_imgur", image_bytes)
        //             .fit_to_exact_size(egui::Vec2::new(available_width, target_height));
        //         let _image_response = ui.add(image_widget);
        //     });
    }
}

/// Applies `settings` to `ctx` alone, resolving Auto from the visuals the
/// context already has (the OS preference eframe reported, or the last
/// theme applied).
fn apply_story_theme(ctx: &egui::Context, settings: &MaterialThemeContext) {
    let dark = ctx.global_style().visuals.dark_mode;
    theme::apply_theme_context(
        ctx,
        settings,
        Some(|| {
            if dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            }
        }),
    );
}
