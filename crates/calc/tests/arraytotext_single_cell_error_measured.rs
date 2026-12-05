//! ARRAYTOTEXT of a reference to one cell that holds an error returns the error, however the reference is produced;
//! arrays (even 1x1) and multi-cell references still write their errors as text. Expected values measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook; no Excel-produced bytes are included.
use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// N1 `=1/0`, N2 = 2, N3 `=NA()`, O1 = "x", P1 `=SEQUENCE(1)/0`. The formula goes in A30.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    let f = |t: &str| Cell::formula(Formula::new(t));
    s.cells.set(CellRef::new(0, 13), f("=1/0"));
    s.cells.set(CellRef::new(1, 13), Cell::value(Value::Number(2.0)));
    s.cells.set(CellRef::new(2, 13), f("=NA()"));
    s.cells.set(CellRef::new(0, 14), Cell::value(Value::from("x")));
    s.cells.set(CellRef::new(0, 15), f("=SEQUENCE(1)/0"));
    let at = CellRef::new(29, 0);
    s.cells.set(at, f(&format!("={formula}")));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn arraytotext_single_cell_error_measured() {
    let div = Value::Error(CellError::Div0);
    let na = Value::Error(CellError::NA);
    let t = |s: &str| Value::from(s);
    let mut rows: Vec<(String, Value)> = Vec::new();
    for src in
        ["N1", "(N1)", "N1:N1", "IF(1,N1)", "INDEX(N1:N2,1)", "OFFSET(N1,0,0)", r#"INDIRECT("N1")"#, "CHOOSE(1,N1)", "LET(a,N1,a)", "P1", "P1#"]
    {
        rows.push((format!("ARRAYTOTEXT({src})"), div.clone()));
        rows.push((format!("ARRAYTOTEXT({src},1)"), div.clone()));
        rows.push((format!("VALUETOTEXT({src})"), t("#DIV/0!")));
    }
    rows.push(("ARRAYTOTEXT(N3)".into(), na.clone()));
    rows.push(("ARRAYTOTEXT(N3,1)".into(), na));
    rows.push(("ARRAYTOTEXT(N1:N2)".into(), t("#DIV/0!, 2")));
    rows.push(("ARRAYTOTEXT(N1:N2,1)".into(), t("{#DIV/0!;2}")));
    rows.push(("ARRAYTOTEXT(N1:O1,1)".into(), t(r#"{#DIV/0!,"x"}"#)));
    rows.push(("ARRAYTOTEXT({#N/A})".into(), t("#N/A")));
    rows.push(("ARRAYTOTEXT({#N/A},1)".into(), t("{#N/A}")));
    rows.push(("ARRAYTOTEXT(SEQUENCE(1)/0)".into(), t("#DIV/0!")));
    rows.push(("ARRAYTOTEXT(SEQUENCE(1)/0,1)".into(), t("{#DIV/0!}")));
    rows.push(("ARRAYTOTEXT(N2,1)".into(), t("{2}")));
    rows.push(("ARRAYTOTEXT(1/0,1)".into(), div));
    let bad: Vec<String> = rows
        .iter()
        .filter_map(|(f, want)| {
            let got = eval(f);
            (got != *want).then(|| format!("{f}: got {got:?}, Excel {want:?}"))
        })
        .collect();
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
