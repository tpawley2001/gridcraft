//! Find & Replace never turns a formula into text: a replacement that would leave a formula Excel
//! refuses is itself refused, and nothing changes.

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use serde_json::json;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn input(s: &Session, cell: &str) -> String {
    s.doc().unwrap().wb.active().unwrap().input_text(CellRef::parse(cell).unwrap())
}

fn value(s: &Session, cell: &str) -> Value {
    s.doc().unwrap().wb.active().unwrap().value(CellRef::parse(cell).unwrap())
}

fn replace(s: &mut Session, what: &str, with: &str) -> Result<serde_json::Value, String> {
    s.execute("edit.replace", json!({"what": what, "with": with, "within": "sheet"})).map_err(|e| format!("{e:?}"))
}

#[test]
fn replace_that_names_a_missing_table_is_refused() {
    let mut s = session();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Item", "Sales"], ["a", 10], ["b", 20]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B3", "name": "Sales", "header": true})).unwrap();
    s.execute("cell.set", json!({"cell": "F2", "input": "=SUM(Sales[Item])"})).unwrap();
    s.execute("cell.set", json!({"cell": "F3", "input": "Sales"})).unwrap();
    let e = replace(&mut s, "Sales", "Nope").expect_err("the replacement breaks F2's formula");
    assert!(e.contains("There's a problem with this formula"), "{e}");
    assert_eq!(input(&s, "F2"), "=SUM(Sales[Item])", "F2 keeps its formula");
    assert!(s.doc().unwrap().wb.active().unwrap().cell(CellRef::parse("F2").unwrap()).unwrap().formula.is_some());
    assert_eq!(input(&s, "F3"), "Sales", "nothing else was replaced");
    assert_eq!(input(&s, "B1"), "Sales");
    assert!(s.doc().unwrap().wb.active().unwrap().tables.iter().any(|t| t.name == "Sales"));
}

#[test]
fn replace_that_breaks_formula_syntax_is_refused() {
    let mut s = session();
    s.execute("range.setValues", json!({"range": "B2", "values": [[10], [20]]})).unwrap();
    s.execute("cell.set", json!({"cell": "F4", "input": "=SUM(B2:B3)"})).unwrap();
    let e = replace(&mut s, "(", "").expect_err("=SUMB2:B3) is not a formula");
    assert!(e.contains("There's a problem with this formula"), "{e}");
    assert_eq!(input(&s, "F4"), "=SUM(B2:B3)");
    assert_eq!(value(&s, "F4"), Value::Number(30.0));
}

#[test]
fn valid_formula_replacements_and_plain_text_still_work() {
    let mut s = session();
    s.execute("range.setValues", json!({"range": "B2", "values": [[10], [20]]})).unwrap();
    s.execute("cell.set", json!({"cell": "F4", "input": "=SUM(B2:B3)"})).unwrap();
    let r = replace(&mut s, "SUM", "MAX").unwrap();
    assert_eq!(r["replaced"], 1);
    assert_eq!(input(&s, "F4"), "=MAX(B2:B3)");
    assert_eq!(value(&s, "F4"), Value::Number(20.0));

    let mut t = session();
    t.execute("cell.set", json!({"cell": "A1", "input": "a(b"})).unwrap();
    replace(&mut t, "(", "").unwrap();
    assert_eq!(value(&t, "A1"), Value::Text("ab".into()));
}
