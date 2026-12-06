//! A this-row structured reference (`T[@a]`, `T[[#This Row],[a]]`) only intersects a table's data
//! rows. Measured in Microsoft 365 Excel: written outside the table on the header row or on the
//! total row it is #VALUE!, like on a row outside the table; on a data row it is that row's value.

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn run(s: &mut Session, cmd: &str, p: Json) -> Json {
    s.execute(cmd, p).unwrap()
}

/// Table T on D1:E5 (headers a | b, data 1..4 / 10..40) with a Sum total row on row 6.
fn table() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    run(&mut s, "range.setValues", json!({"range": "D1", "values": [["a", "b"], [1, 10], [2, 20], [3, 30], [4, 40]]}));
    run(&mut s, "insert.table", json!({"range": "D1:E5", "header": true, "name": "T"}));
    run(&mut s, "table.totalRow", json!({"table": "T", "on": true}));
    run(&mut s, "table.totalFunction", json!({"table": "T", "column": "b", "function": "sum"}));
    s
}

fn value(s: &mut Session, at: &str, formula: &str) -> Json {
    run(s, "range.setValues", json!({"range": at, "values": [[formula]]}));
    s.execute("sheet.read", json!({"range": at})).unwrap()["values"][0][0].clone()
}

#[test]
fn this_row_on_header_row_is_value_error() {
    let mut s = table();
    assert_eq!(value(&mut s, "B1", "=T[@a]"), json!({"error": "#VALUE!"}));
    assert_eq!(value(&mut s, "A1", "=T[[#This Row],[b]]"), json!({"error": "#VALUE!"}));
}

#[test]
fn this_row_on_total_row_is_value_error() {
    let mut s = table();
    assert_eq!(value(&mut s, "B6", "=T[@b]"), json!({"error": "#VALUE!"}));
    assert_eq!(value(&mut s, "A6", "=SUM(T[@[a]:[b]])"), json!({"error": "#VALUE!"}));
}

#[test]
fn control_this_row_on_data_rows_and_below() {
    let mut s = table();
    assert_eq!(value(&mut s, "B3", "=T[@a]"), json!(2.0));
    assert_eq!(value(&mut s, "B5", "=T[[#This Row],[b]]"), json!(40.0));
    assert_eq!(value(&mut s, "B7", "=T[@a]"), json!({"error": "#VALUE!"}));
}
