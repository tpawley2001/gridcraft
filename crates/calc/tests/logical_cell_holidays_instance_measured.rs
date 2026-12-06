//! A logical cell given as NETWORKDAYS/WORKDAY holidays or as SUBSTITUTE's instance_num, as measured in Microsoft
//! 365 Excel (en-US, CalculateFull) on a synthetic probe workbook (1205zzv). Formulas and Excel's cached values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// U1 blank, U3 TRUE, U4 text "5", U5 ="", U8 text "45000".
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    let u = 20;
    sheet.cells.set(CellRef::new(2, u), Cell::value(Value::Bool(true)));
    sheet.cells.set(CellRef::new(3, u), Cell::value(Value::from("5")));
    sheet.cells.set(CellRef::new(4, u), Cell::formula(Formula::new("=\"\"")));
    sheet.cells.set(CellRef::new(7, u), Cell::value(Value::from("45000")));
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn err(f: &str, want: CellError) {
    assert_eq!(eval(f), Value::Error(want), "{f}");
}

fn num(f: &str, want: f64) {
    assert_eq!(eval(f), Value::Number(want), "{f}");
}

fn text(f: &str, want: &str) {
    assert_eq!(eval(f), Value::from(want), "{f}");
}

#[test]
fn logical_holiday_cell_is_value() {
    err("=NETWORKDAYS(45000,45010,U3)", CellError::Value);
    err("=WORKDAY(45000,5,U3)", CellError::Value);
}

#[test]
fn substitute_logical_instance_cell_is_value() {
    err("=SUBSTITUTE(\"aaa\",\"a\",\"b\",U3)", CellError::Value);
}

#[test]
fn rows_that_already_match_stay() {
    for f in ["=NETWORKDAYS(45000,45010,U1)", "=NETWORKDAYS(45000,45010,U1:U1)", "=NETWORKDAYS(45000,45010,U4)"] {
        num(f, 8.0);
    }
    num("=NETWORKDAYS(45000,45010,U8)", 7.0);
    for f in ["=WORKDAY(45000,5,U1)", "=WORKDAY(45000,5,U1:U1)", "=WORKDAY(45000,5,U4)", "=WORKDAY(45000,5,U8)"] {
        num(f, 45007.0);
    }
    err("=NETWORKDAYS(45000,45010,U5)", CellError::Value);
    err("=WORKDAY(45000,5,U5)", CellError::Value);
    text("=SUBSTITUTE(\"aaa\",\"a\",\"b\",U4)", "aaa");
    text("=SUBSTITUTE(\"aaa\",\"a\",\"b\",U8)", "aaa");
    err("=SUBSTITUTE(\"aaa\",\"a\",\"b\",U1)", CellError::Value);
    err("=SUBSTITUTE(\"aaa\",\"a\",\"b\",U5)", CellError::Value);
}
