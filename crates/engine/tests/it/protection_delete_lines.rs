//! Protect Sheet's Delete rows / Delete columns: a line may be deleted only when every one of its cells is unlocked,
//! empty cells judged the way they draw (own format, else the line's, else the crossing line's, else the locked
//! default). From storytold/gridcraft#1929 by zyzabruh.

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn s() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn v(s: &Session, a1: &str) -> Value {
    s.doc().unwrap().wb.active().unwrap().value(CellRef::parse(a1).unwrap())
}

#[test]
fn protection_allows_deleting_a_line_of_an_unlocked_sheet() {
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1", "values": [[1], [2], [3]]})).unwrap();
    // Select All, unlock: every column takes an unlocked format, so a row's empty cells do too.
    s.execute("home.lockCell", json!({"range": "A1:XFD1048576", "on": false})).unwrap();
    // One cell locked again makes its row undeletable.
    s.execute("home.lockCell", json!({"range": "A2", "on": true})).unwrap();
    s.execute("review.protectSheet", json!({"deleteRows": true})).unwrap();
    // A blank row can go: every one of its cells is unlocked.
    s.execute("home.deleteRows", json!({"rows": "20:20"})).unwrap();
    assert!(s.execute("home.deleteRows", json!({"rows": "2:2"})).is_err(), "A2 is locked");
}

#[test]
fn a_blank_row_of_default_cells_is_still_refused() {
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1", "values": [[1], [2], [3]]})).unwrap();
    s.execute("home.lockCell", json!({"range": "10:10", "on": false})).unwrap();
    s.execute("review.protectSheet", json!({"deleteRows": true})).unwrap();
    assert!(s.execute("home.deleteRows", json!({"rows": "2:2"})).is_err(), "row 2 holds locked values");
    assert!(s.execute("home.deleteRows", json!({"rows": "20:20"})).is_err(), "row 20 falls back to the locked default");
    s.execute("home.deleteRows", json!({"rows": "10:10"})).unwrap();
}

#[test]
fn protection_still_refuses_moving_locked_columns() {
    // A move isn't a delete: the columns keep their cells, so the delete permission doesn't
    // cover relocating locked content.
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1", "values": [[1], [2], [3]]})).unwrap();
    s.execute("range.setValues", json!({"range": "D1", "values": [[10]]})).unwrap();
    s.execute("home.lockCell", json!({"range": "D:D", "on": false})).unwrap();
    s.execute("review.protectSheet", json!({"insertColumns": true, "deleteColumns": true})).unwrap();
    assert!(s.execute("sheet.moveColumns", json!({"cols": "A:A", "before": 3})).is_err());
    // A column unlocked whole moves.
    s.execute("sheet.moveColumns", json!({"cols": "D:D", "before": 0})).unwrap();
    assert_eq!(v(&s, "A1"), Value::Number(10.0));
}

#[test]
fn protection_allows_a_permitted_column_deletion() {
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1", "values": [[1], [2], [3]]})).unwrap();
    // Column D is unlocked whole before the sheet is protected, its empty cells too.
    s.execute("home.lockCell", json!({"range": "D:D", "on": false})).unwrap();
    s.execute("review.protectSheet", json!({"deleteColumns": true})).unwrap();
    // Column A holds locked values: refused, as in Excel, permission or not.
    assert!(s.execute("home.deleteColumns", json!({"cols": "A:A"})).is_err());
    s.execute("home.deleteColumns", json!({"cols": "D:D"})).unwrap();
    assert!(s.execute("home.deleteRows", json!({"rows": "2:2"})).is_err());
}

#[test]
fn protection_refuses_a_column_whose_crossing_row_is_locked() {
    let mut s = s();
    // Column D is unlocked whole, but row 5 has a locked format of its own, which outranks the
    // column for the row's empty cells: D5 stays locked and D undeletable.
    s.execute("home.lockCell", json!({"range": "D:D", "on": false})).unwrap();
    s.execute("home.lockCell", json!({"range": "5:5", "on": true})).unwrap();
    s.execute("review.protectSheet", json!({"deleteColumns": true})).unwrap();
    assert!(s.execute("home.deleteColumns", json!({"cols": "D:D"})).is_err());
}
