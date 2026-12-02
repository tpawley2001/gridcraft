//! Renaming a sheet-scoped defined name (Name Manager > Edit) renames every reference to it, the
//! sheet-qualified form `Two!Rate` included; references to other names of the same text stay.

use gridcraft_engine::Session;
use serde_json::{Value, json};

fn formula(s: &mut Session, sheet: &str, cell: &str) -> Value {
    s.execute("cell.get", json!({"cell": cell, "sheet": sheet})).unwrap()["formula"].clone()
}

fn name_formula(s: &Session, name: &str) -> Option<String> {
    s.doc().unwrap().wb.names.iter().find(|n| n.name == name).map(|n| n.formula.clone())
}

/// Workbook `Rate` = Sheet1!$A$1, `Rate` scoped to `local` = local!$A$1, formulas on both sheets.
fn session(local: &str) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [[1]]})).unwrap();
    s.execute("formulas.defineName", json!({"name": "Rate", "refersTo": "=Sheet1!$A$1"})).unwrap();
    s.execute("home.insertSheet", json!({"name": local})).unwrap();
    let q = if local.contains(' ') { format!("'{local}'") } else { local.to_string() };
    s.execute("range.setValues", json!({"range": "A1", "values": [[5]]})).unwrap();
    s.execute("formulas.defineName", json!({"name": "Rate", "refersTo": format!("={q}!$A$1"), "scope": local})).unwrap();
    s.execute("cell.set", json!({"cell": "B1", "input": "=Rate*2"})).unwrap();
    s.execute("cell.set", json!({"cell": "B2", "input": format!("=Sheet1!Rate+{q}!Rate")})).unwrap();
    s.execute("formulas.defineName", json!({"name": "Both", "refersTo": format!("={q}!Rate+1")})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    s.execute("cell.set", json!({"cell": "B1", "input": "=Rate*3"})).unwrap();
    s.execute("cell.set", json!({"cell": "B2", "input": format!("={q}!Rate")})).unwrap();
    s.execute("formulas.defineName", json!({"name": "Fee", "refersTo": format!("={q}!$A$1"), "scope": local, "oldName": "Rate", "oldScope": local}))
        .unwrap();
    s
}

#[test]
fn renaming_a_sheet_name_renames_its_qualified_references() {
    let mut s = session("Two");
    assert_eq!(formula(&mut s, "Two", "B2"), json!("=Sheet1!Rate+Two!Fee"));
    assert_eq!(formula(&mut s, "Sheet1", "B2"), json!("=Two!Fee"));
    assert_eq!(name_formula(&s, "Both").as_deref(), Some("Two!Fee+1"));
}

#[test]
fn renaming_a_sheet_name_with_a_quoted_sheet_renames_its_qualified_references() {
    let mut s = session("My Sheet");
    assert_eq!(formula(&mut s, "My Sheet", "B2"), json!("=Sheet1!Rate+'My Sheet'!Fee"));
    assert_eq!(formula(&mut s, "Sheet1", "B2"), json!("='My Sheet'!Fee"));
}

#[test]
fn renaming_a_sheet_name_leaves_the_workbook_name_alone() {
    // Controls: the bare name on its own sheet is renamed (works today); the workbook `Rate` read
    // from Sheet1 is another name and stays.
    let mut s = session("Two");
    assert_eq!(formula(&mut s, "Two", "B1"), json!("=Fee*2"));
    assert_eq!(formula(&mut s, "Sheet1", "B1"), json!("=Rate*3"));
    assert_eq!(name_formula(&s, "Rate").as_deref(), Some("Sheet1!$A$1"));
}
