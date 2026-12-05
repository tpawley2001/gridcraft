//! FIXED and DOLLAR edges measured from Excel's CalculateFull results (synthetic probe workbook; no
//! Excel-produced bytes are included): a DOLLAR result too large to write out is #VALUE! (as FIXED), and
//! FIXED's decimals argument written but left empty means the default 2.
use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// A1 = number, B1 = decimals, formula in C1.
fn eval(x: f64, d: Option<f64>, formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 0), Cell::value(Value::Number(x)));
    if let Some(d) = d {
        sheet.cells.set(CellRef::new(0, 1), Cell::value(Value::Number(d)));
    }
    sheet.cells.set(CellRef::new(0, 2), Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(CellRef::new(0, 2))
}

#[test]
fn dollar_too_large_is_value_error() {
    assert_eq!(eval(0.0, None, "=DOLLAR(1E+300,0)"), Value::Error(CellError::Value));
    for d in [-129.0, -128.0, -3.0, -1.9, -1.0, 0.0, 1.9, 2.0, 10.0, 99.0, 127.0, 128.0] {
        assert_eq!(eval(9.99999999999999e307, Some(d), "=DOLLAR(A1,B1)"), Value::Error(CellError::Value), "decimals {d}");
        assert_eq!(eval(9.99999999999999e307, Some(d), "=FIXED(A1,B1)"), Value::Error(CellError::Value), "decimals {d}");
    }
    assert_eq!(eval(0.0, None, "=FIXED(1E+300,0)"), Value::Error(CellError::Value));
}

#[test]
fn fixed_empty_decimals_means_two() {
    assert_eq!(eval(0.0, None, "=FIXED(1234.5,,TRUE)"), Value::from("1234.50"));
    assert_eq!(eval(0.0, None, "=FIXED(1234.5)"), Value::from("1,234.50"));
    assert_eq!(eval(0.0, None, "=FIXED(1234.5,1,2)"), Value::from("1234.5"));
    assert_eq!(eval(0.0, None, "=DOLLAR(1234.5)"), Value::from("$1,234.50"));
}

#[test]
fn unchanged_neighbours() {
    // Already right before this change (same probe): keep them.
    assert_eq!(eval(-1234.5678, Some(-1.0), "=FIXED(A1,B1)"), Value::from("-1,230"));
    assert_eq!(eval(-1234.5678, Some(-1.0), "=DOLLAR(A1,B1)"), Value::from("($1,230)"));
    assert_eq!(eval(0.0, None, "=DOLLAR(-0.0001,2)"), Value::from("($0.00)"));
    assert_eq!(eval(0.0, None, "=FIXED(-0.0001,2)"), Value::from("0.00"));
    assert_eq!(eval(0.0, None, "=FIXED(TRUE,1)"), Value::from("1.0"));
    assert_eq!(eval(0.0, None, "=DOLLAR(\"$5\",0)"), Value::from("$5"));
}
