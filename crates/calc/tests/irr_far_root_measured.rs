//! IRR from the default guess when the root is far from it (a long run of zero cash flows makes the first
//! Newton step overshoot). Expected results measured in Microsoft 365 Excel (en-US, CalculateFull) on a
//! synthetic probe workbook (calcprobes1129u); no workbook bytes are embedded.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Expect {
    Num(f64),
    Err(&'static str),
}

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

/// `{-100, 0 (zeros times), 1}` as an array constant.
fn zero_run(zeros: usize) -> String {
    format!("=IRR({{-100,{}1}})", "0,".repeat(zeros))
}

#[test]
fn irr_finds_a_root_far_from_the_guess_as_excel() {
    let long = zero_run(39);
    let rows: Vec<(&str, Expect)> = vec![
        (long.as_str(), Expect::Num(-0.10874906186629674)),
        ("=IRR({-100,250,-156})", Expect::Num(0.20000000000000084)),
        ("=IRR({100,200})", Expect::Err("#NUM!")),
        ("=IRR({-1E10,1})", Expect::Num(-0.999_999_999_9)),
    ];
    let mut failures = Vec::new();
    for (formula, expect) in &rows {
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
