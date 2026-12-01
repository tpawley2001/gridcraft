//! FACTDOUBLE argument types and limits (1130z)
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
    #[allow(unused_mut)]
    let mut wb = Workbook::new();
    set(&mut wb, "H1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "I1", Cell::value(Value::Number(3.0)));
    set(&mut wb, "J1", Cell::value(Value::Number(5.0)));
    set(&mut wb, "K1", Cell::value(Value::Text(r#"a"#.into())));
    set(&mut wb, "L1", Cell::value(Value::Text(r#"c"#.into())));
    set(&mut wb, "H2", Cell::value(Value::Number(10.0)));
    set(&mut wb, "I2", Cell::value(Value::Number(30.0)));
    set(&mut wb, "J2", Cell::value(Value::Number(50.0)));
    set(&mut wb, "K2", Cell::value(Value::Number(70.0)));
    set(&mut wb, "L2", Cell::value(Value::Number(90.0)));
    set(&mut wb, "H3", Cell::value(Value::Text(r#"p"#.into())));
    set(&mut wb, "I3", Cell::value(Value::Text(r#"q"#.into())));
    set(&mut wb, "J3", Cell::value(Value::Text(r#"r"#.into())));
    set(&mut wb, "K3", Cell::value(Value::Text(r#"s"#.into())));
    set(&mut wb, "L3", Cell::value(Value::Text(r#"t"#.into())));
    set(&mut wb, "H5", Cell::value(Value::Number(100.0)));
    set(&mut wb, "I5", Cell::value(Value::Number(1.0)));
    set(&mut wb, "J5", Cell::value(Value::Text(r#"a"#.into())));
    set(&mut wb, "H6", Cell::value(Value::Text(r#"x"#.into())));
    set(&mut wb, "I6", Cell::value(Value::Number(2.0)));
    set(&mut wb, "J6", Cell::value(Value::Text(r#"b"#.into())));
    set(&mut wb, "H7", Cell::value(Value::Bool(true)));
    set(&mut wb, "I7", Cell::value(Value::Number(3.0)));
    set(&mut wb, "J7", Cell::value(Value::Text(r#"a"#.into())));
    set(&mut wb, "I8", Cell::value(Value::Number(4.0)));
    set(&mut wb, "J8", Cell::value(Value::Text(r#"B"#.into())));
    set(&mut wb, "H9", Cell::value(Value::Text(r#"200"#.into())));
    set(&mut wb, "I9", Cell::value(Value::Number(5.0)));
    set(&mut wb, "J9", Cell::value(Value::Text(r#"a*"#.into())));
    set(&mut wb, "H10", Cell::value(Value::Number(300.0)));
    set(&mut wb, "I10", Cell::value(Value::Number(6.0)));
    set(&mut wb, "C50", Cell::value(Value::Text(r#"3"#.into())));
    set(&mut wb, "D50", Cell::value(Value::Text(r#"5"#.into())));
    set(&mut wb, "C67", Cell::value(Value::Number(9.0)));
    set(&mut wb, "D67", Cell::value(Value::Number(10.0)));
    set(&mut wb, "E67", Cell::value(Value::Number(11.0)));
    set(&mut wb, "F67", Cell::value(Value::Number(12.0)));
    wb
}

#[test]
fn factdouble_edges_measured() {
    let rows: &[(&str, &str, Want)] = &[
        ("B85", r#"=FACTDOUBLE(-1)"#, Want::Num(1.0)),
        ("B86", r#"=FACTDOUBLE(-1.5)"#, Want::Err(r#"#NUM!"#)),
        ("B87", r#"=FACTDOUBLE(0)"#, Want::Num(1.0)),
        ("B88", r#"=FACTDOUBLE(300)"#, Want::Num(8.154414069380598e+307)),
        ("B89", r#"=FACTDOUBLE(301)"#, Want::Err(r#"#NUM!"#)),
        ("B90", r#"=FACTDOUBLE(5.9)"#, Want::Num(15.0)),
        ("B91", r#"=FACTDOUBLE("7")"#, Want::Num(105.0)),
        ("B92", r#"=FACTDOUBLE(TRUE)"#, Want::Err(r#"#VALUE!"#)),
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
