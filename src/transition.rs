// ============================================================================
// Module:       transition
// Description:  Enter and exit transitions for popup layers (menus, tooltips).
//
// Dependencies: egui; crate::tokens::motion
// ============================================================================

//! Enter and exit transitions for popup surfaces drawn in their own layers.
//!
//! A popup is shown only while open, so its exit cannot be drawn by the
//! widget itself. [`snapshot`] keeps the shapes a popup's layers painted on
//! its last open frame, and [`paint_exit`] repaints them, fading, on the
//! frames after it closed. [`enter`] measures how far an opening popup is
//! into its enter transition, and [`scale_layer`] scales a layer about a
//! pivot (Compose's `graphicsLayer { scaleX; scaleY; transformOrigin }`).
//! With reduced motion ([`crate::tokens::motion::reduce_motion`]) the enter
//! is complete at once and nothing is repainted on exit.

use std::time::Duration;

use egui::emath::TSTransform;
use egui::epaint::ClippedShape;
use egui::{Context, Id, LayerId, Order, Pos2};

use crate::tokens::motion::{progress_since, reduce_motion, CubicBezier};

/// When an open popup's run of frames began, and the last frame in it.
#[derive(Clone, Copy, Debug)]
struct Opened {
    start: f64,
    frame: u64,
}

/// Linear progress `0..=1` of the enter transition of the popup keyed by
/// `key`, `duration` long, starting on the first frame of a run of frames
/// in which it is shown. Call once per frame while it is open; 1 with
/// reduced motion. Requests repaints until it completes.
pub(crate) fn enter(ctx: &Context, key: Id, duration: Duration) -> f32 {
    let now = ctx.input(|i| i.time);
    let frame = ctx.cumulative_frame_nr();
    let id = key.with("transition_enter");
    let previous = ctx.data(|d| d.get_temp::<Opened>(id));
    let start = match previous {
        Some(o) if o.frame == frame || o.frame.saturating_add(1) == frame => o.start,
        Some(_) | None => now,
    };
    ctx.data_mut(|d| d.insert_temp(id, Opened { start, frame }));
    progress_since(ctx, start, now, duration)
}

/// Scales `layer` by `scale` about `pivot` (in the layer's coordinates),
/// for both painting and input. A scale of 1 resets the layer's transform.
pub(crate) fn scale_layer(ctx: &Context, layer: LayerId, pivot: Pos2, scale: f32) {
    let transform = if (scale - 1.0).abs() <= f32::EPSILON {
        TSTransform::IDENTITY
    } else {
        TSTransform::new(pivot.to_vec2() * (1.0 - scale), scale)
    };
    ctx.set_transform_layer(layer, transform);
}

/// Where a menu's scale animation is anchored: Compose's
/// `calculateTransformOrigin` (`Menu.kt`), the point of `menu` nearest to
/// `anchor` along each axis (the centre of their overlap, or the edge
/// facing the anchor when they do not overlap).
pub(crate) fn transform_origin(anchor: egui::Rect, menu: egui::Rect) -> Pos2 {
    let axis = |a_min: f32, a_max: f32, m_min: f32, m_max: f32| -> f32 {
        if m_min >= a_max {
            m_min
        } else if m_max <= a_min {
            m_max
        } else if m_max - m_min <= 0.0 {
            m_min
        } else {
            (a_min.max(m_min) + a_max.min(m_max)) / 2.0
        }
    };
    Pos2::new(
        axis(anchor.min.x, anchor.max.x, menu.min.x, menu.max.x),
        axis(anchor.min.y, anchor.max.y, menu.min.y, menu.max.y),
    )
}

/// One layer's shapes and transform, kept for the exit.
#[derive(Clone)]
struct LayerShapes {
    order: Order,
    transform: TSTransform,
    shapes: Vec<ClippedShape>,
}

/// What [`snapshot`] kept, and when the exit started.
#[derive(Clone)]
struct Ghost {
    layers: Vec<LayerShapes>,
    frame: u64,
    /// The time of the frame the shapes are from: the last open frame, so
    /// the exit is timed from the moment the popup closed.
    time: f64,
    exit_start: Option<f64>,
}

fn ghost_id(key: Id) -> Id {
    key.with("transition_ghost")
}

/// Keeps the shapes `layers` painted this frame, for [`paint_exit`] to
/// fade out once the popup keyed by `key` closes. Call after the layers are
/// painted, on the closing frame (or on every open frame, when the closing
/// is only known on the next one). Does nothing with reduced motion.
pub(crate) fn snapshot(ctx: &Context, key: Id, layers: &[LayerId]) {
    if reduce_motion(ctx) {
        return;
    }
    let kept: Vec<LayerShapes> = ctx.graphics(|g| {
        layers
            .iter()
            .filter_map(|layer| {
                let list = g.get(*layer)?;
                Some(LayerShapes {
                    order: layer.order,
                    transform: TSTransform::IDENTITY,
                    shapes: list.all_entries().cloned().collect(),
                })
            })
            .collect()
    });
    let kept = kept
        .into_iter()
        .zip(layers)
        .map(|(mut l, layer)| {
            l.transform = ctx
                .layer_transform_to_global(*layer)
                .unwrap_or(TSTransform::IDENTITY);
            l
        })
        .collect();
    let ghost = Ghost {
        layers: kept,
        frame: ctx.cumulative_frame_nr(),
        time: ctx.input(|i| i.time),
        exit_start: None,
    };
    ctx.data_mut(|d| d.insert_temp(ghost_id(key), ghost));
}

/// Forgets the snapshot of `key`, so no exit is painted.
pub(crate) fn forget(ctx: &Context, key: Id) {
    ctx.data_mut(|d| d.remove::<Ghost>(ghost_id(key)));
}

/// Repaints the popup keyed by `key` fading out over `duration` with
/// `easing`, from the snapshot taken on its last open frame. Call on each
/// frame it is closed. A snapshot older than the previous frame (the popup
/// was not drawn at all for a while) is dropped instead of being faded.
/// Returns whether anything was painted.
pub(crate) fn paint_exit(ctx: &Context, key: Id, duration: Duration, easing: CubicBezier) -> bool {
    paint_exit_with(ctx, key, duration, |t| easing.transform(t), |_| None)
}

/// [`paint_exit`] with the eased progress `0..=1` from `ease` (given the
/// linear progress) and, from `clip` (given the eased progress), a rect
/// the repainted shapes are clipped to: an exit that shrinks as it fades.
pub(crate) fn paint_exit_with(
    ctx: &Context,
    key: Id,
    duration: Duration,
    ease: impl Fn(f32) -> f32,
    clip: impl Fn(f32) -> Option<egui::Rect>,
) -> bool {
    let id = ghost_id(key);
    let Some(mut ghost) = ctx.data(|d| d.get_temp::<Ghost>(id)) else {
        return false;
    };
    let frame = ctx.cumulative_frame_nr();
    let now = ctx.input(|i| i.time);
    let start = match ghost.exit_start {
        Some(start) => start,
        None if ghost.frame.saturating_add(1) >= frame => ghost.time,
        None => {
            forget(ctx, key);
            return false;
        }
    };
    let fraction = progress_since(ctx, start, now, duration);
    if fraction >= 1.0 {
        forget(ctx, key);
        return false;
    }
    let eased = ease(fraction);
    let opacity = 1.0 - eased;
    let bounds = clip(eased);
    for (index, layer) in ghost.layers.iter().enumerate() {
        let layer_id = LayerId::new(layer.order, key.with(("transition_exit", index)));
        ctx.set_transform_layer(layer_id, layer.transform);
        for clipped in &layer.shapes {
            let rect = bounds.map_or(clipped.clip_rect, |b| b.intersect(clipped.clip_rect));
            let mut painter = ctx.layer_painter(layer_id).with_clip_rect(rect);
            painter.set_opacity(opacity);
            painter.add(clipped.shape.clone());
        }
    }
    ghost.exit_start = Some(start);
    ctx.data_mut(|d| d.insert_temp(id, ghost));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_is_the_menu_edge_facing_the_anchor() {
        let anchor = egui::Rect::from_min_max(Pos2::new(10.0, 10.0), Pos2::new(110.0, 40.0));
        // Below the anchor and overlapping it horizontally.
        let menu = egui::Rect::from_min_max(Pos2::new(10.0, 40.0), Pos2::new(210.0, 200.0));
        let origin = transform_origin(anchor, menu);
        assert_eq!(origin, Pos2::new(60.0, 40.0), "overlap centre, top edge");
        // Above the anchor (flipped).
        let above = egui::Rect::from_min_max(Pos2::new(10.0, -150.0), Pos2::new(210.0, 10.0));
        let origin = transform_origin(anchor, above);
        assert_eq!(origin.y, 10.0, "bottom edge when the menu opens upwards");
        // A context menu at a point opens from its top-left corner.
        let point = egui::Rect::from_min_size(Pos2::new(50.0, 50.0), egui::Vec2::ZERO);
        let menu = egui::Rect::from_min_size(Pos2::new(50.0, 50.0), egui::Vec2::splat(100.0));
        assert_eq!(
            transform_origin(point, menu),
            Pos2::new(50.0, 50.0),
            "top-left corner at the pointer"
        );
    }
}
