// ============================================================================
// Module:       datatable_cell_edit_ids (integration test)
// Description:  Inline cell editors of two data tables on one screen.
//
// Dependencies: egui, egui_kittest, egui_material3
// ============================================================================

//! Inline cell editors are keyed by table, row and cell: two editable tables
//! on one screen give every editor its own id, an editor keeps its id (and
//! so its focus) when widgets above the table come and go, and screen readers
//! name it by column and row.

mod support;

use std::cell::Cell;
use std::collections::{HashMap, HashSet};

use egui::accesskit::Role;
use egui::Id;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_material3::data_table;

type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Puts row 0 of the table with `id` in edit mode for the next frame.
fn edit_first_row(ctx: &egui::Context, id: Id) {
    let editing: (HashSet<usize>, HashMap<usize, Vec<String>>) =
        (HashSet::from([0]), HashMap::new());
    ctx.data_mut(|d| d.insert_temp(id.with("external_edit_state"), editing));
}

#[test]
fn two_tables_editing_the_same_cell_have_distinct_editor_ids() -> TestResult {
    let ids = [Id::unique("table_a"), Id::unique("table_b")];
    let (_, theme) = support::themes()
        .into_iter()
        .next()
        .ok_or("support::themes() is empty")?;
    let mut harness = support::harness_for(theme, egui::vec2(480.0, 480.0), |ui| {
        for id in ids {
            edit_first_row(ui.ctx(), id);
            ui.add(
                data_table()
                    .id(id)
                    .column("Name", 160.0, false)
                    .column("Qty", 80.0, true)
                    .row(|row| row.cell("Bolt").cell("4")),
            );
        }
    });
    harness.run();

    let editors: Vec<_> = harness
        .query_all_by_role(Role::TextInput)
        .map(|node| node.accesskit_node().id())
        .collect();
    assert_eq!(
        editors.len(),
        4,
        "two tables with two editable cells each show four editors, found {editors:?}"
    );
    let unique: HashSet<_> = editors.iter().collect();
    assert_eq!(
        unique.len(),
        editors.len(),
        "every cell editor has its own id: {editors:?}"
    );
    Ok(())
}

#[test]
fn cell_editors_are_named_by_column_and_row() -> TestResult {
    let id = Id::unique("named_table");
    let (_, theme) = support::themes()
        .into_iter()
        .next()
        .ok_or("support::themes() is empty")?;
    let harness = support::harness_for(theme, egui::vec2(480.0, 240.0), |ui| {
        edit_first_row(ui.ctx(), id);
        ui.add(
            data_table()
                .id(id)
                .column("Name", 160.0, false)
                .column("Qty", 80.0, true)
                .row(|row| row.cell("Bolt").cell("4")),
        );
    });
    for name in ["Name, row 1", "Qty, row 1"] {
        let node = harness.get_by_label(name);
        assert_eq!(
            node.accesskit_node().role(),
            Role::TextInput,
            "{name} names a cell editor"
        );
    }
    Ok(())
}

#[test]
fn a_cell_editor_keeps_its_id_when_widgets_above_the_table_change() -> TestResult {
    let id = Id::unique("stable_table");
    let banner = Cell::new(false);
    let (_, theme) = support::themes()
        .into_iter()
        .next()
        .ok_or("support::themes() is empty")?;
    let mut harness = support::harness_for(theme, egui::vec2(480.0, 240.0), |ui| {
        if banner.get() {
            ui.label("Unsaved changes");
        }
        edit_first_row(ui.ctx(), id);
        ui.add(
            data_table()
                .id(id)
                .column("Name", 160.0, false)
                .row(|row| row.cell("Bolt")),
        );
    });
    let before = harness.get_by_label("Name, row 1").accesskit_node().id();
    banner.set(true);
    harness.run();
    let after = harness.get_by_label("Name, row 1").accesskit_node().id();
    assert_eq!(
        before, after,
        "the editor's id does not depend on the widgets drawn before the table"
    );
    Ok(())
}
