//! A cycle through an IFERROR fallback met while a deep chain is suspended is reported and clears
//! once removed (from storytold/gridcraft#2156 by addibbi). The cells on it show what Excel shows
//! for a circular reference: the value they had before (0 for a new formula), not an error.

use std::sync::Arc;

use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Sheet, Workbook};

use crate::Calc;

fn put(wb: &mut Workbook, sheet: usize, at: &str, formula: &str) {
    wb.sheet_mut(sheet).unwrap().cells.set(CellRef::parse(at).unwrap(), Cell::formula(Formula::new(formula)));
}

fn value(wb: &Workbook, sheet: usize, at: &str) -> Value {
    wb.sheet(sheet).unwrap().value(CellRef::parse(at).unwrap())
}

/// Sheet1!A1..A63 a chain 64 formulas deep down to A64, an IFERROR over 128 formulas on Data
/// whose `fallback` may read Data!D1, which reads the top of the chain.
fn workbook(fallback: &str) -> Workbook {
    let mut wb = Workbook::new();
    wb.sheets.push(Arc::new(Sheet::new("Data")));
    for r in 1..64 {
        put(&mut wb, 0, &format!("A{r}"), &format!("=A{}+1", r + 1));
    }
    put(&mut wb, 0, "A64", &format!("=IFERROR(SUM(Data!B1:B128),{fallback})"));
    for r in 1..=128 {
        put(&mut wb, 1, &format!("B{r}"), "=1");
    }
    put(&mut wb, 1, "D1", "=Sheet1!A1+1");
    wb
}

fn assert_acyclic(wb: &mut Workbook, calc: &mut Calc) {
    calc.recalc_all(wb);
    assert!(calc.circular.is_empty(), "{:?}", calc.circular);
    assert_eq!((value(wb, 0, "A1"), value(wb, 1, "D1")), (Value::Number(191.0), Value::Number(192.0)));
}

#[test]
fn a_used_fallback_reading_the_chain_is_a_cycle_until_removed() {
    for fallback in ["Data!D1", "SUM(Data!D1:D2)", "SUMPRODUCT(Data!D1:D2)"] {
        let mut wb = workbook(fallback);
        put(&mut wb, 1, "B1", "=1/0");
        let mut calc = Calc::new();
        calc.recalc_all(&mut wb);
        assert!(!calc.circular.is_empty(), "{fallback}");
        assert!(!matches!(value(&wb, 1, "D1"), Value::Number(n) if n == 192.0), "{fallback}");
        put(&mut wb, 1, "B1", "=1");
        assert_acyclic(&mut wb, &mut calc);
    }
}

#[test]
fn cycles_through_the_range_read_at_the_limit_are_reported_until_removed() {
    let mut wb = workbook("0");
    let mut calc = Calc::new();
    // A formula of the range reading back up the suspended chain.
    put(&mut wb, 1, "B1", "=Sheet1!A10+1");
    calc.recalc_all(&mut wb);
    assert!(!calc.circular.is_empty());
    put(&mut wb, 1, "B1", "=1");
    assert_acyclic(&mut wb, &mut calc);
    // Two formulas of the range, batched together, reading each other.
    put(&mut wb, 1, "B1", "=B128+1");
    put(&mut wb, 1, "B128", "=B1+1");
    calc.recalc_all(&mut wb);
    assert!(!calc.circular.is_empty());
    put(&mut wb, 1, "B1", "=1");
    put(&mut wb, 1, "B128", "=1");
    assert_acyclic(&mut wb, &mut calc);
}
