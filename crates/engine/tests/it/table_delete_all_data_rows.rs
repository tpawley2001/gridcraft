//! Deleting every data row of a table keeps one blank data row, as Excel does, so structured
//! references and the totals row keep working (upstream issue storytold/gridcraft#3752).

use gridcraft_core::RangeRef;
use gridcraft_engine::Session;
use gridcraft_model::Table;
use serde_json::{Value as Json, json};

fn run(s: &mut Session, cmd: &str, p: Json) -> Json {
    s.execute(cmd, p).unwrap()
}

fn read(s: &mut Session, sheet: &str, range: &str) -> Json {
    s.execute("sheet.read", json!({"sheet": sheet, "range": range, "formulas": false})).unwrap()["values"][0][0].clone()
}

fn num(v: &Json) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|t| t.parse().ok())).unwrap_or(f64::NAN)
}

fn blank(v: &Json) -> bool {
    v.is_null() || v.as_str() == Some("")
}

fn table(s: &Session) -> Table {
    s.doc().unwrap().wb.sheets[0].tables[0].clone()
}

fn session(totals: bool) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    run(&mut s, "sheet.rename", json!({"name": "Data"}));
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Item", "Amount"], ["a", 10], ["b", 20], ["c", 30]]}));
    run(&mut s, "insert.table", json!({"range": "A1:B4", "name": "T", "header": true}));
    if totals {
        run(&mut s, "table.totalRow", json!({"table": "T", "on": true}));
        run(&mut s, "table.totalFunction", json!({"table": "T", "column": "Amount", "function": "sum"}));
    }
    run(&mut s, "home.insertSheet", json!({"name": "Report"}));
    run(&mut s, "cell.set", json!({"sheet": "Report", "cell": "A1", "input": "=SUM(T[Amount])"}));
    run(&mut s, "cell.set", json!({"sheet": "Report", "cell": "A2", "input": "=ROWS(T[Amount])"}));
    if totals {
        run(&mut s, "cell.set", json!({"sheet": "Report", "cell": "A3", "input": "=T[[#Totals],[Amount]]"}));
    }
    run(&mut s, "sheet.activate", json!({"sheet": "Data"}));
    s
}

fn delete_rows(s: &mut Session, range: &str) {
    run(s, "home.deleteRows", json!({"range": range}));
}

fn check_with_totals(s: &mut Session) {
    let t = table(s);
    assert_eq!(t.range, RangeRef::parse("A1:B3").unwrap(), "header, one blank data row, totals");
    assert!(t.header_row && t.totals_row);
    assert!(blank(&read(s, "Data", "A2")) && blank(&read(s, "Data", "B2")));
    assert_eq!(num(&read(s, "Data", "B3")), 0.0, "the totals cell sums the blank row");
    assert_eq!(num(&read(s, "Report", "A1")), 0.0);
    assert_eq!(num(&read(s, "Report", "A2")), 1.0);
    assert_eq!(num(&read(s, "Report", "A3")), 0.0);
}

#[test]
fn deleting_all_data_rows_keeps_a_blank_row_above_the_totals() {
    let mut s = session(true);
    delete_rows(&mut s, "A2:A4");
    check_with_totals(&mut s);
}

#[test]
fn deleting_all_data_rows_of_a_table_without_totals_keeps_a_blank_row() {
    let mut s = session(false);
    delete_rows(&mut s, "A2:A4");
    let t = table(&s);
    assert_eq!(t.range, RangeRef::parse("A1:B2").unwrap());
    assert!(blank(&read(&mut s, "Data", "B2")));
    assert_eq!(num(&read(&mut s, "Report", "A1")), 0.0);
    assert_eq!(num(&read(&mut s, "Report", "A2")), 1.0);
}

#[test]
fn the_kept_blank_row_survives_save_and_reopen() {
    let mut s = session(true);
    delete_rows(&mut s, "A2:A4");
    let r = run(&mut s, "file.saveBytes", json!({"format": "xlsx"}));
    let b64 = r["base64"].as_str().unwrap().to_string();
    run(&mut s, "file.open", json!({"name": "x.xlsx", "base64": b64}));
    check_with_totals(&mut s);
}

#[test]
fn undo_restores_the_records_in_one_step() {
    let mut s = session(true);
    delete_rows(&mut s, "A2:A4");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(table(&s).range, RangeRef::parse("A1:B5").unwrap());
    assert_eq!(num(&read(&mut s, "Report", "A1")), 60.0);
    assert_eq!(num(&read(&mut s, "Report", "A2")), 3.0);
}

#[test]
fn deleting_some_data_rows_is_unchanged() {
    let mut s = session(true);
    delete_rows(&mut s, "A2:A3");
    assert_eq!(table(&s).range, RangeRef::parse("A1:B3").unwrap());
    assert_eq!(read(&mut s, "Data", "A2").as_str(), Some("c"));
    assert_eq!(num(&read(&mut s, "Report", "A1")), 30.0);
    assert_eq!(num(&read(&mut s, "Report", "A2")), 1.0);
}
