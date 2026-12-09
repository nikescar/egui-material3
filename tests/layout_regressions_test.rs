// ============================================================================
// Module:       layout_regressions_test (integration test)
// Description:  Layout regressions found while generating the README
//               screenshots: FAB spacing, card size, timeline wrapping.
//
// Dependencies: egui, egui_material3
// ============================================================================

//! Layout regressions found while generating the README screenshots.

use egui::{Rect, Vec2};
use egui_material3::*;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Run `add` inside a central panel of the given screen size for a few frames and return
/// whatever it returned on the last frame (some widgets measure themselves on frame one).
fn run<R>(size: Vec2, mut add: impl FnMut(&mut egui::Ui) -> R) -> Result<R> {
    let ctx = egui::Context::default();
    let input = || egui::RawInput {
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)),
        ..Default::default()
    };
    let mut out = None;
    for _ in 0..3 {
        let output = ctx.run_ui(input(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| out = Some(add(ui)));
        });
        // Nothing paints here, so the texture uploads are not needed.
        output.drop_without_applying_deltas();
    }
    out.ok_or_else(|| "the widget closure never ran".into())
}

#[test]
fn fabs_in_a_row_get_normal_item_spacing() -> Result<()> {
    let rects = run(Vec2::new(800.0, 400.0), |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            let a = ui
                .add(MaterialFab::secondary().icon("add").size(FabSize::Small))
                .rect;
            let b = ui.add(MaterialFab::tertiary().icon("navigation")).rect;
            let c = ui
                .add(
                    MaterialFab::primary()
                        .icon("edit")
                        .text("Compose")
                        .size(FabSize::Extended),
                )
                .rect;
            [a, b, c]
        })
        .inner
    })?;
    assert!(
        (rects[1].min.x - rects[0].max.x - 20.0).abs() < 0.5,
        "{rects:?}"
    );
    assert!(
        (rects[2].min.x - rects[1].max.x - 20.0).abs() < 0.5,
        "{rects:?}"
    );
    Ok(())
}

#[test]
fn card_height_follows_content_not_available_space() -> Result<()> {
    let rect = run(Vec2::new(800.0, 2000.0), |ui| {
        ui.add(
            MaterialCard2::elevated()
                .header("Title", Some("Subtitle"))
                .content(|ui| {
                    ui.label("One line of content");
                }),
        )
        .rect
    })?;
    assert!(rect.height() < 300.0, "card filled the panel: {rect:?}");
    Ok(())
}

#[test]
fn card_width_fills_a_column_and_is_exact_when_set() -> Result<()> {
    let [vertical, explicit] = run(Vec2::new(800.0, 600.0), |ui| {
        let vertical = ui
            .add(MaterialCard2::outlined().header("A", None::<&str>))
            .rect;
        let explicit = ui
            .horizontal(|ui| {
                ui.add(
                    MaterialCard2::outlined()
                        .header("C", None::<&str>)
                        .width(200.0),
                )
                .rect
            })
            .inner;
        [vertical, explicit]
    })?;
    // Fills a vertical layout, exact when set (also in a row).
    assert!(vertical.width() > 700.0, "{vertical:?}");
    assert!((explicit.width() - 200.0).abs() < 0.5, "{explicit:?}");
    Ok(())
}

#[test]
fn timeline_alternate_with_opposite_does_not_squeeze_content() -> Result<()> {
    let item = || {
        TimelineItem::new()
            .content("Out for delivery")
            .opposite_content("14:40")
    };
    let height = |position| {
        run(Vec2::new(360.0, 600.0), move |ui| {
            ui.add(MaterialTimeline::new().position(position).item(item()))
                .rect
                .height()
        })
    };
    let single = height(TimelinePosition::Right)?;
    let alternate = height(TimelinePosition::Alternate)?;
    // Content used to get ~15pt of width in alternate mode and wrap letter by letter.
    assert!(
        (alternate - single).abs() < 1.0,
        "alternate {alternate} vs single {single}"
    );
    Ok(())
}

#[test]
fn timeline_rows_grow_with_wrapped_content() -> Result<()> {
    let height = |text: &'static str| {
        run(Vec2::new(300.0, 600.0), move |ui| {
            ui.add(MaterialTimeline::new().item(TimelineItem::new().content(text)))
                .rect
                .height()
        })
    };
    let short = height("Short")?;
    let long =
        height("A much longer description that cannot fit on one line at this width and wraps")?;
    assert!(long > short + 15.0, "long {long} vs short {short}");
    Ok(())
}
