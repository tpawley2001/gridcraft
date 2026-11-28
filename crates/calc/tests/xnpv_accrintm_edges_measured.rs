//! XNPV date limits and ACCRINTM omitted dates, as measured in Microsoft 365 Excel (en-US, 1900 date
//! system, CalculateFull) on a synthetic probe workbook. Formulas and Excel's cached values only.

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

fn close(f: &str, want: f64) {
    match eval(f) {
        Value::Number(n) => assert!((n - want).abs() <= 1e-9 * want.abs().max(1.0), "{f}: {n} vs {want}"),
        v => panic!("{f}: {v:?}"),
    }
}

#[test]
fn xnpv_date_after_9999_12_31_is_num() {
    close("=XNPV(0.09,{-10000,2750,4250},{60,2958465,300})", -5984.129_256_986_461_8);
    assert_eq!(eval("=XNPV(0.09,{-10000,2750,4250},{60,2958466,300})"), Value::Error(CellError::Num));
}

#[test]
fn xnpv_text_date_after_the_first_row_is_num() {
    assert_eq!(eval(r#"=XNPV(0.09,{-100,200},{45000,"a"})"#), Value::Error(CellError::Num));
    assert_eq!(eval(r#"=XNPV(0.09,{-100,"a"},{45000,45100})"#), Value::Error(CellError::Num));
}

#[test]
fn xnpv_rows_that_already_match_stay() {
    close("=XNPV(0.09,{-10000,2750,4250},{60.9,61.2,300})", -3234.778_464_356_227_7);
    close("=XNPV(0.09,{100,200},{45000,45100})", 295.333_243_070_184_04);
    close("=XNPV(0.09,100,45000)", 100.0);
    assert_eq!(eval("=XNPV(0,{-100,200},{45000,45100})"), Value::Error(CellError::Num));
}

#[test]
fn accrintm_omitted_settlement_beats_bad_basis() {
    assert_eq!(eval("=ACCRINTM(,DATE(2025,6,1),0.05,1000,9)"), Value::Error(CellError::NA));
}
