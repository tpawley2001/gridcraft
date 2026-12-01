//! IMLN of a complex number whose squared modulus underflows (Excel 365, measured)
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
    set(&mut wb, "E1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "E2", Cell::value(Value::Number(2.0)));
    set(&mut wb, "E3", Cell::value(Value::Text(r#"3"#.into())));
    set(&mut wb, "E4", Cell::value(Value::Bool(true)));
    set(&mut wb, "E6", Cell::value(Value::Number(4.5)));
    set(&mut wb, "E7", Cell::value(Value::Number(-2.0)));
    set(&mut wb, "E8", Cell::value(Value::Number(0.0)));
    set(&mut wb, "E9", Cell::value(Value::Text(r#"abc"#.into())));
    set(&mut wb, "E10", Cell::value(Value::Number(10.0)));
    wb
}

#[test]
fn imln_tiny_modulus_measured() {
    let rows: &[(&str, &str, Want)] = &[
        ("B31", r#"=IMLN("1e-310")"#, Want::Err(r#"#NUM!"#)),
        ("B32", r#"=IMLN("1e-160+1e-160i")"#, Want::Err(r#"#NUM!"#)),
        ("B33", r#"=IMLN("1e-200i")"#, Want::Text(r#"-460.517018598809+1.5707963267949i"#)),
        ("B34", r#"=IMLN("-1e-300")"#, Want::Text(r#"-690.775527898214+3.14159265358979i"#)),
        ("B35", r#"=IMLN("1e-320i")"#, Want::Err(r#"#NUM!"#)),
        ("B36", r#"=IMABS("1e-200+1e-200i")"#, Want::Num(1.414213562373095e-200)),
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
