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
        let formula = "=ACCRINT(DATE(2023,1,1),DATE(2023,7,1),DATE(2023,10,1),0.1,1000,2,1,TRUE)";
        let expected: f64 = 75.41436464088397;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=ACCRINT(DATE(2023,1,1),DATE(2023,7,1),DATE(2023,10,1),0.1,1000,2,2,TRUE)";
        let expected: f64 = 75.55555555555556;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=ACCRINT(DATE(2023,1,1),DATE(2023,7,1),DATE(2023,10,1),0.1,1000,2,3,TRUE)";
        let expected: f64 = 75.2054794520548;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
}
