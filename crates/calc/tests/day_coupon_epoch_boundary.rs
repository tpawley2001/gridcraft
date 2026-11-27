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

/// Guards measured early coupon day counts; the prior implementation disagrees.
#[test]
fn early_coupon_day_counts() {
    {
        let formula = "=COUPDAYBS(1,DATE(2025,6,30),2,0)";
        let expected: f64 = 1.0;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=COUPDAYS(1,DATE(2025,6,30),2,0)";
        let expected: f64 = 180.0;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=COUPDAYSNC(1,DATE(2025,6,30),2,0)";
        let expected: f64 = 179.0;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=COUPDAYBS(365,DATE(2025,6,30),2,0)";
        let expected: f64 = 180.0;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
}

/// Guards measured early coupon dates and num guard; the prior implementation disagrees.
#[test]
fn early_coupon_dates_and_num_guard() {
    {
        let formula = "=COUPNCD(1,DATE(2025,6,30),2,0)";
        let expected: f64 = 182.0;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=COUPPCD(1,DATE(2025,6,30),2,0)";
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
        let formula = "=COUPNUM(1,DATE(2025,6,30),2,0)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NUM!", "{formula}"),
            other => panic!("{formula}: expected #NUM!, got {other:?}"),
        }
    }
}
