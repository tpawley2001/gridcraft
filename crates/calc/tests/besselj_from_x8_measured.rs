//! BESSELJ from x = 8 as measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe grid. Excel's
//! J0 and J1 there are the 5-term asymptotic expansions with two table quirks (J0's second P coefficient is
//! -0.1098628267e-2, while BESSELY keeps -0.1098628627e-2; J1's P polynomial repeats its third coefficient, six terms),
//! and n >= 2 come from upward recurrence when x > n, else the fixed-start downward recurrence. Formulas only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

/// (x as typed, n, Excel's value); relative tolerance 1e-12 for every row.
const ROWS: &[(&str, u32, f64)] = &[
    ("8", 0, 0.17165080731769355),
    ("8", 1, 0.2346283865070744),
    ("8", 2, -0.11299371069092495),
    ("8", 3, -0.29112524185253685),
    ("8", 6, 0.33756899714105165),
    ("8.001", 0, 0.17141609985143053),
    ("8.001", 1, 0.23477058380193766),
    ("8.001", 2, -0.11273078956473195),
    ("8.001", 3, -0.29112893379055504),
    ("8.001", 6, 0.3375015190729337),
    ("10", 0, -0.2459357644412996),
    ("10", 1, 0.04347224965225415),
    ("10", 2, 0.25463021437175043),
    ("10", 3, 0.05837983609644603),
    ("10", 6, -0.014459373553669497),
    ("15", 0, -0.014224472705558025),
    ("15", 1, 0.20510386426874308),
    ("15", 2, 0.041571654608057104),
    ("15", 3, -0.1940180897065945),
    ("15", 6, 0.20614956700951081),
    ("30", 0, -0.08636798364311063),
    ("30", 1, -0.11875106091123117),
    ("30", 2, 0.07845124624902855),
    ("30", 3, 0.1292112270777683),
    ("30", 6, 0.004862236177909915),
    ("100", 0, 0.019985850252688894),
    ("100", 1, -0.07714535200539635),
    ("100", 2, -0.02152875729279682),
    ("100", 3, 0.07628420171368448),
    ("100", 6, -0.0335253830918214),
    ("10", 30, 1.551096078257464e-12),
];

#[test]
fn besselj_from_x8_matches_excel() {
    let mut failures = Vec::new();
    for &(x, n, want) in ROWS {
        let formula = format!("=BESSELJ({x},{n})");
        match eval(&formula) {
            Value::Number(got) if ((got - want) / want).abs() <= 1e-12 => {}
            other => failures.push(format!("{formula}: got {other:?}, Excel {want:?}")),
        }
    }
    assert!(failures.is_empty(), "{} of {} rows differ:\n{}", failures.len(), ROWS.len(), failures.join("\n"));
}
