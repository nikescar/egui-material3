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
//!   grids, layout grids, toolbars, tree views, image lists, data tables,
//!   the time picker's selectors) is one Tab stop; the arrows move inside
//!   it. A FAB menu opened from the keyboard works as a menu.

mod support;

use std::cell::Cell;

use egui::{Key, Modifiers, Pos2, Rect, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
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

// ---------------------------------------------------------------------------
// One Tab stop per composite widget.

/// The label of the node with keyboard focus.
fn focused_label(harness: &Harness<'_>) -> Option<String> {
    harness
        .query(egui_kittest::kittest::by().predicate(|n| n.is_focused()))
        .and_then(|n| n.accesskit_node().label())
}

/// A harness with a "Before" button, `composite` and an "After" button,
/// stacked.
fn composite_app<'a>(mut composite: impl FnMut(&mut egui::Ui) + 'a) -> Harness<'a> {
    harness(move |ui| {
        let _before = ui.button("Before");
        composite(ui);
        let _after = ui.button("After");
    })
}

/// Every widget Tab stops on between "Before" and "After", in order.
fn tab_stops(harness: &mut Harness<'_>) -> Vec<String> {
    harness.get_by_label("Before").focus();
    harness.run();
    let mut stops = Vec::new();
    for _ in 0..60 {
        press(harness, Key::Tab);
        match focused_label(harness) {
            Some(label) if label == "After" => break,
            Some(label) => stops.push(label),
            None => stops.push(String::new()),
        }
    }
    stops
}

/// Focuses the `position`th Tab stop after "Before".
fn tab_to(harness: &mut Harness<'_>, position: usize) {
    harness.get_by_label("Before").focus();
    harness.run();
    for _ in 0..=position {
        press(harness, Key::Tab);
    }
}

/// Asserts that of `items`, Tab stops on `entry` alone, and that `arrow`
/// then moves focus to `arrow_target`.
fn assert_one_stop(
    name: &str,
    harness: &mut Harness<'_>,
    items: &[&str],
    entry: &str,
    (arrow, arrow_target): (Key, &str),
) {
    let stops = tab_stops(harness);
    let inside: Vec<&String> = stops
        .iter()
        .filter(|s| items.contains(&s.as_str()))
        .collect();
    assert_eq!(
        inside,
        vec![entry],
        "{name}: Tab stops once, on {entry}: {stops:?}"
    );
    let position = stops.iter().position(|s| s == entry).unwrap_or(0);
    tab_to(harness, position);
    assert!(focused(harness, entry), "{name}: back on {entry}");
    press(harness, arrow);
    assert!(
        focused(harness, arrow_target),
        "{name}: {arrow:?} moves to {arrow_target}"
    );
}

#[test]
fn tabs_navigation_bar_and_rail_are_one_tab_stop() -> TestResult {
    use egui_material3::{MaterialTabs, NavigationBar, NavigationItem, NavigationRail};
    let items = ["Home", "Mail", "Settings"];
    let navigation_items = || items.map(|label| NavigationItem::new("home", label));

    let mut tabs = composite_app(|ui| {
        let mut selected = 1;
        ui.add(
            MaterialTabs::primary(&mut selected)
                .tab("Home")
                .tab("Mail")
                .tab("Settings"),
        );
    });
    assert_one_stop(
        "tabs",
        &mut tabs,
        &items,
        "Mail",
        (Key::ArrowRight, "Settings"),
    );

    let mut bar = composite_app(|ui| {
        let mut selected = 2;
        let mut bar = NavigationBar::new(&mut selected);
        for item in navigation_items() {
            bar = bar.item(item);
        }
        ui.add(bar);
    });
    assert_one_stop(
        "bar",
        &mut bar,
        &items,
        "Settings",
        (Key::ArrowRight, "Home"),
    );

    let mut rail = composite_app(|ui| {
        let mut selected = 0;
        let mut rail = NavigationRail::new(&mut selected);
        for item in navigation_items() {
            rail = rail.item(item);
        }
        ui.add(rail);
    });
    assert_one_stop("rail", &mut rail, &items, "Home", (Key::ArrowDown, "Mail"));
    Ok(())
}

#[test]
fn chip_sets_are_one_tab_stop() -> TestResult {
    let mut set = composite_app(|ui| {
        let mut on = [false, true, false];
        egui_material3::chip_set(ui, |ui| {
            for (label, on) in ["Rust", "egui", "Material"].into_iter().zip(&mut on) {
                ui.add(egui_material3::filter_chip(label, on));
            }
            ui.add(egui_material3::input_chip("Tag").removable(true));
        });
    });
    assert_one_stop(
        "chip set",
        &mut set,
        &["Rust", "egui", "Material", "Tag", "Remove Tag"],
        "Rust",
        (Key::ArrowRight, "egui"),
    );
    Ok(())
}

#[test]
fn lists_and_virtual_lists_are_one_tab_stop() -> TestResult {
    use egui_material3::{ListItem, MaterialList};
    let labels = ["Alpha", "Beta", "Gamma"];
    let mut list = composite_app(|ui| {
        let mut list = MaterialList::new().id(egui::Id::unique("list"));
        for label in labels {
            list = list.item(ListItem::new(label));
        }
        ui.add(list);
    });
    assert_one_stop(
        "list",
        &mut list,
        &labels,
        "Alpha",
        (Key::ArrowDown, "Beta"),
    );

    let rows: Vec<String> = (0..50).map(|i| format!("Row {i}")).collect();
    let row_labels: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut virtual_list = composite_app(|ui| {
        egui::ScrollArea::vertical()
            .id_salt("rows")
            .max_height(200.0)
            .show_viewport(ui, |ui, viewport| {
                let _shown = MaterialList::new()
                    .id(egui::Id::unique("virtual"))
                    .show_rows(ui, viewport, 50, 40.0, |index| {
                        ListItem::new(format!("Row {index}"))
                    });
            });
    });
    assert_one_stop(
        "virtual list",
        &mut virtual_list,
        &row_labels,
        "Row 0",
        (Key::ArrowDown, "Row 1"),
    );
    Ok(())
}

#[test]
fn layout_grid_rows_are_one_tab_stop() -> TestResult {
    use egui_material3::MaterialLayoutGrid;
    let tiles: Vec<String> = (0..20)
        .flat_map(|row| (0..3).map(move |column| format!("Tile {row}.{column}")))
        .collect();
    let tile_labels: Vec<&str> = tiles.iter().map(String::as_str).collect();
    let mut grid = composite_app(|ui| {
        egui::ScrollArea::vertical()
            .id_salt("grid")
            .max_height(300.0)
            .show_viewport(ui, |ui, viewport| {
                let _shown = MaterialLayoutGrid::new()
                    .id(egui::Id::unique("grid"))
                    .columns(3)
                    .tile_sense(egui::Sense::click())
                    .show_rows(ui, viewport, 20, 80.0, |row, index| {
                        for column in 0..3 {
                            let _tile =
                                row.labeled_cell(1, &format!("Tile {index}.{column}"), |_| ());
                        }
                    });
            });
    });
    assert_one_stop(
        "grid",
        &mut grid,
        &tile_labels,
        "Tile 0.0",
        (Key::ArrowDown, "Tile 1.0"),
    );
    Ok(())
}

#[test]
fn carousels_are_one_tab_stop() -> TestResult {
    let labels: Vec<String> = (0..6).map(|i| format!("Photo {i}")).collect();
    let item_labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let offset = Cell::new(0.0);
    let mut carousel = composite_app(|ui| {
        let mut value = offset.get();
        let mut c = egui_material3::MaterialCarousel::new(&mut value).label("Photos");
        for i in 0..6 {
            c = c.item_text(format!("Photo {i}"));
        }
        let _shown = c.show(ui);
        offset.set(value);
    });
    assert_one_stop(
        "carousel",
        &mut carousel,
        &item_labels,
        "Photo 0",
        (Key::ArrowRight, "Photo 1"),
    );
    Ok(())
}

#[test]
fn the_date_grid_and_year_list_are_one_tab_stop() -> TestResult {
    use egui_material3::date_picker::{Date, DatePicker};
    let today = Date::new(2024, 3, 15).ok_or("a date")?;
    let mut picker = composite_app(|ui| {
        let mut value = None;
        ui.add(DatePicker::single(&mut value).id_salt("grid").today(today));
    });
    let stops = tab_stops(&mut picker);
    let is_day = |s: &&String| s.contains(", March ") && s.contains(", 2024");
    let days: Vec<&String> = stops.iter().filter(is_day).collect();
    assert_eq!(
        days,
        vec!["Friday, March 15, 2024, Today"],
        "the day grid is one Tab stop, on today: {stops:?}"
    );

    // The year list: open it, then Tab finds one year.
    let toggle = stops
        .iter()
        .position(|s| s.contains("Switch to selecting a year"))
        .ok_or("the year toggle is a Tab stop")?;
    tab_to(&mut picker, toggle);
    press(&mut picker, Key::Enter);
    let stops = tab_stops(&mut picker);
    let years: Vec<&String> = stops
        .iter()
        .filter(|s| s.len() == 4 && s.chars().all(|c| c.is_ascii_digit()))
        .collect();
    assert_eq!(
        years,
        vec!["2024"],
        "the year list is one Tab stop: {stops:?}"
    );
    let position = stops.iter().position(|s| s == "2024").unwrap_or(0);
    tab_to(&mut picker, position);
    press(&mut picker, Key::ArrowRight);
    assert!(focused(&picker, "2025"), "Right moves to the next year");
    press(&mut picker, Key::ArrowUp);
    assert!(
        focused(&picker, "2022"),
        "Up moves a row (three years) back"
    );
    Ok(())
}

#[test]
fn the_time_pickers_period_selector_is_one_tab_stop() -> TestResult {
    use egui_material3::time_picker::{Time, TimePicker};
    let time = Cell::new(Time::new(9, 15).ok_or("a time")?);
    let mut picker = composite_app(|ui| {
        let mut t = time.get();
        ui.add(TimePicker::new(&mut t).id_salt("period"));
        time.set(t);
    });
    let stops = tab_stops(&mut picker);
    let periods: Vec<&String> = stops.iter().filter(|s| *s == "AM" || *s == "PM").collect();
    assert_eq!(
        periods,
        vec!["AM"],
        "one stop, on the selected period: {stops:?}"
    );
    let position = stops.iter().position(|s| s == "AM").unwrap_or(0);
    tab_to(&mut picker, position);
    press(&mut picker, Key::ArrowDown);
    assert!(focused(&picker, "PM"), "the arrows move to PM");
    assert!(time.get().is_pm(), "and pick it, as in a radio group");
    Ok(())
}

#[test]
fn the_time_pickers_hour_and_minute_selectors_are_one_tab_stop() -> TestResult {
    use egui_material3::time_picker::{Time, TimeInput, TimePicker};
    let time = Cell::new(Time::new(9, 15).ok_or("a time")?);
    let mut picker = composite_app(|ui| {
        let mut t = time.get();
        ui.add(TimePicker::new(&mut t).id_salt("selectors"));
        time.set(t);
    });
    let stops = tab_stops(&mut picker);
    let selectors: Vec<&String> = stops
        .iter()
        .filter(|s| s.starts_with("Hour ") || s.starts_with("Minute "))
        .collect();
    assert_eq!(
        selectors,
        vec!["Hour 09"],
        "one stop, on the selected hour: {stops:?}"
    );
    let position = stops.iter().position(|s| s == "Hour 09").unwrap_or(0);
    tab_to(&mut picker, position);
    press(&mut picker, Key::ArrowRight);
    assert!(focused(&picker, "Minute 15"), "Right moves to the minute");
    let stops = tab_stops(&mut picker);
    assert!(
        stops.iter().any(|s| s == "Minute 15") && !stops.iter().any(|s| s == "Hour 09"),
        "the minute, now selected, is the stop: {stops:?}"
    );

    // The input fields are text fields, whose arrows move the caret: two
    // stops.
    let mut input = composite_app(|ui| {
        let mut t = time.get();
        ui.add(TimeInput::new(&mut t).id_salt("fields"));
        time.set(t);
    });
    let stops = tab_stops(&mut input);
    let fields: Vec<&String> = stops
        .iter()
        .filter(|s| *s == "Hour" || *s == "Minute")
        .collect();
    assert_eq!(
        fields,
        vec!["Hour", "Minute"],
        "the hour and minute fields are each a stop: {stops:?}"
    );
    Ok(())
}

#[test]
fn toolbars_are_one_tab_stop() -> TestResult {
    use egui_material3::{floating_toolbar, toolbar, MaterialButton};
    let mut docked = composite_app(|ui| {
        ui.add(
            toolbar()
                .item(MaterialButton::text("Home"))
                .item(MaterialButton::text("Profile"))
                .spacer()
                .item(MaterialButton::text("Settings")),
        );
    });
    assert_one_stop(
        "docked toolbar",
        &mut docked,
        &["Home", "Profile", "Settings"],
        "Home",
        (Key::ArrowRight, "Profile"),
    );
    press(&mut docked, Key::ArrowRight);
    assert!(
        focused(&docked, "Settings"),
        "Right reaches the end-aligned item"
    );
    press(&mut docked, Key::Tab);
    assert!(focused(&docked, "After"), "Tab leaves the toolbar");
    press_shift(&mut docked, Key::Tab);
    assert!(
        focused(&docked, "Settings"),
        "Shift+Tab comes back to the item that last had focus"
    );

    let mut floating = composite_app(|ui| {
        ui.add(
            floating_toolbar()
                .action("home", "Home", || {})
                .action("search", "Search", || {})
                .action("share", "Share", || {})
                .fab("add", "Add", || {}),
        );
    });
    let stops = tab_stops(&mut floating);
    assert!(
        stops.iter().any(|s| s == "Add"),
        "the FAB is a stop of its own: {stops:?}"
    );
    assert_one_stop(
        "floating toolbar",
        &mut floating,
        &["Home", "Search", "Share"],
        "Home",
        (Key::ArrowRight, "Search"),
    );
    Ok(())
}

#[test]
fn tree_views_are_one_tab_stop() -> TestResult {
    use egui_material3::{MaterialTreeView, TreeViewItem, TreeViewState};
    let items = vec![
        TreeViewItem::new("root", "Root")
            .child(TreeViewItem::new("a", "Child A"))
            .child(TreeViewItem::new("b", "Child B")),
        TreeViewItem::new("other", "Other"),
    ];
    let mut state = TreeViewState::new();
    state.set_expanded("root", true);
    let mut tree = composite_app(move |ui| {
        ui.add(MaterialTreeView::new(&items, &mut state).id_salt("tree"));
    });
    let labels = ["Root", "Child A", "Child B", "Other"];
    assert_one_stop(
        "tree",
        &mut tree,
        &labels,
        "Root",
        (Key::ArrowDown, "Child A"),
    );
    press(&mut tree, Key::ArrowLeft);
    assert!(focused(&tree, "Root"), "Left on a child goes to its parent");
    press(&mut tree, Key::ArrowLeft);
    assert!(
        tree.query_by_label("Child A").is_none(),
        "Left on an expanded row collapses it"
    );
    press(&mut tree, Key::ArrowRight);
    assert!(
        tree.query_by_label("Child A").is_some(),
        "Right expands it again"
    );
    press(&mut tree, Key::ArrowRight);
    assert!(
        focused(&tree, "Child A"),
        "Right on an expanded row enters it"
    );
    press(&mut tree, Key::End);
    assert!(focused(&tree, "Other"), "End goes to the last row");
    press(&mut tree, Key::Home);
    assert!(focused(&tree, "Root"), "Home goes to the first row");
    Ok(())
}

#[test]
fn image_lists_are_one_tab_stop() -> TestResult {
    use egui_material3::MaterialImageList;
    let labels: Vec<String> = (0..6).map(|i| format!("Photo {i}")).collect();
    let item_labels: Vec<&str> = labels.iter().map(String::as_str).collect();
    let mut list = composite_app(|ui| {
        let mut list = MaterialImageList::standard().columns(3).id_salt("photos");
        for i in 0..6 {
            list = list.item(format!("Photo {i}"), "missing.png");
        }
        ui.add(list);
    });
    assert_one_stop(
        "image list",
        &mut list,
        &item_labels,
        "Photo 0",
        (Key::ArrowRight, "Photo 1"),
    );
    press(&mut list, Key::ArrowDown);
    assert!(focused(&list, "Photo 4"), "Down moves a row (three tiles)");
    press(&mut list, Key::ArrowDown);
    assert!(focused(&list, "Photo 4"), "Down stops at the last row");
    press(&mut list, Key::Home);
    assert!(focused(&list, "Photo 0"), "Home goes to the first tile");
    press(&mut list, Key::End);
    assert!(focused(&list, "Photo 5"), "End goes to the last tile");
    Ok(())
}

#[test]
fn data_tables_are_one_tab_stop() -> TestResult {
    use egui_material3::MaterialDataTable;
    let selected = std::cell::RefCell::new(Vec::new());
    let mut table = composite_app(|ui| {
        let mut table = MaterialDataTable::new()
            .id(egui::Id::unique("people"))
            .allow_selection(true)
            .sortable_column("Name", 160.0, false)
            .column("Age", 80.0, true);
        for (name, age) in [("Ada", "36"), ("Grace", "45"), ("Alan", "41")] {
            table = table.row(|row| row.cell(name).cell(age));
        }
        let shown = table.show(ui);
        *selected.borrow_mut() = shown.selected_rows;
    });
    let rows = ["Ada, 36", "Grace, 45", "Alan, 41"];
    let mut items = rows.to_vec();
    items.extend(["Select all rows", "Name"]);
    assert_one_stop(
        "data table",
        &mut table,
        &items,
        "Ada, 36",
        (Key::ArrowDown, "Grace, 45"),
    );
    press(&mut table, Key::Space);
    assert_eq!(
        selected.borrow().clone(),
        vec![false, true, false],
        "Space selects the focused row"
    );
    press(&mut table, Key::End);
    assert!(focused(&table, "Alan, 41"), "End goes to the last row");
    press(&mut table, Key::Home);
    press(&mut table, Key::ArrowUp);
    assert!(
        focused(&table, "Select all rows"),
        "Up from the first row reaches the header"
    );
    press(&mut table, Key::ArrowRight);
    assert!(focused(&table, "Name"), "Right moves along the header");
    press(&mut table, Key::ArrowDown);
    assert!(focused(&table, "Ada, 36"), "Down goes back to the rows");
    Ok(())
}

#[test]
fn a_fab_menu_opened_from_the_keyboard_works_as_a_menu() -> TestResult {
    use egui_material3::FabMenu;
    let open = Cell::new(false);
    let picked = Cell::new(None);
    let mut harness = composite_app(|ui| {
        let mut o = open.get();
        let shown = FabMenu::new(&mut o)
            .id_salt("fab_menu")
            .item("reply", "Reply")
            .item("forward", "Forward")
            .item("archive", "Archive")
            .show(ui);
        if shown.clicked.is_some() {
            picked.set(shown.clicked);
        }
        open.set(o);
    });
    let items = ["Reply", "Forward", "Archive"];
    let stops = tab_stops(&mut harness);
    assert!(
        stops.iter().any(|s| s == "Menu") && !stops.iter().any(|s| items.contains(&s.as_str())),
        "closed, the button is the only stop: {stops:?}"
    );

    harness.get_by_label("Menu").focus();
    harness.run();
    press(&mut harness, Key::Enter);
    assert!(open.get(), "Enter opens the menu");
    assert!(focused(&harness, "Reply"), "on its first item");
    press(&mut harness, Key::ArrowDown);
    assert!(focused(&harness, "Forward"), "Down moves to the next item");
    press(&mut harness, Key::End);
    assert!(focused(&harness, "Archive"), "End goes to the last item");
    press(&mut harness, Key::Escape);
    assert!(!open.get(), "Escape closes the menu");
    assert!(focused(&harness, "Menu"), "and gives focus back to the FAB");

    press(&mut harness, Key::Space);
    assert!(
        focused(&harness, "Reply"),
        "Space opens it on its first item"
    );
    press(&mut harness, Key::ArrowDown);
    press(&mut harness, Key::Enter);
    assert_eq!(picked.get(), Some(1), "Enter picks the focused item");
    assert!(!open.get(), "picking closes the menu");
    assert!(focused(&harness, "Menu"), "a pick gives focus back");

    press(&mut harness, Key::Enter);
    press(&mut harness, Key::Tab);
    assert!(!open.get(), "Tab closes the menu");
    assert!(
        focused(&harness, "After"),
        "Tab moves on to the control after the FAB"
    );
    Ok(())
}
