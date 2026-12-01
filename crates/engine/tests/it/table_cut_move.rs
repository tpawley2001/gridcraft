//! Cutting (or dragging) a block that holds a whole table moves the table with its cells, as Excel does: same name,
//! columns and totals row, and structured references elsewhere keep reading it. Before, the table stayed behind on the
//! emptied cells with its columns renamed Column1..N, and `Orders[Amount]` became `Orders[Column3]` (0).

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use serde_json::json;

/// Table `Orders` at A1:C6 (header, four records, totals row summing Amount) on Sheet1; a `Report` sheet refers to
/// it. Sheet1 stays active.
fn orders() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    let rows = json!([["Item", "Region", "Amount"], ["a", "North", 10], ["b", "South", 20], ["c", "North", 30], ["d", "East", 40]]);
    s.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
    s.execute("insert.table", json!({"range": "A1:C5", "header": true, "name": "Orders"})).unwrap();
    s.execute("table.totalRow", json!({"table": "Orders", "on": true})).unwrap();
    s.execute("table.totalFunction", json!({"table": "Orders", "column": "Amount", "function": "sum"})).unwrap();
    s.execute("home.insertSheet", json!({"name": "Report"})).unwrap();
    s.execute(
        "range.setValues",
        json!({"range": "A1", "values": [["=SUM(Orders[Amount])"], ["=COUNTIF(Orders[Region],\"North\")"], ["=Orders[[#Totals],[Amount]]"]]}),
    )
    .unwrap();
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    s
}

fn report(s: &mut Session) -> (String, Vec<Value>) {
    let f = s.execute("sheet.read", json!({"sheet": "Report", "range": "A1:A3", "formulas": true})).unwrap().to_string();
    let d = s.doc().unwrap();
    let sh = d.wb.sheet(d.wb.sheet_index("Report").unwrap()).unwrap();
    (f, (0..3).map(|r| sh.value(CellRef::new(r, 0))).collect())
}

/// (name, range, column names) of every table on `sheet`.
fn tables(s: &Session, sheet: &str) -> Vec<(String, String, Vec<String>)> {
    let d = s.doc().unwrap();
    let sh = d.wb.sheet(d.wb.sheet_index(sheet).unwrap()).unwrap();
    sh.tables.iter().map(|t| (t.name.to_string(), t.range.a1(), t.columns.iter().map(|c| c.name.to_string()).collect())).collect()
}

fn cols() -> Vec<String> {
    ["Item", "Region", "Amount"].iter().map(|c| c.to_string()).collect()
}

fn expected_report() -> Vec<Value> {
    vec![Value::Number(100.0), Value::Number(2.0), Value::Number(100.0)]
}

fn assert_report_unchanged(s: &mut Session) {
    let (f, v) = report(s);
    assert!(f.contains("Orders[Amount]") && f.contains("Orders[Region]") && !f.contains("Column"), "{f}");
    assert_eq!(v, expected_report(), "{f}");
}

#[test]
fn cut_and_paste_on_the_same_sheet_moves_the_table() {
    let mut s = orders();
    assert_report_unchanged(&mut s);
    s.execute("edit.cut", json!({"range": "A1:C6"})).unwrap();
    s.execute("edit.paste", json!({"at": "K20"})).unwrap();
    assert_eq!(tables(&s, "Sheet1"), vec![("Orders".to_string(), "K20:M25".to_string(), cols())]);
    assert_report_unchanged(&mut s);
}

#[test]
fn dragging_the_table_moves_it() {
    let mut s = orders();
    s.execute("range.move", json!({"range": "A1:C6", "to": "B3", "overwrite": true})).unwrap();
    assert_eq!(tables(&s, "Sheet1"), vec![("Orders".to_string(), "B3:D8".to_string(), cols())]);
    assert_report_unchanged(&mut s);
}

#[test]
fn a_block_larger_than_the_table_takes_it_along() {
    let mut s = orders();
    s.execute("range.setValues", json!({"range": "E1", "values": [["beside"]]})).unwrap();
    s.execute("edit.cut", json!({"range": "A1:E8"})).unwrap();
    s.execute("edit.paste", json!({"at": "A11"})).unwrap();
    assert_eq!(tables(&s, "Sheet1"), vec![("Orders".to_string(), "A11:C16".to_string(), cols())]);
    assert_report_unchanged(&mut s);
}

#[test]
fn cut_and_paste_to_another_sheet_moves_the_table_there() {
    let mut s = orders();
    s.execute("edit.cut", json!({"range": "A1:C6"})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Report"})).unwrap();
    s.execute("edit.paste", json!({"at": "C5"})).unwrap();
    assert!(tables(&s, "Sheet1").is_empty(), "{:?}", tables(&s, "Sheet1"));
    assert_eq!(tables(&s, "Report"), vec![("Orders".to_string(), "C5:E10".to_string(), cols())]);
    assert_report_unchanged(&mut s);
}

#[test]
fn a_move_onto_another_table_is_refused_and_changes_nothing() {
    let mut s = orders();
    s.execute("range.setValues", json!({"range": "K22", "values": [["Key", "Val"], ["x", 1]]})).unwrap();
    s.execute("insert.table", json!({"range": "K22:L23", "header": true, "name": "Other"})).unwrap();
    let before = tables(&s, "Sheet1");
    s.execute("edit.cut", json!({"range": "A1:C6"})).unwrap();
    let e = s.execute("edit.paste", json!({"at": "K20"})).unwrap_err();
    assert!(e.to_string().contains("overlap"), "{e}");
    assert_eq!(tables(&s, "Sheet1"), before);
    assert_report_unchanged(&mut s);
}

#[test]
fn undo_puts_the_table_back() {
    let mut s = orders();
    s.execute("edit.cut", json!({"range": "A1:C6"})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Report"})).unwrap();
    s.execute("edit.paste", json!({"at": "C5"})).unwrap();
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(tables(&s, "Sheet1"), vec![("Orders".to_string(), "A1:C6".to_string(), cols())]);
    assert!(tables(&s, "Report").is_empty());
    assert_report_unchanged(&mut s);
}
