//! MULTINOMIAL given a lone text cell or a union, and IRR of a lone ="" cell, as measured in Microsoft 365 Excel
//! (en-US, CalculateFull) on a synthetic probe workbook (1205zzu). Formulas and Excel's cached values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// U1 blank, U2 "x", U3 TRUE, U4 text "5", U5 ="", U6 6.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    let u = 20;
    sheet.cells.set(CellRef::new(1, u), Cell::value(Value::from("x")));
    sheet.cells.set(CellRef::new(2, u), Cell::value(Value::Bool(true)));
    sheet.cells.set(CellRef::new(3, u), Cell::value(Value::from("5")));
    sheet.cells.set(CellRef::new(4, u), Cell::formula(Formula::new("=\"\"")));
    sheet.cells.set(CellRef::new(5, u), Cell::value(Value::Number(6.0)));
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn close(f: &str, want: f64) {
    match eval(f) {
        Value::Number(n) => assert!((n - want).abs() <= 1e-9 * want.abs().max(1.0), "{f}: {n} vs {want}"),
        v => panic!("{f}: {v:?} vs {want}"),
    }
}

fn err(f: &str, want: CellError) {
    assert_eq!(eval(f), Value::Error(want), "{f}");
}

#[test]
fn multinomial_lone_text_cell_converts() {
    close("=MULTINOMIAL(U4,2)", 21.0);
    err("=MULTINOMIAL(U5,2)", CellError::Value);
}

#[test]
fn multinomial_union_is_value() {
    err("=MULTINOMIAL((U6,U6),2)", CellError::Value);
}

#[test]
fn multinomial_rows_that_already_match_stay() {
    close("=MULTINOMIAL(U1,2)", 1.0);
    close("=MULTINOMIAL(U1:U1,2)", 1.0);
    err("=MULTINOMIAL(U3,2)", CellError::Value);
}

#[test]
fn irr_lone_empty_text_cell_is_num() {
    err("=IRR(U5)", CellError::Num);
}

#[test]
fn irr_rows_that_already_match_stay() {
    for f in ["=IRR(U1)", "=IRR(U1:U1)", "=IRR(U4)", "=IRR(U3)", "=IRR((U6,U6))"] {
        err(f, CellError::Num);
    }
}
