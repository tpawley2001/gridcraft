//! LINEST/LOGEST of an exact fit (y = x, no intercept) and of two points with an intercept (df = 0) (1204zzb)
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
    set(&mut wb, "D1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "D2", Cell::value(Value::Number(2.0)));
    set(&mut wb, "F1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "F2", Cell::value(Value::Number(1.0)));
    set(&mut wb, "F3", Cell::value(Value::Number(1.0)));
    set(&mut wb, "F4", Cell::value(Value::Number(1.0)));
    set(&mut wb, "F5", Cell::value(Value::Number(1.0)));
    set(&mut wb, "G1", Cell::value(Value::Number(3.0)));
    set(&mut wb, "G2", Cell::value(Value::Number(5.0)));
    wb
}

#[test]
fn linest_exact_fit_stats() {
    let rows: &[(&str, &str, Want)] = &[
        ("B581", r#"=INDEX(LINEST(F1:F5,F1:F5,FALSE,TRUE),1,1)"#, Want::Num(1.0)),
        ("B582", r#"=INDEX(LOGEST(F1:F5,F1:F5,FALSE,TRUE),1,1)"#, Want::Num(1.0)),
        ("B583", r#"=INDEX(LINEST(F1:F5,F1:F5,FALSE,TRUE),1,2)"#, Want::Num(0.0)),
        ("B584", r#"=INDEX(LOGEST(F1:F5,F1:F5,FALSE,TRUE),1,2)"#, Want::Num(1.0)),
        ("B585", r#"=INDEX(LINEST(F1:F5,F1:F5,FALSE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B586", r#"=INDEX(LOGEST(F1:F5,F1:F5,FALSE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B587", r#"=INDEX(LINEST(F1:F5,F1:F5,FALSE,TRUE),3,1)"#, Want::Num(1.0)),
        ("B588", r#"=INDEX(LOGEST(F1:F5,F1:F5,FALSE,TRUE),3,1)"#, Want::Num(1.0)),
        ("B589", r#"=INDEX(LINEST(F1:F5,F1:F5,FALSE,TRUE),3,2)"#, Want::Num(0.0)),
        ("B590", r#"=INDEX(LOGEST(F1:F5,F1:F5,FALSE,TRUE),3,2)"#, Want::Num(0.0)),
        ("B591", r#"=INDEX(LINEST(F1:F5,F1:F5,FALSE,TRUE),4,1)"#, Want::Err("#NUM!")),
        ("B592", r#"=INDEX(LOGEST(F1:F5,F1:F5,FALSE,TRUE),4,1)"#, Want::Err("#NUM!")),
        ("B593", r#"=INDEX(LINEST(F1:F5,F1:F5,FALSE,TRUE),4,2)"#, Want::Num(4.0)),
        ("B594", r#"=INDEX(LOGEST(F1:F5,F1:F5,FALSE,TRUE),4,2)"#, Want::Num(4.0)),
        ("B595", r#"=INDEX(LINEST(F1:F5,F1:F5,FALSE,TRUE),5,1)"#, Want::Num(5.0)),
        ("B596", r#"=INDEX(LOGEST(F1:F5,F1:F5,FALSE,TRUE),5,1)"#, Want::Num(0.0)),
        ("B597", r#"=INDEX(LINEST(F1:F5,F1:F5,FALSE,TRUE),5,2)"#, Want::Num(0.0)),
        ("B598", r#"=INDEX(LOGEST(F1:F5,F1:F5,FALSE,TRUE),5,2)"#, Want::Num(0.0)),
        ("B649", r#"=INDEX(LINEST(G1:G2,D1:D2,TRUE,TRUE),3,2)"#, Want::Num(0.0)),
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
