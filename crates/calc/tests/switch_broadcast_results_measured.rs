//! SWITCH over an array expression broadcasts array-valued results and default (Excel 365, measured)
//! Expected values measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook.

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

fn set(wb: &mut Workbook, a1: &str, c: Cell) {
    wb.sheet_mut(0).unwrap().cells.set(CellRef::parse(a1).unwrap(), c);
}

fn book() -> Workbook {
    let mut wb = Workbook::new();
    set(&mut wb, "F1", Cell::value(Value::Text("a".into())));
    set(&mut wb, "F2", Cell::value(Value::Text("B".into())));
    set(&mut wb, "F3", Cell::formula(Formula::new("=NA()")));
    set(&mut wb, "G1", Cell::value(Value::Number(2.0)));
    set(&mut wb, "G2", Cell::value(Value::Number(4.0)));
    set(&mut wb, "G3", Cell::value(Value::Number(4.0)));
    set(&mut wb, "L1", Cell::formula(Formula::new("=1/0")));
    wb
}

#[test]
fn switch_broadcast_results_measured() {
    let rows: &[(&str, &str, Want)] = &[
        ("B15", r#"=INDEX(SWITCH(G1:G3,2,L1,0),2)"#, Want::Num(0.0)),
        ("B16", r#"=SUM(SWITCH(G1:G3,4,{1,2,3},0))"#, Want::Num(12.0)),
        ("B19", r#"=SUM(SWITCH(G1:G3,4,1,L1,2,0))"#, Want::Err("#DIV/0!")),
        ("B22", r#"=SUM(--(SWITCH(F1:F2,"A","x","b","y")="x"))"#, Want::Num(1.0)),
        ("B23", r#"=ISNA(INDEX(SWITCH(F1:F3,"a",1,0),3))"#, Want::Bool(true)),
        ("B24", r#"=SUM(SWITCH({2,4},4,1,0))"#, Want::Num(1.0)),
        ("B25", r#"=SWITCH(G1:G1,2,"one")"#, Want::Text("one")),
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
            (Want::Num(w), Value::Number(g)) => (w - g).abs() <= 1e-9 * w.abs().max(1e-300) || w == g,
            (Want::Text(w), Value::Text(g)) => &**g == *w,
            (Want::Bool(w), Value::Bool(g)) => w == g,
            (Want::Err(w), Value::Error(e)) => CellError::parse(w) == Some(*e),
            _ => false,
        };
        if !ok {
            bad.push(format!("{cell} {f}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
