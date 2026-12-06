//! LEGACY formulas (read from a file without dynamic-array metadata) are calculated with implicit
//! intersection and never spill. Measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic
//! probe workbooks: a 1x1 array constant in OFFSET's rows or INDIRECT's ref_text is just its element
//! (the call still returns a reference), and FORMULATEXT/ISFORMULA of a multi-cell reference read its
//! top-left cell. Dynamic-array formulas keep their own (lifting) behaviour, tested elsewhere.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn a1(s: &str) -> CellRef {
    let col = s.chars().take_while(|c| c.is_ascii_alphabetic()).fold(0u32, |n, c| n * 26 + (c as u32 - 'A' as u32 + 1)) - 1;
    let row: u32 = s.trim_start_matches(|c: char| c.is_ascii_alphabetic()).parse().unwrap();
    CellRef::new(row - 1, col)
}

/// Fixture: U1:U3 = 3,1,2; H1:H3 = 1,2,3; L1 = =SUM(H1:H3), L2 = 5, L3 = =1+1; K1 = =1+1, K2 = 7;
/// M1 = =SUM(H1:H3), M2 = 4, N1 = 1, N2 = =1+1. The probe formula goes in B<row>.
fn eval_at(row: u32, formula: &str, legacy: bool) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (cell, v) in
        [("U1", 3.0), ("U2", 1.0), ("U3", 2.0), ("H1", 1.0), ("H2", 2.0), ("H3", 3.0), ("L2", 5.0), ("K2", 7.0), ("M2", 4.0), ("N1", 1.0)]
    {
        sheet.cells.set(a1(cell), Cell::value(Value::Number(v)));
    }
    for (cell, f) in [("L1", "=SUM(H1:H3)"), ("L3", "=1+1"), ("K1", "=1+1"), ("M1", "=SUM(H1:H3)"), ("N2", "=1+1")] {
        sheet.cells.set(a1(cell), Cell::formula(Formula::new(f)));
    }
    let at = CellRef::new(row - 1, 1);
    let mut f = Formula::new(formula);
    f.legacy = legacy;
    sheet.cells.set(at, Cell::formula(f));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn matches(kind: &str, expected: &str, got: &Value) -> bool {
    match (kind, got) {
        ("num", Value::Number(n)) => *n == expected.parse::<f64>().unwrap(),
        ("bool", Value::Bool(b)) => b.to_string().eq_ignore_ascii_case(expected),
        ("text", Value::Text(t)) => t.as_ref() as &str == expected,
        ("err", Value::Error(e)) => e.to_string() == expected,
        _ => false,
    }
}

fn check(rows: &[(u32, &str, &str, &str)]) {
    let mut bad = Vec::new();
    for &(row, formula, kind, expected) in rows {
        let got = eval_at(row, formula, true);
        if !matches(kind, expected, &got) {
            bad.push(format!("B{row} {formula}: expected {kind} {expected}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} legacy rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

/// Probe 1205zq (legacy cells).
#[test]
fn legacy_one_item_array_offset_and_indirect_give_references() {
    check(&[
        (1, "=OFFSET(U1,{2},0)", "num", "2"),
        (10, "=ISREF(OFFSET(U1,{2},0))", "bool", "TRUE"),
        (11, "=ISERROR(OFFSET(U1,{2},0))", "bool", "FALSE"),
        (12, "=ERROR.TYPE(OFFSET(U1,{2},0))", "err", "#N/A"),
        (13, "=IFERROR(OFFSET(U1,{2},0),\"x\")", "num", "2"),
        (14, "=IFNA(OFFSET(U1,{2},0),\"x\")", "num", "2"),
        (54, "=SHEET(INDIRECT({\"U2\"}))", "num", "1"),
    ]);
}

/// Probes 1129ab, 1130b, 1130i, 1130v, 1201d (legacy cells, rows that do not intersect the range).
#[test]
fn legacy_formulatext_isformula_of_a_range_read_its_top_left_cell() {
    check(&[
        (162, "=FORMULATEXT(L1:L3)", "text", "=SUM(H1:H3)"),
        (165, "=ISFORMULA(L1:L2)", "bool", "TRUE"),
        (147, "=ISFORMULA(H1:H2)", "bool", "FALSE"),
        (151, "=FORMULATEXT(M1:N2)", "text", "=SUM(H1:H3)"),
        (93, "=ISFORMULA(K1:K3)", "bool", "TRUE"),
        (97, "=FORMULATEXT(K1:K2)", "text", "=1+1"),
        (206, "=FORMULATEXT(L1:L3)", "text", "=SUM(H1:H3)"),
    ]);
}

/// Guards: legacy forms that already match Excel keep matching.
#[test]
fn legacy_guards() {
    check(&[
        (20, "=OFFSET(U1,2,0)", "num", "2"),
        (21, "=ISREF(OFFSET(U1,2,0))", "bool", "TRUE"),
        (22, "=FORMULATEXT(L1)", "text", "=SUM(H1:H3)"),
        (23, "=ISFORMULA(L2)", "bool", "FALSE"),
        (24, "=SHEET(INDIRECT(\"U2\"))", "num", "1"),
    ]);
}
