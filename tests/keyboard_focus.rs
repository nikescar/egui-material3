// ============================================================================
// Module:       keyboard_focus (integration test)
// Description:  Keyboard focus into and out of menus, dialogs and sheets,
//               search suggestions, and one Tab stop per composite widget.
//
// Dependencies: egui, egui_kittest, egui_material3
// ============================================================================

//! Keyboard focus, driven from the keyboard as a user would.
//!
//! - Menus (item and custom content, with submenus) and context menus
//!   opened from the keyboard put focus on their first item; every way of
//!   closing them gives focus back to the opener, and Tab closes them and
//!   moves on to the control after the opener (WAI-ARIA menu pattern).
//! - Dialogs and sheets opened from the keyboard focus their first control
//!   and give focus back when they close.
//! - Search suggestions are reached with the arrow keys, not Tab.
//! - Each composite widget (tabs, navigation bar and rail, segmented
//!   buttons, radio groups, chip sets, lists, carousels, the date picker's
//!   grids, layout grids) is one Tab stop; the arrows move inside it.

mod support;

use std::cell::Cell;

use egui::{Key, Modifiers, Pos2, Rect, Vec2};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use egui_material3::{menu_item, FocusState, MaterialMenu, MaterialTheme};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn size() -> Vec2 {
    Vec2::new(700.0, 700.0)
}

fn harness<'a>(app: impl FnMut(&mut egui::Ui) + 'a) -> Harness<'a> {
    // The light theme of the default theme file (focus does not depend on
    // the colours).
    let theme = support::themes()
        .into_iter()
        .next()
        .map_or_else(|| MaterialTheme::baseline(false), |(_, theme)| theme);
    support::harness_for(theme, size(), app)
}

/// Whether the widget labelled `label` has keyboard focus.
fn focused(harness: &Harness<'_>, label: &str) -> bool {
    harness
        .query_by_label(label)
        .is_some_and(|node| node.is_focused())
}

/// Presses `key` and lets the frames settle.
fn press(harness: &mut Harness<'_>, key: Key) {
    harness.key_press(key);
    harness.run();
}

/// Presses Shift+`key` and lets the frames settle.
fn press_shift(harness: &mut Harness<'_>, key: Key) {
    harness.key_press_modifiers(Modifiers::SHIFT, key);
    harness.run();
}

/// Clicks far from everything, at the bottom-right corner.
fn click_outside(harness: &mut Harness<'_>) {
    let far = Pos2::new(690.0, 690.0);
    harness.event(egui::Event::PointerMoved(far));
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: far,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    harness.run();
}

// ---------------------------------------------------------------------------
// Menus.

/// "Before", "Open" (toggles an item menu of "Cut", "Copy", "Paste") and
/// "After" buttons in a row.
fn item_menu_app<'a>(open: &'a Cell<bool>, picked: &'a Cell<Option<usize>>) -> Harness<'a> {
    harness(move |ui| {
        let mut anchor = Rect::NOTHING;
        ui.horizontal(|ui| {
            let _before = ui.button("Before");
            let opener = ui.button("Open");
            if opener.clicked() {
                open.set(!open.get());
            }
            anchor = opener.rect;
            let _after = ui.button("After");
        });
        let mut o = open.get();
        let shown = MaterialMenu::new(egui::Id::unique("item_menu"), &mut o)
            .anchor_rect(anchor)
            .item(menu_item("Cut"))
            .item(menu_item("Copy"))
            .item(menu_item("Paste"))
            .show(ui.ctx());
        if let Some(index) = shown.activated {
            picked.set(Some(index));
        }
        open.set(o);
    })
}

/// Focuses "Open" and presses Enter, opening the menu from the keyboard.
fn open_with_enter(harness: &mut Harness<'_>, open: &Cell<bool>) {
    harness.get_by_label("Open").focus();
    harness.run();
    press(harness, Key::Enter);
    assert!(open.get(), "Enter on the opener opens the menu");
}

#[test]
fn an_item_menu_opened_from_the_keyboard_starts_on_its_first_item() -> TestResult {
    let open = Cell::new(false);
    let picked = Cell::new(None);
    let mut harness = item_menu_app(&open, &picked);
    open_with_enter(&mut harness, &open);
    assert!(focused(&harness, "Cut"), "focus is on the first item");
    press(&mut harness, Key::ArrowDown);
    assert!(
        focused(&harness, "Copy"),
        "Down moves focus to the next item"
    );
    press(&mut harness, Key::Enter);
    assert_eq!(picked.get(), Some(1), "Enter picks the focused item");
    assert!(!open.get(), "picking an item closes the menu");
    assert!(focused(&harness, "Open"), "an item pick gives focus back");
    Ok(())
}

#[test]
fn an_item_menu_opened_with_the_pointer_highlights_nothing() -> TestResult {
    let open = Cell::new(false);
    let picked = Cell::new(None);
    let mut harness = item_menu_app(&open, &picked);
    harness.get_by_label("Open").click();
    harness.run();
    assert!(open.get(), "a click opens the menu");
    for item in ["Cut", "Copy", "Paste"] {
        assert!(!focused(&harness, item), "{item} is not focused");
    }
    Ok(())
}

#[test]
fn every_way_of_closing_an_item_menu_returns_focus_to_the_opener() -> TestResult {
    let open = Cell::new(false);
    let picked = Cell::new(None);
    let mut harness = item_menu_app(&open, &picked);

    open_with_enter(&mut harness, &open);
    press(&mut harness, Key::Escape);
    assert!(!open.get(), "Escape closes the menu");
    assert!(focused(&harness, "Open"), "Escape gives focus back");

    press(&mut harness, Key::Enter);
    assert!(focused(&harness, "Cut"), "reopened on its first item");
    click_outside(&mut harness);
    assert!(!open.get(), "an outside click closes the menu");
    assert!(
        focused(&harness, "Open"),
        "an outside click gives focus back"
    );

    press(&mut harness, Key::Enter);
    press(&mut harness, Key::Tab);
    assert!(!open.get(), "Tab closes the menu");
    assert!(
        focused(&harness, "After"),
        "Tab moves on to the control after the opener"
    );

    harness.get_by_label("Open").focus();
    harness.run();
    press(&mut harness, Key::Enter);
    press_shift(&mut harness, Key::Tab);
    assert!(!open.get(), "Shift+Tab closes the menu");
    assert!(
        focused(&harness, "Before"),
        "Shift+Tab moves to the control before the opener"
    );
    Ok(())
}

#[test]
fn tab_in_an_item_submenu_closes_the_whole_menu() -> TestResult {
    let open = Cell::new(false);
    let mut harness = harness(|ui| {
        let mut anchor = Rect::NOTHING;
        ui.horizontal(|ui| {
            let opener = ui.button("Open");
            if opener.clicked() {
                open.set(true);
            }
            anchor = opener.rect;
            let _after = ui.button("After");
        });
        let mut o = open.get();
        MaterialMenu::new(egui::Id::unique("sub_menu"), &mut o)
            .anchor_rect(anchor)
            .item(menu_item("Share").submenu([menu_item("Email"), menu_item("Fax")]))
            .item(menu_item("Delete"))
            .show(ui.ctx());
        open.set(o);
    });
    open_with_enter(&mut harness, &open);
    press(&mut harness, Key::ArrowRight);
    assert!(
        focused(&harness, "Email"),
        "Right opens the submenu on its first item"
    );
    press(&mut harness, Key::Tab);
    assert!(!open.get(), "Tab in a submenu closes the whole menu");
    assert!(
        harness.query_by_label("Email").is_none(),
        "no submenu is left"
    );
    assert!(focused(&harness, "After"), "focus moves on from the opener");
    Ok(())
}

/// "Open" toggles a custom-content menu holding "Zoom in", a "More"
/// submenu (holding "Reset") and "Zoom out"; "After" follows "Open".
fn custom_menu_app(open: &Cell<bool>, focus: FocusState) -> Harness<'_> {
    harness(move |ui| {
        let mut anchor = Rect::NOTHING;
        ui.horizontal(|ui| {
            let opener = ui.button("Open");
            if opener.clicked() {
                open.set(!open.get());
            }
            anchor = opener.rect;
            let _after = ui.button("After");
        });
        let mut o = open.get();
        MaterialMenu::new(egui::Id::unique("custom_menu"), &mut o)
            .anchor_rect(anchor)
            .default_focus(focus)
            .show_with(ui.ctx(), |ui| {
                let _zoom_in = ui.button("Zoom in");
                MaterialMenu::submenu(ui, "More", |ui| {
                    let _reset = ui.button("Reset");
                });
                let _zoom_out = ui.button("Zoom out");
            });
        open.set(o);
    })
}

#[test]
fn custom_content_opened_from_the_keyboard_focuses_its_first_widget() -> TestResult {
    let open = Cell::new(false);
    let mut harness = custom_menu_app(&open, FocusState::None);
    open_with_enter(&mut harness, &open);
    assert!(focused(&harness, "Zoom in"), "focus is on the first widget");

    press(&mut harness, Key::Escape);
    assert!(!open.get(), "Escape closes the menu");
    assert!(focused(&harness, "Open"), "Escape gives focus back");

    press(&mut harness, Key::Enter);
    assert!(focused(&harness, "Zoom in"), "reopened on its first widget");
    press(&mut harness, Key::Enter);
    assert!(!open.get(), "activating a content widget closes the menu");
    assert!(focused(&harness, "Open"), "a pick gives focus back");

    press(&mut harness, Key::Enter);
    click_outside(&mut harness);
    assert!(!open.get(), "an outside click closes the menu");
    assert!(
        focused(&harness, "Open"),
        "an outside click gives focus back"
    );

    press(&mut harness, Key::Enter);
    press(&mut harness, Key::Tab);
    assert!(
        !open.get(),
        "Tab closes the menu instead of stepping through it"
    );
    assert!(focused(&harness, "After"), "Tab moves on from the opener");
    Ok(())
}

#[test]
fn tab_in_a_custom_submenu_closes_the_whole_menu() -> TestResult {
    let open = Cell::new(false);
    let mut harness = custom_menu_app(&open, FocusState::None);
    open_with_enter(&mut harness, &open);
    harness.get_by_label("More").focus();
    harness.run();
    press(&mut harness, Key::ArrowRight);
    assert!(
        focused(&harness, "Reset"),
        "Right opens the submenu on its first widget"
    );
    press(&mut harness, Key::Tab);
    assert!(!open.get(), "Tab in a submenu closes the whole menu");
    assert!(focused(&harness, "After"), "focus moves on from the opener");
    Ok(())
}

#[test]
fn custom_content_honours_first_item_default_focus() -> TestResult {
    let open = Cell::new(false);
    let mut harness = custom_menu_app(&open, FocusState::FirstItem);
    harness.get_by_label("Open").click();
    harness.run();
    assert!(open.get(), "a click opens the menu");
    assert!(
        focused(&harness, "Zoom in"),
        "FirstItem focuses the first widget of pointer-opened content too"
    );

    let open = Cell::new(false);
    let mut harness = custom_menu_app(&open, FocusState::None);
    harness.get_by_label("Open").click();
    harness.run();
    assert!(
        !focused(&harness, "Zoom in"),
        "without it, pointer-opened content takes no focus"
    );
    Ok(())
}

/// A "Target" button with a context menu of "Inspect" and "Copy", and a
/// "Show menu" flag that opens it with `open_context_for`.
fn context_menu_app(show: &Cell<bool>) -> Harness<'_> {
    harness(move |ui| {
        let id = egui::Id::unique("target_menu");
        ui.add_space(100.0);
        let target = ui.button("Target");
        let _after = ui.button("After");
        if show.replace(false) {
            MaterialMenu::open_context_for(&target, id);
        }
        MaterialMenu::context(id)
            .item(menu_item("Inspect"))
            .item(menu_item("Copy"))
            .show_context(&target);
    })
}

#[test]
fn the_menu_key_and_shift_f10_open_a_context_menu_on_its_first_item() -> TestResult {
    let show = Cell::new(false);
    let mut harness = context_menu_app(&show);
    for open_it in [
        (|h: &mut Harness<'_>| press(h, Key::Menu)) as fn(&mut Harness<'_>),
        |h: &mut Harness<'_>| press_shift(h, Key::F10),
    ] {
        harness.get_by_label("Target").focus();
        harness.run();
        open_it(&mut harness);
        assert!(
            focused(&harness, "Inspect"),
            "the menu opens on its first item"
        );
        let target = harness.get_by_label("Target").rect();
        let menu = harness.get_by_role(egui::accesskit::Role::Menu).rect();
        assert!(
            (menu.min.x - target.min.x).abs() < 1.0 && (menu.min.y - target.max.y).abs() < 1.0,
            "it opens at the widget's bottom-left corner: {menu:?} vs {target:?}"
        );
        press(&mut harness, Key::Escape);
        assert!(
            harness.query_by_label("Inspect").is_none(),
            "Escape closes it"
        );
        assert!(focused(&harness, "Target"), "focus is back on the widget");
    }
    Ok(())
}

#[test]
fn apps_can_open_and_close_a_context_menu_programmatically() -> TestResult {
    let show = Cell::new(false);
    let mut harness = context_menu_app(&show);
    let id = egui::Id::unique("target_menu");
    harness.get_by_label("Target").focus();
    harness.run();
    show.set(true);
    harness.run();
    assert!(
        MaterialMenu::is_context_open(&harness.ctx, id),
        "open_context_for opens the menu"
    );
    assert!(
        focused(&harness, "Inspect"),
        "opened for a focused widget, it takes focus"
    );
    press(&mut harness, Key::Tab);
    assert!(
        !MaterialMenu::is_context_open(&harness.ctx, id),
        "Tab closes it"
    );
    assert!(focused(&harness, "After"), "Tab moves on from the widget");

    MaterialMenu::open_context_at(&harness.ctx, id, Pos2::new(300.0, 300.0));
    harness.run();
    let menu = harness.get_by_role(egui::accesskit::Role::Menu).rect();
    assert!(
        (menu.min - Pos2::new(300.0, 300.0)).length() < 1.0,
        "open_context_at opens it at the given point: {menu:?}"
    );
    MaterialMenu::close_context(&harness.ctx, id);
    harness.run();
    assert!(
        harness.query_by_label("Inspect").is_none(),
        "close_context closes it"
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Dialogs and sheets.

/// Which modal surface a test opens.
#[derive(Clone, Copy, Debug)]
enum Modal {
    Dialog,
    FullScreen,
    BottomSheet,
    SideSheet,
}

/// "Open" opens `modal`, whose content is a "First" and a "Second" button
/// ("First" closes it); "After" follows "Open".
fn modal_app(open: &Cell<bool>, modal: Modal) -> Harness<'_> {
    harness(move |ui| {
        ui.horizontal(|ui| {
            if ui.button("Open").clicked() {
                open.set(true);
            }
            let _after = ui.button("After");
        });
        let mut o = open.get();
        let content = |ui: &mut egui::Ui, open: &mut bool| {
            if ui.button("First").clicked() {
                *open = false;
            }
            let _second = ui.button("Second");
        };
        let id = egui::Id::unique(("modal", format!("{modal:?}")));
        match modal {
            Modal::Dialog => {
                let _shown = egui_material3::MaterialDialog::new(id, "Title", &mut o)
                    .quick(true)
                    .content(content)
                    .text_action("Cancel", || {})
                    .show(ui.ctx());
            }
            Modal::FullScreen => {
                let _shown = egui_material3::FullScreenDialog::new(id, "Title", &mut o)
                    .show(ui.ctx(), content);
            }
            Modal::BottomSheet => {
                let _shown = egui_material3::BottomSheet::modal(id, &mut o).show(ui.ctx(), content);
            }
            Modal::SideSheet => {
                let _shown = egui_material3::SideSheet::modal(id, &mut o).show(ui.ctx(), content);
            }
        }
        open.set(o);
    })
}

#[test]
fn modals_opened_from_the_keyboard_focus_their_first_control_and_give_focus_back() -> TestResult {
    for modal in [
        Modal::Dialog,
        Modal::FullScreen,
        Modal::BottomSheet,
        Modal::SideSheet,
    ] {
        let open = Cell::new(false);
        let mut harness = modal_app(&open, modal);
        harness.get_by_label("Open").focus();
        harness.run();
        press(&mut harness, Key::Enter);
        assert!(open.get(), "{modal:?}: Enter opens it");
        let inside = ["First", "Close", "Cancel", "Drag handle"]
            .into_iter()
            .any(|label| focused(&harness, label));
        assert!(inside, "{modal:?}: focus moves to its first control");
        press(&mut harness, Key::Escape);
        assert!(!open.get(), "{modal:?}: Escape closes it");
        assert!(focused(&harness, "Open"), "{modal:?}: focus is given back");
    }
    Ok(())
}

#[test]
fn modals_opened_with_the_pointer_focus_nothing() -> TestResult {
    let open = Cell::new(false);
    let mut harness = modal_app(&open, Modal::BottomSheet);
    harness.get_by_label("Open").click();
    harness.run();
    assert!(open.get(), "a click opens the sheet");
    assert!(
        harness.ctx.memory(|m| m.focused()).is_none(),
        "a pointer-opened modal leaves focus alone"
    );
    Ok(())
}

#[test]
fn picker_dialogs_take_focus_from_the_keyboard_and_give_it_back() -> TestResult {
    use egui_material3::date_picker::{self, Date, DatePicker, DatePickerDialog};
    use egui_material3::time_picker::{self, Time, TimePickerDialog};

    for time in [false, true] {
        let open = Cell::new(false);
        let mut date: Option<Date> = None;
        let mut clock = Time::default();
        let mut harness = harness(|ui| {
            if ui.button("Open").clicked() {
                open.set(true);
            }
            if !open.get() {
                return;
            }
            let done = if time {
                !matches!(
                    TimePickerDialog::new(&mut clock).show(ui.ctx()),
                    time_picker::DialogAction::Open
                )
            } else {
                !matches!(
                    DatePickerDialog::new(DatePicker::single(&mut date).id_salt("due"))
                        .show(ui.ctx()),
                    date_picker::DialogAction::Open
                )
            };
            if done {
                open.set(false);
            }
        });
        harness.get_by_label("Open").focus();
        harness.run();
        press(&mut harness, Key::Enter);
        assert!(open.get(), "Enter opens the picker");
        let focus = harness.ctx.memory(|m| m.focused());
        assert!(
            focus.is_some() && !focused(&harness, "Open"),
            "time={time}: focus moves into the dialog"
        );
        press(&mut harness, Key::Escape);
        assert!(!open.get(), "time={time}: Escape dismisses it");
        assert!(
            focused(&harness, "Open"),
            "time={time}: focus is given back"
        );
    }
    Ok(())
}
