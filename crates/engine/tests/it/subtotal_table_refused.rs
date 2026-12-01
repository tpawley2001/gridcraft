//! Data > Subtotal over a table is refused, as in Excel (subtotals aren't supported in tables; convert the table to a
//! range first). Before, subtotal rows were inserted inside the table, which grew over them.

use gridcraft_engine::Session;
use serde_json::json;

fn with_table() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    let rows = json!([["Region", "Amount"], ["East", 10], ["East", 20], ["West", 30], ["West", 40]]);
    s.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B5", "header": true, "name": "Sales"})).unwrap();
    s
}

fn snapshot(s: &mut Session) -> (String, Vec<String>) {
    let cells = s.execute("sheet.read", json!({"range": "A1:C12", "formulas": true})).unwrap().to_string();
    let d = s.doc().unwrap();
    let tables = d.wb.sheet(0).unwrap().tables.iter().map(|t| format!("{} {}", t.name, t.range.a1())).collect();
    (cells, tables)
}

#[test]
fn subtotal_over_a_table_is_refused_and_changes_nothing() {
    for range in ["A1:B5", "A2:B5", "A1:B3", "A1:C8"] {
        let mut s = with_table();
        let before = snapshot(&mut s);
        let e = s.execute("data.subtotal", json!({"range": range, "groupBy": "A", "function": "sum", "columns": ["B"], "header": true})).unwrap_err();
        assert!(e.to_string().contains("Subtotals aren't available in a table"), "{range}: {e}");
        assert_eq!(snapshot(&mut s), before, "{range}");
    }
}

#[test]
fn subtotal_with_the_current_region_of_a_table_is_refused() {
    let mut s = with_table();
    s.execute("selection.set", json!({"range": "A3"})).unwrap();
    let before = snapshot(&mut s);
    let e = s.execute("data.subtotal", json!({"groupBy": "A", "function": "sum", "columns": ["B"], "header": true})).unwrap_err();
    assert!(e.to_string().contains("Subtotals aren't available in a table"), "{e}");
    assert_eq!(snapshot(&mut s), before);
}

#[test]
fn a_list_below_the_table_still_gets_subtotals() {
    let mut s = with_table();
    let rows = json!([["Region", "Amount"], ["East", 1], ["East", 2], ["West", 3]]);
    s.execute("range.setValues", json!({"range": "A10", "values": rows})).unwrap();
    s.execute("data.subtotal", json!({"range": "A10:B13", "groupBy": "A", "function": "sum", "columns": ["B"], "header": true})).unwrap();
    let get = |s: &mut Session, a: &str| s.execute("cell.get", json!({"cell": a})).unwrap();
    assert_eq!(get(&mut s, "A13")["text"], json!("East Total"));
    assert_eq!(get(&mut s, "B13")["value"], json!(3.0));
    let d = s.doc().unwrap();
    assert_eq!(d.wb.sheet(0).unwrap().tables[0].range.a1(), "A1:B5", "the table is untouched");
}
