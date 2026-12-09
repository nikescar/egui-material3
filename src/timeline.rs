//! Material Design 3 Timeline Components
//!
//! # M3 Color Role Usage
//!
//! Colours come from the context's [`MaterialTheme`], type from the M3 type
//! scale ([`TypeRole`]).
//!
//! - **outlineVariant**: Timeline axis line
//! - **outline**: Default (grey) markers
//! - **primary**: Event markers, active indicators
//! - **onSurface**: Event text, and the state layer on a hovered or pressed
//!   item with an action
//! - **onSurfaceVariant**: Timestamps, supporting text

use crate::tokens::{ColorRole, InteractionState, Shape, TypeRole};
use crate::MaterialTheme;
use egui::text::LayoutJob;
use egui::{self, Color32, FontId, Galley, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, Widget};
use std::sync::Arc;

/// Position where timeline content appears relative to the timeline axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelinePosition {
    /// Content appears on the left side of the timeline
    Left,
    /// Content appears on the right side of the timeline
    #[default]
    Right,
    /// Content alternates between left and right sides
    Alternate,
    /// Content alternates between right and left sides (starts on right)
    AlternateReverse,
}

/// Variant for timeline dot appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelineDotVariant {
    /// Filled solid dot
    #[default]
    Filled,
    /// Outlined dot with border
    Outlined,
}

/// Color scheme for timeline dot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelineDotColor {
    /// Grey color (default)
    #[default]
    Grey,
    /// Inherit color from context
    Inherit,
    /// Primary theme color
    Primary,
    /// Secondary theme color
    Secondary,
    /// Error/danger color
    Error,
    /// Info color
    Info,
    /// Success color
    Success,
    /// Warning color
    Warning,
}

/// Material Design timeline component.
///
/// Timelines display a list of events in chronological order.
/// They can be used to show a sequence of events, process steps, or historical data.
///
/// # Example
/// ```rust
/// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
/// # egui::__run_test_ui(|ui| {
/// ui.add(MaterialTimeline::new()
///     .position(TimelinePosition::Right)
///     .item(TimelineItem::new()
///         .content("First event")
///         .dot(TimelineDot::new()
///             .color(TimelineDotColor::Primary)))
///     .item(TimelineItem::new()
///         .content("Second event")
///         .dot(TimelineDot::new()
///             .color(TimelineDotColor::Success))));
/// # });
/// ```
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct MaterialTimeline<'a> {
    /// Position of content relative to timeline
    position: TimelinePosition,
    /// List of timeline items
    items: Vec<TimelineItem<'a>>,
    /// Optional unique ID for this timeline
    id: Option<egui::Id>,
}

/// Individual item in a timeline.
pub struct TimelineItem<'a> {
    /// Main content text
    content: Option<String>,
    /// Custom content renderer (takes precedence over content text)
    #[allow(clippy::type_complexity)]
    content_custom: Option<Box<dyn Fn(&mut Ui) + 'a>>,
    /// Optional opposite side content
    opposite_content: Option<String>,
    /// Timeline dot configuration
    dot: Option<TimelineDot>,
    /// Whether to show connector line below this item
    show_connector: bool,
    /// Optional callback when item is clicked
    action: Option<Box<dyn Fn() + 'a>>,
    /// Optional custom content color
    content_color: Option<Color32>,
    /// Optional custom opposite content color
    opposite_content_color: Option<Color32>,
    /// Custom min height for this item (useful for cards/complex content)
    min_height: Option<f32>,
}

/// Timeline dot/indicator configuration.
pub struct TimelineDot {
    /// Visual variant (filled or outlined)
    variant: TimelineDotVariant,
    /// Color scheme
    color: TimelineDotColor,
    /// Optional icon text to display in the dot
    icon: Option<String>,
    /// Optional texture icon to display in the dot
    texture_icon: Option<egui::TextureId>,
    /// Optional custom color
    custom_color: Option<Color32>,
    /// Optional custom dot size (defaults to DOT_SIZE constant)
    size: Option<f32>,
}

impl<'a> MaterialTimeline<'a> {
    /// Create a new timeline with default right-aligned position.
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let timeline = MaterialTimeline::new();
    /// ```
    pub fn new() -> Self {
        Self {
            position: TimelinePosition::default(),
            items: Vec::new(),
            id: None,
        }
    }

    /// Set the position where content appears relative to the timeline axis.
    ///
    /// # Arguments
    /// * `position` - The position (Left, Right, Alternate, or AlternateReverse)
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let timeline = MaterialTimeline::new()
    ///     .position(TimelinePosition::Alternate);
    /// ```
    pub fn position(mut self, position: TimelinePosition) -> Self {
        self.position = position;
        self
    }

    /// Add an item to the timeline.
    ///
    /// # Arguments
    /// * `item` - The timeline item to add
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let timeline = MaterialTimeline::new()
    ///     .item(TimelineItem::new().content("Event"));
    /// ```
    pub fn item(mut self, item: TimelineItem<'a>) -> Self {
        self.items.push(item);
        self
    }

    /// Set a unique ID for this timeline to avoid widget ID collisions.
    ///
    /// # Arguments
    /// * `id` - Unique identifier
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let timeline = MaterialTimeline::new()
    ///     .id(egui::Id::unique("my_timeline"));
    /// ```
    pub fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }
}

impl<'a> TimelineItem<'a> {
    /// Create a new timeline item.
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let item = TimelineItem::new();
    /// ```
    pub fn new() -> Self {
        Self {
            content: None,
            content_custom: None,
            opposite_content: None,
            dot: None,
            show_connector: true,
            action: None,
            content_color: None,
            opposite_content_color: None,
            min_height: None,
        }
    }

    /// Set the main content text.
    ///
    /// # Arguments
    /// * `text` - Content text to display
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let item = TimelineItem::new()
    ///     .content("Event description");
    /// ```
    pub fn content(mut self, text: impl Into<String>) -> Self {
        self.content = Some(text.into());
        self
    }

    /// Set custom content renderer with a closure.
    ///
    /// This takes precedence over the text-based `content()` method.
    ///
    /// # Arguments
    /// * `render` - Closure that renders custom UI
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let item = TimelineItem::new()
    ///     .content_custom(|ui| {
    ///         ui.label("Custom content");
    ///         ui.button("Click me");
    ///     });
    /// ```
    pub fn content_custom<F: Fn(&mut Ui) + 'a>(mut self, render: F) -> Self {
        self.content_custom = Some(Box::new(render));
        self
    }

    /// Set minimum height for this timeline item.
    ///
    /// Useful when using custom content that needs more vertical space.
    ///
    /// # Arguments
    /// * `height` - Minimum height in pixels
    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = Some(height);
        self
    }

    /// Set the opposite side content text.
    ///
    /// This appears on the opposite side of the timeline axis from the main content.
    ///
    /// # Arguments
    /// * `text` - Opposite content text to display
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let item = TimelineItem::new()
    ///     .content("Event description")
    ///     .opposite_content("09:30 am");
    /// ```
    pub fn opposite_content(mut self, text: impl Into<String>) -> Self {
        self.opposite_content = Some(text.into());
        self
    }

    /// Set the timeline dot configuration.
    ///
    /// # Arguments
    /// * `dot` - TimelineDot configuration
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let item = TimelineItem::new()
    ///     .content("Event")
    ///     .dot(TimelineDot::new()
    ///         .color(TimelineDotColor::Primary));
    /// ```
    pub fn dot(mut self, dot: TimelineDot) -> Self {
        self.dot = Some(dot);
        self
    }

    /// Set whether to show the connector line below this item.
    ///
    /// # Arguments
    /// * `show` - true to show connector, false to hide
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let item = TimelineItem::new()
    ///     .content("Final event")
    ///     .show_connector(false); // Last item doesn't need connector
    /// ```
    pub fn show_connector(mut self, show: bool) -> Self {
        self.show_connector = show;
        self
    }

    /// Set a callback to execute when this item is clicked.
    ///
    /// # Arguments
    /// * `action` - Callback function
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let item = TimelineItem::new()
    ///     .content("Clickable event")
    ///     .on_click(|| println!("Item clicked"));
    /// ```
    pub fn on_click<F: Fn() + 'a>(mut self, action: F) -> Self {
        self.action = Some(Box::new(action));
        self
    }

    /// Set custom color for the main content.
    ///
    /// # Arguments
    /// * `color` - Custom color
    pub fn content_color(mut self, color: Color32) -> Self {
        self.content_color = Some(color);
        self
    }

    /// Set custom color for the opposite content.
    ///
    /// # Arguments
    /// * `color` - Custom color
    pub fn opposite_content_color(mut self, color: Color32) -> Self {
        self.opposite_content_color = Some(color);
        self
    }
}

impl TimelineDot {
    /// Create a new timeline dot with default settings.
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let dot = TimelineDot::new();
    /// ```
    pub fn new() -> Self {
        Self {
            variant: TimelineDotVariant::default(),
            color: TimelineDotColor::default(),
            icon: None,
            texture_icon: None,
            custom_color: None,
            size: None,
        }
    }

    /// Set the visual variant (filled or outlined).
    ///
    /// # Arguments
    /// * `variant` - Dot variant
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let dot = TimelineDot::new()
    ///     .variant(TimelineDotVariant::Outlined);
    /// ```
    pub fn variant(mut self, variant: TimelineDotVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Set the color scheme.
    ///
    /// # Arguments
    /// * `color` - Color scheme
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let dot = TimelineDot::new()
    ///     .color(TimelineDotColor::Primary);
    /// ```
    pub fn color(mut self, color: TimelineDotColor) -> Self {
        self.color = color;
        self
    }

    /// Set an icon to display in the dot.
    ///
    /// # Arguments
    /// * `icon` - Icon text (emoji or character)
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let dot = TimelineDot::new()
    ///     .icon("✓");
    /// ```
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Set a texture icon to display in the dot.
    ///
    /// # Arguments
    /// * `texture` - Texture ID from egui's texture manager
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// # let texture_id = egui::TextureId::default();
    /// let dot = TimelineDot::new()
    ///     .texture_icon(texture_id);
    /// ```
    pub fn texture_icon(mut self, texture: egui::TextureId) -> Self {
        self.texture_icon = Some(texture);
        self
    }

    /// Set a custom color for the dot.
    ///
    /// # Arguments
    /// * `color` - Custom color
    pub fn custom_color(mut self, color: Color32) -> Self {
        self.custom_color = Some(color);
        self
    }

    /// Set a custom size for the dot.
    ///
    /// # Arguments
    /// * `size` - Dot diameter in pixels
    ///
    /// # Example
    /// ```rust
    /// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
    /// let dot = TimelineDot::new()
    ///     .size(40.0)  // Large dot
    ///     .icon("🚀");
    /// ```
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }
}

impl Default for TimelineDot {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Default for TimelineItem<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Default for MaterialTimeline<'a> {
    fn default() -> Self {
        Self::new()
    }
}

// Constants for Material Design 3 timeline styling
const DOT_SIZE: f32 = 12.0;
const CONNECTOR_WIDTH: f32 = 2.0;
/// Horizontal gap between the axis (dot edge) and the text beside it.
const CONTENT_GAP: f32 = 16.0;
/// Vertical gap between consecutive items.
const ROW_GAP: f32 = 16.0;
/// Minimum height of an item row.
const MIN_ITEM_SPACING: f32 = 24.0;
/// Width of the opposite-content column in Left/Right layouts.
const OPPOSITE_CONTENT_WIDTH: f32 = 80.0;
/// Default height reserved for custom content when no `min_height` is given.
const DEFAULT_CUSTOM_HEIGHT: f32 = 48.0;

/// Horizontal geometry of one row: where the axis is, and the spans for both text columns.
struct RowColumns {
    separator_x: f32,
    /// (left, right) of the content column.
    content: (f32, f32),
    /// (left, right) of the opposite column.
    opposite: (f32, f32),
    /// True when the content column is to the right of the axis.
    content_right: bool,
}

/// Measured layout of one row, computed before anything is painted.
struct RowLayout {
    columns: RowColumns,
    dot_size: f32,
    /// Offset from the row top to the dot center (and the first text line's center).
    line_center: f32,
    content_galley: Option<Arc<Galley>>,
    opposite_galley: Option<Arc<Galley>>,
    /// Offset from the row top to the top of the content text (first line centered on the dot).
    text_top: f32,
    /// Offset from the row top to the top of the opposite text.
    opposite_top: f32,
    height: f32,
}

fn dot_size_of(item: &TimelineItem<'_>) -> f32 {
    item.dot.as_ref().and_then(|d| d.size).unwrap_or(DOT_SIZE)
}

impl<'a> MaterialTimeline<'a> {
    /// The axis position and the two text columns of item `index` in `rect`.
    fn columns_for(
        &self,
        index: usize,
        rect: Rect,
        max_dot: f32,
        any_opposite: bool,
    ) -> RowColumns {
        let item_right = match self.position {
            TimelinePosition::Right => true,
            TimelinePosition::Left => false,
            TimelinePosition::Alternate => index.is_multiple_of(2),
            TimelinePosition::AlternateReverse => index % 2 == 1,
        };
        let alternate = matches!(
            self.position,
            TimelinePosition::Alternate | TimelinePosition::AlternateReverse
        );
        let half_dot = max_dot / 2.0;

        if alternate {
            // Axis in the middle; content on one half, opposite content on the other.
            let center = rect.center().x;
            let side = (rect.width() / 2.0 - half_dot - CONTENT_GAP).max(0.0);
            let right_span = (
                center + half_dot + CONTENT_GAP,
                center + half_dot + CONTENT_GAP + side,
            );
            let left_span = (
                center - half_dot - CONTENT_GAP - side,
                center - half_dot - CONTENT_GAP,
            );
            let (content, opposite) = if item_right {
                (right_span, left_span)
            } else {
                (left_span, right_span)
            };
            RowColumns {
                separator_x: center,
                content,
                opposite,
                content_right: item_right,
            }
        } else if item_right {
            // [opposite] axis [content ...........]
            let separator_x = if any_opposite {
                rect.min.x + OPPOSITE_CONTENT_WIDTH + CONTENT_GAP + half_dot
            } else {
                rect.min.x + half_dot
            };
            RowColumns {
                separator_x,
                content: (separator_x + half_dot + CONTENT_GAP, rect.max.x),
                opposite: (rect.min.x, rect.min.x + OPPOSITE_CONTENT_WIDTH),
                content_right: true,
            }
        } else {
            // [........... content] axis [opposite]
            let separator_x = if any_opposite {
                rect.max.x - OPPOSITE_CONTENT_WIDTH - CONTENT_GAP - half_dot
            } else {
                rect.max.x - half_dot
            };
            RowColumns {
                separator_x,
                content: (rect.min.x, separator_x - half_dot - CONTENT_GAP),
                opposite: (rect.max.x - OPPOSITE_CONTENT_WIDTH, rect.max.x),
                content_right: false,
            }
        }
    }
}

/// `text` laid out in `font` and `color`, wrapped at `width`.
fn layout_text(
    ui: &Ui,
    text: &str,
    font: &FontId,
    color: Color32,
    width: f32,
    align_right: bool,
) -> Arc<Galley> {
    let mut job = LayoutJob::simple(text.to_owned(), font.clone(), color, width.max(1.0));
    if align_right {
        job.halign = egui::Align::RIGHT;
    }
    ui.painter().layout_job(job)
}

/// Height of the first text line of `galley`, or `fallback` for an empty one.
fn first_row_height(galley: &Galley, fallback: f32) -> f32 {
    galley
        .rows
        .first()
        .map_or(fallback, |row| row.rect().height())
}

/// Paints a dot's icon into `rect`: a Material Symbols name as a symbol,
/// anything else (a glyph such as "✓", an emoji) as plain text.
fn paint_dot_icon(painter: &egui::Painter, rect: Rect, icon: &str, size: f32, color: Color32) {
    if crate::icon::resolve_symbol(icon).is_some() {
        crate::icon::paint_icon(
            painter,
            rect,
            &crate::icon::Icon::Symbol(icon.to_owned()),
            &crate::icon::SymbolOptions::default(),
            color,
        );
    } else {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            icon,
            FontId::proportional(size),
            color,
        );
    }
}

impl<'a> Widget for MaterialTimeline<'a> {
    fn ui(mut self, ui: &mut Ui) -> Response {
        let base_id = self.id.unwrap_or_else(|| ui.make_persistent_id("timeline"));

        // The last item never draws a connector.
        if let Some(last) = self.items.last_mut() {
            last.show_connector = false;
        }

        // Material Design 3 colors and type
        let m3 = MaterialTheme::of(ui.ctx());
        let on_surface = m3.color(ColorRole::OnSurface);
        let on_surface_variant = m3.color(ColorRole::OnSurfaceVariant);
        let outline = m3.color(ColorRole::Outline);
        let connector_color = m3.color(ColorRole::OutlineVariant);
        let label_font = TypeRole::BodyMedium.style().font_id(ui.ctx());
        let content_font = TypeRole::BodyLarge.style().font_id(ui.ctx());

        let available_width = ui.available_width();
        let max_dot = self.items.iter().map(dot_size_of).fold(DOT_SIZE, f32::max);
        let any_opposite = self.items.iter().any(|i| i.opposite_content.is_some());

        // Pass 1: measure every row against a provisional rect at the origin, so
        // wrapped text makes its row taller before anything is painted.
        let measure_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(available_width, 0.0));
        let mut rows: Vec<RowLayout> = Vec::with_capacity(self.items.len());
        for (index, item) in self.items.iter().enumerate() {
            let columns = self.columns_for(index, measure_rect, max_dot, any_opposite);
            let dot_size = dot_size_of(item);
            let content_width = columns.content.1 - columns.content.0;
            let opposite_width = columns.opposite.1 - columns.opposite.0;

            let content_galley = if item.content_custom.is_none() {
                item.content.as_ref().map(|text| {
                    let color = item.content_color.unwrap_or(on_surface);
                    layout_text(
                        ui,
                        text,
                        &content_font,
                        color,
                        content_width,
                        !columns.content_right,
                    )
                })
            } else {
                None
            };
            let opposite_galley = item.opposite_content.as_ref().map(|text| {
                let color = item.opposite_content_color.unwrap_or(on_surface_variant);
                // Opposite text hugs the axis: right-aligned when it sits left of it.
                layout_text(
                    ui,
                    text,
                    &label_font,
                    color,
                    opposite_width,
                    columns.content_right,
                )
            });

            let content_line = content_galley
                .as_ref()
                .map_or(content_font.size * 1.25, |g| {
                    first_row_height(g, content_font.size)
                });
            let opposite_line = opposite_galley
                .as_ref()
                .map_or(0.0, |g| first_row_height(g, label_font.size));
            let line_center = content_line.max(opposite_line).max(dot_size) / 2.0;
            let text_top = line_center - content_line / 2.0;
            let opposite_top = line_center - opposite_line / 2.0;

            let content_bottom = if item.content_custom.is_some() {
                item.min_height.unwrap_or(DEFAULT_CUSTOM_HEIGHT)
            } else {
                content_galley
                    .as_ref()
                    .map_or(0.0, |g| text_top + g.size().y)
            };
            let opposite_bottom = opposite_galley
                .as_ref()
                .map_or(0.0, |g| opposite_top + g.size().y);
            let body = content_bottom
                .max(opposite_bottom)
                .max(line_center + dot_size / 2.0)
                .max(item.min_height.unwrap_or(0.0));
            let gap = if index + 1 < self.items.len() {
                ROW_GAP
            } else {
                0.0
            };
            let height = (body + gap).max(MIN_ITEM_SPACING);

            rows.push(RowLayout {
                columns,
                dot_size,
                line_center,
                content_galley,
                opposite_galley,
                text_top,
                opposite_top,
                height,
            });
        }

        let total_height: f32 = rows.iter().map(|r| r.height).sum();
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(available_width, total_height.max(MIN_ITEM_SPACING)),
            Sense::hover(),
        );
        let dx = rect.min.x;
        let painter = ui.painter().clone();

        // Row tops in screen space, needed to draw connectors between rows.
        let mut row_tops = Vec::with_capacity(rows.len());
        let mut y = rect.min.y;
        for row in &rows {
            row_tops.push(y);
            y += row.height;
        }

        // Pass 2: paint.
        for (index, ((item, row), top)) in self
            .items
            .iter()
            .zip(rows.iter())
            .zip(row_tops.iter().copied())
            .enumerate()
        {
            let separator_x = row.columns.separator_x + dx;
            let dot_center = Pos2::new(separator_x, top + row.line_center);
            let dot_size = row.dot_size;

            // Connector from the bottom of this dot to the top of the next one.
            if item.show_connector {
                if let (Some(next_top), Some(next)) = (row_tops.get(index + 1), rows.get(index + 1))
                {
                    let next_x = next.columns.separator_x + dx;
                    let start = Pos2::new(separator_x, dot_center.y + dot_size / 2.0);
                    let end = Pos2::new(next_x, next_top + next.line_center - next.dot_size / 2.0);
                    painter
                        .line_segment([start, end], Stroke::new(CONNECTOR_WIDTH, connector_color));
                }
            }

            // Dot.
            let dot = item.dot.as_ref();
            let dot_color = match dot {
                Some(d) => d.custom_color.unwrap_or(match d.color {
                    TimelineDotColor::Grey => m3.color(ColorRole::Outline),
                    TimelineDotColor::Inherit => on_surface,
                    TimelineDotColor::Primary => m3.color(ColorRole::Primary),
                    TimelineDotColor::Secondary => m3.color(ColorRole::Secondary),
                    TimelineDotColor::Error => m3.color(ColorRole::Error),
                    TimelineDotColor::Info => m3.color(ColorRole::Tertiary),
                    // M3 has no success or warning colour role: these
                    // two stay fixed hues in every theme.
                    TimelineDotColor::Success => Color32::from_rgb(76, 175, 80),
                    TimelineDotColor::Warning => Color32::from_rgb(255, 152, 0),
                }),
                None => outline,
            };
            let variant = dot.map(|d| d.variant).unwrap_or_default();
            let icon_color = match variant {
                TimelineDotVariant::Filled => {
                    painter.circle_filled(dot_center, dot_size / 2.0, dot_color);
                    let sum = dot_color.r() as u32 + dot_color.g() as u32 + dot_color.b() as u32;
                    if sum > 384 {
                        Color32::BLACK
                    } else {
                        Color32::WHITE
                    }
                }
                TimelineDotVariant::Outlined => {
                    let stroke_width = (dot_size / 6.0).max(2.0);
                    painter.circle_stroke(
                        dot_center,
                        dot_size / 2.0 - stroke_width / 2.0,
                        Stroke::new(stroke_width, dot_color),
                    );
                    dot_color
                }
            };
            let icon_size = (dot_size * 0.7).max(10.0);
            if let Some(d) = dot {
                let icon_rect = Rect::from_center_size(dot_center, Vec2::splat(icon_size));
                if let Some(texture_id) = d.texture_icon {
                    painter.image(
                        texture_id,
                        icon_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else if let Some(icon) = &d.icon {
                    paint_dot_icon(&painter, icon_rect, icon, icon_size, icon_color);
                }
            }

            // Opposite content (e.g. a timestamp).
            if let Some(galley) = &row.opposite_galley {
                let (left, right) = row.columns.opposite;
                // Right-aligned galleys extend left from their anchor.
                let x = if row.columns.content_right {
                    right
                } else {
                    left
                } + dx;
                painter.galley(
                    Pos2::new(x, top + row.opposite_top),
                    Arc::clone(galley),
                    on_surface_variant,
                );
            }

            // Content.
            let (left, right) = row.columns.content;
            let content_rect = Rect::from_min_max(
                Pos2::new(left + dx, top),
                Pos2::new(right + dx, top + row.height),
            );
            let has_action = item.action.is_some();
            let interact = ui.interact(
                content_rect,
                base_id.with(("content", index)),
                if has_action {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );

            // M3 state layer (StateTokens) on an item with an action.
            if has_action {
                crate::a11y::button(
                    &interact,
                    true,
                    item.content.as_deref().unwrap_or("Timeline item"),
                );
                crate::paint::paint_state_layer_animated(
                    &painter,
                    interact.id,
                    content_rect,
                    Shape::EXTRA_SMALL.corner_radius(content_rect, m3.layout_direction),
                    on_surface,
                    InteractionState::from_response(&interact),
                );
            }

            if let Some(custom_render) = &item.content_custom {
                let align = if row.columns.content_right {
                    egui::Align::LEFT
                } else {
                    egui::Align::RIGHT
                };
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(content_rect)
                        .layout(egui::Layout::top_down(align)),
                    |ui| custom_render(ui),
                );
            } else if let Some(galley) = &row.content_galley {
                let x = if row.columns.content_right {
                    left
                } else {
                    right
                } + dx;
                painter.galley(
                    Pos2::new(x, top + row.text_top),
                    Arc::clone(galley),
                    on_surface,
                );
            }

            if has_action && interact.clicked() {
                if let Some(action) = &item.action {
                    action();
                }
            }
        }

        response
    }
}

/// Convenience function to create a timeline.
///
/// # Example
/// ```rust
/// # use egui_material3::{MaterialTimeline, TimelinePosition, TimelineItem, TimelineDot, TimelineDotColor, TimelineDotVariant, timeline};
/// # egui::__run_test_ui(|ui| {
/// ui.add(timeline()
///     .item(TimelineItem::new().content("Event 1"))
///     .item(TimelineItem::new().content("Event 2")));
/// # });
/// ```
pub fn timeline<'a>() -> MaterialTimeline<'a> {
    MaterialTimeline::new()
}
