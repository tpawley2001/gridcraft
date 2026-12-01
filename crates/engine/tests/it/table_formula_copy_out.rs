//! Copying a formula out of a table qualifies its unqualified structured references with the
//! table's name, as Excel does (upstream issue storytold/gridcraft#3748, PR #3933).

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn run(s: &mut Session, cmd: &str, p: Json) -> Json {
    s.execute(cmd, p).unwrap()
}

fn cell(s: &mut Session, sheet: &str, at: &str, formulas: bool) -> Json {
    s.execute("sheet.read", json!({"sheet": sheet, "range": at, "formulas": formulas})).unwrap()["values"][0][0].clone()
}

fn num(v: &Json) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|t| t.parse().ok())).unwrap_or(f64::NAN)
}

/// Orders on Sheet1!A1:C3 (Qty 2/3, Price 10/20, Amount `=[@Qty]*[@Price]`).
fn orders() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Qty", "Price", "Amount"], [2, 10, null], [3, 20, null]]}));
    run(&mut s, "insert.table", json!({"range": "A1:C3", "header": true, "name": "Orders"}));
    run(&mut s, "range.setValues", json!({"range": "C2", "values": [["=[@Qty]*[@Price]"], ["=[@Qty]*[@Price]"]]}));
    s
}

#[test]
fn pasting_outside_the_table_qualifies_the_references() {
    let mut s = orders();
    run(&mut s, "edit.copy", json!({"range": "C2:C3"}));
    run(&mut s, "edit.paste", json!({"at": "F2"}));
    assert_eq!(cell(&mut s, "Sheet1", "F2", true), json!("=Orders[@Qty]*Orders[@Price]"));
    assert_eq!(cell(&mut s, "Sheet1", "F3", true), json!("=Orders[@Qty]*Orders[@Price]"));
    assert_eq!(num(&cell(&mut s, "Sheet1", "F2", false)), 20.0);
    assert_eq!(num(&cell(&mut s, "Sheet1", "F3", false)), 60.0);
    run(&mut s, "cell.set", json!({"cell": "A2", "input": "5"}));
    assert_eq!(num(&cell(&mut s, "Sheet1", "F2", false)), 50.0);
}

#[test]
fn the_qualified_references_survive_save_and_reopen() {
    let mut s = orders();
    run(&mut s, "edit.copy", json!({"range": "C2:C3"}));
    run(&mut s, "edit.paste", json!({"at": "F2"}));
    let r = run(&mut s, "file.saveBytes", json!({"format": "xlsx"}));
    let b64 = r["base64"].as_str().unwrap().to_string();
    run(&mut s, "file.open", json!({"name": "x.xlsx", "base64": b64}));
    assert_eq!(cell(&mut s, "Sheet1", "F2", true), json!("=Orders[@Qty]*Orders[@Price]"));
    assert_eq!(num(&cell(&mut s, "Sheet1", "F3", false)), 60.0);
}

#[test]
fn pasting_on_another_sheet_qualifies_the_references() {
    let mut s = orders();
    run(&mut s, "edit.copy", json!({"range": "C2"}));
    run(&mut s, "home.insertSheet", json!({"name": "Other"}));
    run(&mut s, "edit.paste", json!({"at": "B2"}));
    assert_eq!(cell(&mut s, "Other", "B2", true), json!("=Orders[@Qty]*Orders[@Price]"));
}

#[test]
fn pasting_inside_the_same_table_keeps_them_unqualified() {
    let mut s = orders();
    run(&mut s, "cell.set", json!({"cell": "C3", "input": "7"}));
    run(&mut s, "edit.copy", json!({"range": "C2"}));
    run(&mut s, "edit.paste", json!({"at": "C3"}));
    assert_eq!(cell(&mut s, "Sheet1", "C3", true), json!("=[@Qty]*[@Price]"));
    assert_eq!(num(&cell(&mut s, "Sheet1", "C3", false)), 60.0);
}

#[test]
fn qualified_sources_are_unchanged() {
    let mut s = orders();
    run(&mut s, "cell.set", json!({"cell": "E1", "input": "=SUM(Orders[Price])"}));
    run(&mut s, "edit.copy", json!({"range": "E1"}));
    run(&mut s, "edit.paste", json!({"at": "H1"}));
    assert_eq!(cell(&mut s, "Sheet1", "H1", true), json!("=SUM(Orders[Price])"));
    assert_eq!(num(&cell(&mut s, "Sheet1", "H1", false)), 30.0);
}
