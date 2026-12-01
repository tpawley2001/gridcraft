//! Database-function field argument (exact header match, no trimming; TRUE = column 1) and COUNTIF/SUMIF over a
//! union of references (#VALUE!). Expected values measured in Microsoft 365 Excel on a synthetic probe workbook.
//! Data: P1:Q4 = Name/Amt with (a,1), (b,2), (a,3); S1:S2 = criteria Name / a; Z1:Z3 empty.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

#[allow(dead_code)]
enum Want {
    Num(f64),
    Text(&'static str),
    Bool(bool),
    Err(&'static str),
}
use Want::*;

fn set(wb: &mut Workbook, a1: &str, c: Cell) {
    wb.sheet_mut(0).unwrap().cells.set(CellRef::parse(a1).unwrap(), c);
}

fn book() -> Workbook {
    let mut wb = Workbook::new();
    let t = |s: &str| Cell::value(Value::Text(s.into()));
    let num = |x: f64| Cell::value(Value::Number(x));
    set(&mut wb, "P1", t("Name"));
    set(&mut wb, "Q1", t("Amt"));
    for (r, (nm, amt)) in [("a", 1.0), ("b", 2.0), ("a", 3.0)].into_iter().enumerate() {
        set(&mut wb, &format!("P{}", r + 2), t(nm));
        set(&mut wb, &format!("Q{}", r + 2), num(amt));
    }
    set(&mut wb, "S1", t("Name"));
    set(&mut wb, "S2", t("a"));
    wb
}

#[test]
fn dfield_union_measured_1201() {
    let rows: &[(&str, &str, Want)] = &[
        ("B33", r#"=COUNTIF((Z1:Z2,Z3),"")"#, Err("#VALUE!")),
        ("B34", r#"=SUMIF((P2:P3,P4),"a")"#, Err("#VALUE!")),
        ("B37", r#"=DSUM(P1:Q4,"Amt",S1:S2)"#, Num(4.0)),
        ("B38", r#"=DSUM(P1:Q4," Amt",S1:S2)"#, Err("#VALUE!")),
        ("B39", r#"=DSUM(P1:Q4,"Amt ",S1:S2)"#, Err("#VALUE!")),
        ("B40", r#"=DSUM(P1:Q4,"amt",S1:S2)"#, Num(4.0)),
        ("B41", r#"=DSUM(P1:Q4,"AMT",S1:S2)"#, Num(4.0)),
        ("B42", r#"=DSUM(P1:Q4,2,S1:S2)"#, Num(4.0)),
        ("B43", r#"=DSUM(P1:Q4,2.9,S1:S2)"#, Num(4.0)),
        ("B44", r#"=DSUM(P1:Q4,0,S1:S2)"#, Err("#VALUE!")),
        ("B45", r#"=DSUM(P1:Q4,3,S1:S2)"#, Err("#VALUE!")),
        ("B46", r#"=DSUM(P1:Q4,-1,S1:S2)"#, Err("#VALUE!")),
        ("B47", r#"=DSUM(P1:Q4,"",S1:S2)"#, Err("#VALUE!")),
        ("B48", r#"=DSUM(P1:Q4,TRUE,S1:S2)"#, Num(0.0)),
        ("B49", r#"=DSUM(P1:Q4,"2",S1:S2)"#, Err("#VALUE!")),
        ("B50", r#"=DSUM(P1:Q4,"Am*",S1:S2)"#, Err("#VALUE!")),
        ("B51", r#"=DSUM(P1:Q4,Q1,S1:S2)"#, Num(4.0)),
        ("B52", r#"=DCOUNT(P1:Q4,,S1:S2)"#, Num(2.0)),
        ("B53", r#"=DCOUNTA(P1:Q4,,S1:S2)"#, Num(2.0)),
        ("B54", r#"=DCOUNT(P1:Q4,"Name",S1:S2)"#, Num(0.0)),
        ("B55", r#"=DGET(P1:Q4," Amt",S1:S2)"#, Err("#VALUE!")),
    ];
    let mut wb = book();
    for (cell, f, _) in rows {
        set(&mut wb, cell, Cell::formula(Formula::new(f)));
    }
    Calc::new().recalc_all(&mut wb);
    let mut bad = Vec::new();
    for (cell, f, want) in rows {
        let got = wb.sheet(0).unwrap().value(CellRef::parse(cell).unwrap());
        let ok = match (want, &got) {
            (Num(w), Value::Number(g)) => (w - g).abs() <= 1e-9 * w.abs().max(1e-300) || w == g,
            (Text(w), Value::Text(g)) => &**g == *w,
            (Bool(w), Value::Bool(g)) => w == g,
            (Err(w), Value::Error(e)) => CellError::parse(w) == Some(*e),
            _ => false,
        };
        if !ok {
            bad.push(format!("{cell} {f}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
