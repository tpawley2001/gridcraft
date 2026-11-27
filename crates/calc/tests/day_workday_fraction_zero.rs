//! Original synthetic calculation regressions, specified from saved CalculateFull probes.
//! No Excel-produced file bytes are included. Assertions inspect typed results, not XML.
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

#[test]
fn measured_regressions_and_controls() {
    {
        let formula = "=WORKDAY(DATE(2024,3,1),1.9)";
        let expected: f64 = 45355.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=WORKDAY(DATE(2024,3,1),-1.9)";
        let expected: f64 = 45350.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=WORKDAY(DATE(2024,3,2),1)";
        let expected: f64 = 45355.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=WORKDAY(DATE(2024,3,2),-1)";
        let expected: f64 = 45352.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=WORKDAY(DATE(2024,3,1),1,DATE(2024,3,4))";
        let expected: f64 = 45356.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=WORKDAY(DATE(2024,3,1),1,{45355,45356})";
        let expected: f64 = 45357.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=WORKDAY.INTL(DATE(2024,3,1),1,\"1111111\")";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#VALUE!", "{formula}"),
            other => panic!("{formula}: expected #VALUE!, got {other:?}"),
        }
    }
    {
        let formula = "=WORKDAY.INTL(DATE(2024,3,1),0,\"1111111\")";
        let expected: f64 = 45352.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=WORKDAY.INTL(DATE(2024,3,1),1,\"0000000\")";
        let expected: f64 = 45353.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=WORKDAY.INTL(DATE(2024,3,1),5,11)";
        let expected: f64 = 45358.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=WORKDAY.INTL(DATE(2024,3,1),5,8)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NUM!", "{formula}"),
            other => panic!("{formula}: expected #NUM!, got {other:?}"),
        }
    }
    {
        let formula = "=WORKDAY.INTL(DATE(2024,3,1),5,17)";
        let expected: f64 = 45358.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=WORKDAY.INTL(DATE(2024,3,1),5,18)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NUM!", "{formula}"),
            other => panic!("{formula}: expected #NUM!, got {other:?}"),
        }
    }
}
