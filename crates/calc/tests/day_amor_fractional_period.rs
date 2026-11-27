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

/// Guards measured negative fraction rejected; the prior implementation disagrees.
#[test]
fn negative_fraction_rejected() {
    {
        let formula = "=AMORLINC(1000,DATE(2023,1,1),DATE(2023,7,1),100,-0.5,0.2,0)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NUM!", "{formula}"),
            other => panic!("{formula}: expected #NUM!, got {other:?}"),
        }
    }
    {
        let formula = "=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,7,1),100,-0.5,0.2,0)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NUM!", "{formula}"),
            other => panic!("{formula}: expected #NUM!, got {other:?}"),
        }
    }
}

/// Guards measured positive fraction is not period zero; the prior implementation disagrees.
#[test]
fn positive_fraction_is_not_period_zero() {
    {
        let formula = "=AMORLINC(1000,DATE(2023,1,1),DATE(2023,7,1),100,0.5,0.2,0)";
        let expected: f64 = 200.0;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=AMORLINC(1000,DATE(2023,1,1),DATE(2023,7,1),100,1.5,0.2,0)";
        let expected: f64 = 200.0;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,7,1),100,0.5,0.2,0)";
        let expected: f64 = 0.0;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,7,1),100,1.5,0.2,0)";
        let expected: f64 = 320.0;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
}
