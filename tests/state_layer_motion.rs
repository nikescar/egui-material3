// ============================================================================
// Module:       state_layer_motion (integration test)
// Description:  State-layer fades, ripples and slider handle motion over time.
//
// Dependencies: egui, egui_material3
// ============================================================================

//! Motion of interaction feedback under simulated time: state layers fade
//! on Compose's `StateLayer` timings, a press paints a ripple that grows
//! and fades on `RippleAnimation`'s, the slider handle springs to a new
//! value and narrows when pressed, its value indicator fades in, and with
//! reduced motion every one of them snaps (and the ripple is replaced by a
//! pressed state layer).

use egui::epaint::{ClippedShape, PathShape, RectShape, Shape as PaintShape};
use egui::{Color32, Event, Id, Pos2, Rect, Vec2};
use egui_material3::paint::paint_ripple;
use egui_material3::tokens::state::{animate_state_layer, InteractionState};
use egui_material3::tokens::ColorRole;
use egui_material3::{MaterialButton, MaterialSlider, MaterialTheme};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Frames at times the test chooses, in a context with its own theme.
struct Driver {
    ctx: egui::Context,
}

impl Driver {
    fn new(reduce: bool) -> Self {
        let ctx = egui::Context::default();
        MaterialTheme::set(&ctx, MaterialTheme::baseline(false));
        MaterialTheme::set_reduce_motion(&ctx, reduce);
        Self { ctx }
    }

    fn frame_at(
        &mut self,
        time: f64,
        events: Vec<Event>,
        app: &mut dyn FnMut(&mut egui::Ui),
    ) -> Vec<ClippedShape> {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 400.0))),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| app(ui));
        output.textures_delta.clear();
        output.shapes
    }

    /// The state-layer opacity of one widget in `state` at `time`.
    fn layer_at(&mut self, time: f64, state: InteractionState) -> f32 {
        let mut opacity = f32::NAN;
        let _ = self.frame_at(time, Vec::new(), &mut |ui| {
            opacity = animate_state_layer(ui.ctx(), Id::unique("widget"), state);
        });
        opacity
    }
}

fn walk<'a>(shape: &'a PaintShape, rects: &mut Vec<&'a RectShape>, paths: &mut Vec<&'a PathShape>) {
    match shape {
        PaintShape::Rect(r) => rects.push(r),
        PaintShape::Path(p) => paths.push(p),
        PaintShape::Vec(v) => v.iter().for_each(|s| walk(s, rects, paths)),
        PaintShape::Noop
        | PaintShape::LineSegment { .. }
        | PaintShape::Circle(_)
        | PaintShape::Ellipse(_)
        | PaintShape::Text(_)
        | PaintShape::Mesh(_)
        | PaintShape::QuadraticBezier(_)
        | PaintShape::CubicBezier(_)
        | PaintShape::Band(_)
        | PaintShape::Clear(_)
        | PaintShape::Callback(_) => {}
    }
}

fn rects(shapes: &[ClippedShape]) -> Vec<RectShape> {
    let (mut rects, mut paths) = (Vec::new(), Vec::new());
    for clipped in shapes {
        walk(&clipped.shape, &mut rects, &mut paths);
    }
    rects.into_iter().cloned().collect()
}

/// Filled paths (ripples are clipped circles, painted as convex polygons).
fn filled_paths(shapes: &[ClippedShape]) -> Vec<PathShape> {
    let (mut rects, mut paths) = (Vec::new(), Vec::new());
    for clipped in shapes {
        walk(&clipped.shape, &mut rects, &mut paths);
    }
    paths
        .into_iter()
        .filter(|p| p.closed && p.fill != Color32::TRANSPARENT)
        .cloned()
        .collect()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 2e-3
}

fn hovered() -> InteractionState {
    InteractionState {
        hovered: true,
        ..Default::default()
    }
}

// ---------------------------------------------------------------------------
// State layers

#[test]
fn hover_fades_in_and_out_over_15_ms() -> TestResult {
    let mut d = Driver::new(false);
    let idle = InteractionState::default();
    assert_eq!(d.layer_at(1.0, idle), 0.0, "the first call starts idle");
    assert_eq!(d.layer_at(2.0, hovered()), 0.0, "the fade starts from idle");
    let half = d.layer_at(2.0075, hovered());
    assert!(close(half, 0.04), "half of 0.08 after 7.5 ms: {half}");
    assert_eq!(d.layer_at(2.015, hovered()), 0.08, "0.08 after 15 ms");
    assert_eq!(d.layer_at(3.0, idle), 0.08, "the fade out starts at 0.08");
    let half = d.layer_at(3.0075, idle);
    assert!(close(half, 0.04), "hover fades out over 15 ms: {half}");
    assert_eq!(d.layer_at(3.015, idle), 0.0, "gone after 15 ms");
    Ok(())
}

#[test]
fn focus_fades_in_over_45_ms_and_out_over_15() -> TestResult {
    let mut d = Driver::new(false);
    let focused = InteractionState {
        focused: true,
        ..Default::default()
    };
    let idle = InteractionState::default();
    let _ = d.layer_at(1.0, idle);
    let _ = d.layer_at(2.0, focused);
    let half = d.layer_at(2.0225, focused);
    assert!(close(half, 0.05), "half of 0.10 after 22.5 ms: {half}");
    assert_eq!(d.layer_at(2.045, focused), 0.10, "0.10 after 45 ms");
    let _ = d.layer_at(3.0, idle);
    let half = d.layer_at(3.0075, idle);
    assert!(close(half, 0.05), "focus fades out over 15 ms: {half}");
    Ok(())
}

#[test]
fn drag_fades_in_over_45_ms_and_out_over_150() -> TestResult {
    let mut d = Driver::new(false);
    let dragged = InteractionState {
        dragged: true,
        ..Default::default()
    };
    let idle = InteractionState::default();
    let _ = d.layer_at(1.0, idle);
    let _ = d.layer_at(2.0, dragged);
    assert_eq!(d.layer_at(2.045, dragged), 0.16, "0.16 after 45 ms");
    let _ = d.layer_at(3.0, idle);
    let half = d.layer_at(3.075, idle);
    assert!(close(half, 0.08), "a drag fades out over 150 ms: {half}");
    assert_eq!(d.layer_at(3.15, idle), 0.0, "gone after 150 ms");
    Ok(())
}

#[test]
fn a_pressed_layer_fades_on_the_ripple_timings() -> TestResult {
    let mut d = Driver::new(false);
    let pressed = InteractionState {
        pressed: true,
        ..Default::default()
    };
    let idle = InteractionState::default();
    let _ = d.layer_at(1.0, idle);
    let _ = d.layer_at(2.0, pressed);
    let half = d.layer_at(2.0375, pressed);
    assert!(close(half, 0.05), "fades in over 75 ms: {half}");
    let _ = d.layer_at(3.0, idle);
    let half = d.layer_at(3.075, idle);
    assert!(close(half, 0.05), "fades out over 150 ms: {half}");
    Ok(())
}

#[test]
fn reduced_motion_snaps_the_state_layer() -> TestResult {
    let mut d = Driver::new(true);
    let _ = d.layer_at(1.0, InteractionState::default());
    assert_eq!(d.layer_at(2.0, hovered()), 0.08, "hover shows at once");
    assert_eq!(
        d.layer_at(3.0, InteractionState::default()),
        0.0,
        "and goes at once"
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Ripples

/// The ripple of a 100 x 40 pill at (50, 50), pressed at (60, 60).
fn ripple_frame(d: &mut Driver, time: f64, pressed: bool) -> Vec<PathShape> {
    let shapes = d.frame_at(time, Vec::new(), &mut |ui| {
        let rect = Rect::from_min_size(Pos2::new(50.0, 50.0), Vec2::new(100.0, 40.0));
        paint_ripple(
            ui.painter(),
            Id::unique("ripple"),
            rect,
            20,
            Color32::BLACK,
            pressed,
            Some(Pos2::new(60.0, 60.0)),
        );
    });
    filled_paths(&shapes)
}

/// The opacity of a black fill.
fn black_alpha(fill: Color32) -> f32 {
    f32::from(fill.a()) / 255.0
}

#[test]
fn a_ripple_grows_from_the_press_and_fades_after_release() -> TestResult {
    let mut d = Driver::new(false);
    assert!(
        ripple_frame(&mut d, 1.0, false).is_empty(),
        "no press, no ripple"
    );
    let start = ripple_frame(&mut d, 2.0, true);
    assert!(start.is_empty(), "transparent on the frame of the press");
    let early = ripple_frame(&mut d, 2.05, true);
    let early = early.first().ok_or("a ripple 50 ms in")?;
    let alpha = black_alpha(early.fill);
    assert!(
        alpha > 0.05 && alpha < 0.09,
        "two thirds of the way to 0.10 after 50 ms: {alpha}"
    );
    let bounds = Rect::from_points(&early.points);
    assert!(
        bounds.width() < 100.0 && bounds.min.x >= 49.99 && bounds.min.y >= 49.99,
        "still growing, and clipped to the pill: {bounds:?}"
    );
    let held = ripple_frame(&mut d, 2.5, true);
    assert!(
        held.is_empty(),
        "fully grown it covers the pill, painted as the pill itself"
    );
    let shapes = d.frame_at(2.6, Vec::new(), &mut |ui| {
        let rect = Rect::from_min_size(Pos2::new(50.0, 50.0), Vec2::new(100.0, 40.0));
        paint_ripple(
            ui.painter(),
            Id::unique("ripple"),
            rect,
            20,
            Color32::BLACK,
            false,
            None,
        );
    });
    let full = rects(&shapes)
        .into_iter()
        .find(|r| r.fill.a() > 0)
        .ok_or("the released ripple still covers the pill")?;
    assert!(
        close(black_alpha(full.fill), 0.10),
        "at the pressed opacity when released: {:?}",
        full.fill
    );
    let shapes = d.frame_at(2.675, Vec::new(), &mut |ui| {
        let rect = Rect::from_min_size(Pos2::new(50.0, 50.0), Vec2::new(100.0, 40.0));
        paint_ripple(
            ui.painter(),
            Id::unique("ripple"),
            rect,
            20,
            Color32::BLACK,
            false,
            None,
        );
    });
    let fading = rects(&shapes)
        .into_iter()
        .find(|r| r.fill.a() > 0)
        .ok_or("fading out")?;
    assert!(
        (black_alpha(fading.fill) - 0.05).abs() < 0.01,
        "half faded 75 ms after release: {:?}",
        fading.fill
    );
    let shapes = d.frame_at(2.76, Vec::new(), &mut |ui| {
        let rect = Rect::from_min_size(Pos2::new(50.0, 50.0), Vec2::new(100.0, 40.0));
        paint_ripple(
            ui.painter(),
            Id::unique("ripple"),
            rect,
            20,
            Color32::BLACK,
            false,
            None,
        );
    });
    assert!(
        rects(&shapes).iter().all(|r| r.fill.a() == 0) && filled_paths(&shapes).is_empty(),
        "gone 150 ms after release"
    );
    Ok(())
}

#[test]
fn reduced_motion_paints_no_ripple() -> TestResult {
    let mut d = Driver::new(true);
    let _ = ripple_frame(&mut d, 1.0, false);
    for t in [2.0, 2.05, 2.5] {
        assert!(
            ripple_frame(&mut d, t, true).is_empty(),
            "no ripple at {t} with reduced motion"
        );
    }
    Ok(())
}

/// A filled button at the top left, pressed at `press` on the second frame.
fn press_button(reduce: bool) -> Result<(Vec<ClippedShape>, Color32), Box<dyn std::error::Error>> {
    let mut d = Driver::new(reduce);
    let on_primary = MaterialTheme::baseline(false).color(ColorRole::OnPrimary);
    let mut app = |ui: &mut egui::Ui| {
        ui.add(MaterialButton::filled("Press me"));
    };
    let at = Pos2::new(20.0, 20.0);
    let _ = d.frame_at(1.0, vec![Event::PointerMoved(at)], &mut app);
    let _ = d.frame_at(
        1.1,
        vec![Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
        &mut app,
    );
    Ok((d.frame_at(1.15, Vec::new(), &mut app), on_primary))
}

#[test]
fn a_pressed_button_paints_a_ripple_in_its_content_colour() -> TestResult {
    let (shapes, on_primary) = press_button(false)?;
    let ripple = filled_paths(&shapes)
        .into_iter()
        .find(|p| {
            // OnPrimary at some opacity, premultiplied.
            let f = p.fill;
            let k = f32::from(f.a()) / f32::from(on_primary.a());
            f.a() > 0
                && [
                    (f.r(), on_primary.r()),
                    (f.g(), on_primary.g()),
                    (f.b(), on_primary.b()),
                ]
                .iter()
                .all(|(c, o)| (f32::from(*c) - f32::from(*o) * k).abs() <= 2.0)
        })
        .ok_or("a ripple in OnPrimary 50 ms after the press")?;
    assert!(
        ripple.fill.a() < 26,
        "at most the 0.10 pressed opacity: {:?}",
        ripple.fill
    );
    Ok(())
}

#[test]
fn reduced_motion_shows_a_press_as_a_state_layer_instead() -> TestResult {
    let (shapes, _) = press_button(true)?;
    assert!(
        filled_paths(&shapes).is_empty(),
        "no ripple with reduced motion"
    );
    let primary = MaterialTheme::baseline(false).color(ColorRole::Primary);
    let container = rects(&shapes)
        .into_iter()
        .find(|r| r.rect.height() >= 40.0 && r.fill.a() == 255)
        .ok_or("the button container")?;
    assert_ne!(
        container.fill, primary,
        "the pressed layer is composited into the container"
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Slider

/// The slider handle: the `Primary` rect as tall as the XS handle (44 dp).
fn handle(shapes: &[ClippedShape]) -> Option<Rect> {
    let primary = MaterialTheme::baseline(false).color(ColorRole::Primary);
    rects(shapes)
        .into_iter()
        .find(|r| r.fill == primary && (r.rect.height() - 44.0).abs() < 0.01)
        .map(|r| r.rect)
}

#[test]
fn the_slider_handle_springs_to_a_new_value() -> TestResult {
    for reduce in [false, true] {
        let mut d = Driver::new(reduce);
        let mut value = 0.0_f32;
        let mut target = 0.0_f32;
        let mut frame = |d: &mut Driver, time: f64, target: f32| {
            d.frame_at(time, Vec::new(), &mut |ui| {
                value = target;
                ui.add(
                    MaterialSlider::new(&mut value, 0.0..=100.0)
                        .width(304.0)
                        .show_value(false),
                );
            })
        };
        let start = handle(&frame(&mut d, 1.0, target)).ok_or("handle at 0")?;
        target = 100.0;
        let _ = frame(&mut d, 1.02, target);
        let jump = handle(&frame(&mut d, 1.04, target)).ok_or("handle moving")?;
        let mut end = jump;
        for i in 2..30 {
            end = handle(&frame(&mut d, 1.02 + f64::from(i) * 0.02, target)).ok_or("handle")?;
        }
        if reduce {
            assert_eq!(jump, end, "with reduced motion the handle jumps to 100");
        } else {
            assert!(
                jump.center().x > start.center().x && jump.center().x < end.center().x - 10.0,
                "the handle is on its way 20 ms after the jump: {} {} {}",
                start.center().x,
                jump.center().x,
                end.center().x
            );
        }
        assert!(
            (end.center().x - start.center().x - 300.0).abs() < 0.5,
            "it ends at the far end: {} {}",
            start.center().x,
            end.center().x
        );
    }
    Ok(())
}

#[test]
fn the_slider_handle_narrows_with_a_spring_when_pressed() -> TestResult {
    for reduce in [false, true] {
        let mut d = Driver::new(reduce);
        let mut value = 50.0_f32;
        let mut app = |ui: &mut egui::Ui| {
            ui.add(
                MaterialSlider::new(&mut value, 0.0..=100.0)
                    .width(204.0)
                    .show_value(false),
            );
        };
        let idle = handle(&d.frame_at(1.0, Vec::new(), &mut app)).ok_or("idle handle")?;
        assert_eq!(idle.width(), 4.0, "4 dp at rest");
        let at = idle.center();
        let press = Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = d.frame_at(1.1, vec![Event::PointerMoved(at), press], &mut app);
        let _ = d.frame_at(1.11, Vec::new(), &mut app);
        let early = handle(&d.frame_at(1.13, Vec::new(), &mut app)).ok_or("pressed handle")?;
        let mut settled = early;
        for i in 1..20 {
            let time = 1.13 + f64::from(i) * 0.02;
            settled = handle(&d.frame_at(time, Vec::new(), &mut app)).ok_or("handle")?;
        }
        if reduce {
            assert_eq!(early.width(), 2.0, "2 dp at once with reduced motion");
        } else {
            assert!(
                early.width() > 2.05 && early.width() < 4.0,
                "narrowing 20 to 30 ms after the press: {}",
                early.width()
            );
        }
        assert!(
            (settled.width() - 2.0).abs() < 0.01,
            "2 dp once settled: {}",
            settled.width()
        );
    }
    Ok(())
}

#[test]
fn the_value_indicator_fades_in() -> TestResult {
    for reduce in [false, true] {
        let mut d = Driver::new(reduce);
        let inverse = MaterialTheme::baseline(false).color(ColorRole::InverseSurface);
        let mut value = 50.0_f32;
        let mut app = |ui: &mut egui::Ui| {
            ui.add_space(80.0);
            ui.add(
                MaterialSlider::new(&mut value, 0.0..=100.0)
                    .width(204.0)
                    .show_value(false)
                    .show_value_indicator(true),
            );
        };
        let at = handle(&d.frame_at(1.0, Vec::new(), &mut app))
            .ok_or("handle")?
            .center();
        let press = Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        };
        let to = at + Vec2::new(20.0, 0.0);
        let _ = d.frame_at(1.1, vec![Event::PointerMoved(at), press], &mut app);
        let bubble_alpha = |shapes: &[ClippedShape]| {
            rects(shapes)
                .into_iter()
                .filter(|r| (r.rect.height() - 44.0).abs() < 0.01 && r.rect.width() >= 48.0)
                .map(|r| f32::from(r.fill.a()) / f32::from(inverse.a()))
                .fold(0.0_f32, f32::max)
        };
        let mut alphas = Vec::new();
        for i in 0..12 {
            let time = 1.2 + f64::from(i) * 0.01;
            let shapes = d.frame_at(time, vec![Event::PointerMoved(to)], &mut app);
            alphas.push(bubble_alpha(&shapes));
        }
        let first_shown = alphas
            .iter()
            .copied()
            .find(|a| *a > 0.0)
            .ok_or("the value indicator appears while dragging")?;
        let last = alphas.last().copied().unwrap_or_default();
        if reduce {
            assert_eq!(first_shown, 1.0, "fully shown at once with reduced motion");
        } else {
            assert!(
                first_shown < 0.9,
                "it fades in rather than popping: {alphas:?}"
            );
        }
        assert!(last > 0.95, "shown once settled: {alphas:?}");
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Colour changes (checkbox outline, radio, tab content)

#[test]
fn colours_spring_to_a_new_value_and_snap_with_reduced_motion() -> TestResult {
    use egui_material3::tokens::motion::animate_color_with_spring;
    use egui_material3::tokens::{MotionScheme, SpringSpeed};
    for reduce in [false, true] {
        let mut d = Driver::new(reduce);
        let spring = MotionScheme::Standard.effects(SpringSpeed::Default);
        let sample = |d: &mut Driver, time: f64, target: Color32| {
            let mut color = Color32::TRANSPARENT;
            let _ = d.frame_at(time, Vec::new(), &mut |ui| {
                color = animate_color_with_spring(ui.ctx(), Id::unique("color"), target, spring);
            });
            color
        };
        assert_eq!(
            sample(&mut d, 1.0, Color32::BLACK),
            Color32::BLACK,
            "the first call starts at the target"
        );
        let _ = sample(&mut d, 2.0, Color32::WHITE);
        let mid = sample(&mut d, 2.02, Color32::WHITE);
        let settled = sample(&mut d, 3.0, Color32::WHITE);
        if reduce {
            assert_eq!(mid, Color32::WHITE, "snaps with reduced motion");
        } else {
            assert!(
                mid.r() > 0 && mid.r() < 255,
                "between black and white 20 ms in: {mid:?}"
            );
        }
        assert_eq!(settled, Color32::WHITE, "settles on the target");
    }
    Ok(())
}
