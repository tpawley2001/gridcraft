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

/// Guards measured off schedule first coupon; the prior implementation disagrees.
#[test]
fn off_schedule_first_coupon() {
    {
        let formula = "=ODDFPRICE(DATE(2023,3,15),DATE(2025,11,30),DATE(2022,1,1),DATE(2023,7,1),0.05,0.04,100,2,1)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NUM!", "{formula}"),
            other => panic!("{formula}: expected #NUM!, got {other:?}"),
        }
    }
    {
        let formula = "=ODDFYIELD(DATE(2023,3,15),DATE(2025,11,30),DATE(2022,1,1),DATE(2023,7,1),0.05,100,100,2,1)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NUM!", "{formula}"),
            other => panic!("{formula}: expected #NUM!, got {other:?}"),
        }
    }
    {
        let formula = "=ODDFPRICE(DATE(2023,3,15),DATE(2025,7,1),DATE(2022,1,1),DATE(2023,7,1),0.05,0.04,100,2,1)";
        let expected: f64 = 102.11047568809803;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
}

/// Guards measured regular first period refusal; the prior implementation disagrees.
#[test]
fn regular_first_period_refusal() {
    {
        let formula = "=ODDFPRICE(DATE(2023,2,1),DATE(2025,7,1),DATE(2023,1,1),DATE(2023,7,1),0.05,0.04,100,2,0)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NUM!", "{formula}"),
            other => panic!("{formula}: expected #NUM!, got {other:?}"),
        }
    }
    {
        let formula = "=ODDFYIELD(DATE(2023,2,1),DATE(2025,7,1),DATE(2023,1,1),DATE(2023,7,1),0.05,100,100,2,0)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NUM!", "{formula}"),
            other => panic!("{formula}: expected #NUM!, got {other:?}"),
        }
    }
}

/// Guards measured february first coupon; the prior implementation disagrees.
#[test]
fn february_first_coupon() {
    {
        let formula = "=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),0.05,0.04,100,4,1)";
        let expected: f64 = 100.75149091528777;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=ODDFYIELD(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),0.05,100,100,4,1)";
        // Excel answers 0.04367432759646277: its iteration stops about 1e-10 short of the exact
        // root of the ODDFPRICE equation (0.04367432769601587), by a stopping rule no public source
        // documents. Accept either within 1e-9 absolute (both agree to 9 significant digits).
        let expected: f64 = 0.04367432759646277;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-9, "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),0.05,0.04,100,4,0)";
        let expected: f64 = 100.75640446264788;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
}

/// Guards measured february last coupon; the prior implementation disagrees.
#[test]
fn february_last_coupon() {
    {
        let formula = "=ODDLPRICE(DATE(2024,3,31),DATE(2024,10,15),DATE(2024,2,29),0.05,0.04,100,1,4)";
        let expected: f64 = 100.52244359863063;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=ODDLYIELD(DATE(2024,3,31),DATE(2024,10,15),DATE(2024,2,29),0.05,100,100,1,4)";
        let expected: f64 = 0.04978505061711266;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
    {
        let formula = "=ODDLPRICE(DATE(2024,3,31),DATE(2024,10,15),DATE(2024,2,29),0.05,0.04,100,1,0)";
        let expected: f64 = 100.50745423237267;
        let actual = eval(formula);
        match actual {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
}
