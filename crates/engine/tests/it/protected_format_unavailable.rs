//! Cell-formatting commands are unavailable (greyed) on a protected sheet unless its protection allows Format cells,
//! for locked and unlocked cells alike, as Excel; a command aimed at another sheet is judged by that sheet when it
//! runs, and merges refuse on a protected target. From storytold/gridcraft#3247 by hectorviov.

use gridcraft_core::CellRef;
use gridcraft_engine::{Session, find_command};
use serde_json::json;

fn s() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn enabled(s: &Session, id: &str) -> bool {
    find_command(id).unwrap_or_else(|| panic!("no command {id}")).info(s).enabled
}

#[test]
fn format_commands_are_unavailable_on_a_protected_sheet() {
    let mut s = s();
    s.execute("home.lockCell", json!({"range": "A1", "on": false})).unwrap();
    assert!(enabled(&s, "home.bold"), "unprotected");
    s.execute("review.protectSheet", json!({})).unwrap();
    s.execute("selection.set", json!({"range": "B2"})).unwrap();
    for id in ["home.bold", "home.fillColor", "home.borders", "home.numberFormat", "home.formatCells", "home.mergeCenter"] {
        assert!(!enabled(&s, id), "{id} on a locked cell");
    }
    assert!(enabled(&s, "home.columnWidth"), "sizing has its own allowance and check");
    // An unlocked cell can't be formatted either: Excel refuses it, and running refuses it.
    s.execute("selection.set", json!({"range": "A1"})).unwrap();
    assert!(!enabled(&s, "home.bold"));
    assert!(s.execute("home.bold", json!({})).is_err());
    // Protection that allows formatting cells keeps them available everywhere.
    s.execute("review.unprotectSheet", json!({})).unwrap();
    s.execute("review.protectSheet", json!({"formatCells": true})).unwrap();
    s.execute("selection.set", json!({"range": "B2"})).unwrap();
    assert!(enabled(&s, "home.bold"));
}

#[test]
fn format_commands_still_run_on_another_sheet_while_the_active_one_is_protected() {
    let mut s = s();
    s.execute("home.insertSheet", json!({"name": "Sheet2"})).unwrap();
    s.execute("sheet.activate", json!({"sheet": 0})).unwrap();
    s.execute("review.protectSheet", json!({})).unwrap();
    assert!(!enabled(&s, "home.bold"), "still greyed for the protected active sheet");
    s.execute("home.bold", json!({"range": "Sheet2!A1"})).unwrap();
    s.execute("home.fillColor", json!({"range": "Sheet2!B2", "color": "#FFFF00"})).unwrap();
    let d = s.doc().unwrap();
    let sh = d.wb.sheet(1).unwrap();
    assert!(d.wb.styles.get(sh.style_id(CellRef::new(0, 0))).font.bold, "Sheet2!A1 is bold");
    assert!(s.execute("home.bold", json!({"range": "A1"})).is_err(), "the protected sheet still refuses it");
    assert!(s.execute("home.bold", json!({})).is_err(), "and so does the active cell");
}

#[test]
fn merging_on_a_protected_sheet_is_refused_when_it_runs() {
    let merges = |s: &Session, i: usize| s.doc().unwrap().wb.sheet(i).unwrap().merges.clone();
    let mut s = s();
    s.execute("home.insertSheet", json!({"name": "Sheet2"})).unwrap();
    s.execute("home.mergeCells", json!({"range": "Sheet2!A1:B2"})).unwrap();
    s.execute("sheet.activate", json!({"sheet": 1})).unwrap();
    s.execute("review.protectSheet", json!({})).unwrap();
    s.execute("sheet.activate", json!({"sheet": 0})).unwrap();
    s.execute("home.mergeCells", json!({"range": "A1:B2"})).unwrap();
    s.execute("review.protectSheet", json!({})).unwrap();
    for (id, range) in [("home.mergeCells", "C3:D4"), ("home.mergeAcross", "C3:D4"), ("home.mergeCenter", "C3:D4"), ("home.unmergeCells", "A1:B2")] {
        assert!(s.execute(id, json!({"range": range})).is_err(), "{id} {range} on the protected active sheet");
    }
    assert!(s.execute("home.unmergeCells", json!({"range": "Sheet2!A1:B2"})).is_err(), "on a protected other sheet");
    assert!(s.execute("home.mergeCells", json!({"range": "Sheet2!C3:D4"})).is_err(), "on a protected other sheet");
    assert!(s.execute("home.bold", json!({"range": "E5"})).is_err(), "an empty cell's style is refused too");
    assert_eq!(merges(&s, 0).len(), 1);
    assert_eq!(merges(&s, 1).len(), 1);
}
