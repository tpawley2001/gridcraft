//! The intersection operator with a spill reference on the left, `M1# M2`. M1 spills SEQUENCE(3)
//! into M1:M3, so `M1#` is M1:M3 and the results follow from the operator (ECMA-376 Part 1,
//! 18.17.2.2: the cells both references cover; none -> #NULL!).

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

/// (cell, formula, expected)
const CASES: &[(&str, &str, Result<f64, &str>)] = &[
    ("B1", "ROWS(M1# M2)", Ok(1.0)),
    ("B2", "SUM(M1# M2:M9)", Ok(5.0)),
    ("B3", "ROWS(M1# 2:3)", Ok(2.0)),
    ("B4", "SUM(M1# M:M)", Ok(6.0)),
    ("B5", "(M1# C1)", Err("#NULL!")),
    ("B6", "SUM(Sheet1!M1# M3)", Ok(3.0)),
];

#[test]
fn spill_ref_intersections_evaluate() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "M1", "input": "=SEQUENCE(3)"})).unwrap();
    for (cell, f, _) in CASES {
        s.execute("cell.set", json!({"cell": cell, "input": format!("={f}")})).unwrap();
    }
    let sheet = s.doc().unwrap().wb.sheet(0).unwrap();
    let mut wrong = Vec::new();
    for (cell, f, want) in CASES {
        let got = sheet.value(CellRef::parse(cell).unwrap());
        let ok = match (want, &got) {
            (Ok(w), Value::Number(n)) => (n - w).abs() <= 1e-9,
            (Err(w), Value::Error(e)) => e.to_string() == *w,
            _ => false,
        };
        if !ok {
            wrong.push(format!("{cell} ={f}: want {want:?}, got {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
