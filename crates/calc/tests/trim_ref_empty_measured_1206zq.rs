//! Trim-reference operators (`A1:.A10`, `A1.:A10`, `A1.:.A10`) over a range with nothing in it are `#REF!`, like
//! the TRIMRANGE function, as measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe
//! workbook (1206zq) that stored the operators in Excel's own file form.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// E3 = 1, E4 = 2, E6 = 4, F4 = "x", H1 = "h", F7 = ="" ; column I empty. The formula goes in B1.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    s.cells.set(CellRef::new(2, 4), Cell::value(Value::Number(1.0)));
    s.cells.set(CellRef::new(3, 4), Cell::value(Value::Number(2.0)));
    s.cells.set(CellRef::new(5, 4), Cell::value(Value::Number(4.0)));
    s.cells.set(CellRef::new(3, 5), Cell::value(Value::text("x")));
    s.cells.set(CellRef::new(6, 5), Cell::formula(Formula::new("=\"\"")));
    s.cells.set(CellRef::new(0, 7), Cell::value(Value::text("h")));
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn check(rows: &[(&str, Value)]) {
    let bad: Vec<String> = rows
        .iter()
        .filter_map(|(f, want)| {
            let got = eval(f);
            (got != *want).then(|| format!("{f}: got {got:?}, Excel {want:?}"))
        })
        .collect();
    assert!(bad.is_empty(), "{} row(s) differ from Excel:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn trim_reference_over_blanks_is_ref_error() {
    let r = Value::Error(CellError::Ref);
    check(&[("=ROWS(H2:.H10)", r.clone()), ("=ROWS(I1:.I10)", r.clone()), ("=ROWS(E1:.E2)", r.clone()), ("=ROWS(E5:.E5)", r.clone())]);
}

#[test]
fn trim_references_already_right_stay_right() {
    let n = Value::Number;
    check(&[
        ("=ROWS(TRIMRANGE(I1:I10))", Value::Error(CellError::Ref)),
        ("=SUM(E1:.E10)", n(7.0)),
        ("=ROWS(E1:.E10)", n(6.0)),
        ("=ROWS(E1.:E10)", n(8.0)),
        ("=ROWS(E1.:.E10)", n(4.0)),
        ("=ROWS(E:.E)", n(6.0)),
        ("=ROWS(E.:.E)", n(4.0)),
        ("=ROWS(E.:E)", n(1048574.0)),
        ("=ROWS(E1:.F10)", n(7.0)),
        ("=COLUMNS(D1:.H10)", n(5.0)),
        ("=ROWS(F1:.F10)", n(7.0)),
        ("=ROWS(F1.:.F10)", n(4.0)),
        ("=ROWS(H:.H)", n(1.0)),
        ("=ROWS(E:.F)", n(7.0)),
        ("=ROWS(E1:.E10 E4:E5)", n(2.0)),
        ("=SUM(OFFSET(E1:.E10,1,0))", n(7.0)),
        ("=ROWS(INDIRECT(\"E1:.E10\"))", Value::Error(CellError::Ref)),
    ]);
}
