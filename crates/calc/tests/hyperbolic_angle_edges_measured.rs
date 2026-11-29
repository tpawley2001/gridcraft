//! SINH/COSH overflow, SECH of huge numbers, RADIANS near the largest double and ATANH close to -1, as measured
//! in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn hyperbolic_overflow_is_num() {
    for f in [
        "=SINH(710)",
        "=SINH(710.4)",
        "=SINH(710.5)",
        "=SINH(711)",
        "=SINH(-711)",
        "=COSH(710.4)",
        "=COSH(710.5)",
        "=COSH(711)",
        "=DEGREES(9.99E+307)",
    ] {
        assert_eq!(eval(f), Value::Error(CellError::Num), "{f}");
    }
}

#[test]
fn hyperbolic_and_angle_values_match_excel() {
    let rows: &[(&str, f64)] = &[
        ("=SECH(710)", 0.0),
        ("=SECH(711)", 0.0),
        ("=SECH(10000000000)", 0.0),
        ("=CSCH(711)", 0.0),
        ("=RADIANS(9.99E+307)", 1.7435839227423352e306),
        ("=RADIANS(180)", std::f64::consts::PI),
        ("=RADIANS(360)", std::f64::consts::TAU),
        ("=ATANH(0.999999999999999)", 17.616361586450413),
        ("=ATANH(-0.999999999999999)", -17.616361586450413),
        ("=ATANH(0.5)", 0.5493061443340549),
    ];
    let mut bad = Vec::new();
    for &(f, want) in rows {
        match eval(f) {
            Value::Number(got) if (got - want).abs() <= 1e-12 * want.abs().max(1e-300) || got == want => {}
            other => bad.push(format!("{f}: want {want:e}, got {other:?}")),
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
