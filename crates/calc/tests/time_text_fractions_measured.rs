//! Time text with fractional seconds (TIMEVALUE, VALUE, SECOND, text-to-number coercion).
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
    set(&mut wb, "I1", Cell::value(Value::Number(2.0)));
    set(&mut wb, "J1", Cell::value(Value::Number(3.0)));
    set(&mut wb, "K1", Cell::value(Value::Number(1e-17)));
    set(&mut wb, "H2", Cell::value(Value::Number(4.0)));
    set(&mut wb, "I2", Cell::value(Value::Number(5.0)));
    set(&mut wb, "J2", Cell::value(Value::Number(6.0)));
    set(&mut wb, "K2", Cell::value(Value::Text(r#"3"#.into())));
    set(&mut wb, "H3", Cell::value(Value::Number(7.0)));
    set(&mut wb, "I3", Cell::value(Value::Number(8.0)));
    set(&mut wb, "J3", Cell::value(Value::Number(10.0)));
    set(&mut wb, "K3", Cell::formula(Formula::new(r#"=NA()"#)));
    set(&mut wb, "H4", Cell::value(Value::Text(r#"x"#.into())));
    set(&mut wb, "I4", Cell::value(Value::Bool(true)));
    wb
}

#[test]
fn time_text_fractional_seconds_match_excel() {
    let rows: &[(&str, &str, Want)] = &[
        ("B102", r#"=TIMEVALUE("0:0:0.4999")*86400"#, Want::Num(0.5)),
        ("B103", r#"=TIMEVALUE("0:0:0.4994")*86400"#, Want::Num(0.499)),
        ("B104", r#"=TIMEVALUE("0:0:0.4995")*86400"#, Want::Num(0.5)),
        ("B105", r#"=TIMEVALUE("0:0:0.0005")*86400000"#, Want::Num(1.0)),
        ("B106", r#"=TIMEVALUE("0:0:0.00049")*86400000"#, Want::Num(0.0)),
        ("B107", r#"=TIMEVALUE("0:0:0.123456789")*86400"#, Want::Num(0.12299999999999998)),
        ("B108", r#"=SECOND("1:2:59.4994")"#, Want::Num(59.0)),
        ("B109", r#"=SECOND("1:2:59.4995")"#, Want::Num(0.0)),
        ("B110", r#"=SECOND("1:2:59.49949")"#, Want::Num(59.0)),
        ("B111", r#"=SECOND("0:0:0.4999")"#, Want::Num(1.0)),
        ("B112", r#"=VALUE("1:2:59.4999")*86400-3779"#, Want::Num(0.5)),
        ("B113", r#"=("1:2:59.4999"+0)*86400-3779"#, Want::Num(0.5)),
        ("B114", r#"=VALUE("2026-1-1 0:0:0.4999")-46023"#, Want::Num(5.787034751847386e-06)),
        ("B115", r#"=TIMEVALUE("59:59.4999")*86400"#, Want::Num(3599.5)),
        ("B116", r#"=SECOND("59:59.4999")"#, Want::Num(0.0)),
        ("B117", r#"=MINUTE("0:59:59.9996")"#, Want::Num(0.0)),
        ("B118", r#"=HOUR("0:59:59.9996")"#, Want::Num(1.0)),
        ("B119", r#"=SECOND(TIMEVALUE("1:2:59.4999"))"#, Want::Num(0.0)),
        ("B120", r#"=SECOND(3779.4999/86400)"#, Want::Num(59.0)),
        ("B121", r#"=SECOND(3779.4995/86400)"#, Want::Num(59.0)),
        ("B122", r#"=TEXT("0:0:0.4999","ss.000")"#, Want::Text(r#"00.500"#)),
        ("B123", r#"=TEXT(TIMEVALUE("0:0:0.4999"),"ss.0000")"#, Want::Err(r#"#VALUE!"#)),
        ("B124", r#"=VALUE("0:0:0.49999999")*86400"#, Want::Num(0.5)),
        ("B125", r#"=VALUE("0:0:.4999")*86400"#, Want::Err(r#"#VALUE!"#)),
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
