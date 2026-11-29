//! `_xlfn.ANCHORARRAY(<expression>)`: Excel's file form of the spill operator takes any expression that
//! gives a reference (INDEX, OFFSET, INDIRECT, IF, parentheses), not only a plain cell reference.
//!
//! M1 holds `=2+3` (a formula that doesn't spill, so its spill range is M1 itself); each formula is in B1.
//! Expected values measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval_with(formula: &str, m1: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    s.cells.set(CellRef::new(0, 12), Cell::formula(Formula::new(m1)));
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn eval(formula: &str) -> Value {
    eval_with(formula, "=2+3")
}

#[test]
fn anchorarray_of_reference_expressions_measured() {
    let rows: Vec<(&str, Value)> = vec![
        ("=ROWS(_xlfn.ANCHORARRAY(INDEX(M:M,1)))", Value::Number(1.0)),
        ("=SUM(_xlfn.ANCHORARRAY(INDEX(M:M,1)))", Value::Number(5.0)),
        ("=SUM(_xlfn.ANCHORARRAY(OFFSET(M1,0,0)))", Value::Number(5.0)),
        (r#"=SUM(_xlfn.ANCHORARRAY(INDIRECT("M1")))"#, Value::Number(5.0)),
        ("=SUM(_xlfn.ANCHORARRAY(IF(TRUE,M1)))", Value::Number(5.0)),
        ("=SUM(_xlfn.ANCHORARRAY((M1)))", Value::Number(5.0)),
        ("=ISREF(_xlfn.ANCHORARRAY(INDEX(M:M,1)))", Value::Bool(true)),
    ];
    let bad: Vec<String> = rows
        .iter()
        .filter_map(|(f, want)| {
            let got = eval(f);
            (got != *want).then(|| format!("{f}: got {got:?}, Excel {want:?}"))
        })
        .collect();
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
fn anchorarray_of_an_expression_matches_the_spill_operator() {
    // When M1 spills, ANCHORARRAY of an expression naming M1 is the same range as M1#.
    for f in ["INDEX(M:M,1)", "OFFSET(M1,0,0)", "IF(TRUE,M1)"] {
        let via_fn = eval_with(&format!("=SUM(_xlfn.ANCHORARRAY({f}))"), "=SEQUENCE(3)");
        let via_op = eval_with("=SUM(M1#)", "=SEQUENCE(3)");
        assert_eq!(via_op, Value::Number(6.0));
        assert_eq!(via_fn, via_op, "{f}");
    }
}
