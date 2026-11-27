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
        let formula = "=DATEDIF(DATE(2024,2,29),DATE(2025,3,1),\"YD\")";
        let expected: f64 = 0.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=DATEDIF(DATE(2023,1,31),DATE(2023,3,1),\"YD\")";
        let expected: f64 = 29.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=DATEDIF(DATE(2024,1,31),DATE(2024,3,1),\"MD\")";
        let expected: f64 = -1.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=DATEDIF(DATE(2024,2,29),DATE(2025,2,28),\"Y\")";
        let expected: f64 = 0.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=DATEDIF(DATE(2024,2,29),DATE(2025,2,28),\"YD\")";
        let expected: f64 = 365.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=DATEDIF(DATE(2023,3,1),DATE(2024,2,29),\"YD\")";
        let expected: f64 = 365.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=DATEDIF(DATE(2023,6,15),DATE(2024,6,14),\"YM\")";
        let expected: f64 = 11.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=DATEDIF(DATE(2023,6,15),DATE(2024,6,14),\"MD\")";
        let expected: f64 = 30.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=DATEDIF(DATE(2023,6,15),DATE(2024,6,14),\"YD\")";
        let expected: f64 = 365.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=DATEDIF(DATE(2024,3,31),DATE(2024,4,30),\"M\")";
        let expected: f64 = 0.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=DATEDIF(DATE(2024,3,31),DATE(2024,4,30),\"MD\")";
        let expected: f64 = 30.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
}
