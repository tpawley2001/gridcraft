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
    for (formula, kind, expected) in [
        ("=POWER(10,7.5)-EXP((7.5)*LN(10))", "number", "0"),
        ("=POWER(3,15.5)-EXP((15.5)*LN(3))", "number", "0"),
        ("=POWER(7,15.5)-EXP((15.5)*LN(7))", "number", "0"),
        ("=POWER(100,7.5)-EXP((7.5)*LN(100))", "number", "0"),
        ("=POWER(100,15.5)-EXP((15.5)*LN(100))", "number", "0"),
        ("=POWER(100,2.5)-EXP((2.5)*LN(100))", "number", "0"),
    ] {
        check(formula, kind, expected);
    }
}

#[test]
fn case_2() {
    for (formula, kind, expected) in [
        ("=POWER(10,7.5)-31622776.6", "number", "1.6838870942592621E-3"),
        ("=10^7.5-31622776.6", "number", "1.6838870942592621E-3"),
        ("=POWER(10,7.5)-SQRT(10^15)", "number", "9.6857547760009766E-8"),
        ("=POWER(10,7.25)-SQRT(SQRT(10^29))", "number", "3.3527612686157227E-8"),
    ] {
        check(formula, kind, expected);
    }
}
