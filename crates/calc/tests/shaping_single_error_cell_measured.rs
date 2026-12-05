//! Array-shaping functions given a reference to ONE cell that holds an error treat it as a 1x1 array whose element is
//! the error (TOCOL/FILTER/CHOOSECOLS/CHOOSEROWS give {#DIV/0!}, the ignore-errors modes #CALC!); a scalar error value
//! still propagates. Expected values measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe
//! workbook; no Excel-produced bytes are included.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// N1 `=1/0`. The formula goes in A30.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    s.cells.set(CellRef::new(0, 13), Cell::formula(Formula::new("=1/0")));
    let at = CellRef::new(29, 0);
    s.cells.set(at, Cell::formula(Formula::new(&format!("={formula}"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

/// `ROWS&"x"&COLUMNS` of `x`, or `"E"&ERROR.TYPE` when `x` is an error.
fn shape(x: &str) -> String {
    let e = format!(r#"ROWS({x})&"x"&COLUMNS({x})"#);
    format!(r#"IFERROR({e},"E"&ERROR.TYPE({e}))"#)
}

#[test]
fn shaping_single_error_cell_measured() {
    let rows: &[(&str, &str)] = &[
        // A single-cell reference holding an error: a 1x1 array.
        ("TOCOL(N1)", "1x1"),
        ("TOCOL(N1,2)", "E14"),
        ("TOCOL(N1,3)", "E14"),
        ("TOROW(N1,2)", "E14"),
        (r#"FILTER(N1,TRUE)"#, "1x1"),
        ("CHOOSECOLS(N1,1)", "1x1"),
        ("CHOOSEROWS(N1,1)", "1x1"),
        (r#"TEXTSPLIT(SEQUENCE(1)/0,",")"#, "1x1"),
        // Unchanged: a scalar error value propagates; a 1x1 computed array keeps its shape.
        ("TOCOL(1/0)", "E2"),
        ("TOCOL(SEQUENCE(1)/0)", "1x1"),
        ("TOCOL(SEQUENCE(1)/0,2)", "E14"),
        ("FILTER(1/0,TRUE)", "E2"),
        ("FILTER(SEQUENCE(1)/0,TRUE)", "1x1"),
        ("CHOOSECOLS(1/0,1)", "E2"),
        ("CHOOSECOLS(SEQUENCE(1)/0,1)", "1x1"),
        ("CHOOSEROWS(1/0,1)", "E2"),
        ("CHOOSEROWS(SEQUENCE(1)/0,1)", "1x1"),
        (r#"TEXTSPLIT(N1,",")"#, "E2"),
        (r#"TEXTSPLIT(1/0,",")"#, "E2"),
    ];
    let bad: Vec<String> = rows
        .iter()
        .filter_map(|(x, want)| {
            let got = eval(&shape(x));
            (got != Value::from(*want)).then(|| format!("{x}: got {got:?}, Excel {want:?}"))
        })
        .collect();
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
