//! VALUE, TIMEVALUE and DATEVALUE text coercion edge cases. Expected results were measured in
//! Microsoft 365 Excel (en-US, 1900 date system, CalculateFull) on synthetic probe formulas
//! (calcprobes1112f / calcprobes1112h, 2026-11-12); no workbook bytes are embedded.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Expect {
    Num(f64),
    Err(&'static str),
}

/// Evaluate a formula in a fresh default (1900-system) synthetic workbook.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn check(rows: &[(&str, Expect)]) {
    let mut failures = Vec::new();
    for (formula, expect) in rows {
        let got = eval(formula);
        let ok = match (expect, &got) {
            (Expect::Num(e), Value::Number(n)) => (n - e).abs() <= 1e-12_f64.max(e.abs() * 1e-12),
            (Expect::Err(e), Value::Error(err)) => err.to_string() == *e,
            _ => false,
        };
        if !ok {
            let want = match expect {
                Expect::Num(e) => e.to_string(),
                Expect::Err(e) => e.to_string(),
            };
            failures.push(format!("{formula}: expected {want}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
}

/// The measured rows the current parser gets wrong.
#[test]
fn measured_edge_text_reads_as_excel() {
    check(&[
        (r#"=VALUE("12:60")"#, Expect::Num(0.5416666666666666)),
        (r#"=TIMEVALUE("0:60")"#, Expect::Num(0.041666666666666664)),
        (r#"=VALUE("3:")"#, Expect::Num(0.125)),
        (r#"=VALUE("0:0:86400")"#, Expect::Err("#VALUE!")),
        (r#"=VALUE("%5")"#, Expect::Num(0.05)),
        (r#"=VALUE("1,234e2")"#, Expect::Num(123400.0)),
        (r#"=VALUE("1.2.3")"#, Expect::Err("#VALUE!")),
        (r#"=VALUE("12a")"#, Expect::Err("#VALUE!")),
        (r#"=DATEVALUE("13:00")"#, Expect::Num(0.0)),
    ]);
}

/// Measured rows that already match Excel and must keep matching.
#[test]
fn measured_guard_rows_keep_matching() {
    check(&[
        (r#"=VALUE("1:60 AM")"#, Expect::Err("#VALUE!")),
        (r#"=VALUE(":30")"#, Expect::Err("#VALUE!")),
        (r#"=VALUE("5%%")"#, Expect::Err("#VALUE!")),
        (r#"=VALUE("%")"#, Expect::Err("#VALUE!")),
        (r#"=VALUE("1:30:90")"#, Expect::Num(0.06354166666666666)),
        (r#"=TIMEVALUE("0:0:90")"#, Expect::Num(0.0010416666666666667)),
        (r#"=VALUE("12:30:15.5")"#, Expect::Num(0.5210127314814815)),
        (r#"=VALUE("24:00:00")"#, Expect::Num(1.0)),
        (r#"=VALUE("10000:00")"#, Expect::Err("#VALUE!")),
        (r#"=VALUE("1,23")"#, Expect::Err("#VALUE!")),
        (r#"=VALUE("1.5e3.5")"#, Expect::Err("#VALUE!")),
        (r#"=VALUE("1e3%")"#, Expect::Num(10.0)),
        (r#"=VALUE("12 PM")"#, Expect::Num(0.5)),
        (r#"=VALUE("2024/2/29")"#, Expect::Num(45351.0)),
        (r#"=VALUE("2024-02-29")"#, Expect::Num(45351.0)),
        (r#"=TIMEVALUE("9999:00:00")"#, Expect::Num(0.625)),
        (r#"=TIMEVALUE("10000:00:00")"#, Expect::Err("#VALUE!")),
        (r#"=DATEVALUE("2024-02-29 13:00")"#, Expect::Num(45351.0)),
        (r#"=DATEVALUE("1900-02-29")"#, Expect::Num(60.0)),
    ]);
}
