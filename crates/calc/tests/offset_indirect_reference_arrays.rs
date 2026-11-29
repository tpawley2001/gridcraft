//! OFFSET and INDIRECT with ARRAY arguments return one reference per element, which reference-taking
//! parameters (SUBTOTAL, N, SUMIF, COUNTIF, ...) consume element by element under SUMPRODUCT. A value
//! context such as `--` over that array of references is #VALUE!.
//!
//! H1:H5 = 1,2,3,4,5, each formula in B1. The two #VALUE! rows were measured in Microsoft 365 Excel
//! (en-US, CalculateFull) on a synthetic probe workbook; the other rows are the long-documented
//! visible-rows (SUBTOTAL/OFFSET) and multi-range (SUMIF/INDIRECT) idioms.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str, legacy: bool) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for r in 0..5u32 {
        s.cells.set(CellRef::new(r, 7), Cell::value(Value::Number(f64::from(r + 1))));
    }
    let at = CellRef::new(0, 1);
    let mut f = Formula::new(formula);
    f.legacy = legacy;
    s.cells.set(at, Cell::formula(f));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn rows() -> Vec<(&'static str, Value)> {
    vec![
        (r#"=SUMPRODUCT(--(OFFSET(H1,{0,2},0)))"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(--(INDIRECT({"H1","H3"})))"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(SUBTOTAL(3,OFFSET(H1:H5,ROW(H1:H5)-MIN(ROW(H1:H5)),,1)))"#, Value::Number(5.0)),
        (r#"=SUMPRODUCT(SUBTOTAL(9,OFFSET(H1,{0,2},0)))"#, Value::Number(4.0)),
        (r#"=SUMPRODUCT(SUBTOTAL(9,INDIRECT({"H1","H3"})))"#, Value::Number(4.0)),
        (r#"=SUMPRODUCT(N(OFFSET(H1,{0,2},0)))"#, Value::Number(4.0)),
        (r#"=SUMPRODUCT(SUMIF(INDIRECT({"H1:H2","H4:H5"}),">1"))"#, Value::Number(11.0)),
        (r#"=SUMPRODUCT(COUNTIF(OFFSET(H1,{0,2},0),">1"))"#, Value::Number(1.0)),
    ]
}

fn check(legacy: bool) {
    let mut bad = Vec::new();
    for (f, want) in rows() {
        let got = eval(f, legacy);
        if got != want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ (legacy={legacy}):\n{}", bad.len(), rows().len(), bad.join("\n"));
}

#[test]
fn reference_arrays_match_excel() {
    check(false);
}

#[test]
fn reference_arrays_match_excel_in_legacy_formulas() {
    check(true);
}
