//! WEEKNUM return_type edge cases. Expected results were measured in Microsoft 365 Excel (en-US,
//! 1900 date system, CalculateFull) on a synthetic probe workbook (calcprobes1127a, 2026-11-27);
//! no workbook bytes are embedded.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Expect {
    Num(f64),
    Err(&'static str),
}

/// Evaluate `formula` in A1 of a fresh workbook whose Y1 holds the boolean TRUE.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 24), Cell::value(Value::Bool(true)));
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn weeknum_return_type_matches_excel() {
    let rows: &[(&str, Expect)] = &[
        ("=WEEKNUM(45658,TRUE)", Expect::Err("#VALUE!")),
        ("=WEEKNUM(45658,FALSE)", Expect::Err("#VALUE!")),
        ("=WEEKNUM(45658,Y1)", Expect::Err("#VALUE!")),
        ("=WEEKNUM(45658,)", Expect::Num(1.0)),
        // Controls that already match Excel.
        ("=WEEKNUM(45658)", Expect::Num(1.0)),
        ("=WEEKNUM(45658,1)", Expect::Num(1.0)),
        ("=WEEKNUM(45658,2)", Expect::Num(1.0)),
        ("=WEEKNUM(45658,21)", Expect::Num(1.0)),
        ("=WEEKNUM(45658,\"2\")", Expect::Num(1.0)),
        ("=WEEKNUM(45658,0)", Expect::Err("#NUM!")),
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
