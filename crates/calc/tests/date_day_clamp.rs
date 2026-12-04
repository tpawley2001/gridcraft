//! DATE with a day argument outside -32768..=32767: Excel treats it as 32767 at any size,
//! negative ones included. Expected values measured from Excel's CalculateFull results
//! (synthetic probe workbook); no Excel-produced bytes are included here.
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

fn assert_number(formula: &str, expected: f64) {
    match eval(formula) {
        Value::Number(n) => assert!((n - expected).abs() < 1e-9, "{formula}: expected {expected}, got {n}"),
        other => panic!("{formula}: expected {expected}, got {other:?}"),
    }
}

#[test]
fn large_positive_day_is_capped_at_any_size() {
    for f in
        ["=DATE(2024,1,32767)", "=DATE(2024,1,32768)", "=DATE(2024,1,2^30)", "=DATE(2024,1,2^31)", "=DATE(2024,1,2^31+0.5)", "=DATE(2024,1,1E+15)"]
    {
        assert_number(f, 78058.0);
    }
}

#[test]
fn day_below_minus_32768_acts_as_plus_32767() {
    assert_number("=DATE(2024,1,-32768)", 12523.0);
    for f in ["=DATE(2024,1,-32769)", "=DATE(2024,1,-45291)", "=DATE(2024,1,-2^31-1)", "=DATE(2024,1,-10000000000)"] {
        assert_number(f, 78058.0);
    }
}

#[test]
fn parts_of_a_capped_date() {
    assert_number("=YEAR(DATE(2024,1,2^31))", 2113.0);
    assert_number("=MONTH(DATE(2024,1,2^31))", 9.0);
    assert_number("=DAY(DATE(2024,1,2^31))", 17.0);
    assert_number("=MONTH(DATE(2024,1,-2^31))", 9.0);
}
