//! Rendering implementation for MaterialDataTable

use super::{types::*, MaterialDataTable};
use crate::tokens::typography::{font_family, WEIGHT_MEDIUM, WEIGHT_REGULAR};
use crate::tokens::{state, ColorRole};
use crate::{button::MaterialButton, MaterialTheme};
use egui::{
    ecolor::Color32,
    epaint::{CornerRadius, Stroke},
    EventFilter, FontId, Id, Key, Modifiers, Rect, Response, Role, Sense, Ui, Vec2, Widget,
};
use std::collections::{HashMap, HashSet};

// Responsive breakpoints for datatable sizing
// Tables automatically scale fonts and padding based on total width
const NARROW_THRESHOLD: f32 = 400.0; // Very narrow tables: 12px fonts, 12px padding
const COMPACT_THRESHOLD: f32 = 500.0; // Compact tables: 14px fonts, 18px padding
                                      // Wide tables (≥500px): 16px fonts, 24px padding (default)

impl<'a> MaterialDataTable<'a> {
    fn get_table_style(&self, m3: &MaterialTheme) -> (Color32, Stroke) {
        let md_surface = self
            .theme
            .decoration
            .unwrap_or_else(|| m3.color(ColorRole::Surface));
        let md_outline = m3.color(ColorRole::OutlineVariant);
        let border_stroke = self
            .theme
            .border_stroke
            .unwrap_or_else(|| Stroke::new(1.0, md_outline));
        (md_surface, border_stroke)
    }

    /// Show the data table and return both UI response and selection state
    pub fn show(self, ui: &mut Ui) -> DataTableResponse {
        let m3 = MaterialTheme::of(ui.ctx());
        let (background_color, border_stroke) = self.get_table_style(&m3);
        // Header text in the Medium weight (TypeScaleTokens.TitleSmallWeight),
        // cells in Regular (BodyMediumWeight); measuring and painting both use
        // these, so a row's measured height matches what is drawn.
        let header_family = font_family(ui.ctx(), WEIGHT_MEDIUM);
        let cell_family = font_family(ui.ctx(), WEIGHT_REGULAR);

        // Generate table ID for state persistence
        let table_id = self.id.unwrap_or_else(|| {
            use std::collections::hash_map::DefaultHasher;
            use std::hash::{Hash, Hasher};
            let mut hasher = DefaultHasher::new();

            // Hash based on columns and first few rows for uniqueness
            for col in &self.columns {
                col.title.hash(&mut hasher);
                col.width.to_bits().hash(&mut hasher);
            }
            for (i, row) in self.rows.iter().take(3).enumerate() {
                i.hash(&mut hasher);
                for cell in &row.cells {
                    match &cell.content {
                        CellContent::Text(t) => t.text().hash(&mut hasher),
                        CellContent::Widget(_) => "widget".hash(&mut hasher),
                    }
                }
            }
            self.rows.len().hash(&mut hasher);
            Id::unique(format!("datatable_{}", hasher.finish()))
        });

        // Get or create persistent state
        let mut state: DataTableState =
            ui.data_mut(|d| d.get_persisted(table_id).unwrap_or_default());

        // Get external editing state from UI memory if available
        if let Some(external_editing_state) = ui.memory(|mem| {
            mem.data
                .get_temp::<(HashSet<usize>, HashMap<usize, Vec<String>>)>(
                    table_id.with("external_edit_state"),
                )
        }) {
            state.editing_rows = external_editing_state.0;
            state.edit_data = external_editing_state.1;
        }

        // Initialize sorting state from widget if not set
        if state.sorted_column.is_none() && self.sorted_column.is_some() {
            state.sorted_column = self.sorted_column;
            state.sort_direction = self.sort_direction.clone();
        }

        // Ensure state vectors match current row count
        if state.selected_rows.len() != self.rows.len() {
            state.selected_rows.resize(self.rows.len(), false);
        }

        // Sync selection state only for rows where the caller explicitly set `.selected()`.
        // Rows without an explicit `.selected()` call preserve their internally-clicked state.
        for (selected, row) in state.selected_rows.iter_mut().zip(self.rows.iter()) {
            if row.selection_externally_set {
                *selected = row.selected;
            }
        }

        // === PERFORMANCE OPTIMIZATION: Option 2 - Throttling ===
        // Check if enough time has passed since last refresh
        let current_time = ui.input(|i| i.time);
        let should_throttle = self.refresh_interval > 0.0
            && (current_time - state.last_refresh_time) < self.refresh_interval as f64;

        let MaterialDataTable {
            columns,
            mut rows,
            allow_selection,
            allow_drawer,
            drawer_row_height,
            sticky_header: _,
            progress_visible,
            corner_radius,
            default_row_height,
            theme,
            auto_height,
            refresh_interval: _,
            compact_mode,
            ..
        } = self;

        // === PERFORMANCE OPTIMIZATION: Option 1 - Caching ===
        // Calculate hash of layout-affecting properties
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        rows.len().hash(&mut hasher);
        columns.len().hash(&mut hasher);
        for col in &columns {
            col.width.to_bits().hash(&mut hasher);
        }
        state.sorted_column.hash(&mut hasher);
        state.sort_direction.clone().hash(&mut hasher);
        auto_height.hash(&mut hasher);
        default_row_height.to_bits().hash(&mut hasher);

        let current_layout_hash = hasher.finish();

        // Check if layout has changed (structural changes requiring recalculation)
        let layout_changed = state.layout_cache_hash != current_layout_hash
            || state.cached_row_heights.len() != rows.len();

        // Cache is valid if: layout hasn't changed AND (we have cached data OR we're throttling)
        // When throttling, use cached data even if hash is 0 (from fresh state load)
        let cache_is_valid = !layout_changed && (state.layout_cache_hash != 0 || should_throttle);

        // Update cache only when layout changed AND not throttling
        let needs_cache_update = layout_changed && !should_throttle;

        // === SORTING: Apply sorting whenever a column is selected ===
        // Sorting must happen on every frame (not cached) because rows come in original order
        if let Some(sort_col_idx) = state.sorted_column {
            if let Some(sort_column) = columns.get(sort_col_idx) {
                rows.sort_by(|a, b| {
                    let cell_a_text = a
                        .cells
                        .get(sort_col_idx)
                        .and_then(|c| match &c.content {
                            CellContent::Text(t) => Some(t.text()),
                            CellContent::Widget(_) => None,
                        })
                        .unwrap_or("");
                    let cell_b_text = b
                        .cells
                        .get(sort_col_idx)
                        .and_then(|c| match &c.content {
                            CellContent::Text(t) => Some(t.text()),
                            CellContent::Widget(_) => None,
                        })
                        .unwrap_or("");

                    let comparison = if sort_column.numeric {
                        // Try to parse as numbers for numeric columns
                        let a_num: f64 = cell_a_text.trim_start_matches('$').parse().unwrap_or(0.0);
                        let b_num: f64 = cell_b_text.trim_start_matches('$').parse().unwrap_or(0.0);
                        a_num
                            .partial_cmp(&b_num)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    } else {
                        // Alphabetical comparison for text columns
                        cell_a_text.cmp(cell_b_text)
                    };

                    match state.sort_direction {
                        SortDirection::Ascending => comparison,
                        SortDirection::Descending => comparison.reverse(),
                    }
                });
            }
        }

        // Calculate table dimensions with dynamic row heights.
        // Use the data-columns width to decide whether to use compact special-column widths:
        // when the total table width would be < 500px, minimize checkbox/arrow padding.
        let columns_only_width: f32 = columns.iter().map(|col| col.width).sum();
        let base_checkbox_width = if allow_selection && theme.show_checkbox_column {
            48.0
        } else {
            0.0
        };
        let base_drawer_arrow_width = if allow_drawer { 32.0 } else { 0.0 };
        let is_narrow = base_checkbox_width + base_drawer_arrow_width + columns_only_width < 500.0;
        let checkbox_width = if allow_selection && theme.show_checkbox_column {
            if is_narrow {
                32.0
            } else {
                48.0
            }
        } else {
            0.0
        };
        let drawer_arrow_width = if allow_drawer {
            if is_narrow {
                20.0
            } else {
                32.0
            }
        } else {
            0.0
        };
        let total_width = checkbox_width + drawer_arrow_width + columns_only_width;
        let min_row_height = theme.data_row_min_height.unwrap_or(default_row_height);

        // Determine effective width for responsive calculations
        // This allows overriding automatic detection with compact_mode
        let effective_width = match compact_mode {
            CompactMode::Auto => total_width,
            CompactMode::ForceNarrow => 300.0, // Below NARROW_THRESHOLD (400px)
            CompactMode::ForceCompact => 450.0, // Between NARROW_THRESHOLD and COMPACT_THRESHOLD
            CompactMode::ForceWide => 600.0,   // Above COMPACT_THRESHOLD (500px)
        };

        // Responsive header height: scale down for narrow tables
        let base_header_height = theme.heading_row_height.unwrap_or(56.0);
        let min_header_height = if effective_width < NARROW_THRESHOLD {
            base_header_height * 0.714 // 40px for very narrow (< 400px)
        } else if effective_width < COMPACT_THRESHOLD {
            base_header_height * 0.857 // 48px for compact (< 500px)
        } else {
            base_header_height // 56px for normal (≥ 500px)
        };

        // Responsive padding: reduce padding for narrow tables
        // This is used for header/cell padding and spacing around icons
        let responsive_padding = if effective_width < NARROW_THRESHOLD {
            32.0 // Reduced padding for very narrow tables
        } else if effective_width < COMPACT_THRESHOLD {
            40.0 // Medium padding for compact tables
        } else {
            48.0 // Full padding for normal tables
        };

        // === PERFORMANCE OPTIMIZATION: Cached Header Height ===
        // Calculate header height with text wrapping (use cache if valid)
        let header_height: f32 = if cache_is_valid && state.cached_header_height > 0.0 {
            state.cached_header_height
        } else {
            let mut h: f32 = min_header_height;

            // Responsive header font size: scale down for narrow tables
            let base_header_font_size = theme.header_font_size.unwrap_or(16.0);
            let responsive_header_font_size = if effective_width < NARROW_THRESHOLD {
                base_header_font_size * 0.75 // 12px for very narrow
            } else if effective_width < COMPACT_THRESHOLD {
                base_header_font_size * 0.875 // 14px for compact
            } else {
                base_header_font_size // 16px for normal
            };

            for column in &columns {
                let available_width = column.width - responsive_padding; // Account for padding and sort icon
                let header_font = FontId::new(responsive_header_font_size, header_family.clone());

                let galley = ui.painter().layout_job(egui::text::LayoutJob {
                    text: column.title.clone(),
                    sections: vec![egui::text::LayoutSection {
                        leading_space: 0.0,
                        wrap_indent: 0.0,
                        byte_range: egui::text::ByteIndex(0)
                            ..egui::text::ByteIndex(column.title.len()),
                        format: egui::TextFormat {
                            font_id: header_font,
                            color: m3.color(ColorRole::OnSurface),
                            ..Default::default()
                        },
                    }],
                    wrap: egui::text::TextWrapping {
                        max_width: available_width,
                        ..Default::default()
                    },
                    break_on_newline: true,
                    halign: egui::Align::LEFT,
                    justify: false,
                    first_row_min_height: 0.0,
                    round_output_to_gui: true,
                    keep_trailing_whitespace: false,
                });

                let content_height: f32 = galley.size().y + 16.0; // Add padding
                h = h.max(content_height);
            }
            h
        };

        // === PERFORMANCE OPTIMIZATION: Cached Row Heights ===
        // Calculate individual row heights based on content (use cache if valid)
        let row_heights: Vec<f32> =
            if cache_is_valid && state.cached_row_heights.len() == rows.len() {
                // Use cached row heights for maximum performance
                state.cached_row_heights.clone()
            } else {
                // Recalculate row heights and cache them
                let mut heights = Vec::new();
                for row in &rows {
                    // In auto_height mode, start with a minimal height, otherwise use min_row_height
                    let base_height = if auto_height { 20.0 } else { min_row_height };
                    let mut max_height: f32 = base_height;

                    for (cell_idx, cell) in row.cells.iter().enumerate() {
                        if let Some(column) = columns.get(cell_idx) {
                            match &cell.content {
                                CellContent::Text(cell_text) => {
                                    let available_width = column.width - 32.0;

                                    // Use responsive font size (same as rendering)
                                    let base_cell_font_size =
                                        if let Some((ref font_id, _)) = theme.data_text_style {
                                            font_id.size
                                        } else {
                                            14.0
                                        };
                                    let responsive_cell_font_size =
                                        if effective_width < NARROW_THRESHOLD {
                                            base_cell_font_size * 0.75
                                        } else if effective_width < COMPACT_THRESHOLD {
                                            base_cell_font_size * 0.875
                                        } else {
                                            base_cell_font_size
                                        };
                                    let cell_font =
                                        FontId::new(responsive_cell_font_size, cell_family.clone());

                                    let galley = ui.painter().layout_job(egui::text::LayoutJob {
                                        text: cell_text.text().to_string(),
                                        sections: vec![egui::text::LayoutSection {
                                            leading_space: 0.0,
                                            wrap_indent: 0.0,
                                            byte_range: egui::text::ByteIndex(0)
                                                ..egui::text::ByteIndex(cell_text.text().len()),
                                            format: egui::TextFormat {
                                                font_id: cell_font,
                                                color: m3.color(ColorRole::OnSurface),
                                                ..Default::default()
                                            },
                                        }],
                                        wrap: egui::text::TextWrapping {
                                            max_width: available_width,
                                            ..Default::default()
                                        },
                                        break_on_newline: true,
                                        halign: egui::Align::LEFT, // Always left-align within galley; positioning handles cell alignment
                                        justify: false,
                                        first_row_min_height: 0.0,
                                        round_output_to_gui: true,
                                        keep_trailing_whitespace: false,
                                    });

                                    let content_height: f32 = galley.size().y + 16.0; // Add padding
                                    max_height = max_height.max(content_height);
                                }
                                CellContent::Widget(_) => {
                                    // For widgets, use minimum height - they will size themselves
                                    // In auto mode, don't force a minimum for widget rows
                                    if !auto_height {
                                        max_height = max_height.max(min_row_height);
                                    }
                                }
                            }
                        }
                    }

                    // Apply minimum height constraint
                    let final_height = max_height.max(min_row_height);
                    heights.push(final_height);
                }
                heights
            };

        // Calculate drawer heights for open rows (0.0 when closed)
        let drawer_heights: Vec<f32> = rows
            .iter()
            .enumerate()
            .map(|(row_idx, row)| {
                if allow_drawer && row.drawer.is_some() && state.drawer_open_rows.contains(&row_idx)
                {
                    // Use fixed height if specified, otherwise check cached height from previous frame
                    if let Some(fixed_height) = drawer_row_height {
                        fixed_height
                    } else {
                        // Try to get cached height from previous frame's rendering
                        let cached_height = ui.data(|data| {
                            data.get_temp::<f32>(
                                table_id.with(format!("drawer_height_{}", row_idx)),
                            )
                        });
                        cached_height.unwrap_or(120.0) // Default to 120 if not cached yet
                    }
                } else {
                    0.0
                }
            })
            .collect();

        let total_height =
            header_height + row_heights.iter().sum::<f32>() + drawer_heights.iter().sum::<f32>();

        // Collect all row actions from this frame
        let mut all_row_actions: Vec<RowAction> = Vec::new();

        // Apply Material theme styling
        let surface = m3.color(ColorRole::Surface);
        let on_surface = m3.color(ColorRole::OnSurface);
        let primary = m3.color(ColorRole::Primary);
        // Alternate rows: surfaceContainerHighest, not the M2 surfaceVariant.
        let stripe_color = m3.color(ColorRole::SurfaceContainerHighest);
        // Read-only rows sit a step below the table surface.
        let readonly_color = m3.color(ColorRole::SurfaceContainerLow);

        // Style only this table's drawing: the caller's style is restored
        // before returning, and the app's global style is never touched.
        let previous_style = ui.style().clone();
        let mut style = (**ui.style()).clone();
        style.visuals.widgets.noninteractive.bg_fill = surface;
        style.visuals.widgets.inactive.bg_fill = surface;
        // Hovered and pressed are the M3 state layers (StateTokens) of
        // onSurface over the table's surface.
        style.visuals.widgets.hovered.bg_fill =
            crate::paint::state_layer_over(surface, on_surface, state::HOVER_OPACITY);
        style.visuals.widgets.active.bg_fill =
            crate::paint::state_layer_over(surface, on_surface, state::PRESSED_OPACITY);
        style.visuals.selection.bg_fill = primary;
        style.visuals.widgets.noninteractive.fg_stroke.color = on_surface;
        style.visuals.widgets.inactive.fg_stroke.color = on_surface;
        style.visuals.widgets.hovered.fg_stroke.color = on_surface;
        style.visuals.widgets.active.fg_stroke.color = on_surface;
        style.visuals.grid.striped = true;
        style.visuals.table.striped = true;
        style.visuals.faint_bg_color = stripe_color;
        ui.set_style(style);

        // Keyboard: the table is one Tab stop over its header controls and
        // its rows (see `table_keyboard`).
        let header_checkbox_id = table_id.with("header_checkbox");
        let mut header_ids = Vec::new();
        if allow_selection && theme.show_checkbox_column {
            header_ids.push(header_checkbox_id);
        }
        for (col_idx, column) in columns.iter().enumerate() {
            if column.sortable {
                header_ids.push(table_id.with(format!("column_header_{}", col_idx)));
            }
        }
        let row_ids: Vec<Id> = (0..rows.len())
            .map(|row_idx| table_id.with(("keyboard_row", row_idx)))
            .collect();
        let keys = table_keyboard(ui, table_id, &header_ids, &row_ids);
        let control_sense =
            |id: Id| crate::navigation::roving_sense(Sense::click(), keys.stop == Some(id));

        let desired_size = Vec2::new(total_width, total_height);
        // Clickable, but no Tab stop: the keyboard reaches the rows instead.
        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::CLICK);
        // Ensure the allocated rect is marked as used to advance the cursor properly
        ui.advance_cursor_after_rect(rect);

        if ui.is_rect_visible(rect) {
            // Draw table background
            ui.painter()
                .rect_filled(rect, corner_radius, background_color);
            ui.painter().rect_stroke(
                rect,
                corner_radius,
                border_stroke,
                egui::epaint::StrokeKind::Inside,
            );

            let mut current_y = rect.min.y;

            // Draw header
            let header_rect = Rect::from_min_size(rect.min, Vec2::new(total_width, header_height));
            let header_bg = theme
                .heading_row_color
                .unwrap_or_else(|| m3.color(ColorRole::SurfaceContainerHigh));
            ui.painter()
                .rect_filled(header_rect, CornerRadius::ZERO, header_bg);

            let mut current_x = rect.min.x;

            // Header checkbox
            if allow_selection && theme.show_checkbox_column {
                let checkbox_rect = Rect::from_min_size(
                    egui::pos2(current_x, current_y),
                    Vec2::new(checkbox_width, header_height),
                );

                let checkbox_center = checkbox_rect.center();
                let checkbox_size = Vec2::splat(18.0);
                let checkbox_inner_rect = Rect::from_center_size(checkbox_center, checkbox_size);

                let checkbox_color = if state.header_checkbox {
                    m3.color(ColorRole::Primary)
                } else {
                    Color32::TRANSPARENT
                };

                ui.painter().rect_filled(
                    checkbox_inner_rect,
                    CornerRadius::from(2.0),
                    checkbox_color,
                );
                ui.painter().rect_stroke(
                    checkbox_inner_rect,
                    CornerRadius::from(2.0),
                    Stroke::new(2.0, m3.color(ColorRole::OnSurfaceVariant)),
                    egui::epaint::StrokeKind::Inside,
                );

                if state.header_checkbox {
                    // Draw checkmark
                    let check_points = [
                        checkbox_inner_rect.min + Vec2::new(4.0, 9.0),
                        checkbox_inner_rect.min + Vec2::new(8.0, 13.0),
                        checkbox_inner_rect.min + Vec2::new(14.0, 5.0),
                    ];
                    ui.painter().line_segment(
                        [check_points[0], check_points[1]],
                        Stroke::new(2.0, Color32::WHITE),
                    );
                    ui.painter().line_segment(
                        [check_points[1], check_points[2]],
                        Stroke::new(2.0, Color32::WHITE),
                    );
                }

                // Handle header checkbox click
                let checkbox_response = ui.interact(
                    checkbox_inner_rect,
                    header_checkbox_id,
                    control_sense(header_checkbox_id),
                );
                crate::a11y::toggle(
                    &checkbox_response,
                    Role::CheckBox,
                    true,
                    "Select all rows",
                    state.header_checkbox,
                );
                crate::paint::paint_focus_ring_if_focused(
                    ui.painter(),
                    &checkbox_response,
                    CornerRadius::same(2),
                );
                if checkbox_response.clicked() {
                    state.header_checkbox = !state.header_checkbox;
                    // Only update non-readonly rows
                    for (idx, selected) in state.selected_rows.iter_mut().enumerate() {
                        if let Some(row) = rows.get(idx) {
                            if !row.readonly {
                                *selected = state.header_checkbox;
                            }
                        }
                    }
                }

                current_x += checkbox_width;
            }

            // Drawer arrow column spacer in header (no header label)
            if allow_drawer {
                current_x += drawer_arrow_width;
            }

            // Header columns
            for (col_idx, column) in columns.iter().enumerate() {
                let col_rect = Rect::from_min_size(
                    egui::pos2(current_x, current_y),
                    Vec2::new(column.width, header_height),
                );

                // Render header text with wrapping support
                let available_width = column.width - responsive_padding; // Account for padding and sort icon

                // Use responsive font size (same calculation as header height computation)
                let base_header_font_size = theme.header_font_size.unwrap_or(16.0);
                let responsive_header_font_size = if effective_width < NARROW_THRESHOLD {
                    base_header_font_size * 0.75 // 12px for very narrow
                } else if effective_width < COMPACT_THRESHOLD {
                    base_header_font_size * 0.875 // 14px for compact
                } else {
                    base_header_font_size // 16px for normal
                };
                let header_font = FontId::new(responsive_header_font_size, header_family.clone());

                let galley = ui.painter().layout_job(egui::text::LayoutJob {
                    text: column.title.clone(),
                    sections: vec![egui::text::LayoutSection {
                        leading_space: 0.0,
                        wrap_indent: 0.0,
                        byte_range: egui::text::ByteIndex(0)
                            ..egui::text::ByteIndex(column.title.len()),
                        format: egui::TextFormat {
                            font_id: header_font,
                            color: m3.color(ColorRole::OnSurface),
                            ..Default::default()
                        },
                    }],
                    wrap: egui::text::TextWrapping {
                        max_width: available_width,
                        ..Default::default()
                    },
                    break_on_newline: true,
                    halign: egui::Align::LEFT,
                    justify: false,
                    first_row_min_height: 0.0,
                    round_output_to_gui: true,
                    keep_trailing_whitespace: false,
                });

                let text_pos = egui::pos2(
                    current_x + 16.0,
                    current_y + (header_height - galley.size().y) / 2.0,
                );

                ui.painter()
                    .galley(text_pos, galley, m3.color(ColorRole::OnSurface));

                // Handle column header clicks for sorting
                if column.sortable {
                    let header_click_id = table_id.with(format!("column_header_{}", col_idx));
                    let mut header_response =
                        ui.interact(col_rect, header_click_id, control_sense(header_click_id));
                    crate::a11y::button(&header_response, true, &column.title);
                    crate::paint::paint_focus_ring_if_focused(
                        ui.painter(),
                        &header_response,
                        CornerRadius::ZERO,
                    );

                    // Show tooltip if available
                    if let Some(ref tooltip) = column.tooltip {
                        header_response = header_response.on_hover_text(tooltip);
                    }

                    if header_response.clicked() {
                        // Handle sorting logic
                        if state.sorted_column == Some(col_idx) {
                            // Same column clicked, toggle direction
                            state.sort_direction = match state.sort_direction {
                                SortDirection::Ascending => SortDirection::Descending,
                                SortDirection::Descending => SortDirection::Ascending,
                            };
                        } else {
                            // New column clicked
                            state.sorted_column = Some(col_idx);
                            state.sort_direction = SortDirection::Ascending;
                        }
                        ui.memory_mut(|mem| {
                            mem.data
                                .insert_temp(table_id.with("column_clicked"), Some(col_idx));
                        });
                    }

                    let icon_pos = egui::pos2(
                        current_x + column.width - 32.0,
                        current_y + (header_height - 24.0) / 2.0,
                    );
                    let icon_rect = Rect::from_min_size(icon_pos, Vec2::splat(24.0));

                    // Determine if this column is currently sorted
                    let is_sorted = state.sorted_column == Some(col_idx);
                    let sort_direction = if is_sorted {
                        Some(&state.sort_direction)
                    } else {
                        None
                    };

                    // Draw sort arrow with enhanced visual feedback
                    let arrow_color = if is_sorted {
                        theme
                            .sort_active_color
                            .unwrap_or_else(|| m3.color(ColorRole::Primary)) // Highlight active sort column
                    } else {
                        theme
                            .sort_inactive_color
                            .unwrap_or_else(|| m3.color(ColorRole::OnSurfaceVariant))
                    };

                    let center = icon_rect.center();

                    // Draw triangle arrows
                    match sort_direction {
                        Some(SortDirection::Ascending) => {
                            // Up triangle (▲)
                            let points = [
                                center + Vec2::new(0.0, -6.0), // Top point
                                center + Vec2::new(-5.0, 4.0), // Bottom left
                                center + Vec2::new(5.0, 4.0),  // Bottom right
                            ];
                            ui.painter().line_segment(
                                [points[0], points[1]],
                                Stroke::new(2.0, arrow_color),
                            );
                            ui.painter().line_segment(
                                [points[1], points[2]],
                                Stroke::new(2.0, arrow_color),
                            );
                            ui.painter().line_segment(
                                [points[2], points[0]],
                                Stroke::new(2.0, arrow_color),
                            );
                        }
                        Some(SortDirection::Descending) => {
                            // Down triangle (▼)
                            let points = [
                                center + Vec2::new(0.0, 6.0),   // Bottom point
                                center + Vec2::new(-5.0, -4.0), // Top left
                                center + Vec2::new(5.0, -4.0),  // Top right
                            ];
                            ui.painter().line_segment(
                                [points[0], points[1]],
                                Stroke::new(2.0, arrow_color),
                            );
                            ui.painter().line_segment(
                                [points[1], points[2]],
                                Stroke::new(2.0, arrow_color),
                            );
                            ui.painter().line_segment(
                                [points[2], points[0]],
                                Stroke::new(2.0, arrow_color),
                            );
                        }
                        None => {
                            // Neutral state - show both arrows faintly
                            let light_color = arrow_color.gamma_multiply(0.5);
                            // Up triangle
                            let up_points = [
                                center + Vec2::new(0.0, -8.0),
                                center + Vec2::new(-3.0, -2.0),
                                center + Vec2::new(3.0, -2.0),
                            ];
                            ui.painter().line_segment(
                                [up_points[0], up_points[1]],
                                Stroke::new(1.0, light_color),
                            );
                            ui.painter().line_segment(
                                [up_points[1], up_points[2]],
                                Stroke::new(1.0, light_color),
                            );
                            ui.painter().line_segment(
                                [up_points[2], up_points[0]],
                                Stroke::new(1.0, light_color),
                            );

                            // Down triangle
                            let down_points = [
                                center + Vec2::new(0.0, 8.0),
                                center + Vec2::new(-3.0, 2.0),
                                center + Vec2::new(3.0, 2.0),
                            ];
                            ui.painter().line_segment(
                                [down_points[0], down_points[1]],
                                Stroke::new(1.0, light_color),
                            );
                            ui.painter().line_segment(
                                [down_points[1], down_points[2]],
                                Stroke::new(1.0, light_color),
                            );
                            ui.painter().line_segment(
                                [down_points[2], down_points[0]],
                                Stroke::new(1.0, light_color),
                            );
                        }
                    }
                }

                current_x += column.width;
            }

            current_y += header_height;

            // Draw rows with dynamic heights
            for (row_idx, row) in rows.iter().enumerate() {
                let row_height = row_heights.get(row_idx).copied().unwrap_or(min_row_height);
                let row_rect = Rect::from_min_size(
                    egui::pos2(rect.min.x, current_y),
                    Vec2::new(total_width, row_height),
                );

                let row_selected = state.selected_rows.get(row_idx).copied().unwrap_or(false);

                // Determine row background color with priority: custom color > selected > readonly > alternating
                let row_bg = if let Some(custom_color) = row.color {
                    custom_color
                } else if row_selected {
                    theme
                        .selected_row_color
                        .unwrap_or_else(|| m3.color(ColorRole::SecondaryContainer))
                } else if row.readonly {
                    // Subtle background for readonly rows
                    readonly_color
                } else if row_idx % 2 == 1 {
                    theme.data_row_color.unwrap_or(stripe_color)
                } else {
                    background_color
                };

                ui.painter()
                    .rect_filled(row_rect, CornerRadius::ZERO, row_bg);

                // The row's keyboard target: focusable when it is the
                // table's Tab stop, and never clicked (the cells take the
                // pointer).
                if let Some(&row_id) = row_ids.get(row_idx) {
                    let sense = if keys.stop == Some(row_id) {
                        Sense::FOCUSABLE
                    } else {
                        Sense::hover()
                    };
                    let row_response = ui.interact(row_rect, row_id, sense);
                    let label = row
                        .cells
                        .iter()
                        .filter_map(|cell| match &cell.content {
                            CellContent::Text(t) => Some(t.text()),
                            CellContent::Widget(_) => None,
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    crate::a11y::describe(&row_response, Role::Row, true, &label, None);
                    ui.ctx().accesskit_node_builder(row_id, |node| {
                        node.set_selected(row_selected);
                    });
                    crate::paint::paint_focus_ring_if_focused(
                        ui.painter(),
                        &row_response,
                        CornerRadius::ZERO,
                    );
                }

                // Draw divider below row — skip when a drawer immediately follows
                let row_has_open_drawer = allow_drawer
                    && row.drawer.is_some()
                    && state.drawer_open_rows.contains(&row_idx);
                if !row_has_open_drawer && (row_idx < rows.len() - 1 || theme.show_bottom_border) {
                    let divider_y = current_y + row_height;
                    let divider_thickness = theme.divider_thickness.unwrap_or(1.0);
                    let divider_color = theme
                        .divider_color
                        .unwrap_or_else(|| m3.color(ColorRole::OutlineVariant));
                    ui.painter().line_segment(
                        [
                            egui::pos2(rect.min.x, divider_y),
                            egui::pos2(rect.min.x + total_width, divider_y),
                        ],
                        Stroke::new(divider_thickness, divider_color),
                    );
                }

                current_x = rect.min.x;

                // Row checkbox
                if allow_selection && theme.show_checkbox_column {
                    let checkbox_rect = Rect::from_min_size(
                        egui::pos2(current_x, current_y),
                        Vec2::new(checkbox_width, row_height),
                    );

                    let checkbox_center = checkbox_rect.center();
                    let checkbox_size = Vec2::splat(18.0);
                    let checkbox_inner_rect =
                        Rect::from_center_size(checkbox_center, checkbox_size);

                    let checkbox_color = if row_selected {
                        m3.color(ColorRole::Primary)
                    } else {
                        Color32::TRANSPARENT
                    };

                    let border_color = if row.readonly {
                        // CheckboxTokens.UnselectedDisabledOutlineColor:
                        // onSurface at the disabled opacity.
                        m3.color(ColorRole::OnSurface)
                            .gamma_multiply(state::DISABLED_CONTENT_OPACITY)
                    } else {
                        // CheckboxTokens.UnselectedOutlineColor.
                        m3.color(ColorRole::OnSurfaceVariant)
                    };

                    ui.painter().rect_filled(
                        checkbox_inner_rect,
                        CornerRadius::from(2.0),
                        checkbox_color,
                    );
                    ui.painter().rect_stroke(
                        checkbox_inner_rect,
                        CornerRadius::from(2.0),
                        Stroke::new(2.0, border_color),
                        egui::epaint::StrokeKind::Inside,
                    );

                    if row_selected {
                        // Draw checkmark
                        let check_points = [
                            checkbox_inner_rect.min + Vec2::new(4.0, 9.0),
                            checkbox_inner_rect.min + Vec2::new(8.0, 13.0),
                            checkbox_inner_rect.min + Vec2::new(14.0, 5.0),
                        ];
                        ui.painter().line_segment(
                            [check_points[0], check_points[1]],
                            Stroke::new(2.0, Color32::WHITE),
                        );
                        ui.painter().line_segment(
                            [check_points[1], check_points[2]],
                            Stroke::new(2.0, Color32::WHITE),
                        );
                    }

                    // Handle row checkbox click
                    let row_checkbox_id = table_id.with(format!("row_checkbox_{}", row_idx));
                    // Pointer only: Space on the focused row toggles it.
                    let checkbox_response =
                        ui.interact(checkbox_inner_rect, row_checkbox_id, Sense::CLICK);
                    let toggled =
                        checkbox_response.clicked() || keys.toggle_selection == Some(row_idx);
                    if toggled && !row.readonly {
                        if let Some(selected) = state.selected_rows.get_mut(row_idx) {
                            *selected = !*selected;
                        }

                        // Update header checkbox state based on row selections
                        // Only consider non-readonly rows for header checkbox state
                        let non_readonly_indices: Vec<usize> = rows
                            .iter()
                            .enumerate()
                            .filter(|(_, row)| !row.readonly)
                            .map(|(idx, _)| idx)
                            .collect();

                        if !non_readonly_indices.is_empty() {
                            let all_non_readonly_selected = non_readonly_indices
                                .iter()
                                .all(|&idx| state.selected_rows.get(idx).copied().unwrap_or(false));
                            let none_non_readonly_selected =
                                non_readonly_indices.iter().all(|&idx| {
                                    !state.selected_rows.get(idx).copied().unwrap_or(false)
                                });
                            state.header_checkbox =
                                all_non_readonly_selected && !none_non_readonly_selected;
                        }
                    }

                    current_x += checkbox_width;
                }

                // Row drawer arrow
                if allow_drawer {
                    let arrow_area_rect = Rect::from_min_size(
                        egui::pos2(current_x, current_y),
                        Vec2::new(drawer_arrow_width, row_height),
                    );

                    if row.drawer.is_some() {
                        let is_open = state.drawer_open_rows.contains(&row_idx);
                        let arrow_color = m3.color(ColorRole::OnSurfaceVariant);
                        let center = arrow_area_rect.center();

                        if is_open {
                            // Down chevron: v
                            let pts = [
                                center + Vec2::new(-5.0, -3.0),
                                center + Vec2::new(0.0, 3.0),
                                center + Vec2::new(5.0, -3.0),
                            ];
                            ui.painter()
                                .line_segment([pts[0], pts[1]], Stroke::new(2.0, arrow_color));
                            ui.painter()
                                .line_segment([pts[1], pts[2]], Stroke::new(2.0, arrow_color));
                        } else {
                            // Right chevron: >
                            let pts = [
                                center + Vec2::new(-3.0, -5.0),
                                center + Vec2::new(3.0, 0.0),
                                center + Vec2::new(-3.0, 5.0),
                            ];
                            ui.painter()
                                .line_segment([pts[0], pts[1]], Stroke::new(2.0, arrow_color));
                            ui.painter()
                                .line_segment([pts[1], pts[2]], Stroke::new(2.0, arrow_color));
                        }

                        let arrow_id = table_id.with(format!("drawer_arrow_{}", row_idx));
                        // Pointer only: Right and Left on the focused row
                        // open and close the drawer.
                        let arrow_response = ui.interact(arrow_area_rect, arrow_id, Sense::CLICK);
                        let keyed = keys
                            .drawer
                            .is_some_and(|(r, open)| r == row_idx && open != is_open);
                        if arrow_response.clicked() || keyed {
                            if is_open {
                                state.drawer_open_rows.remove(&row_idx);
                            } else {
                                state.drawer_open_rows.insert(row_idx);
                            }
                        }
                    }

                    current_x += drawer_arrow_width;
                }

                // Track row actions for this specific row
                let mut row_actions: Vec<RowAction> = Vec::new();

                // Row cells
                for (cell_idx, cell) in row.cells.iter().enumerate() {
                    if let Some(column) = columns.get(cell_idx) {
                        let cell_rect = Rect::from_min_size(
                            egui::pos2(current_x, current_y),
                            Vec2::new(column.width, row_height),
                        );

                        let is_row_editing = state.editing_rows.contains(&row_idx);
                        let is_actions_column = column.title == "Actions";

                        if is_actions_column {
                            // Render action buttons
                            let button_rect = Rect::from_min_size(
                                egui::pos2(current_x + 8.0, current_y + (row_height - 32.0) / 2.0),
                                Vec2::new(column.width - 16.0, 32.0),
                            );

                            ui.scope_builder(egui::UiBuilder::new().max_rect(button_rect), |ui| {
                                egui::ScrollArea::horizontal()
                                    .id_salt(format!("actions_scroll_{}", row_idx))
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            if is_row_editing {
                                                if ui
                                                    .add(MaterialButton::filled("Save").small())
                                                    .clicked()
                                                {
                                                    row_actions.push(RowAction::Save(row_idx));
                                                }
                                                if ui
                                                    .add(MaterialButton::filled("Cancel").small())
                                                    .clicked()
                                                {
                                                    row_actions.push(RowAction::Cancel(row_idx));
                                                }
                                            } else {
                                                if ui
                                                    .add(MaterialButton::filled("Edit").small())
                                                    .clicked()
                                                {
                                                    row_actions.push(RowAction::Edit(row_idx));
                                                }
                                                if ui
                                                    .add(MaterialButton::filled("Delete").small())
                                                    .clicked()
                                                {
                                                    row_actions.push(RowAction::Delete(row_idx));
                                                }
                                            }
                                        });
                                    });
                            });
                        } else if is_row_editing {
                            // Render editable text field
                            let edit_rect = Rect::from_min_size(
                                egui::pos2(current_x + 8.0, current_y + (row_height - 24.0) / 2.0),
                                Vec2::new(column.width - 16.0, 24.0),
                            );

                            // Get or initialize edit data
                            let edit_data = state.edit_data.entry(row_idx).or_insert_with(|| {
                                row.cells
                                    .iter()
                                    .map(|c| match &c.content {
                                        CellContent::Text(t) => t.text().to_string(),
                                        CellContent::Widget(_) => String::new(),
                                    })
                                    .collect()
                            });

                            // Ensure we have enough entries for this cell
                            if edit_data.len() <= cell_idx {
                                edit_data.resize(cell_idx + 1, String::new());
                            }

                            if let Some(edit_text) = edit_data.get_mut(cell_idx) {
                                ui.scope_builder(
                                    egui::UiBuilder::new().max_rect(edit_rect),
                                    |ui| {
                                        let editor = ui.add(
                                            egui::TextEdit::singleline(edit_text)
                                                .id_salt(table_id.with((
                                                    "cell_edit",
                                                    row_idx,
                                                    cell_idx,
                                                )))
                                                .desired_width(column.width - 16.0),
                                        );
                                        // Screen readers name the editor by
                                        // its column and row.
                                        let name = format!("{}, row {}", column.title, row_idx + 1);
                                        ui.ctx().accesskit_node_builder(editor.id, |node| {
                                            node.set_label(name);
                                        });
                                    },
                                );
                            }
                        } else {
                            // Determine alignment from cell or column
                            let h_align = cell.h_align.as_ref().unwrap_or(&column.h_align);
                            let v_align = cell.v_align.as_ref().unwrap_or(&column.v_align);

                            match &cell.content {
                                CellContent::Text(cell_text) => {
                                    // Save current clip rect and set clipping to cell bounds
                                    let old_clip_rect = ui.clip_rect();
                                    let cell_clip_rect = cell_rect.intersect(old_clip_rect);
                                    ui.set_clip_rect(cell_clip_rect);

                                    // Render normal text with alignment
                                    let available_width = column.width - 32.0; // Account for padding

                                    // Use responsive font size (same calculation as header font size)
                                    let base_cell_font_size =
                                        if let Some((ref font_id, _)) = theme.data_text_style {
                                            font_id.size
                                        } else {
                                            14.0
                                        };
                                    let responsive_cell_font_size =
                                        if effective_width < NARROW_THRESHOLD {
                                            base_cell_font_size * 0.75 // e.g., 10.5px for very narrow
                                        } else if effective_width < COMPACT_THRESHOLD {
                                            base_cell_font_size * 0.875 // e.g., 12.25px for compact
                                        } else {
                                            base_cell_font_size // e.g., 14px for normal
                                        };
                                    let cell_font =
                                        FontId::new(responsive_cell_font_size, cell_family.clone());

                                    let text_color = if cell.placeholder {
                                        m3.color(ColorRole::OnSurfaceVariant)
                                    } else if let Some((_, ref color)) = theme.data_text_style {
                                        *color
                                    } else {
                                        m3.color(ColorRole::OnSurface)
                                    };

                                    let galley = ui.painter().layout_job(egui::text::LayoutJob {
                                        text: cell_text.text().to_string(),
                                        sections: vec![egui::text::LayoutSection {
                                            leading_space: 0.0,
                                            wrap_indent: 0.0,
                                            byte_range: egui::text::ByteIndex(0)
                                                ..egui::text::ByteIndex(cell_text.text().len()),
                                            format: egui::TextFormat {
                                                font_id: cell_font,
                                                color: text_color,
                                                ..Default::default()
                                            },
                                        }],
                                        wrap: egui::text::TextWrapping {
                                            max_width: available_width,
                                            ..Default::default()
                                        },
                                        break_on_newline: true,
                                        halign: egui::Align::LEFT, // Always left-align within galley; positioning handles cell alignment
                                        justify: false,
                                        first_row_min_height: 0.0,
                                        round_output_to_gui: true,
                                        keep_trailing_whitespace: false,
                                    });

                                    // Calculate horizontal position based on alignment
                                    let text_x = match h_align {
                                        HAlign::Left => current_x + 16.0,
                                        HAlign::Center => {
                                            current_x + (column.width - galley.size().x) / 2.0
                                        }
                                        HAlign::Right => {
                                            current_x + column.width - 16.0 - galley.size().x
                                        }
                                    };

                                    // Calculate vertical position based on alignment
                                    let text_y = match v_align {
                                        VAlign::Top => current_y + 8.0,
                                        VAlign::Center => {
                                            current_y + (row_height - galley.size().y) / 2.0
                                        }
                                        VAlign::Bottom => {
                                            current_y + row_height - galley.size().y - 8.0
                                        }
                                    };

                                    // Check tooltip settings before painting
                                    // (need galley size before it's moved)
                                    let text_width = galley.size().x;
                                    let should_show_tooltip = if theme.enable_cell_tooltips {
                                        // Always show tooltips when explicitly enabled
                                        true
                                    } else if theme.smart_cell_tooltips {
                                        // Only show tooltip if text is truncated (wider than available space)
                                        text_width > available_width
                                    } else {
                                        // Tooltips disabled
                                        false
                                    };

                                    let text_pos = egui::pos2(text_x, text_y);
                                    ui.painter().galley(text_pos, galley, text_color);

                                    if should_show_tooltip {
                                        let cell_interact_id =
                                            table_id.with(format!("cell_{}_{}", row_idx, cell_idx));
                                        let cell_response = ui.interact(
                                            cell_rect,
                                            cell_interact_id,
                                            Sense::hover(),
                                        );
                                        if cell_response.hovered() {
                                            use crate::tooltip::{
                                                show_tooltip_on_hover, TooltipPosition,
                                            };
                                            show_tooltip_on_hover(
                                                ui,
                                                &cell_response,
                                                cell_text.text(),
                                                TooltipPosition::Auto,
                                            );
                                        }
                                    }

                                    // Draw edit icon if requested
                                    if cell.show_edit_icon {
                                        let icon_size = 16.0;
                                        let icon_x = current_x + column.width - icon_size - 8.0;
                                        let icon_y = current_y + (row_height - icon_size) / 2.0;
                                        let icon_rect = Rect::from_min_size(
                                            egui::pos2(icon_x, icon_y),
                                            Vec2::splat(icon_size),
                                        );
                                        // Draw simple pencil icon
                                        let icon_color = m3.color(ColorRole::OnSurfaceVariant);
                                        ui.painter().line_segment(
                                            [
                                                icon_rect.left_top() + Vec2::new(4.0, 10.0),
                                                icon_rect.left_top() + Vec2::new(10.0, 4.0),
                                            ],
                                            Stroke::new(1.5, icon_color),
                                        );
                                        ui.painter().line_segment(
                                            [
                                                icon_rect.left_top() + Vec2::new(2.0, 12.0),
                                                icon_rect.left_top() + Vec2::new(4.0, 10.0),
                                            ],
                                            Stroke::new(1.5, icon_color),
                                        );
                                    }

                                    // Restore original clip rect
                                    ui.set_clip_rect(old_clip_rect);
                                }
                                CellContent::Widget(widget_fn) => {
                                    // Save current clip rect and set clipping to cell bounds
                                    let old_clip_rect = ui.clip_rect();
                                    let cell_clip_rect = cell_rect.intersect(old_clip_rect);
                                    ui.set_clip_rect(cell_clip_rect);

                                    // Render custom widget
                                    // Calculate widget rect based on alignment
                                    let padding = 8.0;
                                    let available_width = column.width - 2.0 * padding;
                                    let available_height = row_height - 2.0 * padding;

                                    // For now, center the widget area. Alignment can be refined based on widget's actual size
                                    let widget_rect = match (h_align, v_align) {
                                        (HAlign::Left, VAlign::Top) => Rect::from_min_size(
                                            egui::pos2(current_x + padding, current_y + padding),
                                            Vec2::new(available_width, available_height),
                                        ),
                                        (HAlign::Center, VAlign::Center) => Rect::from_min_size(
                                            egui::pos2(current_x + padding, current_y + padding),
                                            Vec2::new(available_width, available_height),
                                        ),
                                        (HAlign::Right, VAlign::Center) => Rect::from_min_size(
                                            egui::pos2(current_x + padding, current_y + padding),
                                            Vec2::new(available_width, available_height),
                                        ),
                                        _ => Rect::from_min_size(
                                            egui::pos2(current_x + padding, current_y + padding),
                                            Vec2::new(available_width, available_height),
                                        ),
                                    };

                                    ui.scope_builder(
                                        egui::UiBuilder::new().max_rect(widget_rect),
                                        |ui| {
                                            // Apply alignment to the UI
                                            match h_align {
                                                HAlign::Left => ui.with_layout(
                                                    egui::Layout::left_to_right(egui::Align::Min),
                                                    |ui| {
                                                        widget_fn(ui);
                                                    },
                                                ),
                                                HAlign::Center => ui.with_layout(
                                                    egui::Layout::left_to_right(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        widget_fn(ui);
                                                    },
                                                ),
                                                HAlign::Right => ui.with_layout(
                                                    egui::Layout::right_to_left(egui::Align::Min),
                                                    |ui| {
                                                        widget_fn(ui);
                                                    },
                                                ),
                                            };
                                        },
                                    );

                                    // Restore original clip rect
                                    ui.set_clip_rect(old_clip_rect);
                                }
                            }
                        }

                        current_x += column.width;
                    }
                }

                // Add this row's actions to the global collection
                all_row_actions.extend(row_actions);

                current_y += row_height;

                // Draw open drawer panel below this row
                if let Some(open_drawer_height) = drawer_heights.get(row_idx).copied() {
                    if open_drawer_height > 0.0 {
                        if let Some(drawer_fn) = &row.drawer {
                            let drawer_rect = Rect::from_min_size(
                                egui::pos2(rect.min.x, current_y),
                                Vec2::new(total_width, open_drawer_height),
                            );

                            // Save the current clip rect and set a new one constrained to table bounds
                            let old_clip_rect = ui.clip_rect();
                            let table_clip_rect = rect.intersect(old_clip_rect);
                            ui.set_clip_rect(table_clip_rect);

                            // Drawer background: match the row color above
                            // Recalculate row_bg using same logic as row rendering (lines 675-696)
                            let drawer_bg = if let Some(custom_color) = row.color {
                                custom_color
                            } else if row_selected {
                                theme
                                    .selected_row_color
                                    .unwrap_or_else(|| m3.color(ColorRole::SecondaryContainer))
                            } else if row.readonly {
                                // Subtle background for readonly rows
                                readonly_color
                            } else if row_idx % 2 == 1 {
                                theme.data_row_color.unwrap_or(stripe_color)
                            } else {
                                background_color
                            };
                            ui.painter()
                                .rect_filled(drawer_rect, CornerRadius::ZERO, drawer_bg);

                            // Left accent stripe in primary color
                            let primary = m3.color(ColorRole::Primary);
                            ui.painter().rect_filled(
                                Rect::from_min_size(
                                    drawer_rect.left_top(),
                                    Vec2::new(3.0, open_drawer_height),
                                ),
                                CornerRadius::ZERO,
                                primary,
                            );

                            // Render drawer content with proper clipping using child_ui
                            let content_rect = Rect::from_min_size(
                                drawer_rect.left_top() + Vec2::new(12.0, 12.0),
                                Vec2::new(total_width - 24.0, open_drawer_height - 24.0),
                            );

                            // Get parent's clip rect and intersect with our content rect for proper clipping
                            let parent_clip_rect = ui.clip_rect();
                            let clipped_rect = content_rect.intersect(parent_clip_rect);

                            // Use child_ui with proper clip rect inheritance
                            let mut child_ui = ui.new_child(
                                egui::UiBuilder::new()
                                    .max_rect(content_rect)
                                    .layout(egui::Layout::top_down(egui::Align::LEFT))
                                    .id_salt(format!("drawer_{}", row_idx)),
                            );
                            child_ui.set_clip_rect(clipped_rect);

                            // Remove default top spacing for visual consistency
                            child_ui.style_mut().spacing.item_spacing.y = 0.0;

                            drawer_fn(&mut child_ui);

                            // Cache the actual measured height for next frame if auto-sizing
                            if drawer_row_height.is_none() {
                                let actual_height = child_ui.min_rect().height().max(40.0) + 24.0;
                                ui.data_mut(|data| {
                                    data.insert_temp(
                                        table_id.with(format!("drawer_height_{}", row_idx)),
                                        actual_height,
                                    );
                                });
                            }

                            // Divider at the bottom of the drawer
                            let divider_thickness = theme.divider_thickness.unwrap_or(1.0);
                            let divider_color = theme
                                .divider_color
                                .unwrap_or_else(|| m3.color(ColorRole::OutlineVariant));
                            ui.painter().line_segment(
                                [
                                    egui::pos2(rect.min.x, current_y + open_drawer_height),
                                    egui::pos2(
                                        rect.min.x + total_width,
                                        current_y + open_drawer_height,
                                    ),
                                ],
                                Stroke::new(divider_thickness, divider_color),
                            );

                            // Restore the original clip rect
                            ui.set_clip_rect(old_clip_rect);

                            current_y += open_drawer_height;
                        }
                    }
                }
            }

            // Draw progress indicator if visible
            if progress_visible {
                // Dim the rows with the table's own surface, so the scrim
                // follows light and dark themes.
                let scrim_color = background_color.gamma_multiply(0.5);
                ui.painter().rect_filled(rect, corner_radius, scrim_color);

                // Draw progress bar
                let progress_rect = Rect::from_min_size(
                    egui::pos2(rect.min.x, rect.min.y + header_height),
                    Vec2::new(total_width, 4.0),
                );

                let progress_color = m3.color(ColorRole::Primary);
                ui.painter()
                    .rect_filled(progress_rect, CornerRadius::ZERO, progress_color);
            }
        }

        // === PERFORMANCE OPTIMIZATION: Update Cache ===
        // Update cached values if we recalculated them
        if needs_cache_update {
            state.cached_row_heights = row_heights.clone();
            state.cached_header_height = header_height;
            state.layout_cache_hash = current_layout_hash;
            state.last_refresh_time = current_time;
        }

        // Persist the state
        ui.data_mut(|d| d.insert_persisted(table_id, state.clone()));

        // Store editing state back to memory for external access
        ui.memory_mut(|mem| {
            mem.data.insert_temp(
                table_id.with("external_edit_state"),
                (state.editing_rows.clone(), state.edit_data.clone()),
            );
        });

        // Check for column clicks using stored state
        let column_clicked = ui
            .memory(|mem| {
                mem.data
                    .get_temp::<Option<usize>>(table_id.with("column_clicked"))
            })
            .flatten();

        // Clear the stored click state
        ui.memory_mut(|mem| {
            mem.data
                .remove::<Option<usize>>(table_id.with("column_clicked"));
        });

        // Ensure the UI cursor is advanced past the full table height
        // This is critical when child UIs are used for drawer content
        ui.expand_to_include_rect(rect);
        ui.set_style(previous_style);

        DataTableResponse {
            response,
            selected_rows: state.selected_rows,
            header_checkbox: state.header_checkbox,
            column_clicked,
            sort_state: (state.sorted_column, state.sort_direction.clone()),
            row_actions: all_row_actions,
        }
    }
}

impl Widget for MaterialDataTable<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        self.show(ui).response
    }
}

#[cfg(test)]
mod style_tests {
    use crate::datatable::data_table;

    /// Regression test for nikescar/egui-material3#20: showing a data table
    /// changes neither the global style nor the style of widgets after it.
    #[test]
    fn test_table_does_not_leak_style() {
        let ctx = egui::Context::default();
        let marker = egui::Color32::from_rgb(1, 2, 3);
        ctx.global_style_mut(|style| {
            style.visuals.widgets.inactive.bg_fill = marker;
            style.visuals.grid.striped = false;
            style.visuals.table.striped = false;
        });
        let mut after = None;
        ctx.run_ui(Default::default(), |ui| {
            data_table()
                .column("Col", 100.0, false)
                .row(|row| row.cell("A"))
                .show(ui);
            after = Some(ui.style().visuals.clone());
        })
        .textures_delta
        .clear();
        let global = ctx.global_style().visuals.clone();
        assert_eq!(
            global.widgets.inactive.bg_fill, marker,
            "the global style must keep the app's colours"
        );
        assert!(
            !global.grid.striped,
            "the global style must not become striped"
        );
        assert_eq!(
            after.map(|v| (v.widgets.inactive.bg_fill, v.grid.striped)),
            Some((marker, false)),
            "widgets after the table must keep the caller's style"
        );
    }
}

/// What the keyboard asked a data table to do this frame.
#[derive(Debug, Default)]
struct TableKeys {
    /// The table's one Tab stop: a header control or a row.
    stop: Option<Id>,
    /// The row whose selection Space toggled.
    toggle_selection: Option<usize>,
    /// The row whose drawer Right (`true`) or Left (`false`) opens or
    /// closes.
    drawer: Option<(usize, bool)>,
}

/// The data table's keyboard model, a WAI-ARIA grid with one Tab stop: the
/// control or row that last had focus (at first the first row). The header
/// row holds the select-all checkbox and the sortable column headers, with
/// Left/Right (and Home/End) between them and Down to the first row; Enter
/// or Space activates one. Among the rows Up/Down move (Up from the first
/// row goes to the header), Home/End go to the first and last row, Space
/// toggles the row's selection and Right/Left open and close its drawer.
fn table_keyboard(ui: &Ui, table_id: Id, header: &[Id], rows: &[Id]) -> TableKeys {
    let stop_key = table_id.with("keyboard_stop");
    let all: Vec<(Id, bool)> = header.iter().chain(rows).map(|id| (*id, true)).collect();
    let mut keys = TableKeys::default();
    let focused = ui
        .memory(|m| m.focused())
        .filter(|f| all.iter().any(|(id, _)| id == f));
    if let Some(focused) = focused {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                focused,
                EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            );
        });
        let pressed = |key| ui.ctx().input_mut(|i| i.consume_key(Modifiers::NONE, key));
        let mut target = None;
        if let Some(h) = header.iter().position(|id| *id == focused) {
            if pressed(Key::ArrowRight) {
                target = header.get(h + 1);
            } else if pressed(Key::ArrowLeft) {
                target = h.checked_sub(1).and_then(|p| header.get(p));
            } else if pressed(Key::Home) {
                target = header.first();
            } else if pressed(Key::End) {
                target = header.last();
            } else if pressed(Key::ArrowDown) {
                target = rows.first();
            }
        } else if let Some(r) = rows.iter().position(|id| *id == focused) {
            if pressed(Key::ArrowDown) {
                target = rows.get(r + 1);
            } else if pressed(Key::ArrowUp) {
                target = match r.checked_sub(1) {
                    Some(p) => rows.get(p),
                    None => header.first(),
                };
            } else if pressed(Key::Home) {
                target = rows.first();
            } else if pressed(Key::End) {
                target = rows.last();
            } else if pressed(Key::Space) {
                keys.toggle_selection = Some(r);
            } else if pressed(Key::ArrowRight) {
                keys.drawer = Some((r, true));
            } else if pressed(Key::ArrowLeft) {
                keys.drawer = Some((r, false));
            }
        }
        if let Some(&target) = target {
            ui.memory_mut(|m| m.request_focus(target));
        }
        let now = target.copied().unwrap_or(focused);
        ui.data_mut(|d| d.insert_temp(stop_key, now));
    }
    let remembered = ui
        .data(|d| d.get_temp::<Id>(stop_key))
        .and_then(|stop| all.iter().position(|(id, _)| *id == stop));
    let first_row = if rows.is_empty() { 0 } else { header.len() };
    let stop = crate::navigation::tab_stop(ui.ctx(), &all, remembered.or(Some(first_row)));
    keys.stop = stop.and_then(|i| all.get(i)).map(|(id, _)| *id);
    keys
}
