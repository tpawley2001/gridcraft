//! A table grows when a value is typed in the row directly below it or the column directly to its
//! right, as Excel does with its "Include new rows and columns in table" AutoCorrect option (on by
//! default). Upstream issues storytold/gridcraft#258 and #2111.

use gridcraft_core::RangeRef;
use gridcraft_engine::Session;
use gridcraft_model::Table;
use serde_json::{Value as Json, json};

fn run(s: &mut Session, cmd: &str, p: Json) -> Json {
    s.execute(cmd, p).unwrap()
}

fn cell(s: &mut Session, range: &str, formulas: bool) -> Json {
    s.execute("sheet.read", json!({"range": range, "formulas": formulas})).unwrap()["values"][0][0].clone()
}

fn num(v: &Json) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|t| t.parse().ok())).unwrap_or(f64::NAN)
}

fn table(s: &Session) -> Table {
    s.doc().unwrap().wb.sheets[0].tables[0].clone()
}

fn range(s: &Session) -> RangeRef {
    table(s).range
}

fn r(a: &str) -> RangeRef {
    RangeRef::parse(a).unwrap()
}

/// `T` = A1:B3 (Item, Amount; 10, 20) with =SUM(T[Amount]) in E1.
fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Item", "Amount"], ["a", 10], ["b", 20]]}));
    run(&mut s, "insert.table", json!({"range": "A1:B3", "name": "T", "header": true}));
    run(&mut s, "cell.set", json!({"cell": "E1", "input": "=SUM(T[Amount])"}));
    s
}

#[test]
fn typing_below_the_last_row_adds_a_row() {
    let mut s = session();
    run(&mut s, "cell.set", json!({"cell": "B4", "input": "5"}));
    assert_eq!(range(&s), r("A1:B4"));
    assert_eq!(num(&cell(&mut s, "E1", false)), 35.0, "SUM(T[Amount]) includes the new row");
}

#[test]
fn typing_right_of_the_header_adds_a_column() {
    let mut s = session();
    run(&mut s, "cell.set", json!({"cell": "C1", "input": "Qty"}));
    let t = table(&s);
    assert_eq!(t.range, r("A1:C3"));
    assert_eq!(t.columns.len(), 3);
    assert_eq!(t.columns[2].name, "Qty");
}

#[test]
fn typing_below_a_totals_row_does_not_grow_the_table() {
    let mut s = session();
    run(&mut s, "table.totalRow", json!({"table": "T", "on": true}));
    assert_eq!(range(&s), r("A1:B4"));
    run(&mut s, "cell.set", json!({"cell": "A5", "input": "c"}));
    assert_eq!(range(&s), r("A1:B4"));
    assert!(table(&s).totals_row);
}

#[test]
fn typing_diagonally_does_not_grow_the_table() {
    let mut s = session();
    run(&mut s, "cell.set", json!({"cell": "C4", "input": "x"}));
    assert_eq!(range(&s), r("A1:B3"));
}

#[test]
fn a_calculated_column_fills_into_the_new_row() {
    let mut s = Session::new();
    s.new_workbook();
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Item", "Amount", "Dbl"], ["a", 10, null], ["b", 20, null]]}));
    run(&mut s, "insert.table", json!({"range": "A1:C3", "name": "T", "header": true}));
    run(&mut s, "cell.set", json!({"cell": "C2", "input": "=[@Amount]*2"}));
    assert_eq!(num(&cell(&mut s, "C3", false)), 40.0, "baseline: the calculated column fills the table");
    run(&mut s, "cell.set", json!({"cell": "B4", "input": "7"}));
    assert_eq!(range(&s), r("A1:C4"));
    assert_eq!(num(&cell(&mut s, "C4", false)), 14.0, "the formula fills into the new row");
    let f = cell(&mut s, "C4", true);
    assert!(f.as_str().is_some_and(|t| t.starts_with('=') && t.contains("Amount")), "C4 holds the column's formula, got {f}");
}

#[test]
fn one_undo_restores_the_table_and_the_cell() {
    let mut s = session();
    run(&mut s, "cell.set", json!({"cell": "A4", "input": "c"}));
    assert_eq!(range(&s), r("A1:B4"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(range(&s), r("A1:B3"));
    let v = cell(&mut s, "A4", false);
    assert!(v.is_null() || v.as_str() == Some(""), "A4 is empty again, got {v}");
}
