//! ISREF of IFERROR/IFNA, as measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic
//! probe workbook: IFERROR and IFNA return a value, never a reference, while their blank behaviour
//! stays that of the cell. Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    // N1 =1/0, N2 = 2, N3 empty, N4 "ab", N6 = 7 (column N = index 13).
    sheet.cells.set(CellRef::new(0, 13), Cell::formula(Formula::new("=1/0")));
    sheet.cells.set(CellRef::new(1, 13), Cell::value(Value::number(2.0)));
    sheet.cells.set(CellRef::new(3, 13), Cell::value(Value::text("ab")));
    sheet.cells.set(CellRef::new(5, 13), Cell::value(Value::number(7.0)));
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn isref_of_iferror_and_ifna_matches_excel() {
    let rows: &[(&str, Value)] = &[
        ("=ISREF(IFERROR(N2,0))", Value::Bool(false)),
        ("=ISREF(IFNA(N2,0))", Value::Bool(false)),
        ("=ISREF(IFERROR(N1,N2))", Value::Bool(false)),
        ("=ISREF(IFNA(N1,N2))", Value::Bool(false)),
        ("=ISREF((IFERROR(N2,0)))", Value::Bool(false)),
        ("=ISREF(IFERROR(N2:N3,0))", Value::Bool(false)),
        ("=ISREF(IF(TRUE,N2))", Value::Bool(true)),
        ("=ISREF(IFS(TRUE,N2))", Value::Bool(true)),
        ("=ISREF(SWITCH(1,1,N2))", Value::Bool(true)),
        ("=ISREF(CHOOSE(1,N2))", Value::Bool(true)),
        ("=ISREF(LET(x,N2,x))", Value::Bool(true)),
        // Unchanged single-cell blank behaviour (already as Excel).
        ("=ISBLANK(IFERROR(N3,0))", Value::Bool(true)),
        ("=ISBLANK(IFNA(N3,0))", Value::Bool(true)),
        ("=IFERROR(N3,0)&\"|\"", Value::text("|")),
        ("=TYPE(IFERROR(N3,0))", Value::number(1.0)),
        ("=ISBLANK(IFERROR(N1,N3))", Value::Bool(true)),
        ("=IFERROR(N1,N3)&\"|\"", Value::text("|")),
        ("=COUNTA(IFERROR(N2:N4,0))", Value::number(3.0)),
        ("=SUM(IFERROR(N1:N6,0))", Value::number(9.0)),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if &got != want {
            bad.push(format!("{f}: want {want:?}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
