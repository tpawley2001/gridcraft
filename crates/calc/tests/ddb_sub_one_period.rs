//! DDB with a period of 1 or less depreciates like the first period: the opening book value is the cost, never above
//! it, including when factor / life is at least 1. Expected values are Microsoft Excel 16.0 results (upstream issue
//! #3956); periods 1.5 and 2.5 are unchanged by the fix.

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

#[test]
fn ddb_period_up_to_one_matches_excel() {
    let rows: &[(&str, f64)] = &[
        ("=DDB(1000,100,5,0.5,2)", 400.0),
        ("=DDB(1000,100,2.5,0.5,2)", 800.0),
        ("=DDB(1000,100,5,0.5,10)", 900.0),
        ("=DDB(1000,100,5,1,2)", 400.0),
        ("=DDB(1000,100,5,1.5,2)", 309.838667696593),
        ("=DDB(1000,100,5,2.5,2)", 185.903200617956),
    ];
    let mut bad = Vec::new();
    for &(formula, expected) in rows {
        match eval(formula) {
            Value::Number(n) if (n - expected).abs() <= 1e-9 => {}
            got => bad.push(format!("{formula}: expected {expected}, got {got:?}")),
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
