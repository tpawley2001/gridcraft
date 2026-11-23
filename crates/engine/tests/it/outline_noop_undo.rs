//! Outline commands that find nothing to act on add no undo step, and Ungroup around a collapsed group's summary row
//! leaves no stale collapsed mark, as Excel. From storytold/gridcraft#3227 by hectorviov.

use gridcraft_engine::Session;
use serde_json::json;

fn s() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

#[test]
fn outline_commands_with_nothing_to_act_on_add_no_undo_step() {
    let mut s = s();
    s.execute("data.group", json!({"rows": "5:8"})).unwrap();
    s.execute("selection.set", json!({"range": "C20"})).unwrap();
    for id in ["data.showDetail", "data.hideDetail", "data.ungroup"] {
        s.execute(id, json!({})).unwrap();
    }
    let undo = s.execute("history.list", json!({})).unwrap()["undo"].clone();
    assert_eq!(undo.as_array().map(Vec::len), Some(1), "only the Group step: {undo}");
}

#[test]
fn ungroup_on_a_whole_column_selection_with_no_groups_adds_no_undo_step() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "A1", "input": "1"})).unwrap();
    s.execute("selection.set", json!({"range": "A:A"})).unwrap();
    s.execute("data.ungroup", json!({"rows": "1:1048576"})).unwrap();
    let undo = s.execute("history.list", json!({})).unwrap()["undo"].clone();
    assert_eq!(undo.as_array().map(Vec::len), Some(1), "only the cell edit: {undo}");
}

#[test]
fn ungrouping_around_the_summary_row_clears_its_collapsed_mark() {
    // Rows 5:8 grouped and collapsed (summary row 9), then Ungroup on 4:9, which ends on the summary row.
    let mut s = s();
    s.execute("data.group", json!({"rows": "5:8"})).unwrap();
    s.execute("data.hideDetail", json!({"rows": "5:8"})).unwrap();
    s.execute("selection.set", json!({"range": "4:9"})).unwrap();
    s.execute("data.ungroup", json!({})).unwrap();
    let sh = s.doc().unwrap().wb.active().unwrap().clone();
    // Row keys are 0-based: rows 3..=9 cover sheet rows 4..10.
    assert!((3..=9).all(|r| sh.rows.get(&r).is_none_or(|e| !e.collapsed && !e.hidden && e.outline == 0)), "{:?}", sh.rows);
    // Grouped again, the group is open and its summary row isn't marked collapsed.
    s.execute("data.group", json!({"rows": "5:8"})).unwrap();
    let sh = s.doc().unwrap().wb.active().unwrap().clone();
    assert!((3..=9).all(|r| sh.rows.get(&r).is_none_or(|e| !e.collapsed && !e.hidden)), "{:?}", sh.rows);
}
