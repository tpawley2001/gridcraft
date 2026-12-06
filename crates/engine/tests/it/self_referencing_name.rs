//! A defined name whose formula refers to itself (`N = N+1`) is `#NAME?` in Excel (measured on a
//! recalculated file), not an evaluation-depth `#NUM!`. A recursive LAMBDA bound to a name still
//! recurses.

use gridcraft_core::Value;
use gridcraft_engine::Session;
use serde_json::json;

fn v(s: &Session, cell: &str) -> Value {
    s.doc().unwrap().wb.sheets[0].value(gridcraft_core::CellRef::parse(cell).unwrap())
}

#[test]
fn a_name_that_refers_to_itself_is_a_name_error() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("formulas.defineName", json!({"name": "N", "refersTo": "=N+1"})).unwrap();
    let rows = [
        ("=N", Value::Error(gridcraft_core::CellError::Name)),
        ("=ROWS(N)", Value::Error(gridcraft_core::CellError::Name)),
        ("=SUM(N)", Value::Error(gridcraft_core::CellError::Name)),
        ("=ERROR.TYPE(N)", Value::number(5.0)),
        ("=TYPE(N)", Value::number(16.0)),
        ("=ISREF(N)", Value::Bool(false)),
        ("=IFERROR(N&\"\",\"e\")", Value::text("e")),
    ];
    for (i, (f, _)) in rows.iter().enumerate() {
        s.execute("cell.set", json!({"cell": format!("B{}", i + 1), "input": f})).unwrap();
    }
    for (i, (f, want)) in rows.iter().enumerate() {
        assert_eq!(v(&s, &format!("B{}", i + 1)), *want, "{f}");
    }
}

#[test]
fn a_recursive_lambda_name_still_recurses() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("formulas.defineName", json!({"name": "CD", "refersTo": "=LAMBDA(n,IF(n=0,0,CD(n-1)))"})).unwrap();
    s.execute("formulas.defineName", json!({"name": "FACT", "refersTo": "=LAMBDA(n,IF(n<=1,1,n*FACT(n-1)))"})).unwrap();
    s.execute("cell.set", json!({"cell": "A1", "input": "=CD(5)"})).unwrap();
    s.execute("cell.set", json!({"cell": "A2", "input": "=FACT(5)"})).unwrap();
    assert_eq!(v(&s, "A1"), Value::number(0.0));
    assert_eq!(v(&s, "A2"), Value::number(120.0));
}
