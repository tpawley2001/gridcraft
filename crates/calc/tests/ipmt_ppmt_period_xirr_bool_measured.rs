//! IPMT/PPMT periods up to nper + 1 and XIRR with a logical guess. Expected results measured in Microsoft 365
//! Excel (en-US, 1900 date system, CalculateFull) on a synthetic probe workbook (calcprobes1125a); no workbook
//! bytes are embedded.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Expect {
    Num(f64),
    Err(&'static str),
}

/// Evaluate `formula` in A1. D1:D3 hold cash flows -1000, 300, 900; E1:E3 the dates 2024-01-01, 2024-07-01,
/// 2025-01-01 (serials 45292, 45474, 45658); F1 holds the logical TRUE.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (row, (cash, date)) in [(-1000.0, 45292.0), (300.0, 45474.0), (900.0, 45658.0)].into_iter().enumerate() {
        sheet.cells.set(CellRef::new(row as u32, 3), Cell::value(Value::Number(cash)));
        sheet.cells.set(CellRef::new(row as u32, 4), Cell::value(Value::Number(date)));
    }
    sheet.cells.set(CellRef::new(0, 5), Cell::value(Value::Bool(true)));
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn ipmt_ppmt_period_range_and_xirr_logical_guess_match_excel() {
    let rows: &[(&str, Expect)] = &[
        ("=XIRR(D1:D3,E1:E3,TRUE)", Expect::Err("#VALUE!")),
        ("=XIRR(D1:D3,E1:E3,FALSE)", Expect::Err("#VALUE!")),
        ("=XIRR(D1:D3,E1:E3,F1)", Expect::Err("#VALUE!")),
        ("=IPMT(0.01,12.1,12,1000)", Expect::Num(-0.7921152511683128)),
        ("=IPMT(0.01,12.9,12,1000)", Expect::Num(-0.0883635147242696)),
        ("=PPMT(0.01,12.9,12,1000)", Expect::Num(-88.76042516361743)),
        ("=PPMT(0.01,13,12.9,1000)", Expect::Num(-82.27318090489057)),
        ("=PPMT(0.01,1,0.5,1000)", Expect::Num(-2004.9875621120889)),
    ];
    let mut failures = Vec::new();
    for (formula, expect) in rows {
        let got = eval(formula);
        let ok = match (expect, &got) {
            (Expect::Num(e), Value::Number(n)) => (n - e).abs() <= 1e-9 * e.abs().max(1.0),
            (Expect::Err(e), Value::Error(err)) => err.to_string() == *e,
            _ => false,
        };
        if !ok {
            failures.push(format!("{formula}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
}
