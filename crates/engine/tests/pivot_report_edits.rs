//! PivotTable report cells: a value, subtotal or grand-total cell cannot be typed over, a value
//! field's header and the "Row Labels" caption are renamed by typing into them, and clearing the
//! whole report deletes the PivotTable while clearing part of it is refused (as Excel does).

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, RangeRef, Value};
use serde_json::{Value as Json, json};

const PART: &str = "Cannot change this part of a PivotTable report.";

/// Sheet1 holds Region/Sales; a PivotTable (rows: Region, values: Sum of Sales) sits on a new,
/// active sheet. Returns the session and the report's range.
fn report() -> (Session, RangeRef) {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Region", "Sales"], ["East", 10], ["North", 30], ["West", 20]]})).unwrap();
    s.execute("selection.set", json!({"range": "A1"})).unwrap();
    s.execute("insert.pivotTable", json!({"rows": ["Region"], "values": ["Sales"]})).unwrap();
    let r = range(&s);
    (s, r)
}

fn range(s: &Session) -> RangeRef {
    s.doc().unwrap().wb.active().unwrap().pivots.last().expect("a PivotTable").last_range.expect("rendered")
}
fn pivots(s: &Session) -> usize {
    s.doc().unwrap().wb.active().unwrap().pivots.len()
}
fn val(s: &Session, row: u32, col: u32) -> Value {
    s.doc().unwrap().wb.active().unwrap().value(CellRef::new(row, col))
}
fn a1(row: u32, col: u32) -> String {
    CellRef::new(row, col).a1()
}
fn value_name(s: &Session) -> String {
    s.doc().unwrap().wb.active().unwrap().pivots.last().unwrap().values[0].name.clone()
}
fn err(s: &mut Session, cmd: &str, p: Json) -> String {
    s.run(cmd, p).expect_err("the command must be refused")
}
/// The (row) of the report whose first column shows `label`.
fn row_of(s: &Session, r: RangeRef, label: &str) -> u32 {
    (r.start.row..=r.end.row).find(|row| val(s, *row, r.start.col).display() == label).unwrap_or_else(|| panic!("no {label} row"))
}

#[test]
fn the_report_layout_these_tests_assume() {
    let (s, r) = report();
    let (top, left) = (r.start.row, r.start.col);
    assert_eq!(r.end.col, left + 1, "one label column and one value column");
    assert_eq!(val(&s, top, left).display(), "Row Labels");
    assert_eq!(val(&s, top, left + 1).display(), "Sum of Sales");
    assert_eq!(val(&s, row_of(&s, r, "North"), left + 1), Value::Number(30.0));
    assert_eq!(val(&s, row_of(&s, r, "Grand Total"), left + 1), Value::Number(60.0));
}

#[test]
fn typing_over_a_value_or_grand_total_cell_is_refused() {
    let (mut s, r) = report();
    let c = r.start.col + 1;
    let north = row_of(&s, r, "North");
    let total = row_of(&s, r, "Grand Total");
    assert!(err(&mut s, "cell.set", json!({"cell": a1(north, c), "input": "99"})).contains(PART));
    assert!(err(&mut s, "cell.set", json!({"cell": a1(total, c), "input": "=1+1"})).contains(PART));
    assert_eq!(val(&s, north, c), Value::Number(30.0), "the value cell keeps the report's number");
    assert_eq!(val(&s, total, c), Value::Number(60.0));
    // A block write that reaches into the report is refused as a whole: the cell outside it stays empty too.
    let e = err(&mut s, "range.setValues", json!({"range": a1(north, c), "values": [[1, 2]]}));
    assert!(e.contains(PART), "{e}");
    assert_eq!(val(&s, north, c + 1), Value::Empty);
    // Outside the report, and formatting inside it, still work.
    s.execute("cell.set", json!({"cell": a1(r.end.row + 3, c + 3), "input": "free"})).unwrap();
    s.execute("home.bold", json!({"range": a1(north, c)})).unwrap();
}

#[test]
fn typing_into_the_value_header_renames_the_value_field() {
    let (mut s, r) = report();
    let head = a1(r.start.row, r.start.col + 1);
    s.execute("cell.set", json!({"cell": head, "input": "Total Sales"})).unwrap();
    assert_eq!(value_name(&s), "Total Sales");
    s.execute("pivot.refresh", json!({})).unwrap();
    let r2 = range(&s);
    assert_eq!(val(&s, r2.start.row, r2.start.col + 1).display(), "Total Sales", "the name is the field's, not a typed-over cell");
    // A trailing space is kept: Excel users name a field like its source column this way.
    s.execute("cell.set", json!({"cell": head, "input": "Sales "})).unwrap();
    assert_eq!(value_name(&s), "Sales ");
    // The source column's own name, in any case, is taken.
    assert!(err(&mut s, "cell.set", json!({"cell": head, "input": "sales"})).contains("PivotTable field name already exists."));
    assert_eq!(value_name(&s), "Sales ");
    // One undo step per rename.
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(value_name(&s), "Total Sales");
}

#[test]
fn typing_into_row_labels_sets_the_caption() {
    let (mut s, r) = report();
    let head = a1(r.start.row, r.start.col);
    s.execute("cell.set", json!({"cell": head, "input": "Region list"})).unwrap();
    s.execute("pivot.refresh", json!({})).unwrap();
    let r2 = range(&s);
    assert_eq!(val(&s, r2.start.row, r2.start.col).display(), "Region list", "the caption survives a refresh");
    s.execute("edit.undo", json!({})).unwrap();
    s.execute("pivot.refresh", json!({})).unwrap();
    let r3 = range(&s);
    assert_eq!(val(&s, r3.start.row, r3.start.col).display(), "Row Labels");
}

#[test]
fn clearing_the_whole_report_deletes_it_and_part_of_it_is_refused() {
    let (mut s, r) = report();
    let north = row_of(&s, r, "North");
    let part = format!("{}:{}", a1(north, r.start.col + 1), a1(r.end.row, r.start.col + 1));
    assert!(err(&mut s, "edit.clearContents", json!({"range": part})).contains(PART));
    assert_eq!(pivots(&s), 1);
    assert_eq!(val(&s, north, r.start.col + 1), Value::Number(30.0));
    let whole = format!("{}:{}", r.start.a1(), r.end.a1());
    s.execute("edit.clearContents", json!({"range": whole})).unwrap();
    assert_eq!(pivots(&s), 0, "the PivotTable is gone, not just its cells");
    assert_eq!(val(&s, north, r.start.col), Value::Empty);
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(pivots(&s), 1, "one undo brings the report back");
    assert_eq!(val(&s, north, r.start.col + 1), Value::Number(30.0));
}
