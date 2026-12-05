//! Spill references given to INDIRECT as text (`INDIRECT("D1#")`) and a typed range operator whose right end is a spill
//! reference (`D1:E1#`). Expected values measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe
//! workbooks; no Excel-produced bytes are included.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// D1 `=SEQUENCE(3)` (D1:D3), E1 `=SEQUENCE(2,3)` (E1:G2), H5 `=SEQUENCE(2,2,10)` (H5:I6), I1 = 5, K1 `=SEQUENCE(1)`,
/// L1 `=FILTER(D1:D3,D1:D3>5,"none")`, N1 `=1/0`, M1 blank. The formula goes in A30.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    let f = |t: &str| Cell::formula(Formula::new(t));
    s.cells.set(CellRef::new(0, 3), f("=SEQUENCE(3)"));
    s.cells.set(CellRef::new(0, 4), f("=SEQUENCE(2,3)"));
    s.cells.set(CellRef::new(4, 7), f("=SEQUENCE(2,2,10)"));
    s.cells.set(CellRef::new(0, 8), Cell::value(Value::Number(5.0)));
    s.cells.set(CellRef::new(0, 10), f("=SEQUENCE(1)"));
    s.cells.set(CellRef::new(0, 11), f(r#"=FILTER(D1:D3,D1:D3>5,"none")"#));
    s.cells.set(CellRef::new(0, 13), f("=1/0"));
    let at = CellRef::new(29, 0);
    s.cells.set(at, f(&format!("={formula}")));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

/// `ROWS&"x"&COLUMNS&"s"&SUM` of `x`, or `"E"&ERROR.TYPE` when that is an error.
fn shape(x: &str) -> String {
    let e = format!(r#"ROWS({x})&"x"&COLUMNS({x})&"s"&SUM({x})"#);
    format!(r#"IFERROR({e},"E"&ERROR.TYPE({e}))"#)
}

fn check(rows: &[(String, Value)]) {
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
fn indirect_spill_reference_text_measured() {
    let a1: &[(&str, &str)] = &[
        ("D1#", "3x1s6"),
        ("$D$1#", "3x1s6"),
        ("d1#", "3x1s6"),
        ("E1#", "2x3s21"),
        ("I1#", "E4"),
        ("M1#", "E4"),
        ("K1#", "1x1s1"),
        ("N1#", "E4"),
        ("L1#", "1x1s0"),
        ("Sheet1!D1#", "3x1s6"),
        ("'Sheet1'!E1#", "2x3s21"),
        ("D1#:D5", "E4"),
        ("D1:E1#", "E4"),
        ("D1#:E1#", "E4"),
        ("D1 #", "3x1s6"),
        ("D1##", "E4"),
        (" D1#", "E4"),
        ("D1# ", "3x1s6"),
        ("D2#", "E4"),
        ("H5#", "2x2s46"),
        ("R1C4#", "E4"),
        ("#", "E4"),
        ("D#", "E4"),
        ("A1:H5#", "E4"),
    ];
    let r1c1: &[(&str, &str)] = &[("R1C4#", "3x1s6"), ("R1C5#", "2x3s21"), ("R[0]C[3]#", "E4"), ("D1#", "E4")];
    let mut rows: Vec<(String, Value)> = a1.iter().map(|(t, want)| (shape(&format!(r#"INDIRECT("{t}")"#)), Value::from(*want))).collect();
    rows.extend(r1c1.iter().map(|(t, want)| (shape(&format!(r#"INDIRECT("{t}",FALSE)"#)), Value::from(*want))));
    rows.push((r#"ISREF(INDIRECT("D1#"))"#.into(), Value::Bool(true)));
    rows.push((r#"AREAS(INDIRECT("D1#"))"#.into(), Value::Number(1.0)));
    rows.push((r#"CELL("address",INDIRECT("E1#"))"#.into(), Value::from("$E$1")));
    check(&rows);
}

#[test]
fn typed_range_with_spill_reference_on_the_right_measured() {
    let rows: Vec<(String, Value)> = vec![
        (shape("D1:E1#"), Value::from("2x4s24")),
        (r#"ROWS(D2:E1#)&"x"&COLUMNS(D2:E1#)"#.into(), Value::from("2x4")),
        (r#"ROWS(J9:H5#)&"x"&COLUMNS(J9:H5#)"#.into(), Value::from("5x3")),
    ];
    check(&rows);
}
