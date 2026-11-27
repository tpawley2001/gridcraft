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

/// Guards measured text next smaller numeric; the prior implementation disagrees.
#[test]
fn text_next_smaller_numeric() {
    {
        let formula = "=XMATCH(\"z\",{1,2,3},-1)";
        let expected: f64 = 3.0;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=XMATCH(\"\",{1,2,3},-1)";
        let expected: f64 = 3.0;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=XLOOKUP(\"z\",{1,2,3},{10,20,30},999,-1)";
        let expected: f64 = 30.0;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
}

/// Guards measured cross type not found controls; the prior implementation disagrees.
#[test]
fn cross_type_not_found_controls() {
    {
        let formula = "=XMATCH(2,{\"a\",\"b\",\"c\"},-1)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#N/A", "{formula}"),
            other => panic!("{formula}: expected #N/A, got {other:?}"),
        }
    }
    {
        let formula = "=XMATCH(\"z\",{1,2,3},1)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#N/A", "{formula}"),
            other => panic!("{formula}: expected #N/A, got {other:?}"),
        }
    }
}
