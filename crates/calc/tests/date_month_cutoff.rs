//! DATE month argument of 32767 or more is #NUM!; a fractional day below -32768 is capped to
//! 32767 like any other out-of-range day. Expected values measured from Excel's CalculateFull results
//! (synthetic probe workbook); no Excel-produced bytes are included here.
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

fn assert_number(formula: &str, expected: f64) {
    match eval(formula) {
        Value::Number(n) => assert!((n - expected).abs() < 1e-9, "{formula}: expected {expected}, got {n}"),
        other => panic!("{formula}: expected {expected}, got {other:?}"),
    }
}

fn assert_num_error(formula: &str) {
    match eval(formula) {
        Value::Error(e) => assert_eq!(e, CellError::Num, "{formula}"),
        other => panic!("{formula}: expected #NUM!, got {other:?}"),
    }
}

#[test]
fn month_below_32767_normalizes() {
    assert_number("=DATE(2024,30000,1)", 958367.0);
    assert_number("=DATE(2024,32766,1)", 1042555.0);
    assert_number("=DATE(2024,32766.5,1)", 1042555.0);
    assert_number("=MONTH(DATE(2024,32766,1))", 6.0);
    assert_number("=DATE(2024,-1000,1)", 14824.0);
}

#[test]
fn month_of_32767_or_more_is_num_error() {
    for f in ["=DATE(2024,32767,1)", "=DATE(2024,32768,1)", "=DATE(2024,65536,1)", "=MONTH(DATE(2024,32767,1))", "=DATE(2024,-32769,1)"] {
        assert_num_error(f);
    }
}

#[test]
fn fractional_day_below_minus_32768_is_capped() {
    assert_number("=DATE(2024,1,-32768)", 12523.0);
    assert_number("=DATE(2024,1,-32768.5)", 78058.0);
    assert_number("=YEAR(DATE(2024,1,-32768.5))", 2113.0);
    assert_number("=MONTH(DATE(2024,1,-32768.5))", 9.0);
    assert_number("=DAY(DATE(2024,1,-32768.5))", 17.0);
}
