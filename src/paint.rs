//! Painting primitives shared by the components: state layers, ripples,
//! elevation shadows and the focus ring. Custom widgets that use them match
//! the built-in ones.
//!
//! # Interaction feedback
//!
//! A widget drawn every frame paints its state layer with
//! [`paint_state_layer_animated`] (it fades on Compose's `StateLayer`
//! timings: see [`crate::tokens::state#animation`]) or, for buttons, icon
//! buttons, chips, list and menu items, cards, FABs and tabs,
//! [`paint_state_layer_with_ripple`], which shows a press as a ripple
//! ([`paint_ripple`]) the way Compose's `ripple()` does. egui clips only to
//! axis-aligned rects, so the ripple is clipped to its rounded shape by
//! intersecting the circle and the shape as polygons: exact for the convex
//! shapes (rounded rects, pills, circles) the components use. Under
//! [reduced motion](crate::tokens::motion#reduced-motion) layers snap and
//! there is no ripple: the press shows as a state layer.

use egui::{Color32, CornerRadius, Id, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};

use crate::tokens::motion::{reduce_motion, CubicBezier};
use crate::tokens::state::{
    animate_state_layer, InteractionState, PRESSED_OPACITY, RIPPLE_FADE_IN, RIPPLE_FADE_OUT,
};
use crate::tokens::{ColorRole, Elevation};

/// Paints the state layer for `state` over `rect`, in `content_color` at the
/// state's opacity (see [`InteractionState::opacity`]). Call it after the
/// container fill and before the content. Nothing is drawn when idle.
///
/// Works on transparent containers too (text and outlined buttons): the
/// layer is a translucent fill of its own, not a blend into the container.
/// It changes at once with `state`; a widget drawn every frame uses
/// [`paint_state_layer_animated`] so the layer fades instead.
pub fn paint_state_layer(
    painter: &Painter,
    rect: Rect,
    corner_radius: impl Into<CornerRadius>,
    content_color: Color32,
    state: InteractionState,
) {
    let opacity = state.opacity();
    if opacity > 0.0 {
        painter.rect_filled(rect, corner_radius, content_color.gamma_multiply(opacity));
    }
}

/// `content_color` at `opacity`, composited over `container`: a state layer
/// on a container, as one colour. Correct for translucent and transparent
/// containers as well as opaque ones.
pub fn state_layer_over(container: Color32, content_color: Color32, opacity: f32) -> Color32 {
    let layer = content_color.gamma_multiply(opacity.clamp(0.0, 1.0));
    // Premultiplied "over": layer + container * (1 - layer alpha).
    let keep = 1.0 - f32::from(layer.a()) / 255.0;
    let mix = |l: u8, c: u8| {
        (f32::from(l) + f32::from(c) * keep)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgba_premultiplied(
        mix(layer.r(), container.r()),
        mix(layer.g(), container.g()),
        mix(layer.b(), container.b()),
        mix(layer.a(), container.a()),
    )
}

/// Paints the soft key and ambient shadows of `level` under a surface at
/// `rect`. Call it before the surface fill.
pub fn paint_elevation(
    painter: &Painter,
    rect: Rect,
    corner_radius: impl Into<CornerRadius>,
    level: Elevation,
    shadow_color: Color32,
) {
    let corner_radius = corner_radius.into();
    for shadow in level.shadows(shadow_color) {
        if shadow.color != Color32::TRANSPARENT {
            painter.add(shadow.as_shape(rect, corner_radius));
        }
    }
}

/// Paints the shadows of a surface `dp` high (between levels, while an
/// elevation animates: see [`crate::tokens::elevation::animate_elevation`])
/// under `rect`.
pub fn paint_elevation_dp(
    painter: &Painter,
    rect: Rect,
    corner_radius: impl Into<CornerRadius>,
    dp: f32,
    shadow_color: Color32,
) {
    let corner_radius = corner_radius.into();
    for shadow in Elevation::shadows_at(dp, shadow_color) {
        if shadow.color != Color32::TRANSPARENT {
            painter.add(shadow.as_shape(rect, corner_radius));
        }
    }
}

/// Focus ring stroke width (3 dp), from the M3 focus-indicator spec. The
/// colour is each component's `FocusIndicatorColor` token, which Compose
/// sets to `ColorSchemeKeyTokens.Secondary` throughout.
pub const FOCUS_RING_WIDTH: f32 = 3.0;
/// Gap between a widget's edge and its focus ring (2 dp).
pub const FOCUS_RING_OFFSET: f32 = 2.0;

/// Paints the keyboard focus ring outside `rect`, following its corners.
pub fn paint_focus_ring(
    painter: &Painter,
    rect: Rect,
    corner_radius: impl Into<CornerRadius>,
    color: Color32,
) {
    let corner_radius = corner_radius.into();
    let grow = FOCUS_RING_OFFSET + FOCUS_RING_WIDTH / 2.0;
    let grow_u8 = grow.ceil().clamp(0.0, 255.0) as u8;
    let grown = |r: u8| if r == 0 { 0 } else { r.saturating_add(grow_u8) };
    let radius = CornerRadius {
        nw: grown(corner_radius.nw),
        ne: grown(corner_radius.ne),
        sw: grown(corner_radius.sw),
        se: grown(corner_radius.se),
    };
    painter.rect_stroke(
        rect.expand(grow),
        radius,
        Stroke::new(FOCUS_RING_WIDTH, color),
        StrokeKind::Middle,
    );
}

/// Paints the focus ring around `response` when it has keyboard focus, in
/// the theme's `secondary` colour.
pub fn paint_focus_ring_if_focused(
    painter: &Painter,
    response: &egui::Response,
    corner_radius: impl Into<CornerRadius>,
) {
    if response.has_focus() {
        let color = crate::MaterialTheme::of(&response.ctx).color(ColorRole::Secondary);
        paint_focus_ring(painter, response.rect, corner_radius, color);
    }
}

/// Paints the state layer of the widget `id` for `state`, fading between
/// states on Compose's timings ([`animate_state_layer`]). Use it in place
/// of [`paint_state_layer`] in a widget that is drawn every frame, so the
/// layer fades instead of snapping. A press shows as a layer here; widgets
/// with a ripple use [`paint_state_layer_with_ripple`] instead.
pub fn paint_state_layer_animated(
    painter: &Painter,
    id: Id,
    rect: Rect,
    corner_radius: impl Into<CornerRadius>,
    content_color: Color32,
    state: InteractionState,
) {
    let opacity = animate_state_layer(painter.ctx(), id, state);
    if opacity > 0.0 {
        painter.rect_filled(rect, corner_radius, content_color.gamma_multiply(opacity));
    }
}

/// The part of `state` a state layer shows beside a ripple: everything but
/// the press, which the ripple shows, or all of it under
/// [reduced motion](crate::tokens::motion#reduced-motion), where there is
/// no ripple. For widgets that composite the layer into their container
/// ([`state_layer_over`]) and paint [`paint_ripple`] themselves.
pub fn state_beside_ripple(ctx: &egui::Context, state: InteractionState) -> InteractionState {
    if reduce_motion(ctx) {
        state
    } else {
        state.without_press()
    }
}

/// Paints the animated state layer of `response`'s widget for `state` and,
/// on a press, a ripple from the press point ([`paint_ripple`]), clipped to
/// `rect` with `corner_radius`. Under
/// [reduced motion](crate::tokens::motion#reduced-motion) there is no
/// ripple and the press shows as a state layer.
pub fn paint_state_layer_with_ripple(
    painter: &Painter,
    response: &egui::Response,
    rect: Rect,
    corner_radius: impl Into<CornerRadius>,
    content_color: Color32,
    state: InteractionState,
) {
    let corner_radius = corner_radius.into();
    let layer = state_beside_ripple(&response.ctx, state);
    paint_state_layer_animated(
        painter,
        response.id,
        rect,
        corner_radius,
        content_color,
        layer,
    );
    paint_ripple(
        painter,
        response.id,
        rect,
        corner_radius,
        content_color,
        state.pressed,
        response.interact_pointer_pos(),
    );
}

/// `RippleAnimation.kt` `RadiusDuration`: the ripple grows (with
/// `FastOutSlowInEasing`) and its centre moves to the middle (linearly)
/// over 225 ms.
const RIPPLE_RADIUS_DURATION: f64 = 0.225;
/// `RippleAnimation.kt` `BoundedRippleExtraRadius`: a bounded ripple ends
/// 10 dp beyond the corners of its bounds.
const RIPPLE_EXTRA_RADIUS: f32 = 10.0;
/// `RippleAnimation.kt` `getRippleStartRadius`: a ripple starts at 0.3 of
/// the larger side.
const RIPPLE_START_FRACTION: f32 = 0.3;
/// Ripples kept per widget; a newer press drops the oldest.
const MAX_RIPPLES: usize = 4;

/// One press's ripple, positioned relative to the widget's top-left corner
/// so it follows the widget if it moves.
#[derive(Clone, Copy, Debug)]
struct Ripple {
    origin: Vec2,
    start: f64,
    release: Option<f64>,
}

/// A widget's ripples, and whether it was pressed last frame.
#[derive(Clone, Debug, Default)]
struct Ripples {
    list: Vec<Ripple>,
    pressed: bool,
}

/// Where a ripple's centre is (from the bounds' top-left), its radius and
/// its opacity `now`, in bounds of `size`; `None` once it has faded out.
/// As `RippleAnimation.animate`: fade in over 75 ms while the radius and
/// centre move over 225 ms; once released and fully grown, fade out over
/// 150 ms. Released while still fading in, it jumps to full opacity, as
/// `RippleAnimation.draw` does.
fn ripple_at(ripple: &Ripple, now: f64, size: Vec2) -> Option<(Vec2, f32, f32)> {
    let fade_in = RIPPLE_FADE_IN.as_secs_f64();
    let fade_out = RIPPLE_FADE_OUT.as_secs_f64();
    let t = (now - ripple.start).max(0.0);
    let alpha = match ripple.release {
        Some(release) => {
            let out_from = release.max(ripple.start + RIPPLE_RADIUS_DURATION);
            let out = ((now - out_from) / fade_out).max(0.0);
            if out >= 1.0 {
                return None;
            }
            1.0 - out
        }
        None => (t / fade_in).min(1.0),
    } as f32;
    let grow = (t / RIPPLE_RADIUS_DURATION).min(1.0) as f32;
    let start_radius = size.x.max(size.y) * RIPPLE_START_FRACTION;
    let end_radius = size.length() / 2.0 + RIPPLE_EXTRA_RADIUS;
    let radius = start_radius + (end_radius - start_radius) * CubicBezier::LEGACY.transform(grow);
    let center = ripple.origin + (size / 2.0 - ripple.origin) * grow;
    Some((center, radius, alpha))
}

/// Paints the ripples of the widget `id`: a circle of `content_color` at
/// the pressed opacity that grows from the press point and fades out after
/// release, clipped to `rect` with `corner_radius`, on the timings of
/// Compose's `RippleAnimation` (`material-ripple` `RippleAnimation.kt`).
/// `pressed` is whether the widget is held down this frame and `press_pos`
/// where the pointer is (the centre when `None`). Call it every frame the
/// widget is drawn, after the state layer and before the content. Under
/// [reduced motion](crate::tokens::motion#reduced-motion) it paints
/// nothing: show the press with a state layer instead
/// ([`state_beside_ripple`]).
pub fn paint_ripple(
    painter: &Painter,
    id: Id,
    rect: Rect,
    corner_radius: impl Into<CornerRadius>,
    content_color: Color32,
    pressed: bool,
    press_pos: Option<Pos2>,
) {
    let shapes = ripple_shapes(
        painter.ctx(),
        id,
        rect,
        corner_radius,
        content_color,
        pressed,
        press_pos,
    );
    painter.extend(shapes);
}

/// [`paint_ripple`]'s shapes, for a widget that places them itself (into a
/// reserved [`egui::layers::ShapeIdx`], say). Advances the ripples as
/// [`paint_ripple`] does, so call one of the two once per frame.
pub fn ripple_shapes(
    ctx: &egui::Context,
    id: Id,
    rect: Rect,
    corner_radius: impl Into<CornerRadius>,
    content_color: Color32,
    pressed: bool,
    press_pos: Option<Pos2>,
) -> Vec<egui::Shape> {
    ripple_shapes_at(
        ctx,
        id,
        (rect, corner_radius.into()),
        content_color,
        PRESSED_OPACITY,
        pressed,
        press_pos,
    )
}

/// [`ripple_shapes`] at `opacity` instead of the pressed state-layer
/// opacity (a menu with a custom pressed overlay).
pub(crate) fn ripple_shapes_at(
    ctx: &egui::Context,
    id: Id,
    (rect, corner_radius): (Rect, CornerRadius),
    content_color: Color32,
    opacity: f32,
    pressed: bool,
    press_pos: Option<Pos2>,
) -> Vec<egui::Shape> {
    let id = id.with("egui_material3::ripple");
    if reduce_motion(ctx) {
        ctx.data_mut(|d| d.remove::<Ripples>(id));
        return Vec::new();
    }
    let now = ctx.input(|i| i.time);
    let mut ripples = ctx.data(|d| d.get_temp::<Ripples>(id)).unwrap_or_default();
    if pressed && !ripples.pressed {
        let origin = press_pos
            .filter(|p| rect.contains(*p))
            .map_or(rect.size() / 2.0, |p| p - rect.min);
        if ripples.list.len() >= MAX_RIPPLES {
            ripples.list.remove(0);
        }
        ripples.list.push(Ripple {
            origin,
            start: now,
            release: None,
        });
    } else if !pressed {
        for ripple in &mut ripples.list {
            ripple.release.get_or_insert(now);
        }
    }
    ripples.pressed = pressed;
    let size = rect.size();
    let mut moving = false;
    let mut shapes = Vec::new();
    ripples.list.retain(|ripple| {
        let Some((center, radius, alpha)) = ripple_at(ripple, now, size) else {
            return false;
        };
        let growing = now - ripple.start < RIPPLE_RADIUS_DURATION;
        moving |= growing || ripple.release.is_some();
        let color = content_color.gamma_multiply((opacity * alpha).clamp(0.0, 1.0));
        shapes.extend(clipped_circle(
            rect.min + center,
            radius,
            rect,
            corner_radius,
            color,
        ));
        true
    });
    if moving {
        ctx.request_repaint();
    }
    if ripples.list.is_empty() && !ripples.pressed {
        ctx.data_mut(|d| d.remove::<Ripples>(id));
    } else {
        ctx.data_mut(|d| d.insert_temp(id, ripples));
    }
    shapes
}

/// A circle filled with `color`, clipped to the rounded rect (`rect`,
/// `corner_radius`). egui clips only to axis-aligned rects, so the
/// intersection of the two convex shapes is computed as a polygon.
fn clipped_circle(
    center: Pos2,
    radius: f32,
    rect: Rect,
    corner_radius: CornerRadius,
    color: Color32,
) -> Option<egui::Shape> {
    if color.a() == 0 || radius <= 0.0 || !rect.is_positive() {
        return None;
    }
    let covers = [
        rect.left_top(),
        rect.right_top(),
        rect.left_bottom(),
        rect.right_bottom(),
    ]
    .iter()
    .all(|corner| corner.distance(center) <= radius);
    if covers {
        return Some(egui::Shape::rect_filled(rect, corner_radius, color));
    }
    let polygon = clip_convex(
        &circle_polygon(center, radius),
        &rounded_rect_polygon(rect, corner_radius),
    );
    (polygon.len() >= 3).then(|| egui::Shape::convex_polygon(polygon, color, Stroke::NONE))
}

/// A circle as a polygon, clockwise on screen (y down).
fn circle_polygon(center: Pos2, radius: f32) -> Vec<Pos2> {
    // About one segment per 2 points of circumference, 24 to 128.
    let segments = (radius * std::f32::consts::PI).clamp(24.0, 128.0) as usize;
    (0..segments)
        .map(|i| {
            let angle = std::f32::consts::TAU * i as f32 / segments as f32;
            center + Vec2::angled(angle) * radius
        })
        .collect()
}

/// A rounded rect as a polygon, clockwise on screen (y down), with each
/// corner radius clamped to half the shorter side as egui paints it.
fn rounded_rect_polygon(rect: Rect, corner_radius: CornerRadius) -> Vec<Pos2> {
    use std::f32::consts::{FRAC_PI_2, PI};
    let limit = rect.width().min(rect.height()) / 2.0;
    let r = |v: u8| f32::from(v).min(limit);
    // Corner, direction to the arc's centre, radius and the arc's start
    // angle, from top-left, clockwise.
    let corners = [
        (
            rect.left_top(),
            Vec2::new(1.0, 1.0),
            r(corner_radius.nw),
            PI,
        ),
        (
            rect.right_top(),
            Vec2::new(-1.0, 1.0),
            r(corner_radius.ne),
            PI + FRAC_PI_2,
        ),
        (
            rect.right_bottom(),
            Vec2::new(-1.0, -1.0),
            r(corner_radius.se),
            0.0,
        ),
        (
            rect.left_bottom(),
            Vec2::new(1.0, -1.0),
            r(corner_radius.sw),
            FRAC_PI_2,
        ),
    ];
    let mut points = Vec::new();
    for (corner, inward, radius, start) in corners {
        if radius <= 0.0 {
            points.push(corner);
            continue;
        }
        let center = corner + inward * radius;
        let steps = (radius / 2.0).clamp(2.0, 16.0) as usize;
        for i in 0..=steps {
            let angle = start + FRAC_PI_2 * i as f32 / steps as f32;
            points.push(center + Vec2::angled(angle) * radius);
        }
    }
    points
}

/// Sutherland-Hodgman: `subject` clipped to the convex polygon `clip`,
/// which runs clockwise on screen (y down).
fn clip_convex(subject: &[Pos2], clip: &[Pos2]) -> Vec<Pos2> {
    let mut output = subject.to_vec();
    let edges = clip.iter().zip(clip.iter().cycle().skip(1));
    for (&a, &b) in edges {
        if output.is_empty() {
            break;
        }
        let edge = b - a;
        // Arcs that meet leave near-zero edges whose direction is rounding
        // noise; they bound nothing.
        if edge.length_sq() < 1e-6 {
            continue;
        }
        let side = |p: Pos2| edge.x * (p.y - a.y) - edge.y * (p.x - a.x);
        let input = std::mem::take(&mut output);
        let pairs = input.iter().zip(input.iter().cycle().skip(1));
        for (&p, &q) in pairs {
            let (sp, sq) = (side(p), side(q));
            if sp >= 0.0 {
                output.push(p);
            }
            if (sp >= 0.0) != (sq >= 0.0) {
                let t = sp / (sp - sq);
                output.push(p + (q - p) * t);
            }
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_circle_inside_the_shape_is_unclipped_and_one_across_its_edge_is_cut() {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 40.0));
        let shape = rounded_rect_polygon(rect, CornerRadius::same(20));
        let inside = clip_convex(&circle_polygon(Pos2::new(50.0, 20.0), 10.0), &shape);
        assert_eq!(
            inside.len(),
            circle_polygon(Pos2::new(50.0, 20.0), 10.0).len(),
            "a circle well inside keeps every point"
        );
        let cut = clip_convex(&circle_polygon(Pos2::new(50.0, 20.0), 30.0), &shape);
        assert!(
            cut.iter().all(|p| p.y >= -0.01 && p.y <= 40.01),
            "a circle taller than the shape is cut to its height: {cut:?}"
        );
        let outside = clip_convex(&circle_polygon(Pos2::new(300.0, 20.0), 10.0), &shape);
        assert!(outside.is_empty(), "a circle outside leaves nothing");
    }

    #[test]
    fn a_ripple_grows_moves_to_the_centre_and_fades_after_release() {
        let size = Vec2::new(100.0, 40.0);
        let ripple = Ripple {
            origin: Vec2::new(10.0, 10.0),
            start: 0.0,
            release: None,
        };
        let begin = ripple_at(&ripple, 0.0, size);
        assert!(
            begin.is_some_and(|(c, r, a)| c == Vec2::new(10.0, 10.0)
                && (r - 30.0).abs() < 1e-3
                && a == 0.0),
            "starts at the press point, 0.3 of the larger side, transparent: {begin:?}"
        );
        let held = ripple_at(&ripple, 1.0, size);
        let end_radius = size.length() / 2.0 + 10.0;
        assert!(
            held.is_some_and(|(c, r, a)| (c - size / 2.0).length() < 1e-3
                && (r - end_radius).abs() < 1e-3
                && a == 1.0),
            "held, it covers the bounds 10 dp beyond the corners, from the centre: {held:?}"
        );
        let mid_fade_in = ripple_at(&ripple, 0.0375, size).map(|(_, _, a)| a);
        assert!(
            mid_fade_in.is_some_and(|a| (a - 0.5).abs() < 1e-3),
            "half faded in after 37.5 ms: {mid_fade_in:?}"
        );
        let quick = Ripple {
            release: Some(0.01),
            ..ripple
        };
        assert_eq!(
            ripple_at(&quick, 0.02, size).map(|(_, _, a)| a),
            Some(1.0),
            "released while fading in, it shows at full opacity"
        );
        let mid_fade_out = ripple_at(&quick, 0.225 + 0.075, size).map(|(_, _, a)| a);
        assert!(
            mid_fade_out.is_some_and(|a| (a - 0.5).abs() < 1e-3),
            "it fades out over 150 ms once fully grown: {mid_fade_out:?}"
        );
        assert!(
            ripple_at(&quick, 0.225 + 0.151, size).is_none(),
            "and is gone after"
        );
    }
}
