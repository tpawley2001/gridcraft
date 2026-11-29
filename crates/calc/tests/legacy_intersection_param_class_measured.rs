//! Implicit intersection in LEGACY formulas (read from a file as plain `<f>` cells) follows each parameter's class,
//! as measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook: E1:E40 = 10*row,
//! F1:H1 = 1,2,3, each probe formula in column B of the row given.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval_at(row: u32, formula: &str, legacy: bool) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for r in 0..40u32 {
        sheet.cells.set(CellRef::new(r, 4), Cell::value(Value::Number(f64::from(r + 1) * 10.0)));
    }
    for (c, v) in [(5u32, 1.0), (6, 2.0), (7, 3.0)] {
        sheet.cells.set(CellRef::new(0, c), Cell::value(Value::Number(v)));
    }
    let at = CellRef::new(row - 1, 1);
    let mut f = Formula::new(formula);
    f.legacy = legacy;
    sheet.cells.set(at, Cell::formula(f));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn legacy_formulas_intersect_by_parameter_class() {
    let rows: &[(u32, &str, &str, &str)] = &[
        (1, "=ROWS(E1:E40+0)", "num", "40"),
        (2, "=ROWS(E1:E40*1)", "num", "40"),
        (3, "=ROWS(-E1:E40)", "num", "40"),
        (4, "=COLUMNS(F1:H1+0)", "num", "3"),
        (5, "=ROWS(E1:E5+0)", "num", "5"),
        (6, "=ROWS(E1:E40>5)", "num", "40"),
        (7, "=MATCH(TRUE,E1:E40>100,0)", "err", "#N/A"),
        (8, "=MATCH(FALSE,E1:E40>100,0)", "err", "#N/A"),
        (9, "=MATCH(110,E1:E40+0,0)", "err", "#N/A"),
        (10, "=MATCH(TRUE,E1:E40>5,0)", "err", "#N/A"),
        (11, "=MATCH(TRUE,E1:E40>100,0)", "err", "#N/A"),
        (12, "=MATCH(110,E1:E40+0,0)", "err", "#N/A"),
        (13, "=MATCH(115,E1:E40+0,1)", "err", "#N/A"),
        (14, "=N(E1:E40)", "num", "10"),
        (15, "=N(E5:E9)", "num", "50"),
        (16, "=N(E1:E40+0)", "num", "160"),
        (17, "=SUM(N(E1:E40+0))", "num", "170"),
        (18, "=SUM(N(E1:E40))", "num", "10"),
    ];
    let mut bad = Vec::new();
    for &(row, formula, kind, expected) in rows {
        let got = eval_at(row, formula, true);
        let ok = match (kind, &got) {
            ("num", Value::Number(n)) => *n == expected.parse::<f64>().unwrap(),
            ("err", Value::Error(e)) => e.to_string() == expected,
            _ => false,
        };
        if !ok {
            bad.push(format!("B{row} {formula}: expected {kind} {expected}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
fn dynamic_formulas_keep_array_arguments() {
    assert_eq!(eval_at(1, "=ROWS(E1:E40+0)", false), Value::Number(40.0));
    assert_eq!(eval_at(10, "=MATCH(TRUE,E1:E40>55,0)", false), Value::Number(6.0));
}
