//! Table Design › Convert to Range: formulas that name the table become ordinary cell references
//! with the same results, instead of #REF!. Upstream storytold/gridcraft#3899 (issue #3749).

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn run(s: &mut Session, cmd: &str, p: Json) -> Json {
    s.execute(cmd, p).unwrap()
}

fn read(s: &mut Session, sheet: &str, range: &str, formulas: bool) -> Json {
    s.execute("sheet.read", json!({"sheet": sheet, "range": range, "formulas": formulas})).unwrap()["values"][0][0].clone()
}

fn num(v: &Json) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|t| t.parse().ok())).unwrap_or(f64::NAN)
}

fn converted() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    run(&mut s, "sheet.rename", json!({"name": "Data"}));
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Item", "Amount", "Qty"], ["a", 10, 1], ["b", 20, 2], ["a", 10, 1]]}));
    run(&mut s, "insert.table", json!({"range": "A1:C4", "name": "T", "header": true}));
    run(&mut s, "cell.set", json!({"cell": "E1", "input": "=SUM(T[Amount])"}));
    run(&mut s, "cell.set", json!({"cell": "E2", "input": "=T[@Qty]*2"}));
    run(&mut s, "home.insertSheet", json!({"name": "Other"}));
    run(&mut s, "cell.set", json!({"sheet": "Other", "cell": "A1", "input": "=SUM(T[Qty])"}));
    run(&mut s, "sheet.activate", json!({"sheet": "Data"}));
    run(&mut s, "table.convertToRange", json!({"table": "T"}));
    s
}

fn check_values(s: &mut Session, e1: f64) {
    assert_eq!(num(&read(s, "Data", "E1", false)), e1);
    assert_eq!(num(&read(s, "Data", "E2", false)), 2.0);
    assert_eq!(num(&read(s, "Other", "A1", false)), 4.0);
}

#[test]
fn formulas_naming_the_table_keep_their_results() {
    let mut s = converted();
    assert!(s.doc().unwrap().wb.sheets.iter().all(|sh| sh.tables.is_empty()));
    for (sheet, cell) in [("Data", "E1"), ("Data", "E2"), ("Other", "A1")] {
        let f = read(&mut s, sheet, cell, true);
        assert!(!f.as_str().unwrap_or("").contains("T["), "{sheet}!{cell} still names the table: {f}");
    }
    check_values(&mut s, 40.0);
}

#[test]
fn the_rewritten_references_still_cover_the_column() {
    let mut s = converted();
    run(&mut s, "cell.set", json!({"cell": "B2", "input": "15"}));
    check_values(&mut s, 45.0);
}

#[test]
fn the_converted_workbook_saves_without_errors() {
    let mut s = converted();
    let r = run(&mut s, "file.saveBytes", json!({"format": "xlsx"}));
    let b64 = r["base64"].as_str().unwrap().to_string();
    run(&mut s, "file.open", json!({"name": "x.xlsx", "base64": b64}));
    check_values(&mut s, 40.0);
}

#[test]
fn undo_brings_the_table_and_its_formulas_back() {
    let mut s = converted();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.doc().unwrap().wb.sheets[0].tables.len(), 1);
    let f = read(&mut s, "Data", "E1", true);
    assert!(f.as_str().unwrap_or("").contains("T[Amount]"), "{f}");
    check_values(&mut s, 40.0);
}
