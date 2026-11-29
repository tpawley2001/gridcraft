//! How consumers see an ARRAY of references (OFFSET/INDIRECT with array arguments): SUM/MAX walk the
//! elements, ROWS/COLUMNS see the array's shape, ISREF is FALSE, INDEX picks an element, AGGREGATE's
//! reference form is #VALUE!, a value context is #VALUE! per element.
//!
//! H1:H5 = 1,2,3,4,5, each formula in B1 (dynamic-array formula). Expected values measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook.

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
        (r#"=SUM(OFFSET(H1,{0,2},0))"#, Value::Number(4.0)),
        (r#"=SUM(INDIRECT({"H1","H3"}))"#, Value::Number(4.0)),
        (r#"=MAX(OFFSET(H1,{0,2},0))"#, Value::Number(3.0)),
        (r#"=COUNT(OFFSET(H1,{0,2},0))"#, Value::Number(0.0)),
        (r#"=ROWS(OFFSET(H1,{0,2},0))"#, Value::Number(1.0)),
        (r#"=COLUMNS(OFFSET(H1,{0,2},0))"#, Value::Number(2.0)),
        (r#"=SUMPRODUCT(ROWS(OFFSET(H1,0,0,{1,2,3})))"#, Value::Number(1.0)),
        (r#"=INDEX(OFFSET(H1,{0,2},0),1,2)"#, Value::Number(3.0)),
        (r#"=ISREF(OFFSET(H1,{0,2},0))"#, Value::Bool(false)),
        (r#"=SUMPRODUCT(ISREF(OFFSET(H1,{0,2},0))+0)"#, Value::Number(0.0)),
        (r#"=SUMPRODUCT(AGGREGATE(9,5,OFFSET(H1,{0,2},0)))"#, Value::Error(CellError::Value)),
        (r#"=TEXTJOIN("|",,IFERROR(OFFSET(H1,{0,2},0)+0,"E"))"#, Value::Text("E|E".into())),
        // Already matching Excel; must stay so.
        (r#"=SUMPRODUCT(SUBTOTAL(9,OFFSET(H1,{0,2},0,{1,2})))"#, Value::Number(8.0)),
        (r#"=SUMPRODUCT(SUBTOTAL(9,OFFSET(H1,{0;1},{0,1})))"#, Value::Number(3.0)),
    ]
}

fn check() {
    let mut bad = Vec::new();
    for (f, want) in rows() {
        let got = eval(f, false);
        if got != want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows().len(), bad.join("\n"));
}

#[test]
fn reference_array_consumers_match_excel() {
    check();
}
