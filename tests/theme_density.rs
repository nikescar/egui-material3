// ============================================================================
// Module:       theme_density (integration test)
// Description:  Theme-wide density and type scale: every covered widget's
//               allocated height at density 0, -2 and -4, an explicit
//               per-widget setting beating the theme, and the type scale.
//
// Dependencies: egui, egui_kittest, egui_material3
// ============================================================================

//! `MaterialTheme::density` and `MaterialTheme::type_scale`, checked
//! headlessly. Density 0 and scale 1.0 are covered by every other test in
//! the crate (none of them changed); these check the dense steps.

mod support;

use std::cell::Cell;

use egui::epaint::{ClippedShape, Shape as PaintShape};
use egui::{Rect, Response, TextStyle, Ui, Vec2};
use egui_kittest::kittest::Queryable;
use egui_material3::input::container_height_for_density;
use egui_material3::tokens::TypeRole;
use egui_material3::{
    ChipVariant, Density, ListItem, MaterialButton, MaterialCheckbox, MaterialChip,
    MaterialIconButton, MaterialInput, MaterialList, MaterialNumberField, MaterialRadio,
    MaterialSelect, MaterialSwitch, MaterialTabs, MaterialTheme, NavigationItem, NavigationRail,
    SegmentedButton, TabVariant, VisualDensity,
};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn themed(density: i8) -> MaterialTheme {
    MaterialTheme::baseline(false).with_density(Density::new(density))
}

/// The allocated height of the widget `add` puts in a theme of `density`.
fn height_at(density: i8, add: impl Fn(&mut Ui) -> Response) -> Result<f32, String> {
    let rect = Cell::new(None::<Rect>);
    let harness = support::harness_for(themed(density), Vec2::new(400.0, 300.0), |ui| {
        rect.set(Some(add(ui).rect));
    });
    drop(harness);
    rect.get()
        .map(|r| r.height())
        .ok_or_else(|| "the widget was not drawn".to_owned())
}

/// Asserts `add` is `expected` tall at density 0, -2 and -4.
fn check_heights(name: &str, expected: [f32; 3], add: impl Fn(&mut Ui) -> Response) -> TestResult {
    for (density, want) in [0, -2, -4].into_iter().zip(expected) {
        let got = height_at(density, &add)?;
        assert!(
            (got - want).abs() < 0.01,
            "{name} at theme density {density}: {got} dp tall, expected {want}"
        );
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// The API

#[test]
fn density_clamps_to_zero_through_minus_five() -> TestResult {
    assert_eq!(Density::new(3).steps(), 0, "never above 0");
    assert_eq!(Density::new(-1).steps(), -1, "in range");
    assert_eq!(Density::new(-5).steps(), -5, "the densest step");
    assert_eq!(Density::new(-100).steps(), -5, "clamped below");
    assert_eq!(Density::default(), Density::new(0), "default is 0");
    assert_eq!(Density::new(-3).offset(), -12.0, "4 dp per step");
    Ok(())
}

#[test]
fn the_constructors_keep_density_zero_and_scale_one() -> TestResult {
    for theme in [
        MaterialTheme::baseline(false),
        MaterialTheme::baseline(true),
        MaterialTheme::default(),
    ] {
        assert_eq!(theme.density, Density::new(0), "density 0");
        assert!((theme.type_scale - 1.0).abs() < f32::EPSILON, "scale 1.0");
    }
    for (_, theme) in support::themes() {
        assert_eq!(theme.density, Density::new(0), "theme file density 0");
        assert!(
            (theme.type_scale - 1.0).abs() < f32::EPSILON,
            "theme file scale 1.0"
        );
    }
    Ok(())
}

#[test]
fn type_scale_is_clamped() -> TestResult {
    let scale = |s: f32| MaterialTheme::baseline(false).with_type_scale(s).type_scale;
    assert!((scale(0.1) - 0.75).abs() < f32::EPSILON, "lower bound");
    assert!((scale(9.0) - 1.25).abs() < f32::EPSILON, "upper bound");
    assert!((scale(0.9) - 0.9).abs() < f32::EPSILON, "in range");
    assert!((scale(f32::NAN) - 1.0).abs() < f32::EPSILON, "NaN is 1.0");
    Ok(())
}

#[test]
fn the_context_readers_follow_the_theme() -> TestResult {
    let ctx = egui::Context::default();
    assert_eq!(MaterialTheme::density_of(&ctx), Density::new(0), "no theme");
    assert!(
        (MaterialTheme::type_scale_of(&ctx) - 1.0).abs() < f32::EPSILON,
        "no theme"
    );
    MaterialTheme::set(&ctx, themed(-3).with_type_scale(1.1));
    assert_eq!(MaterialTheme::of(&ctx).density, Density::new(-3), "of()");
    assert_eq!(MaterialTheme::density_of(&ctx), Density::new(-3), "reader");
    assert!(
        (MaterialTheme::type_scale_of(&ctx) - 1.1).abs() < f32::EPSILON,
        "scale reader"
    );
    Ok(())
}

#[test]
fn applying_a_theme_context_keeps_the_density_and_scale() -> TestResult {
    let ctx = egui::Context::default();
    MaterialTheme::set(&ctx, themed(-2).with_type_scale(0.9));
    egui_material3::theme::apply_theme_context(
        &ctx,
        &egui_material3::theme::MaterialThemeContext::default(),
        None::<fn() -> egui_material3::theme::ThemeMode>,
    );
    assert_eq!(
        MaterialTheme::density_of(&ctx),
        Density::new(-2),
        "density survives apply_theme_context"
    );
    assert!(
        (MaterialTheme::type_scale_of(&ctx) - 0.9).abs() < f32::EPSILON,
        "scale survives apply_theme_context"
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Heights at density 0, -2 and -4

#[test]
fn button_height_follows_the_theme() -> TestResult {
    use egui_material3::MaterialButtonVariant;
    for variant in MaterialButtonVariant::ALL {
        check_heights(&format!("{variant:?} button"), [40.0, 32.0, 24.0], |ui| {
            ui.add(MaterialButton::opt_image_and_text_with_variant(
                variant,
                None,
                Some("Play".into()),
            ))
        })?;
    }
    Ok(())
}

#[test]
fn an_explicit_button_size_beats_the_theme() -> TestResult {
    use egui_material3::ButtonSize;
    check_heights("small()", [32.0, 32.0, 32.0], |ui| {
        ui.add(MaterialButton::filled("Play").small())
    })?;
    check_heights("size(Small)", [40.0, 40.0, 40.0], |ui| {
        ui.add(MaterialButton::filled("Play").size(ButtonSize::Small))
    })
}

#[test]
fn icon_button_height_follows_the_theme() -> TestResult {
    // 40 dp less 4 per step, with the 48 dp touch target off below 0.
    check_heights("icon button", [48.0, 32.0, 24.0], |ui| {
        ui.add(MaterialIconButton::standard("play_arrow").label("Play"))
    })
}

#[test]
fn an_explicit_icon_button_setting_beats_the_theme() -> TestResult {
    check_heights("size and touch target", [48.0, 48.0, 48.0], |ui| {
        ui.add(
            MaterialIconButton::standard("play_arrow")
                .label("Play")
                .size(40.0)
                .min_touch_target(true),
        )
    })?;
    check_heights("size only", [48.0, 40.0, 40.0], |ui| {
        ui.add(
            MaterialIconButton::standard("play_arrow")
                .label("Play")
                .size(40.0),
        )
    })
}

#[test]
fn text_field_height_uses_the_eight_dp_table() -> TestResult {
    check_heights("input", [56.0, 40.0, 28.0], |ui| {
        let mut text = String::from("x");
        ui.add(MaterialInput::outlined(&mut text).label("Name"))
    })?;
    assert_eq!(
        [0, -2, -4].map(container_height_for_density),
        [56.0, 40.0, 28.0],
        "the table the widgets share"
    );
    Ok(())
}

#[test]
fn an_explicit_input_setting_beats_the_theme() -> TestResult {
    check_heights("density(0)", [56.0, 56.0, 56.0], |ui| {
        let mut text = String::new();
        ui.add(MaterialInput::outlined(&mut text).label("Name").density(0))
    })?;
    check_heights("compact(true)", [32.0, 32.0, 32.0], |ui| {
        let mut text = String::new();
        ui.add(
            MaterialInput::outlined(&mut text)
                .label("Name")
                .compact(true),
        )
    })?;
    check_heights("height()", [30.0, 30.0, 30.0], |ui| {
        let mut text = String::new();
        ui.add(
            MaterialInput::outlined(&mut text)
                .label("Name")
                .height(30.0),
        )
    })
}

#[test]
fn number_field_height_follows_the_theme() -> TestResult {
    check_heights("number field", [56.0, 40.0, 28.0], |ui| {
        let mut value = 1.0_f64;
        ui.add(MaterialNumberField::new(&mut value).label("Gain"))
    })?;
    check_heights("density(0)", [56.0, 56.0, 56.0], |ui| {
        let mut value = 1.0_f64;
        ui.add(
            MaterialNumberField::new(&mut value)
                .label("Gain")
                .density(0),
        )
    })?;
    check_heights("compact(true)", [32.0, 32.0, 32.0], |ui| {
        let mut value = 1.0_f64;
        ui.add(
            MaterialNumberField::new(&mut value)
                .label("Gain")
                .compact(true),
        )
    })
}

#[test]
fn select_height_follows_the_theme() -> TestResult {
    check_heights("select", [56.0, 40.0, 28.0], |ui| {
        let mut chosen = Some(0);
        ui.add(
            MaterialSelect::new(&mut chosen)
                .label("Mode")
                .option(0, "Add")
                .option(1, "Mix"),
        )
    })?;
    check_heights("compact(false)", [56.0, 56.0, 56.0], |ui| {
        let mut chosen = Some(0);
        ui.add(
            MaterialSelect::new(&mut chosen)
                .option(0, "Add")
                .compact(false),
        )
    })?;
    check_heights("compact(true)", [32.0, 32.0, 32.0], |ui| {
        let mut chosen = Some(0);
        ui.add(
            MaterialSelect::new(&mut chosen)
                .option(0, "Add")
                .compact(true),
        )
    })
}

#[test]
fn segmented_button_height_follows_the_theme() -> TestResult {
    check_heights("segmented", [40.0, 32.0, 24.0], |ui| {
        let mut selected = 0;
        ui.add(
            SegmentedButton::single(&mut selected)
                .segment("A")
                .segment("B"),
        )
    })?;
    check_heights("density(-1)", [36.0, 36.0, 36.0], |ui| {
        let mut selected = 0;
        ui.add(
            SegmentedButton::single(&mut selected)
                .segment("A")
                .segment("B")
                .density(-1),
        )
    })?;
    check_heights("height(40)", [40.0, 40.0, 40.0], |ui| {
        let mut selected = 0;
        ui.add(
            SegmentedButton::single(&mut selected)
                .segment("A")
                .segment("B")
                .height(40.0),
        )
    })
}

#[test]
fn switch_is_dense_from_density_minus_two() -> TestResult {
    // The 48 dp target, and the dense 40 dp one from -2.
    check_heights("switch", [48.0, 40.0, 40.0], |ui| {
        let mut on = true;
        ui.add(MaterialSwitch::new(&mut on).text("Loop"))
    })?;
    check_heights("dense(false)", [48.0, 48.0, 48.0], |ui| {
        let mut on = true;
        ui.add(MaterialSwitch::new(&mut on).text("Loop").dense(false))
    })?;
    check_heights("dense(true)", [40.0, 40.0, 40.0], |ui| {
        let mut on = true;
        ui.add(MaterialSwitch::new(&mut on).text("Loop").dense(true))
    })
}

#[test]
fn checkbox_and_radio_state_layer_shrinks() -> TestResult {
    // The 40 dp layer loses 4 dp a step and the 48 dp target is off below 0.
    check_heights("checkbox", [48.0, 32.0, 24.0], |ui| {
        let mut checked = true;
        ui.add(MaterialCheckbox::new(&mut checked, "Loop"))
    })?;
    check_heights("radio", [48.0, 32.0, 24.0], |ui| {
        let mut chosen = Some(0);
        ui.add(MaterialRadio::new(&mut chosen, 0, "A"))
    })
}

#[test]
fn chip_height_follows_the_theme() -> TestResult {
    check_heights("chip", [32.0, 24.0, 24.0], |ui| {
        ui.add(MaterialChip::new("Kick", ChipVariant::Assist))
    })?;
    check_heights("small()", [24.0, 24.0, 24.0], |ui| {
        ui.add(MaterialChip::new("Kick", ChipVariant::Assist).small())
    })
}

#[test]
fn tabs_height_follows_the_theme() -> TestResult {
    check_heights("tabs", [48.0, 40.0, 32.0], |ui| {
        let mut selected = 0;
        ui.add(
            MaterialTabs::new(&mut selected, TabVariant::Primary)
                .tab("One")
                .tab("Two"),
        )
    })?;
    check_heights("height(48)", [48.0, 48.0, 48.0], |ui| {
        let mut selected = 0;
        ui.add(
            MaterialTabs::new(&mut selected, TabVariant::Primary)
                .tab("One")
                .tab("Two")
                .height(48.0),
        )
    })
}

#[test]
fn list_row_height_follows_the_theme() -> TestResult {
    let row = |make: fn() -> ListItem<'static>| {
        move |ui: &mut Ui| {
            let list = MaterialList::new().dividers(false).item(make());
            let shown = list.show(ui);
            shown.items.first().cloned().unwrap_or(shown.response)
        }
    };
    // At -4 the row is its content: a 24 dp BodyLarge line and 10 dp above
    // and below, 44 dp, which is above the 40 dp the density asks for.
    check_heights(
        "one-line row",
        [56.0, 48.0, 44.0],
        row(|| ListItem::new("Kick")),
    )?;
    check_heights(
        "visual_density(standard)",
        [56.0, 56.0, 56.0],
        row(|| ListItem::new("Kick").visual_density(VisualDensity::STANDARD)),
    )?;
    check_heights(
        "min_tile_height(56)",
        [56.0, 56.0, 56.0],
        row(|| ListItem::new("Kick").min_tile_height(56.0)),
    )?;
    check_heights(
        "row_height(30)",
        [30.0, 30.0, 30.0],
        row(|| ListItem::new("Kick").row_height(30.0)),
    )
}

#[test]
fn navigation_rail_items_follow_the_theme() -> TestResult {
    // Collapsed items are 64 dp, to 52 dp (indicator, gap and label);
    // expanded ones 56 dp, to 32 dp.
    for (expanded, want) in [(false, [64.0, 56.0, 52.0]), (true, [56.0, 48.0, 40.0])] {
        for (density, want) in [0, -2, -4].into_iter().zip(want) {
            let height = Cell::new(0.0_f32);
            let mut selected = 0;
            let mut open = expanded;
            let harness = support::harness_for(themed(density), Vec2::new(800.0, 600.0), |ui| {
                let rail = NavigationRail::new(&mut selected)
                    .expanded(&mut open)
                    .item(NavigationItem::new("home", "Home"))
                    .item(NavigationItem::new("mail", "Mail"));
                ui.add(rail);
            });
            height.set(harness.get_by_label("Home").rect().height());
            assert!(
                (height.get() - want).abs() < 0.01,
                "rail (expanded: {expanded}) at density {density}: {} dp, expected {want}",
                height.get()
            );
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// The type scale

fn font_sizes(shapes: &[ClippedShape], text: &str) -> Vec<f32> {
    fn collect(shape: &PaintShape, text: &str, out: &mut Vec<f32>) {
        match shape {
            PaintShape::Text(t) if t.galley.job.text == text => {
                out.extend(t.galley.job.sections.iter().map(|s| s.format.font_id.size));
            }
            PaintShape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, text, out)),
            PaintShape::Text(_)
            | PaintShape::Noop
            | PaintShape::Circle(_)
            | PaintShape::Ellipse(_)
            | PaintShape::LineSegment { .. }
            | PaintShape::Path(_)
            | PaintShape::Band(_)
            | PaintShape::Rect(_)
            | PaintShape::Mesh(_)
            | PaintShape::QuadraticBezier(_)
            | PaintShape::CubicBezier(_)
            | PaintShape::Clear(_)
            | PaintShape::Callback(_) => {}
        }
    }
    let mut out = Vec::new();
    for clipped in shapes {
        collect(&clipped.shape, text, &mut out);
    }
    out
}

#[test]
fn a_painted_label_follows_the_type_scale() -> TestResult {
    for (scale, want) in [(1.0, 14.0), (0.875, 12.25), (1.25, 17.5), (0.5, 10.5)] {
        let theme = MaterialTheme::baseline(false).with_type_scale(scale);
        let harness = support::harness_for(theme, Vec2::new(300.0, 100.0), |ui| {
            ui.add(MaterialButton::filled("Scaled"));
        });
        let sizes = font_sizes(&harness.output().shapes, "Scaled");
        assert!(
            sizes.iter().any(|s| (s - want).abs() < 0.01),
            "LabelLarge (14) at scale {scale} should paint at {want}, got {sizes:?}"
        );
    }
    Ok(())
}

#[test]
fn a_scaled_button_grows_with_its_line_height() -> TestResult {
    // The content line is 20 dp at scale 1; the container stays 40 dp until
    // the line plus 8 dp exceeds it (24 * 1.25 = 30, so it does not).
    let theme = MaterialTheme::baseline(false).with_type_scale(1.25);
    let rect = Cell::new(Rect::NOTHING);
    let harness = support::harness_for(theme, Vec2::new(300.0, 100.0), |ui| {
        rect.set(ui.add(MaterialButton::filled("Scaled")).rect);
    });
    drop(harness);
    assert!(
        (rect.get().height() - 40.0).abs() < 0.01,
        "the 40 dp container holds a 25 dp line: {}",
        rect.get().height()
    );
    Ok(())
}

#[test]
fn type_style_scaled_multiplies_size_and_line_height() -> TestResult {
    // `harness_for` runs a frame, which loads the fonts.
    let harness = support::harness_for(
        MaterialTheme::baseline(false).with_type_scale(0.875),
        Vec2::new(100.0, 100.0),
        |_| {},
    );
    let ctx = harness.ctx.clone();
    let base = TypeRole::BodyLarge.style();
    let scaled = base.scaled(&ctx);
    assert!((scaled.size - 14.0).abs() < 0.001, "16 * 0.875");
    assert!((scaled.line_height - 21.0).abs() < 0.001, "24 * 0.875");
    assert_eq!(scaled.weight, base.weight, "weight kept");
    assert!(
        (scaled.tracking - base.tracking).abs() < f32::EPSILON,
        "tracking kept"
    );
    assert!((base.font_id(&ctx).size - 14.0).abs() < 0.001, "font_id");
    let format = base.text_format(&ctx, egui::Color32::WHITE);
    assert!(
        (format.font_id.size - 14.0).abs() < 0.001,
        "text_format size"
    );
    assert_eq!(format.line_height, Some(scaled.line_height), "line height");
    let job = base.layout_job(&ctx, "x", egui::Color32::WHITE);
    let job_size = job.sections.first().map(|s| s.format.font_id.size);
    assert_eq!(job_size, Some(scaled.size), "layout_job size");
    Ok(())
}

#[test]
fn the_egui_text_styles_follow_the_type_scale() -> TestResult {
    let ctx = egui::Context::default();
    MaterialTheme::set(&ctx, MaterialTheme::baseline(false));
    egui_material3::tokens::typography::apply_text_styles(&ctx);
    let body = ctx
        .style_of(egui::Theme::Light)
        .text_styles
        .get(&TextStyle::Body)
        .map(|f| f.size)
        .ok_or("Body style")?;
    assert!((body - 14.0).abs() < 0.001, "Body Medium at scale 1");
    MaterialTheme::set(&ctx, MaterialTheme::baseline(false).with_type_scale(0.875));
    let body = ctx
        .style_of(egui::Theme::Light)
        .text_styles
        .get(&TextStyle::Body)
        .map(|f| f.size)
        .ok_or("Body style")?;
    assert!((body - 12.25).abs() < 0.001, "Body Medium at 0.875: {body}");
    let heading = ctx
        .style_of(egui::Theme::Light)
        .text_styles
        .get(&TypeRole::TitleLarge.text_style())
        .map(|f| f.size)
        .ok_or("TitleLarge style")?;
    assert!(
        (heading - 19.25).abs() < 0.001,
        "Title Large at 0.875: {heading}"
    );
    Ok(())
}
