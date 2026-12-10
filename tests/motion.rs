// ============================================================================
// Module:       motion (integration test)
// Description:  Enter/exit transitions, animated elevation and reduced motion.
//
// Dependencies: egui, egui_material3
// ============================================================================

//! Motion under simulated time: menus scale and fade in from their anchor
//! and fade out, tooltips fade in and out, a standalone snackbar animates
//! out, the search view grows from the bar and shrinks back, the wavy
//! amplitude of `paint_at` eases under an id, elevation changes animate,
//! and with reduced motion every one of them jumps to its end state.

use egui::epaint::{ClippedShape, RectShape, Shape as PaintShape};
use egui::{Color32, Event, Id, Pos2, Rect, Vec2};
use egui_material3::scrim::Transition;
use egui_material3::search::{self, MaterialSearch, SearchViewMode};
use egui_material3::tokens::elevation::animate_elevation;
use egui_material3::tokens::motion::{self, MotionScheme, SpringSpeed};
use egui_material3::tokens::{animate_value_with_spring, ColorRole, Elevation};
use egui_material3::{menu_item, MaterialMenu, MaterialProgress, MaterialSnackbar, MaterialTheme};
use egui_material3::{MaterialTooltip, TooltipPosition};

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// One frame every 1/60 s, with this context's own theme.
struct Driver {
    ctx: egui::Context,
    time: f64,
}

impl Driver {
    fn new(reduce: bool) -> Self {
        let ctx = egui::Context::default();
        MaterialTheme::set(&ctx, MaterialTheme::baseline(false));
        MaterialTheme::set_reduce_motion(&ctx, reduce);
        Self { ctx, time: 0.0 }
    }

    fn frame(
        &mut self,
        events: Vec<Event>,
        app: &mut dyn FnMut(&mut egui::Ui),
    ) -> Vec<ClippedShape> {
        self.time += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let mut output = self.ctx.run_ui(input, |ui| app(ui));
        output.textures_delta.clear();
        output.shapes
    }
}

fn flatten<'a>(shape: &'a PaintShape, out: &mut Vec<&'a RectShape>) {
    match shape {
        PaintShape::Rect(r) => out.push(r),
        PaintShape::Vec(v) => v.iter().for_each(|s| flatten(s, out)),
        PaintShape::Noop
        | PaintShape::LineSegment { .. }
        | PaintShape::Circle(_)
        | PaintShape::Ellipse(_)
        | PaintShape::Path(_)
        | PaintShape::Text(_)
        | PaintShape::Mesh(_)
        | PaintShape::QuadraticBezier(_)
        | PaintShape::CubicBezier(_)
        | PaintShape::Band(_)
        | PaintShape::Clear(_)
        | PaintShape::Callback(_) => {}
    }
}

/// Filled rects whose fill is `color` at any opacity (premultiplied:
/// every channel scaled by the same factor), with that opacity.
fn rects_of(shapes: &[ClippedShape], color: Color32) -> Vec<(Rect, f32)> {
    let mut all = Vec::new();
    for clipped in shapes {
        flatten(&clipped.shape, &mut all);
    }
    all.into_iter()
        .filter_map(|r| {
            let fill = r.fill;
            // Below 5 % a match is a shadow or noise, not a surface.
            if fill.a() < 13 || color.a() == 0 {
                return None;
            }
            let alpha = f32::from(fill.a()) / f32::from(color.a());
            let same = [
                (fill.r(), color.r()),
                (fill.g(), color.g()),
                (fill.b(), color.b()),
            ]
            .iter()
            .all(|(f, c)| (f32::from(*f) - f32::from(*c) * alpha).abs() <= 2.0);
            same.then_some((r.rect, alpha))
        })
        .collect()
}

/// The widest rect filled with `color`, and its opacity.
fn widest(shapes: &[ClippedShape], color: Color32) -> Option<(Rect, f32)> {
    rects_of(shapes, color)
        .into_iter()
        .max_by(|a, b| a.0.width().total_cmp(&b.0.width()))
}

fn color(role: ColorRole) -> Color32 {
    MaterialTheme::baseline(false).color(role)
}

#[test]
fn reduce_motion_flag_is_per_context_and_off_by_default() -> TestResult {
    let a = egui::Context::default();
    let b = egui::Context::default();
    assert!(!MaterialTheme::reduce_motion(&a), "off by default");
    MaterialTheme::set_reduce_motion(&a, true);
    assert!(MaterialTheme::reduce_motion(&a), "on once set");
    assert!(motion::reduce_motion(&a), "the tokens read the same flag");
    assert!(
        !MaterialTheme::reduce_motion(&b),
        "another context keeps motion"
    );
    MaterialTheme::clear(&a);
    assert!(
        MaterialTheme::reduce_motion(&a),
        "clearing the theme keeps the flag"
    );
    Ok(())
}

#[test]
fn reduced_motion_snaps_springs_tweens_elevation_and_transitions() -> TestResult {
    for reduce in [false, true] {
        let mut driver = Driver::new(reduce);
        let spring = MotionScheme::Standard.spatial(SpringSpeed::Default);
        let mut values = Vec::new();
        for target in [0.0_f32, 1.0, 1.0] {
            let mut sampled = (0.0, 0.0, 0.0, 0.0, 0.0);
            let _ = driver.frame(Vec::new(), &mut |ui| {
                let ctx = ui.ctx().clone();
                sampled = (
                    animate_value_with_spring(&ctx, Id::unique("spring"), target, spring),
                    motion::animate_bool_with_time(&ctx, Id::unique("bool"), target > 0.5, 0.3),
                    motion::animate_value_with_time(&ctx, Id::unique("value"), target, 0.3),
                    animate_elevation(
                        &ctx,
                        Id::unique("elevation"),
                        if target > 0.5 {
                            Elevation::Level3
                        } else {
                            Elevation::Level0
                        },
                    ),
                    Transition::EMPHASIZED.animate(&ctx, Id::unique("scrim"), target > 0.5),
                );
            });
            values.push(sampled);
        }
        // The frame after the target changed.
        let Some(&(spring_v, bool_v, value_v, elevation_v, scrim_v)) = values.get(1) else {
            return Err("three frames".into());
        };
        if reduce {
            assert_eq!(spring_v, 1.0, "spring snaps with reduced motion");
            assert_eq!(bool_v, 1.0, "bool tween snaps with reduced motion");
            assert_eq!(value_v, 1.0, "value tween snaps with reduced motion");
            assert_eq!(
                elevation_v, 6.0,
                "elevation snaps to Level 3 with reduced motion"
            );
            assert_eq!(scrim_v, 1.0, "scrim transition snaps with reduced motion");
        } else {
            assert!(spring_v < 1.0, "spring moves over time: {spring_v}");
            assert!(bool_v < 1.0, "bool tween moves over time: {bool_v}");
            assert!(value_v < 1.0, "value tween moves over time: {value_v}");
            assert!(
                elevation_v < 6.0,
                "elevation rises over 120 ms: {elevation_v}"
            );
            assert!(scrim_v < 1.0, "scrim fades over time: {scrim_v}");
        }
    }
    Ok(())
}

#[test]
fn elevation_rises_in_120_ms_and_falls_in_150_ms() -> TestResult {
    let mut driver = Driver::new(false);
    let mut target = Elevation::Level0;
    let run = |driver: &mut Driver, target: Elevation, frames: usize| -> f32 {
        let mut dp = 0.0;
        for _ in 0..frames {
            let _ = driver.frame(Vec::new(), &mut |ui| {
                dp = animate_elevation(ui.ctx(), Id::unique("card"), target);
            });
        }
        dp
    };
    let dp = run(&mut driver, target, 1);
    assert_eq!(dp, 0.0, "the first call starts at the target");
    target = Elevation::Level2;
    let early = run(&mut driver, target, 6);
    assert!(early > 0.0 && early < 3.0, "rising after 100 ms: {early}");
    // The change was seen on the first of those frames: 8 frames later is
    // 133 ms into the rise.
    let risen = run(&mut driver, target, 3);
    assert_eq!(risen, 3.0, "risen to Level 2 after 133 ms");
    let falling = run(&mut driver, Elevation::Level0, 8);
    assert!(
        falling > 0.0,
        "still falling after 117 ms of 150: {falling}"
    );
    let fallen = run(&mut driver, Elevation::Level0, 3);
    assert_eq!(fallen, 0.0, "back to Level 0 after 167 ms");
    Ok(())
}

/// Draws a menu anchored at a fixed rect while `open`.
fn menu_frame(driver: &mut Driver, open: &mut bool) -> Vec<ClippedShape> {
    driver.frame(Vec::new(), &mut |ui| {
        let anchor = Rect::from_min_size(Pos2::new(100.0, 100.0), Vec2::new(120.0, 40.0));
        let _ = MaterialMenu::new(Id::unique("motion_menu"), open)
            .anchor_rect(anchor)
            .item(menu_item("Cut"))
            .item(menu_item("Copy"))
            .item(menu_item("Paste"))
            .show(ui.ctx());
        let _ = ui;
    })
}

#[test]
fn menu_scales_and_fades_in_from_its_anchor_and_fades_out() -> TestResult {
    let container = color(ColorRole::SurfaceContainer);
    let mut driver = Driver::new(false);
    let mut open = true;
    let mut widths = Vec::new();
    for _ in 0..20 {
        let shapes = menu_frame(&mut driver, &mut open);
        if let Some((rect, alpha)) = widest(&shapes, container) {
            widths.push((rect, alpha));
        }
    }
    let (first, first_alpha) = *widths.first().ok_or("the menu is painted")?;
    let (last, last_alpha) = *widths.last().ok_or("the menu is painted")?;
    assert!(
        first.width() < last.width() * 0.95,
        "the menu grows from 0.8 scale: {} then {}",
        first.width(),
        last.width()
    );
    assert!(
        (first.top() - last.top()).abs() < 1.0,
        "it grows from its top edge, next to the anchor below which it opens"
    );
    assert!(first_alpha <= last_alpha, "it fades in");
    assert!((last_alpha - 1.0).abs() < 0.01, "fully opaque once open");

    open = false;
    let shapes = menu_frame(&mut driver, &mut open);
    let (_, alpha) = widest(&shapes, container).ok_or("the closing menu is still painted")?;
    assert!(alpha < 1.0, "the closing menu fades: {alpha}");
    for _ in 0..10 {
        let _ = menu_frame(&mut driver, &mut open);
    }
    let shapes = menu_frame(&mut driver, &mut open);
    assert!(
        widest(&shapes, container).is_none(),
        "gone after the 75 ms fade"
    );
    Ok(())
}

#[test]
fn reduced_motion_menu_opens_and_closes_at_once() -> TestResult {
    let container = color(ColorRole::SurfaceContainer);
    let mut driver = Driver::new(true);
    let mut open = true;
    let mut painted = Vec::new();
    for _ in 0..6 {
        let shapes = menu_frame(&mut driver, &mut open);
        if let Some(found) = widest(&shapes, container) {
            painted.push(found);
        }
    }
    let (first, alpha) = *painted.first().ok_or("the menu is painted")?;
    let (last, _) = *painted.last().ok_or("the menu is painted")?;
    assert_eq!(first, last, "full size from its first painted frame");
    assert!(
        (alpha - 1.0).abs() < 0.01,
        "opaque from its first painted frame"
    );
    open = false;
    let shapes = menu_frame(&mut driver, &mut open);
    assert!(
        widest(&shapes, container).is_none(),
        "no exit fade with reduced motion"
    );
    Ok(())
}

#[test]
fn tooltip_fades_in_and_out() -> TestResult {
    let surface = color(ColorRole::InverseSurface);
    let mut driver = Driver::new(false);
    let mut target = Rect::NOTHING;
    let draw = |driver: &mut Driver, events: Vec<Event>, target: &mut Rect| {
        driver.frame(events, &mut |ui| {
            let response = ui.add(egui::Button::new("Save"));
            *target = response.rect;
            MaterialTooltip::new("Save the project")
                .position(TooltipPosition::Bottom)
                .show_for(&response);
        })
    };
    let _ = draw(&mut driver, Vec::new(), &mut target);
    let mut alphas = Vec::new();
    let mut events = vec![Event::PointerMoved(target.center())];
    for _ in 0..60 {
        let shapes = draw(&mut driver, std::mem::take(&mut events), &mut target);
        if let Some((_, alpha)) = widest(&shapes, surface) {
            alphas.push(alpha);
        }
    }
    let first = *alphas
        .first()
        .ok_or("the tooltip shows after the hover delay")?;
    let last = *alphas.last().ok_or("the tooltip shows")?;
    assert!(
        first < 0.5,
        "it fades in over 150 ms: first painted at {first}"
    );
    assert!((last - 1.0).abs() < 0.01, "opaque once shown: {last}");

    let shapes = draw(&mut driver, vec![Event::PointerGone], &mut target);
    let (_, alpha) = widest(&shapes, surface).ok_or("the tooltip fades out")?;
    assert!(alpha < 1.0, "it fades out: {alpha}");
    for _ in 0..8 {
        let _ = draw(&mut driver, Vec::new(), &mut target);
    }
    let shapes = draw(&mut driver, Vec::new(), &mut target);
    assert!(
        widest(&shapes, surface).is_none(),
        "gone after the 75 ms fade"
    );
    Ok(())
}

#[test]
fn standalone_snackbar_animates_out() -> TestResult {
    let surface = color(ColorRole::InverseSurface);
    for reduce in [false, true] {
        let mut driver = Driver::new(reduce);
        let mut visible = true;
        let draw = |driver: &mut Driver, visible: &mut bool| {
            driver.frame(Vec::new(), &mut |ui| {
                ui.add(
                    MaterialSnackbar::new("Saved")
                        .auto_dismiss(None)
                        .show_if(visible),
                );
            })
        };
        for _ in 0..40 {
            let _ = draw(&mut driver, &mut visible);
        }
        let shapes = draw(&mut driver, &mut visible);
        assert!(widest(&shapes, surface).is_some(), "the snackbar shows");
        visible = false;
        let shapes = draw(&mut driver, &mut visible);
        if reduce {
            assert!(
                widest(&shapes, surface).is_none(),
                "with reduced motion it disappears at once"
            );
        } else {
            // The springs restart from rest on the frame the flag cleared.
            let shapes = draw(&mut driver, &mut visible);
            let (_, alpha) = widest(&shapes, surface).ok_or("it is still fading out")?;
            assert!(alpha < 1.0, "fading: {alpha}");
            for _ in 0..60 {
                let _ = draw(&mut driver, &mut visible);
            }
            let shapes = draw(&mut driver, &mut visible);
            assert!(widest(&shapes, surface).is_none(), "gone once faded");
        }
    }
    Ok(())
}

#[test]
fn search_view_grows_from_the_bar_and_shrinks_back() -> TestResult {
    let container = color(ColorRole::SurfaceContainerHigh);
    let mut driver = Driver::new(false);
    let mut query = String::new();
    let draw = |driver: &mut Driver, query: &mut String| {
        driver.frame(Vec::new(), &mut |ui| {
            let _ = MaterialSearch::new("motion_search", query)
                .mode(SearchViewMode::Docked)
                .width(400.0)
                .suggestions(["Render", "Export", "Import", "Trim"])
                .show(ui);
        })
    };
    let _ = draw(&mut driver, &mut query);
    let bar = widest(&draw(&mut driver, &mut query), container)
        .ok_or("the bar")?
        .0;
    search::set_expanded(&driver.ctx, "motion_search", true);
    let mut heights = Vec::new();
    for _ in 0..50 {
        let shapes = draw(&mut driver, &mut query);
        let tallest = rects_of(&shapes, container)
            .into_iter()
            .map(|(r, _)| r.height())
            .fold(0.0_f32, f32::max);
        heights.push(tallest);
    }
    let early = *heights.get(3).ok_or("frames")?;
    let open = *heights.last().ok_or("frames")?;
    assert!(
        early < open,
        "the view grows over 700 ms: {early} after 67 ms, {open} open"
    );
    assert!(
        (early - bar.height()).abs() < 1.0,
        "it holds at the bar's height through the 100 ms delay: {early}"
    );
    assert!(
        open > bar.height() + 100.0,
        "the open view shows its results"
    );

    search::set_expanded(&driver.ctx, "motion_search", false);
    let _ = draw(&mut driver, &mut query);
    let shapes = draw(&mut driver, &mut query);
    let collapsing = rects_of(&shapes, container)
        .into_iter()
        .map(|(r, _)| r.height())
        .fold(0.0_f32, f32::max);
    assert!(
        collapsing > bar.height() + 1.0,
        "the view is still shrinking back into the bar: {collapsing}"
    );
    for _ in 0..40 {
        let _ = draw(&mut driver, &mut query);
    }
    let shapes = draw(&mut driver, &mut query);
    let settled = rects_of(&shapes, container)
        .into_iter()
        .map(|(r, _)| r.height())
        .fold(0.0_f32, f32::max);
    assert!(
        (settled - bar.height()).abs() < 1.0,
        "only the bar is left: {settled}"
    );
    Ok(())
}

/// The largest vertical extent of any path painted.
fn wave_height(shapes: &[ClippedShape]) -> f32 {
    fn walk(shape: &PaintShape, best: &mut f32) {
        match shape {
            PaintShape::Path(path) => {
                let (lo, hi) = path
                    .points
                    .iter()
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                        (lo.min(p.y), hi.max(p.y))
                    });
                if hi > lo {
                    *best = best.max(hi - lo);
                }
            }
            PaintShape::Vec(v) => v.iter().for_each(|s| walk(s, best)),
            PaintShape::Noop
            | PaintShape::LineSegment { .. }
            | PaintShape::Circle(_)
            | PaintShape::Ellipse(_)
            | PaintShape::Rect(_)
            | PaintShape::Text(_)
            | PaintShape::Mesh(_)
            | PaintShape::QuadraticBezier(_)
            | PaintShape::CubicBezier(_)
            | PaintShape::Band(_)
            | PaintShape::Clear(_)
            | PaintShape::Callback(_) => {}
        }
    }
    let mut best = 0.0;
    for clipped in shapes {
        walk(&clipped.shape, &mut best);
    }
    best
}

#[test]
fn paint_at_eases_the_wave_amplitude_under_an_id() -> TestResult {
    let mut heights = Vec::new();
    for with_id in [false, true] {
        let mut driver = Driver::new(false);
        let draw = |driver: &mut Driver, value: f32| {
            driver.frame(Vec::new(), &mut |ui| {
                let rect = Rect::from_min_size(Pos2::new(20.0, 20.0), Vec2::new(300.0, 20.0));
                let progress = MaterialProgress::linear().wavy(true).value(value);
                let progress = if with_id {
                    progress.id(Id::unique("paint_at_wave"))
                } else {
                    progress
                };
                progress.paint_at(ui.painter(), rect);
            })
        };
        let waving = wave_height(&draw(&mut driver, 0.5));
        // Past 95 % the target amplitude is 0.
        let after = wave_height(&draw(&mut driver, 0.97));
        heights.push((waving, after));
    }
    let [(waving, jumped), (_, eased)] = heights.as_slice() else {
        return Err("two runs".into());
    };
    assert!(*waving > 2.0, "a wave at 50 %: {waving}");
    assert!(
        *jumped < 1.0,
        "without an id the wave flattens at once: {jumped}"
    );
    assert!(*eased > 1.0, "with an id the wave eases out: {eased}");
    Ok(())
}

/// The widest path or line painted (the segment check mark).
fn widest_line(shapes: &[ClippedShape]) -> f32 {
    fn walk(shape: &PaintShape, best: &mut f32) {
        match shape {
            PaintShape::Path(path) => {
                let (lo, hi) = path
                    .points
                    .iter()
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                        (lo.min(p.x), hi.max(p.x))
                    });
                if hi > lo {
                    *best = best.max(hi - lo);
                }
            }
            PaintShape::Vec(v) => v.iter().for_each(|s| walk(s, best)),
            PaintShape::Noop
            | PaintShape::LineSegment { .. }
            | PaintShape::Circle(_)
            | PaintShape::Ellipse(_)
            | PaintShape::Rect(_)
            | PaintShape::Text(_)
            | PaintShape::Mesh(_)
            | PaintShape::QuadraticBezier(_)
            | PaintShape::CubicBezier(_)
            | PaintShape::Band(_)
            | PaintShape::Clear(_)
            | PaintShape::Callback(_) => {}
        }
    }
    let mut best = 0.0;
    for clipped in shapes {
        walk(&clipped.shape, &mut best);
    }
    best
}

#[test]
fn segment_check_mark_scales_in() -> TestResult {
    for reduce in [false, true] {
        let mut driver = Driver::new(reduce);
        let mut selected = 0_usize;
        let draw = |driver: &mut Driver, selected: &mut usize| {
            driver.frame(Vec::new(), &mut |ui| {
                ui.add(
                    egui_material3::SegmentedButton::single(selected)
                        .segments(["Day", "Week", "Month"]),
                );
            })
        };
        let _ = draw(&mut driver, &mut selected);
        let settled = widest_line(&draw(&mut driver, &mut selected));
        selected = 1;
        let _ = draw(&mut driver, &mut selected);
        let entering = widest_line(&draw(&mut driver, &mut selected));
        if reduce {
            assert_eq!(entering, settled, "full size at once with reduced motion");
        } else {
            assert!(
                entering < settled,
                "the new check scales in over 350 ms: {entering} of {settled}"
            );
        }
        for _ in 0..30 {
            let _ = draw(&mut driver, &mut selected);
        }
        let done = widest_line(&draw(&mut driver, &mut selected));
        assert_eq!(done, settled, "full size once entered");
    }
    Ok(())
}
