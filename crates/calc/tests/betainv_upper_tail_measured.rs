//! BETA.INV/BETAINV with a probability next to one, and LOGNORM.DIST's density at a vanishing standard
//! deviation. Expected results measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe
//! workbooks (calcprobes1129y, calcprobes1129ae); no workbook bytes are embedded.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Expect {
    Num(f64),
    Err(&'static str),
    /// Excel itself is not exact here (the true value is 0.5 by symmetry): within an absolute tolerance.
    Near(f64, f64),
}

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn beta_inv_upper_tail_and_lognorm_density_match_excel() {
    let rows: &[(&str, Expect)] = &[
        ("=BETA.INV(1-1E-16,2,3)", Expect::Num(0.999_996_972_270_482)),
        ("=BETAINV(1-0.0000000000000001,2,3)", Expect::Num(0.999_996_972_270_482)),
        ("=BETAINV(0.5,2,3)", Expect::Num(0.385_727_568_132_389_5)),
        ("=BETAINV(0.5,0.00001,0.00001)", Expect::Near(0.499_999_999_998_686_16, 1e-9)),
        ("=BETAINV(0.5,100000,100000)", Expect::Num(0.5)),
        ("=BETAINV(0.5,2,3,1,1)", Expect::Err("#NUM!")),
        ("=BETAINV(0.5,2,3,5,1)", Expect::Err("#NUM!")),
        ("=BETAINV(0,2,3)", Expect::Err("#NUM!")),
        ("=BETAINV(1,2,3)", Expect::Err("#NUM!")),
        ("=BETAINV(0.5,2,3,-1E+300,1E+300)", Expect::Num(-2.285_448_637_352_210_3e299)),
        ("=LOGNORM.DIST(1,0,1E-300,FALSE)", Expect::Err("#DIV/0!")),
        ("=LOGNORMDIST(1,0,1)", Expect::Num(0.5)),
        ("=LOGNORMDIST(0,0,1)", Expect::Err("#NUM!")),
        ("=LOGNORMDIST(1E-300,0,1)", Expect::Num(0.0)),
        ("=LOGNORMDIST(1E+300,0,1)", Expect::Num(1.0)),
        ("=LOGNORMDIST(2,0,0)", Expect::Err("#NUM!")),
        ("=LOGNORMDIST(2,-1E+300,1)", Expect::Num(1.0)),
    ];
    let mut failures = Vec::new();
    for (formula, expect) in rows {
        let got = eval(formula);
        let ok = match (expect, &got) {
            (Expect::Num(e), Value::Number(n)) => (n - e).abs() <= 1e-13 * e.abs() || (*e == 0.0 && n.abs() < 1e-300),
            (Expect::Near(e, tol), Value::Number(n)) => (n - e).abs() <= *tol,
            (Expect::Err(e), Value::Error(err)) => err.to_string() == *e,
            _ => false,
        };
        if !ok {
            failures.push(format!("{formula}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
}
