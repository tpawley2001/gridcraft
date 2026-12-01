//! Table names and defined names share one namespace (ECMA-376 Part 1, 18.5.1.2 `displayName`):
//! a defined name may not reuse a table's name, whatever its case or scope.

use gridcraft_engine::Session;
use serde_json::json;

const EXISTS: &str = "The name entered already exists. Enter a unique name.";

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Item", "Amount"], ["a", 10], ["b", 20]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B3", "name": "Sales", "header": true})).unwrap();
    s
}

fn names(s: &Session) -> Vec<String> {
    let mut v: Vec<String> = s.doc().unwrap().wb.names.iter().map(|n| n.name.clone()).collect();
    v.sort();
    v
}

#[test]
fn define_name_refuses_a_table_name_in_any_case_and_scope() {
    let mut s = session();
    for (name, scope) in [("Sales", "Workbook"), ("sales", "Workbook"), ("SALES", "Sheet1")] {
        let r = s.execute("formulas.defineName", json!({"name": name, "scope": scope, "refersTo": "=Sheet1!$D$1"}));
        let msg = format!("{:?}", r.expect_err("a table already has this name"));
        assert!(msg.contains(EXISTS), "{name}/{scope}: {msg}");
    }
    assert!(names(&s).is_empty(), "nothing was defined: {:?}", names(&s));
    // Different names next to the table stay fine.
    for name in ["Sales_", "SalesX", "My.Sales"] {
        s.execute("formulas.defineName", json!({"name": name, "refersTo": "=Sheet1!$D$1"})).unwrap();
    }
    assert_eq!(names(&s), vec!["My.Sales", "SalesX", "Sales_"]);
}

#[test]
fn name_manager_edit_cannot_rename_to_a_table_name() {
    let mut s = session();
    s.execute("formulas.defineName", json!({"name": "Rate", "refersTo": "=Sheet1!$D$1"})).unwrap();
    let r = s.execute("formulas.defineName", json!({"oldName": "Rate", "name": "sAlEs", "refersTo": "=Sheet1!$D$1"}));
    let msg = format!("{:?}", r.expect_err("a table already has this name"));
    assert!(msg.contains(EXISTS), "{msg}");
    assert_eq!(names(&s), vec!["Rate"], "the old name is kept");
}

#[test]
fn create_from_selection_skips_a_label_that_names_a_table() {
    let mut s = session();
    s.execute("range.setValues", json!({"range": "D1", "values": [["Sales", "Cost"], [1, 2], [3, 4]]})).unwrap();
    let r = s.execute("formulas.createFromSelection", json!({"range": "D1:E3", "top": true, "replace": true})).unwrap();
    assert_eq!(r["created"], json!(1), "{r}");
    assert_eq!(r["skipped"], json!(["Sales"]), "{r}");
    assert_eq!(names(&s), vec!["Cost"]);
}
