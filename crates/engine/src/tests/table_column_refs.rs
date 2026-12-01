//! A reference to a table column an edit removes becomes #REF!, and only that table's: an
//! unqualified `[@Col]` belongs to the table it sits in (storytold/gridcraft#3754).

use super::s;
use crate::Session;
use serde_json::{Value as Json, json};

fn run(s: &mut Session, cmd: &str, p: Json) -> Json {
    s.execute(cmd, p).unwrap()
}

fn read(s: &mut Session, at: &str, formulas: bool) -> Json {
    run(s, "sheet.read", json!({"range": at, "formulas": formulas}))["values"][0][0].clone()
}

fn formula(s: &mut Session, at: &str) -> String {
    read(s, at, true).as_str().unwrap_or_default().to_string()
}

fn refers_to(s: &mut Session, name: &str) -> String {
    let names = run(s, "formulas.nameManager", json!({}));
    let n = names.as_array().unwrap().iter().find(|n| n["name"] == name).unwrap().clone();
    n["refersTo"].as_str().unwrap_or_default().to_string()
}

#[test]
fn deleting_one_tables_column_leaves_a_same_named_column_of_a_neighbour_table_alone() {
    let mut s = s();
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Key", "Amount"], ["a", 1], ["b", 2]]}));
    run(&mut s, "insert.table", json!({"range": "A1:B3", "header": true, "name": "Left"}));
    run(&mut s, "range.setValues", json!({"range": "F1", "values": [["Key", "Amount", "Twice"], ["c", 10], ["d", 20]]}));
    run(&mut s, "insert.table", json!({"range": "F1:H3", "header": true, "name": "Right"}));
    run(&mut s, "cell.set", json!({"cell": "H2", "input": "=[@Amount]*2"}));
    run(&mut s, "cell.set", json!({"cell": "J1", "input": "=SUM(Left[Amount])"}));
    let before = formula(&mut s, "H2");
    assert!(before.contains("Amount"), "{before}");
    run(&mut s, "home.deleteColumns", json!({"cols": "B:B"}));
    // Right moved one column left; its own [@Amount] still reads its own column.
    assert_eq!(formula(&mut s, "G2"), before);
    assert_eq!(read(&mut s, "G2", false).as_f64(), Some(20.0));
    assert_eq!(formula(&mut s, "I1"), "=SUM(#REF!)");
}

#[test]
fn resizing_a_table_turns_references_to_the_columns_it_drops_into_ref_errors() {
    let mut s = s();
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Item", "Amount", "Tax"], ["a", 10, 1], ["b", 20, 2]]}));
    run(&mut s, "insert.table", json!({"range": "A1:C3", "header": true, "name": "T"}));
    run(&mut s, "cell.set", json!({"cell": "E1", "input": "=SUM(T[Tax])"}));
    run(&mut s, "cell.set", json!({"cell": "E2", "input": "=SUM(T[[Amount]:[Tax]])"}));
    run(&mut s, "cell.set", json!({"cell": "E3", "input": "=SUM(T[Amount])"}));
    run(&mut s, "formulas.defineName", json!({"name": "TaxCol", "refersTo": "=T[Tax]"}));
    run(&mut s, "table.resize", json!({"table": "T", "range": "A1:B3"}));
    assert_eq!(formula(&mut s, "E1"), "=SUM(#REF!)");
    assert_eq!(formula(&mut s, "E2"), "=SUM(#REF!)");
    assert!(read(&mut s, "E1", false).to_string().contains("#REF!"));
    assert_eq!(formula(&mut s, "E3"), "=SUM(T[Amount])");
    assert_eq!(read(&mut s, "E3", false).as_f64(), Some(30.0));
    assert_eq!(refers_to(&mut s, "TaxCol"), "=#REF!");
    // One undo brings the column and every reference back.
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(formula(&mut s, "E1"), "=SUM(T[Tax])");
    assert_eq!(formula(&mut s, "E2"), "=SUM(T[[Amount]:[Tax]])");
    assert_eq!(refers_to(&mut s, "TaxCol"), "=T[Tax]");
}
