//! VSTACK / HSTACK keep an error read from a cell (or held inside an array argument) as one element of the result;
//! only a direct scalar error argument collapses the whole result to that error. Expected values are Microsoft
//! Excel's own recalculated answers for the same formulas (measured 2026-11-24).

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn session(cells: &[(&str, &str)]) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    for (cell, input) in cells {
        s.execute("cell.set", json!({"cell": cell, "input": input})).unwrap();
    }
    s
}

fn value(s: &Session, cell: &str) -> Value {
    s.doc().unwrap().wb.sheet(0).unwrap().value(CellRef::parse(cell).unwrap())
}

fn n(x: f64) -> Value {
    Value::Number(x)
}

fn e(err: CellError) -> Value {
    Value::Error(err)
}

/// (source in Z1, or "" for none; formula in B1; Excel's spilled values by cell; cells that must stay empty)
#[allow(clippy::type_complexity)]
fn cases() -> Vec<(&'static str, &'static str, Vec<(&'static str, Value)>, Vec<&'static str>)> {
    vec![
        ("=NA()", "=VSTACK(1,Z1,2)", vec![("B1", n(1.0)), ("B2", e(CellError::NA)), ("B3", n(2.0))], vec!["B4", "C1"]),
        ("=NA()", "=HSTACK(1,Z1,2)", vec![("B1", n(1.0)), ("C1", e(CellError::NA)), ("D1", n(2.0))], vec!["B2", "E1"]),
        ("#DIV/0!", "=VSTACK(1,Z1,2)", vec![("B1", n(1.0)), ("B2", e(CellError::Div0)), ("B3", n(2.0))], vec!["B4"]),
        ("=NA()", "=SUM(IFERROR(HSTACK(1,Z1,2),0))", vec![("B1", n(3.0))], vec!["B2", "C1"]),
        ("", "=VSTACK(1,NA(),2)", vec![("B1", e(CellError::NA))], vec!["B2", "B3"]),
        ("", "=HSTACK(1,NA(),2)", vec![("B1", e(CellError::NA))], vec!["C1", "D1"]),
        ("", "=VSTACK(1,1/0,2)", vec![("B1", e(CellError::Div0))], vec!["B2", "B3"]),
        (
            "",
            "=VSTACK({1;2},{3,4}/0)",
            vec![
                ("B1", n(1.0)),
                ("C1", e(CellError::NA)),
                ("B2", n(2.0)),
                ("C2", e(CellError::NA)),
                ("B3", e(CellError::Div0)),
                ("C3", e(CellError::Div0)),
            ],
            vec!["B4", "D1"],
        ),
    ]
}

#[test]
fn stack_results_match_excel() {
    let mut wrong = Vec::new();
    for (src, formula, want, empty) in cases() {
        let mut cells = vec![("B1", formula)];
        if !src.is_empty() {
            cells.push(("Z1", src));
        }
        let s = session(&cells);
        for (cell, v) in &want {
            let got = value(&s, cell);
            if &got != v {
                wrong.push(format!("Z1 {src:?}, B1 {formula}: {cell} Excel {v:?}, got {got:?}"));
            }
        }
        for cell in &empty {
            let got = value(&s, cell);
            if got != Value::Empty {
                wrong.push(format!("Z1 {src:?}, B1 {formula}: {cell} should be empty, got {got:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} cells differ from Excel:\n{}", wrong.len(), wrong.join("\n"));
}

/// IFERROR over a spilled range with an array fallback works element by element: Excel gives "1,E7,2,E7,E2,E2".
#[test]
fn iferror_over_a_stacked_spill_matches_excel() {
    let s = session(&[
        ("B1", "=VSTACK({1;2},{3,4}/0)"),
        ("G1", r#"=TEXTJOIN(",",FALSE,IFERROR(B1#,"E"&ERROR.TYPE(B1#)))"#),
        ("Z1", "=NA()"),
        ("B10", "=VSTACK(1,Z1,2)"),
        ("G10", r#"=TEXTJOIN(",",FALSE,IFERROR(B10#,"E"&ERROR.TYPE(B10#)))"#),
        ("H10", "=ROWS(B10#)*10+COLUMNS(B10#)"),
        ("I10", "=ERROR.TYPE(B10)"),
    ]);
    assert_eq!(value(&s, "G1"), Value::from("1,E7,2,E7,E2,E2"));
    assert_eq!(value(&s, "G10"), Value::from("1,E7,2"));
    assert_eq!(value(&s, "H10"), n(31.0));
    assert_eq!(value(&s, "I10"), e(CellError::NA));
}
