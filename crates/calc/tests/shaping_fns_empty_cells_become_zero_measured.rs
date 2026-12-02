//! Array-shaping functions (TOCOL, HSTACK, WRAPROWS) keep empty referenced cells as blank elements (TEXTJOIN FALSE joins
//! them as empty text, re-measured 12-01, see `shaping_blank_elements_measured_1201.rs`); IFERROR over the array turns them into 0,
//! measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook. TOCOL's "ignore blanks" drops
//! empties before that conversion. TRIMRANGE returns a reference, so its interior empty cells stay empty (re-measured
//! 2026-11-28, see `trimrange_blanks_measured.rs`); over an all-empty range it is #REF!. Formulas only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// J1 = 1, K1 empty, L1 = "t", M1 empty, P1:Q2 empty; the formula goes in A1.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 9), Cell::value(Value::Number(1.0)));
    sheet.cells.set(CellRef::new(0, 11), Cell::value(Value::Text("t".into())));
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn text(formula: &str, expected: &str) {
    match eval(formula) {
        Value::Text(s) => assert_eq!(s.as_ref(), expected, "{formula}"),
        other => panic!("{formula}: expected text {expected:?}, got {other:?}"),
    }
}

#[test]
fn shaping_functions_return_zero_for_empty_referenced_cells() {
    text("=TEXTJOIN(\"|\",FALSE,TOCOL(J1:L1))", "1||t");
    text("=TEXTJOIN(\"|\",FALSE,TOCOL(J1:M1,2))", "1||t|");
    text("=TEXTJOIN(\"|\",FALSE,HSTACK(K1,1))", "|1");
    text("=TEXTJOIN(\"|\",FALSE,IFERROR(WRAPROWS(J1:M1,3),\"E\"))", "1|0|t|0|E|E");
}

#[test]
fn trimrange_keeps_interior_empty_cells_empty() {
    text("=TEXTJOIN(\"|\",FALSE,TRIMRANGE(J1:M1))", "1||t");
}

#[test]
fn tocol_ignore_blanks_drops_empties_before_zeroing() {
    text("=TEXTJOIN(\"|\",FALSE,TOCOL(J1:M1,1))", "1|t");
}

#[test]
fn plain_ranges_keep_empty_as_empty_text() {
    // Unchanged behaviour: TEXTJOIN over a plain range shows empties as "".
    text("=TEXTJOIN(\"|\",FALSE,J1:L1)", "1||t");
}

#[test]
fn trimrange_over_all_empty_range_is_ref_error() {
    assert_eq!(eval("=ROWS(TRIMRANGE(P1:Q2))"), Value::Error(CellError::Ref));
}
