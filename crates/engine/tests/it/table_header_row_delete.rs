//! Delete Rows never takes a table's header row without the whole table: like Excel, the edit is refused
//! (the same refusal Insert/Delete Cells gives for shifting part of a table) and nothing changes.
//! Behaviour from storytold/gridcraft#3904 by jayzed80 (upstream issue #3753).

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use serde_json::json;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

/// Table `Orders` with its header on `top` (1-based), three records and a totals row summing Amount;
/// a `Report` sheet refers to it. Sheet1 stays active.
fn orders(top: u32) -> Session {
    let mut s = session();
    let at = format!("A{top}");
    let range = format!("A{top}:B{}", top + 3);
    s.execute("range.setValues", json!({"range": at, "values": [["Item", "Amount"], ["a", 10], ["b", 20], ["c", 30]]})).unwrap();
    s.execute("insert.table", json!({"range": range, "header": true, "name": "Orders"})).unwrap();
    s.execute("table.totalRow", json!({"table": "Orders", "on": true})).unwrap();
    s.execute("table.totalFunction", json!({"table": "Orders", "column": "Amount", "function": "sum"})).unwrap();
    s.execute("home.insertSheet", json!({"name": "Report"})).unwrap();
    s.execute(
        "range.setValues",
        json!({"range": "A1", "values": [["=SUM(Orders[Amount])"], ["=ROWS(Orders[Amount])"], ["=Orders[[#Totals],[Amount]]"]]}),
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

fn table_state(s: &Session) -> Option<(String, Vec<String>)> {
    let d = s.doc().unwrap();
    let sh = d.wb.sheet(0).unwrap();
    sh.tables.first().map(|t| (t.range.a1(), t.columns.iter().map(|c| c.name.to_string()).collect()))
}

fn refused(s: &mut Session, rows: &str) {
    let e = s.execute("home.deleteRows", json!({"rows": rows})).unwrap_err();
    assert!(e.to_string().contains("shift cells in a table"), "{rows}: {e}");
}

#[test]
fn deleting_a_header_row_alone_or_with_records_is_refused() {
    let mut s = orders(1);
    let before = report(&mut s);
    assert!(before.0.contains("Orders[Amount]"), "{}", before.0);
    assert_eq!(before.1, [Value::Number(60.0), Value::Number(3.0), Value::Number(60.0)]);
    for rows in ["1:1", "1:2", "1:4"] {
        refused(&mut s, rows);
        assert_eq!(table_state(&s), Some(("A1:B5".to_string(), vec!["Item".to_string(), "Amount".to_string()])), "{rows}");
        assert_eq!(report(&mut s), before, "{rows}");
    }
}

#[test]
fn records_and_the_whole_table_can_still_be_deleted() {
    let mut s = orders(1);
    s.execute("home.deleteRows", json!({"rows": "3:3"})).unwrap();
    assert_eq!(table_state(&s).unwrap().0, "A1:B4");
    assert_eq!(report(&mut s).1, [Value::Number(40.0), Value::Number(2.0), Value::Number(40.0)]);
    s.execute("home.deleteRows", json!({"rows": "1:4"})).unwrap();
    assert_eq!(table_state(&s), None);
}

#[test]
fn records_with_the_totals_row_are_not_refused() {
    let mut s = orders(1);
    s.execute("home.deleteRows", json!({"rows": "2:4"})).unwrap();
    let (_, names) = table_state(&s).expect("the table stays");
    assert_eq!(names, ["Item", "Amount"]);
}

#[test]
fn a_table_lower_on_the_sheet() {
    let mut s = orders(5);
    let before = report(&mut s);
    for rows in ["5:5", "4:6"] {
        refused(&mut s, rows);
        assert_eq!(table_state(&s).unwrap().0, "A5:B9", "{rows}");
        assert_eq!(report(&mut s), before, "{rows}");
    }
    s.execute("home.deleteRows", json!({"rows": "4:4"})).unwrap();
    assert_eq!(table_state(&s), Some(("A4:B8".to_string(), vec!["Item".to_string(), "Amount".to_string()])));
    assert_eq!(report(&mut s).1, before.1);
    s.execute("home.deleteRows", json!({"rows": "4:8"})).unwrap();
    assert_eq!(table_state(&s), None);
}
