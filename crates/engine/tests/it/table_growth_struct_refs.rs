//! A table-less structured reference (`[@Amt]`) typed in the cell a table grows into (the row just
//! below it or the column just right of it) is a formula inside the grown table, as in Excel's
//! calculated-column workflow; anywhere else outside a table it stays refused ([MS-XLSX] 2.2.2).

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use serde_json::json;

fn session(totals: bool) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Item", "Amt"], ["a", 10], ["b", 20]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B3", "name": "T", "header": true})).unwrap();
    if totals {
        s.execute("table.totalRow", json!({"table": "T", "on": true})).unwrap();
    }
    s
}

fn value(s: &Session, cell: &str) -> Value {
    s.doc().unwrap().wb.active().unwrap().value(CellRef::parse(cell).unwrap())
}

fn table_range(s: &Session) -> String {
    let wb = &s.doc().unwrap().wb;
    wb.active().unwrap().tables.iter().find(|t| t.name == "T").unwrap().range.a1()
}

fn refused(s: &mut Session, cell: &str, input: &str) -> bool {
    let before = table_range(s);
    let r = s.execute("cell.set", json!({"cell": cell, "input": input}));
    let Err(e) = r else { return false };
    let msg = format!("{e:?}");
    assert!(msg.contains("There's a problem with this formula"), "{cell} {input}: {msg}");
    assert_eq!(value(s, cell), Value::Empty, "{cell}: the cell is unchanged");
    assert_eq!(table_range(s), before, "{cell}: the table did not grow");
    true
}

#[test]
fn column_right_of_the_table_takes_a_this_row_formula() {
    let mut s = session(false);
    s.execute("cell.set", json!({"cell": "C2", "input": "=[@Amt]*2"})).expect("C2 grows the table, so [@Amt] is inside it");
    assert_eq!(table_range(&s), "A1:C3");
    assert_eq!(value(&s, "C2"), Value::Number(20.0));
    assert_eq!(value(&s, "C3"), Value::Number(40.0), "the new column is a calculated column");
}

#[test]
fn row_below_the_table_takes_a_this_row_formula() {
    let mut s = session(false);
    s.execute("cell.set", json!({"cell": "A4", "input": "=[@Amt]+1"})).expect("A4 grows the table, so [@Amt] is inside it");
    assert_eq!(table_range(&s), "A1:B4");
    assert_eq!(value(&s, "A4"), Value::Number(1.0), "B4 is empty");
}

#[test]
fn cells_the_table_does_not_grow_into_stay_refused() {
    let mut s = session(false);
    for cell in ["C4", "A5", "D2"] {
        assert!(refused(&mut s, cell, "=[@Amt]*2"), "{cell} is not a growth cell");
    }
}

#[test]
fn below_a_total_row_stays_refused() {
    let mut s = session(true);
    assert_eq!(table_range(&s), "A1:B4");
    assert!(refused(&mut s, "A5", "=[@Amt]*2"), "a table with a Total Row doesn't grow down");
}

#[test]
fn grown_formula_survives_save_and_reopen() {
    let mut s = session(false);
    s.execute("cell.set", json!({"cell": "C2", "input": "=[@Amt]*2"})).unwrap();
    let out = s.execute("file.saveBytes", json!({"format": "xlsx"})).unwrap();
    let b64 = out["base64"].as_str().unwrap().to_string();
    let mut r = Session::new();
    r.execute("file.open", json!({"name": "synthetic.xlsx", "base64": b64})).unwrap();
    r.execute("cell.set", json!({"cell": "B2", "input": "15"})).unwrap();
    assert_eq!(value(&r, "C2"), Value::Number(30.0));
}
