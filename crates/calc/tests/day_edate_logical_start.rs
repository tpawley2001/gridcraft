//! Original synthetic regressions derived from saved CalculateFull observations.
//! No corpus or Excel-produced file bytes; assertions inspect typed values, not XML.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn check(formula: &str, kind: &str, expected: &str) {
    let actual = eval(formula);
    match (kind, actual) {
        ("number", Value::Number(n)) => {
            let want: f64 = expected.parse().unwrap();
            assert!(n.is_finite() && (n - want).abs() <= 1e-12_f64.max(want.abs() * 1e-10), "{formula}: expected {want}, got {n}");
        }
        ("error", Value::Error(e)) => assert_eq!(e.to_string(), expected, "{formula}"),
        ("text", Value::Text(s)) => assert_eq!(s.as_ref(), expected, "{formula}"),
        ("bool", Value::Bool(b)) => assert_eq!(b, expected == "1", "{formula}"),
        (_, other) => panic!("{formula}: expected {kind} {expected}, got {other:?}"),
    }
}

#[test]
fn case_1() {
    for (formula, kind, expected) in [("=EDATE(TRUE,1)", "error", "#VALUE!")] {
        check(formula, kind, expected);
    }
}

#[test]
fn case_2() {
    for (formula, kind, expected) in [
        ("=EDATE(DATE(2024,1,31),-0.9)", "number", "45322"),
        ("=EDATE(DATE(2024,1,31),1.9)", "number", "45351"),
        ("=EDATE(0,1)", "number", "31"),
        ("=EDATE(1,-1)", "error", "#NUM!"),
        ("=EDATE(31,1)", "number", "59"),
        ("=EDATE(60,12)", "number", "425"),
        ("=EDATE(DATE(2024,2,29),12)", "number", "45716"),
        ("=EDATE(DATE(2024,2,29),48)", "number", "46812"),
        ("=EDATE(DATE(9999,12,1),1)", "error", "#NUM!"),
        ("=EDATE(45000.9,1)", "number", "45031"),
    ] {
        check(formula, kind, expected);
    }
}
