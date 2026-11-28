//! DATEVALUE and text-to-number coercion of month-first date text with a year, as measured in Microsoft 365 Excel
//! (en-US, 1900 date system, CalculateFull) on a synthetic probe workbook. Month-first text with a year is a date only
//! when a comma and a space separate the day from the year. Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

enum Want {
    Num(f64),
    Err(CellError),
}

#[test]
fn month_first_date_text_with_a_year_matches_excel() {
    use Want::*;
    let rows: &[(&str, Want)] = &[
        ("=DATEVALUE(\"Mar 4 2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 4, 2026\")", Num(46085.0)),
        ("=DATEVALUE(\"Mar 4,2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"March 4 2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"March 4, 2026\")", Num(46085.0)),
        ("=DATEVALUE(\"Mar 04 2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 4 26\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 4 99\")", Err(CellError::Value)),
        ("=DATEVALUE(\"4 Mar 2026\")", Num(46085.0)),
        ("=DATEVALUE(\"4 March 2026\")", Num(46085.0)),
        ("=DATEVALUE(\"4 Mar, 2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"4-Mar-2026\")", Num(46085.0)),
        ("=DATEVALUE(\"4 Mar 26\")", Num(46085.0)),
        ("=DATEVALUE(\"Mar-4-2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar/4/2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 4-2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 4/2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"2026 Mar 4\")", Err(CellError::Value)),
        ("=DATEVALUE(\"2026-Mar-4\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 4 2026 10:30\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 31 2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 13 2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 4  2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 4 1\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 4 12\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 4 123\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 4 1900\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Mar 4 10000\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Jan 1 2021\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Jan 1, 21\")", Num(44197.0)),
        ("=DATEVALUE(\"Mar 2026 4\")", Err(CellError::Value)),
        ("=DATEVALUE(\"4 2026 Mar\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Thu Mar 4 2026\")", Err(CellError::Value)),
        ("=DATEVALUE(\"Thursday, March 4, 2026\")", Err(CellError::Value)),
        ("=\"Mar 4 2026\"+0", Err(CellError::Value)),
        ("=\"Mar 4, 2026\"+0", Num(46085.0)),
        ("=\"Mar 4,2026\"+0", Err(CellError::Value)),
        ("=\"March 4 2026\"+0", Err(CellError::Value)),
        ("=\"March 4, 2026\"+0", Num(46085.0)),
        ("=\"Mar 04 2026\"+0", Err(CellError::Value)),
        ("=\"Mar 4 26\"+0", Err(CellError::Value)),
        ("=\"Mar 4 99\"+0", Err(CellError::Value)),
        ("=\"4 Mar 2026\"+0", Num(46085.0)),
        ("=\"4 March 2026\"+0", Num(46085.0)),
        ("=\"4 Mar, 2026\"+0", Err(CellError::Value)),
        ("=\"4-Mar-2026\"+0", Num(46085.0)),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        let ok = match (want, &got) {
            (Num(n), Value::Number(g)) => n == g,
            (Err(e), Value::Error(g)) => e == g,
            _ => false,
        };
        if !ok {
            bad.push(format!("{f}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
