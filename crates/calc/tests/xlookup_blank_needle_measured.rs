//! XMATCH / XLOOKUP with a blank lookup value. Expected results were measured in Microsoft 365 Excel
//! (en-US, CalculateFull) on a synthetic probe workbook (calcprobes1127c, 2026-11-27); no workbook
//! bytes are embedded.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Expect {
    Num(f64),
    Err(&'static str),
}

/// M1:M3 = 0, 1, 3; N1:N3 = 5, blank, 7; Z1 blank; the formula goes in B1.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (r, v) in [0.0, 1.0, 3.0].into_iter().enumerate() {
        sheet.cells.set(CellRef::new(u32::try_from(r).unwrap(), 12), Cell::value(Value::Number(v)));
    }
    sheet.cells.set(CellRef::new(0, 13), Cell::value(Value::Number(5.0)));
    sheet.cells.set(CellRef::new(2, 13), Cell::value(Value::Number(7.0)));
    let at = CellRef::new(0, 1);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn blank_lookup_value_matches_excel() {
    let rows: &[(&str, Expect)] = &[
        ("=XMATCH(Z1,M1:M3,0)", Expect::Err("#N/A")),
        ("=XMATCH(Z1,N1:N3,0)", Expect::Num(2.0)),
        ("=XLOOKUP(Z1,M1:M3,M1:M3,999)", Expect::Num(999.0)),
        ("=XLOOKUP(Z1,N1:N3,M1:M3,999)", Expect::Num(1.0)),
        ("=XMATCH(,M1:M3)", Expect::Err("#N/A")),
        ("=XMATCH(Z1,M1:M3,1)", Expect::Err("#N/A")),
        ("=XMATCH(Z1,M1:M3,-1)", Expect::Num(3.0)),
        ("=XMATCH(Z1,N1:N3,-1)", Expect::Num(2.0)),
        ("=XMATCH(Z1,N1:N3,1)", Expect::Num(2.0)),
        ("=XMATCH(\"\",N1:N3)", Expect::Err("#N/A")),
        ("=MATCH(Z1,M1:M3,0)", Expect::Num(1.0)),
        ("=MATCH(Z1,N1:N3,0)", Expect::Err("#N/A")),
        ("=VLOOKUP(Z1,M1:M3,1,FALSE)", Expect::Num(0.0)),
    ];
    let mut failures = Vec::new();
    for (formula, expect) in rows {
        let got = eval(formula);
        let ok = match (expect, &got) {
            (Expect::Num(e), Value::Number(n)) => (n - e).abs() < 1e-12,
            (Expect::Err(e), Value::Error(err)) => err.to_string() == *e,
            _ => false,
        };
        if !ok {
            failures.push(format!("{formula}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
}
