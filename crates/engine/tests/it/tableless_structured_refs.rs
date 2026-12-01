//! [MS-XLSX] 2.2.2: a structured reference without a table name is only allowed in a cell inside
//! that table, and TRUE/FALSE are not valid names. Both are refused at entry.

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use serde_json::{Value as Json, json};

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Item", "Amount", "Dbl"], ["a", 10, null], ["b", 20, null]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:C3", "name": "T", "header": true})).unwrap();
    s
}

fn value(s: &Session, cell: &str) -> Value {
    s.doc().unwrap().wb.active().unwrap().value(CellRef::parse(cell).unwrap())
}

fn refused(s: &mut Session, cell: &str, input: &str) -> bool {
    s.execute("cell.set", json!({"cell": cell, "input": "keep"})).unwrap();
    let r = s.execute("cell.set", json!({"cell": cell, "input": input}));
    if r.is_ok() {
        return false;
    }
    let msg = format!("{:?}", r.unwrap_err());
    assert!(msg.contains("There's a problem with this formula"), "{input}: {msg}");
    assert_eq!(value(s, cell), Value::Text("keep".into()), "{input}: the cell is unchanged");
    true
}

#[test]
fn tableless_references_outside_a_table_are_refused() {
    let mut s = session();
    for f in ["=[@Amount]*2", "=SUM([Amount])", "=[#Headers]", "=SUM(T[Amount])+[@Item]", "=[[#This Row],[Amount]]"] {
        assert!(refused(&mut s, "F5", f), "{f} outside the table must be refused");
    }
}

#[test]
fn qualified_references_and_text_stay_allowed_outside() {
    let mut s = session();
    for f in ["=SUM(T[Amount])", "=ROWS(T[[#Headers],[Item]])", "=\"[@Amount]\""] {
        assert!(!refused(&mut s, "F5", f), "{f} is valid outside a table");
    }
    assert_eq!(value(&s, "F5"), Value::Text("[@Amount]".into()));
}

#[test]
fn tableless_references_inside_the_table_still_work() {
    let mut s = session();
    s.execute("cell.set", json!({"cell": "C2", "input": "=[@Amount]*2"})).unwrap();
    assert_eq!(value(&s, "C2"), Value::Number(20.0));
    assert_eq!(value(&s, "C3"), Value::Number(40.0));
}

fn err(r: Result<Json, impl std::fmt::Debug>) -> String {
    format!("{:?}", r.expect_err("must be refused"))
}

#[test]
fn true_and_false_are_not_table_names() {
    let mut s = session();
    for n in ["TRUE", "false", "True"] {
        let m = err(s.execute("table.rename", json!({"table": "T", "name": n})));
        assert!(m.contains("not valid"), "{n}: {m}");
    }
    s.execute("table.rename", json!({"table": "T", "name": "TRUEX"})).unwrap();
    s.execute("table.rename", json!({"table": "TRUEX", "name": "_FALSE"})).unwrap();
    s.execute("range.setValues", json!({"range": "H1", "values": [["X"], [1]]})).unwrap();
    let m = err(s.execute("insert.table", json!({"range": "H1:H2", "name": "FALSE", "header": true})));
    assert!(m.contains("not valid"), "{m}");
}

#[test]
fn true_and_false_are_not_defined_names() {
    let mut s = session();
    for n in ["TRUE", "FALSE", "tRuE"] {
        let m = err(s.execute("formulas.defineName", json!({"name": n, "refersTo": "=Sheet1!$A$1"})));
        assert!(m.contains("not valid"), "{n}: {m}");
    }
    s.execute("formulas.defineName", json!({"name": "FALSE1", "refersTo": "=Sheet1!$A$1"})).unwrap();
}
