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

/// Guards measured zero probability aliases; the prior implementation disagrees.
#[test]
fn zero_probability_aliases() {
    {
        let formula = "=T.INV.2T(0,1)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#DIV/0!", "{formula}"),
            other => panic!("{formula}: expected #DIV/0!, got {other:?}"),
        }
    }
    {
        let formula = "=T.INV.2T(0,2)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NUM!", "{formula}"),
            other => panic!("{formula}: expected #NUM!, got {other:?}"),
        }
    }
    {
        let formula = "=TINV(0,1)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#DIV/0!", "{formula}"),
            other => panic!("{formula}: expected #DIV/0!, got {other:?}"),
        }
    }
}

/// Guards measured above one signed results; the prior implementation disagrees.
#[test]
fn above_one_signed_results() {
    {
        let formula = "=T.INV.2T(1.1,2)";
        let expected: f64 = -0.14213381090374075;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=T.INV.2T(1.00001,2)";
        let expected: f64 = -1.4142135624530703e-05;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=TINV(1.1,2)";
        let expected: f64 = -0.14213381090374075;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
}
