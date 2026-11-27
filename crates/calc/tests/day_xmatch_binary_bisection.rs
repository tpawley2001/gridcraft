//! Synthetic regressions for XMATCH/XLOOKUP binary search (search_mode 2 and -2) over
//! sorted and unsorted data. Expected results were read from a saved Excel CalculateFull
//! probe (calcprobes1112j, 2026-11-12); no workbook bytes are embedded. In-memory values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// E1:E10 unsorted, F1:F10 ascending, G1:G10 descending, H1:H10 the letters a..j.
fn eval(formula: &str) -> Value {
    let e = [5.0, 1.0, 9.0, 3.0, 7.0, 2.0, 8.0, 4.0, 10.0, 6.0];
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for i in 0..10u32 {
        let k = f64::from(i);
        sheet.cells.set(CellRef::new(i, 4), Cell::value(Value::Number(e[i as usize])));
        sheet.cells.set(CellRef::new(i, 5), Cell::value(Value::Number(k + 1.0)));
        sheet.cells.set(CellRef::new(i, 6), Cell::value(Value::Number(10.0 - k)));
        let letter = char::from(b'a' + u8::try_from(i).unwrap()).to_string();
        sheet.cells.set(CellRef::new(i, 7), Cell::value(Value::Text(letter.into())));
    }
    let at = CellRef::new(0, 1);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn check(cases: &[(&str, &str, &str)]) {
    let mut failures = Vec::new();
    for &(formula, kind, expected) in cases {
        let actual = eval(formula);
        let ok = match (kind, &actual) {
            ("number", Value::Number(n)) => *n == expected.parse::<f64>().unwrap(),
            ("error", Value::Error(e)) => e.to_string() == expected,
            ("text", Value::Text(s)) => s.as_ref() == expected,
            _ => false,
        };
        if !ok {
            failures.push(format!("{formula}: expected {kind} {expected}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{} of {} failed:\n{}", failures.len(), cases.len(), failures.join("\n"));
}

/// Unsorted E1:E10: the result follows the bisection path, not a sorted-order bound.
#[test]
fn xmatch_binary_unsorted() {
    check(&[
        ("=XMATCH(6,E1:E10,0,2)", "error", "#N/A"),
        ("=XMATCH(6,E1:E10,0,-2)", "error", "#N/A"),
        ("=XMATCH(6,E1:E10,-1,2)", "number", "2"),
        ("=XMATCH(6,E1:E10,-1,-2)", "number", "6"),
        ("=XMATCH(6,E1:E10,1,2)", "number", "3"),
        ("=XMATCH(6,E1:E10,1,-2)", "number", "5"),
        ("=XMATCH(5.5,E1:E10,0,2)", "error", "#N/A"),
        ("=XMATCH(5.5,E1:E10,0,-2)", "error", "#N/A"),
        ("=XMATCH(5.5,E1:E10,-1,2)", "number", "2"),
        ("=XMATCH(5.5,E1:E10,-1,-2)", "number", "6"),
        ("=XMATCH(5.5,E1:E10,1,2)", "number", "3"),
        ("=XMATCH(5.5,E1:E10,1,-2)", "number", "5"),
        ("=XMATCH(0,E1:E10,0,2)", "error", "#N/A"),
        ("=XMATCH(0,E1:E10,0,-2)", "error", "#N/A"),
        ("=XMATCH(0,E1:E10,-1,2)", "error", "#N/A"),
        ("=XMATCH(0,E1:E10,-1,-2)", "error", "#N/A"),
        ("=XMATCH(0,E1:E10,1,2)", "number", "1"),
        ("=XMATCH(0,E1:E10,1,-2)", "number", "10"),
        ("=XMATCH(11,E1:E10,0,2)", "error", "#N/A"),
        ("=XMATCH(11,E1:E10,0,-2)", "error", "#N/A"),
        ("=XMATCH(11,E1:E10,-1,2)", "number", "10"),
        ("=XMATCH(11,E1:E10,-1,-2)", "number", "1"),
        ("=XMATCH(11,E1:E10,1,2)", "error", "#N/A"),
        ("=XMATCH(11,E1:E10,1,-2)", "error", "#N/A"),
    ]);
}

/// Sorted F (ascending) and G (descending) searched both ways, including the wrong direction.
#[test]
fn xmatch_binary_sorted_either_direction() {
    check(&[
        ("=XMATCH(5.5,F1:F10,0,2)", "error", "#N/A"),
        ("=XMATCH(5.5,F1:F10,0,-2)", "error", "#N/A"),
        ("=XMATCH(5.5,F1:F10,-1,2)", "number", "5"),
        ("=XMATCH(5.5,F1:F10,-1,-2)", "number", "1"),
        ("=XMATCH(5.5,F1:F10,1,2)", "number", "6"),
        ("=XMATCH(5.5,F1:F10,1,-2)", "error", "#N/A"),
        ("=XMATCH(5,F1:F10,0,2)", "number", "5"),
        ("=XMATCH(5,F1:F10,0,-2)", "number", "5"),
        ("=XMATCH(5,F1:F10,-1,2)", "number", "5"),
        ("=XMATCH(5,F1:F10,-1,-2)", "number", "5"),
        ("=XMATCH(5,F1:F10,1,2)", "number", "5"),
        ("=XMATCH(5,F1:F10,1,-2)", "number", "5"),
        ("=XMATCH(0,F1:F10,0,2)", "error", "#N/A"),
        ("=XMATCH(0,F1:F10,0,-2)", "error", "#N/A"),
        ("=XMATCH(0,F1:F10,-1,2)", "error", "#N/A"),
        ("=XMATCH(0,F1:F10,-1,-2)", "error", "#N/A"),
        ("=XMATCH(0,F1:F10,1,2)", "number", "1"),
        ("=XMATCH(0,F1:F10,1,-2)", "number", "10"),
        ("=XMATCH(11,F1:F10,0,2)", "error", "#N/A"),
        ("=XMATCH(11,F1:F10,0,-2)", "error", "#N/A"),
        ("=XMATCH(11,F1:F10,-1,2)", "number", "10"),
        ("=XMATCH(11,F1:F10,-1,-2)", "number", "1"),
        ("=XMATCH(11,F1:F10,1,2)", "error", "#N/A"),
        ("=XMATCH(11,F1:F10,1,-2)", "error", "#N/A"),
        ("=XMATCH(5.5,G1:G10,0,2)", "error", "#N/A"),
        ("=XMATCH(5.5,G1:G10,0,-2)", "error", "#N/A"),
        ("=XMATCH(5.5,G1:G10,-1,2)", "error", "#N/A"),
        ("=XMATCH(5.5,G1:G10,-1,-2)", "number", "6"),
        ("=XMATCH(5.5,G1:G10,1,2)", "number", "1"),
        ("=XMATCH(5.5,G1:G10,1,-2)", "number", "5"),
        ("=XMATCH(5,G1:G10,0,2)", "error", "#N/A"),
        ("=XMATCH(5,G1:G10,0,-2)", "number", "6"),
        ("=XMATCH(5,G1:G10,-1,2)", "error", "#N/A"),
        ("=XMATCH(5,G1:G10,-1,-2)", "number", "6"),
        ("=XMATCH(5,G1:G10,1,2)", "number", "1"),
        ("=XMATCH(5,G1:G10,1,-2)", "number", "6"),
        ("=XMATCH(0,G1:G10,0,2)", "error", "#N/A"),
        ("=XMATCH(0,G1:G10,0,-2)", "error", "#N/A"),
        ("=XMATCH(0,G1:G10,-1,2)", "error", "#N/A"),
        ("=XMATCH(0,G1:G10,-1,-2)", "error", "#N/A"),
        ("=XMATCH(0,G1:G10,1,2)", "number", "1"),
        ("=XMATCH(0,G1:G10,1,-2)", "number", "10"),
        ("=XMATCH(11,G1:G10,0,2)", "error", "#N/A"),
        ("=XMATCH(11,G1:G10,0,-2)", "error", "#N/A"),
        ("=XMATCH(11,G1:G10,-1,2)", "number", "10"),
        ("=XMATCH(11,G1:G10,-1,-2)", "number", "1"),
        ("=XMATCH(11,G1:G10,1,2)", "error", "#N/A"),
        ("=XMATCH(11,G1:G10,1,-2)", "error", "#N/A"),
    ]);
}

/// Linear search modes 1/-1 on the same data are already right and must stay so.
#[test]
fn xmatch_linear_modes_unchanged() {
    check(&[
        ("=XMATCH(6,E1:E10,0,1)", "number", "10"),
        ("=XMATCH(6,E1:E10,0,-1)", "number", "10"),
        ("=XMATCH(6,E1:E10,-1,1)", "number", "10"),
        ("=XMATCH(6,E1:E10,-1,-1)", "number", "10"),
        ("=XMATCH(6,E1:E10,1,1)", "number", "10"),
        ("=XMATCH(6,E1:E10,1,-1)", "number", "10"),
        ("=XMATCH(5.5,E1:E10,0,1)", "error", "#N/A"),
        ("=XMATCH(5.5,E1:E10,0,-1)", "error", "#N/A"),
        ("=XMATCH(5.5,E1:E10,-1,1)", "number", "1"),
        ("=XMATCH(5.5,E1:E10,-1,-1)", "number", "1"),
        ("=XMATCH(5.5,E1:E10,1,1)", "number", "10"),
        ("=XMATCH(5.5,E1:E10,1,-1)", "number", "10"),
        ("=XMATCH(0,E1:E10,0,1)", "error", "#N/A"),
        ("=XMATCH(0,E1:E10,0,-1)", "error", "#N/A"),
        ("=XMATCH(0,E1:E10,-1,1)", "error", "#N/A"),
        ("=XMATCH(0,E1:E10,-1,-1)", "error", "#N/A"),
        ("=XMATCH(0,E1:E10,1,1)", "number", "2"),
        ("=XMATCH(0,E1:E10,1,-1)", "number", "2"),
        ("=XMATCH(11,E1:E10,0,1)", "error", "#N/A"),
        ("=XMATCH(11,E1:E10,0,-1)", "error", "#N/A"),
        ("=XMATCH(11,E1:E10,-1,1)", "number", "9"),
        ("=XMATCH(11,E1:E10,-1,-1)", "number", "9"),
        ("=XMATCH(11,E1:E10,1,1)", "error", "#N/A"),
        ("=XMATCH(11,E1:E10,1,-1)", "error", "#N/A"),
    ]);
}

/// XLOOKUP binary search returns the row XMATCH finds (if_not_found "none").
#[test]
fn xlookup_binary_follows_xmatch() {
    check(&[
        ("=XLOOKUP(6,E1:E10,H1:H10,\"none\",-1,1)", "text", "j"),
        ("=XLOOKUP(6,E1:E10,H1:H10,\"none\",-1,2)", "text", "b"),
        ("=XLOOKUP(6,E1:E10,H1:H10,\"none\",-1,-2)", "text", "f"),
        ("=XLOOKUP(6,E1:E10,H1:H10,\"none\",1,1)", "text", "j"),
        ("=XLOOKUP(6,E1:E10,H1:H10,\"none\",1,2)", "text", "c"),
        ("=XLOOKUP(6,E1:E10,H1:H10,\"none\",1,-2)", "text", "e"),
        ("=XLOOKUP(5.5,E1:E10,H1:H10,\"none\",-1,1)", "text", "a"),
        ("=XLOOKUP(5.5,E1:E10,H1:H10,\"none\",-1,2)", "text", "b"),
        ("=XLOOKUP(5.5,E1:E10,H1:H10,\"none\",-1,-2)", "text", "f"),
        ("=XLOOKUP(5.5,E1:E10,H1:H10,\"none\",1,1)", "text", "j"),
        ("=XLOOKUP(5.5,E1:E10,H1:H10,\"none\",1,2)", "text", "c"),
        ("=XLOOKUP(5.5,E1:E10,H1:H10,\"none\",1,-2)", "text", "e"),
        ("=XLOOKUP(0,E1:E10,H1:H10,\"none\",-1,1)", "text", "none"),
        ("=XLOOKUP(0,E1:E10,H1:H10,\"none\",-1,2)", "text", "none"),
        ("=XLOOKUP(0,E1:E10,H1:H10,\"none\",-1,-2)", "text", "none"),
        ("=XLOOKUP(0,E1:E10,H1:H10,\"none\",1,1)", "text", "b"),
        ("=XLOOKUP(0,E1:E10,H1:H10,\"none\",1,2)", "text", "a"),
        ("=XLOOKUP(0,E1:E10,H1:H10,\"none\",1,-2)", "text", "j"),
        ("=XLOOKUP(11,E1:E10,H1:H10,\"none\",-1,1)", "text", "i"),
        ("=XLOOKUP(11,E1:E10,H1:H10,\"none\",-1,2)", "text", "j"),
        ("=XLOOKUP(11,E1:E10,H1:H10,\"none\",-1,-2)", "text", "a"),
        ("=XLOOKUP(11,E1:E10,H1:H10,\"none\",1,1)", "text", "none"),
        ("=XLOOKUP(11,E1:E10,H1:H10,\"none\",1,2)", "text", "none"),
        ("=XLOOKUP(11,E1:E10,H1:H10,\"none\",1,-2)", "text", "none"),
    ]);
}
