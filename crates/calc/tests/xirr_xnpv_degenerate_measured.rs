//! XIRR, XNPV and the discount-security functions on degenerate inputs, as measured in Microsoft 365 Excel
//! (en-US, 1900 date system, CalculateFull) on synthetic probe workbooks. Formulas and values only.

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

#[test]
fn xirr_single_flow_is_na() {
    assert_eq!(eval("=XIRR(1,1)"), Value::Error(CellError::NA));
}

#[test]
fn xirr_two_flows_without_sign_change_is_num() {
    assert_eq!(eval("=ERROR.TYPE(XIRR({100,50},{39448,39813}))"), Value::Number(6.0));
    assert_eq!(eval("=XIRR({100,50},{39448,39813})"), Value::Error(CellError::Num));
}

#[test]
fn xnpv_date_zero_is_num() {
    assert_eq!(eval("=XNPV(0.09,{-10000,2750,4250},{0,60,300})"), Value::Error(CellError::Num));
}

#[test]
fn disc_invalid_basis_beats_blank_settlement() {
    assert_eq!(eval("=DISC(,DATE(2025,6,1),97,100,9)"), Value::Error(CellError::Num));
}

#[test]
fn blank_settlement_with_valid_or_omitted_basis_stays_na() {
    assert_eq!(eval("=DISC(,DATE(2025,6,1),97,100)"), Value::Error(CellError::NA));
}

#[test]
fn yielddisc_blank_dates_bad_basis_stays_num() {
    assert_eq!(eval("=YIELDDISC(,,97,100,7)"), Value::Error(CellError::Num));
}
