//! Synthetic formula regressions. Expected results were read from the saved Excel
//! CalculateFull probe calcprobes1125b (2026-11-25/26); no workbook bytes are embedded.
//! These tests evaluate formulas in memory and inspect no XML.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// Evaluate a formula in a fresh default (1900-system) synthetic workbook.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

/// Guards measured explicit korean locale; the prior implementation disagrees.
#[test]
fn explicit_korean_locale() {
    assert_eq!(eval("=TEXT(DATE(2026,4,6),\"[$-412]dddd\")"), Value::Text("월요일".into()), "=TEXT(DATE(2026,4,6),\"[$-412]dddd\")");
    assert_eq!(eval("=TEXT(DATE(2026,4,6),\"[$-ko-KR]ddd\")"), Value::Text("월".into()), "=TEXT(DATE(2026,4,6),\"[$-ko-KR]ddd\")");
    assert_eq!(eval("=TEXT(DATE(2026,4,6),\"[$-412]mmmm\")"), Value::Text("4월".into()), "=TEXT(DATE(2026,4,6),\"[$-412]mmmm\")");
}

/// Guards measured weekday a tokens; the prior implementation disagrees.
#[test]
fn weekday_a_tokens() {
    assert_eq!(eval("=TEXT(DATE(2026,4,6),\"aaa\")"), Value::Text("Mon".into()), "=TEXT(DATE(2026,4,6),\"aaa\")");
    assert_eq!(eval("=TEXT(DATE(2026,4,6),\"[$-412]aaaa\")"), Value::Text("월요일".into()), "=TEXT(DATE(2026,4,6),\"[$-412]aaaa\")");
}

