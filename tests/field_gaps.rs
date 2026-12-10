// ============================================================================
// Module:       field_gaps (integration test)
// Description:  Number field format/parse/speed/width, typed select, input edit id.
//
// Dependencies: egui, egui_kittest, egui_material3
// ============================================================================

//! Gaps found converting a control surface: `MaterialNumberField`'s custom
//! formatter, parser, drag speed and compact default width;
//! `MaterialSelect::for_value`; and `MaterialInput::edit_id`.

#![expect(
    clippy::wildcard_enum_match_arm,
    reason = "the tests pick one kind of painted shape out of all of them"
)]

mod support;

use std::cell::{Cell, RefCell};

use egui::epaint::Shape as PaintShape;
use egui::{Event, Id, Key, Modifiers, PointerButton};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use egui_material3::{Density, MaterialInput, MaterialNumberField, MaterialSelect, MaterialTheme};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn light() -> MaterialTheme {
    MaterialTheme::baseline(false)
}

fn painted_any(harness: &Harness<'_>, text: &str) -> bool {
    harness
        .output()
        .shapes
        .iter()
        .any(|clipped| match &clipped.shape {
            PaintShape::Text(shape) => shape.galley.text() == text,
            _ => false,
        })
}

// ---------------------------------------------------------------------------
// MaterialNumberField
// ---------------------------------------------------------------------------

fn percent_field<'a>(value: &'a RefCell<f64>) -> Harness<'a> {
    support::harness_for(light(), egui::vec2(320.0, 120.0), move |ui| {
        let mut value = value.borrow_mut();
        ui.add(
            MaterialNumberField::new(&mut *value)
                .label("Mix")
                .range(0.0..=1.0)
                .step(0.01)
                .formatter(|v| format!("{:.0} %", v * 100.0))
                .parser(|t| {
                    t.trim_end_matches('%')
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .map(|p| p / 100.0)
                }),
        );
    })
}

#[test]
fn formatter_shows_the_value_and_parser_reads_it_back() -> TestResult {
    let value = RefCell::new(0.5);
    let mut harness = percent_field(&value);
    assert!(painted_any(&harness, "50 %"), "stored 0.5 is shown as 50 %");
    assert_eq!(
        harness.get_by_label("Mix").value().as_deref(),
        Some("50 %"),
        "the accessible value uses the formatter"
    );
    harness.get_by_label("Mix").focus();
    harness.run();
    harness.get_by_label("Mix").type_text("25 %");
    harness.key_press(Key::Enter);
    harness.run();
    assert!(
        (*value.borrow() - 0.25).abs() < 1e-9,
        "typed 25 % is stored as 0.25: {}",
        value.borrow()
    );
    Ok(())
}

#[test]
fn parser_rejection_keeps_the_value() -> TestResult {
    let value = RefCell::new(0.5);
    let mut harness = percent_field(&value);
    harness.get_by_label("Mix").focus();
    harness.run();
    harness.get_by_label("Mix").type_text("loud");
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(*value.borrow(), 0.5, "unparsable text is dropped");
    Ok(())
}

fn dragged_by(speed: Option<f64>, points: f32) -> f64 {
    let value = RefCell::new(10.0);
    let mut harness = support::harness_for(light(), egui::vec2(320.0, 120.0), |ui| {
        let mut value = value.borrow_mut();
        let mut field = MaterialNumberField::new(&mut *value)
            .label("Gain")
            .range(0.0..=100.0)
            .step(1.0)
            .compact(true);
        if let Some(speed) = speed {
            field = field.speed(speed);
        }
        ui.add(field);
    });
    let start = harness.get_by_label("Gain").rect().center();
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    harness.event(Event::PointerMoved(start));
    harness.event(button(start, true));
    let steps = points as i32;
    for i in 1..=steps {
        harness.event(Event::PointerMoved(start + egui::vec2(i as f32, 0.0)));
    }
    harness.event(button(start + egui::vec2(points, 0.0), false));
    harness.run();
    let after = *value.borrow();
    after - 10.0
}

#[test]
fn speed_scales_how_far_a_drag_moves_the_value() -> TestResult {
    let slow = dragged_by(None, 16.0);
    let fast = dragged_by(Some(1.0), 16.0);
    assert!(slow > 0.0, "the default drag moves the value: {slow}");
    assert!(
        fast > slow * 2.0,
        "speed 1 (one point per unit) moves well past the default 4 points per step: {fast} vs {slow}"
    );
    Ok(())
}

#[test]
fn width_defaults_narrower_below_density_zero_only() -> TestResult {
    let width_at = |density: i8| -> f32 {
        let theme = light().with_density(Density::new(density));
        let value = Cell::new(1.0_f64);
        let harness = support::harness_for(theme, egui::vec2(400.0, 200.0), |ui| {
            let mut v = value.get();
            ui.add(MaterialNumberField::new(&mut v).label("Width"));
            value.set(v);
        });
        harness.get_by_label("Width").rect().width()
    };
    assert_eq!(width_at(0), 120.0, "density 0 keeps the 120 point default");
    assert_eq!(
        width_at(-2),
        egui_material3::number_field::COMPACT_WIDTH,
        "a dense theme gets the compact default"
    );
    Ok(())
}

#[test]
fn explicit_width_wins_over_the_compact_default() -> TestResult {
    let mut v = 1.0_f64;
    let harness = support::harness_for(light(), egui::vec2(400.0, 200.0), |ui| {
        ui.add(
            MaterialNumberField::new(&mut v)
                .label("Width")
                .compact(true)
                .width(150.0),
        );
    });
    assert_eq!(harness.get_by_label("Width").rect().width(), 150.0, "width");
    Ok(())
}

// ---------------------------------------------------------------------------
// MaterialSelect::for_value
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
enum Blend {
    Add,
    Mix,
    Screen,
}

#[test]
fn typed_select_shows_the_label_of_the_bound_value() -> TestResult {
    for (name, theme) in support::themes() {
        let blend = Cell::new(Blend::Mix);
        let harness = support::harness_for(theme, egui::vec2(320.0, 300.0), |ui| {
            let mut v = blend.get();
            ui.add(
                MaterialSelect::for_value(&mut v)
                    .label("Blend")
                    .width(240.0)
                    .options([(Blend::Add, "Add"), (Blend::Mix, "Mix")]),
            );
            blend.set(v);
        });
        assert_eq!(
            harness.get_by_label("Blend").value().as_deref(),
            Some("Mix"),
            "{name}: the bound value's label is shown"
        );
    }
    Ok(())
}

#[test]
fn typed_select_picks_by_value_and_reports_changed() -> TestResult {
    let blend = Cell::new(Blend::Add);
    let changed = Cell::new(0_u32);
    let mut harness = support::harness_for(light(), egui::vec2(320.0, 400.0), |ui| {
        let mut v = blend.get();
        let response = ui.add(
            MaterialSelect::for_value(&mut v)
                .label("Blend")
                .width(240.0)
                .id_salt("blend")
                .option(Blend::Add, "Add")
                .option(Blend::Mix, "Mix")
                .option(Blend::Screen, "Screen"),
        );
        if response.changed() {
            changed.set(changed.get() + 1);
        }
        blend.set(v);
    });
    harness.get_by_label("Blend").focus();
    harness.run();
    harness.key_press(Key::ArrowDown);
    harness.run();
    harness.key_press(Key::ArrowDown);
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_ne!(
        blend.get(),
        Blend::Add,
        "the value changed: {:?}",
        blend.get()
    );
    assert!(changed.get() >= 1, "changed() was reported");
    let count = changed.get();
    harness.run();
    assert_eq!(changed.get(), count, "changed() fires once per pick");
    Ok(())
}

#[test]
fn typed_select_with_unknown_value_leaves_it_alone() -> TestResult {
    let mut v = Blend::Screen;
    let harness = support::harness_for(light(), egui::vec2(320.0, 200.0), |ui| {
        ui.add(
            MaterialSelect::for_value(&mut v)
                .label("Blend")
                .placeholder("Pick one")
                .option(Blend::Add, "Add"),
        );
    });
    drop(harness);
    assert_eq!(v, Blend::Screen, "the value is untouched");
    Ok(())
}

// ---------------------------------------------------------------------------
// MaterialInput::edit_id
// ---------------------------------------------------------------------------

#[test]
fn edit_id_is_the_text_edit_id_the_app_can_focus() -> TestResult {
    let id = Id::unique("search_box");
    let mut text = String::new();
    let mut harness = support::harness_for(light(), egui::vec2(320.0, 120.0), |ui| {
        ui.add(
            MaterialInput::outlined(&mut text)
                .label("Search")
                .edit_id(id),
        );
    });
    assert!(
        !harness.ctx.memory(|m| m.has_focus(id)),
        "not focused to begin with"
    );
    harness.ctx.memory_mut(|m| m.request_focus(id));
    harness.run();
    assert!(
        harness.ctx.memory(|m| m.has_focus(id)),
        "request_focus on the edit id focuses the field"
    );
    assert!(
        harness.get_by_label("Search").is_focused(),
        "and it is the labelled text edit that has focus"
    );
    Ok(())
}

#[test]
fn salt_edit_id_matches_the_getter() -> TestResult {
    let seen = Cell::new(Id::NULL);
    let mut text = String::new();
    let mut harness = support::harness_for(light(), egui::vec2(320.0, 120.0), |ui| {
        seen.set(MaterialInput::edit_id_for_salt(ui, "find"));
        ui.add(
            MaterialInput::outlined(&mut text)
                .label("Find")
                .id_salt("find"),
        );
    });
    let id = seen.get();
    harness.ctx.memory_mut(|m| m.request_focus(id));
    harness.run();
    assert!(
        harness.ctx.memory(|m| m.has_focus(id)),
        "the getter's id focuses the salted field"
    );
    Ok(())
}
