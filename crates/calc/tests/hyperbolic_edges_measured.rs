//! ACOSH/ASINH return #NUM! once x*x overflows a double (|x| > sqrt(max) ~ 1.3407807929942596e154), and COTH/CSCH
//! have no 2^27 argument limit, as measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe
//! workbook. Formulas only.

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

fn num(formula: &str, expected: f64) {
    match eval(formula) {
        Value::Number(n) => assert!((n - expected).abs() <= expected.abs() * 1e-14, "{formula}: got {n}, expected {expected}"),
        other => panic!("{formula}: expected {expected}, got {other:?}"),
    }
}

#[test]
fn acosh_asinh_keep_values_up_to_1e154() {
    num("=ACOSH(1E+100)", 230.951_656_479_964_53);
    num("=ASINH(-1E+150)", -346.080_911_129_666_8);
    num("=ACOSH(1E+154)", 355.291_251_501_643);
    num("=ASINH(1E+154)", 355.291_251_501_643);
    num("=ASINH(-1E+154)", -355.291_251_501_643);
}

#[test]
fn acosh_asinh_overflow_to_num_error() {
    for x in ["1.34078079299426E+154", "1.35E+154", "1E+155", "1E+200", "1E+250", "9.99999999999999E+307"] {
        for f in [format!("=ACOSH({x})"), format!("=ASINH({x})"), format!("=ASINH(-{x})")] {
            assert_eq!(eval(&f), Value::Error(CellError::Num), "{f}");
        }
    }
}

#[test]
fn coth_csch_have_no_trig_argument_limit() {
    for x in ["134217728", "2^28", "10000000000"] {
        num(&format!("=COTH({x})"), 1.0);
        assert_eq!(eval(&format!("=CSCH({x})")), Value::Number(0.0), "CSCH({x})");
    }
    assert_eq!(eval("=COTH(0)"), Value::Error(CellError::Div0));
    assert_eq!(eval("=CSCH(0)"), Value::Error(CellError::Div0));
}
