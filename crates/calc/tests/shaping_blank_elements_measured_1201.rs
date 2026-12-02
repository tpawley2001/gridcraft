//! Array-shaping functions (TOCOL, TOROW, WRAPROWS, HSTACK) keep an empty source cell as a blank element:
//! ISBLANK is TRUE, COUNTA counts it, TEXTJOIN/CONCAT/ARRAYTOTEXT join it as empty text, IFERROR over the array
//! gives 0 for it. Expected values measured in Microsoft 365 Excel (en-US, CalculateFull, dynamic-array formulas)
//! on a synthetic probe workbook. Data: E1:E10 = 1, 2, "3", TRUE, (empty), 4.5, -2, 0, "abc", 10.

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
    set(&mut wb, "E1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "E2", Cell::value(Value::Number(2.0)));
    set(&mut wb, "E3", Cell::value(Value::Text("3".into())));
    set(&mut wb, "E4", Cell::value(Value::Bool(true)));
    set(&mut wb, "E6", Cell::value(Value::Number(4.5)));
    set(&mut wb, "E7", Cell::value(Value::Number(-2.0)));
    set(&mut wb, "E8", Cell::value(Value::Number(0.0)));
    set(&mut wb, "E9", Cell::value(Value::Text("abc".into())));
    set(&mut wb, "E10", Cell::value(Value::Number(10.0)));
    wb
}

#[test]
fn shaping_blank_elements_measured_1201() {
    let rows: &[(&str, &str, Want)] = &[
        ("B1", r#"=ISBLANK(INDEX(TOCOL(E1:E10,2),5))"#, Bool(true)),
        ("B2", r#"=ISBLANK(INDEX(TOCOL(E1:E10),5))"#, Bool(true)),
        ("B3", r#"=ISNUMBER(INDEX(TOCOL(E1:E10,2),5))"#, Bool(false)),
        ("B4", r#"=TYPE(INDEX(TOCOL(E1:E10,2),5))"#, Num(64.0)),
        ("B5", r#"=INDEX(TOCOL(E1:E10,2),5)&"x""#, Text(r#"x"#)),
        ("B6", r#"=LEN(INDEX(TOCOL(E1:E10,2),5))"#, Num(0.0)),
        ("B7", r#"=COUNTA(TOCOL(E1:E10,2))"#, Num(10.0)),
        ("B8", r#"=COUNT(TOCOL(E1:E10,2))"#, Num(6.0)),
        ("B9", r#"=SUM(--ISBLANK(TOCOL(E1:E10,2)))"#, Num(1.0)),
        ("B10", r#"=SUM(--ISBLANK(TOCOL(E1:E10)))"#, Num(1.0)),
        ("B11", r#"=TEXTJOIN(",",TRUE,TOCOL(E1:E10))"#, Text(r#"1,2,3,TRUE,4.5,-2,0,abc,10"#)),
        ("B12", r#"=TEXTJOIN(",",TRUE,TOCOL(E1:E10,2))"#, Text(r#"1,2,3,TRUE,4.5,-2,0,abc,10"#)),
        ("B13", r#"=TEXTJOIN(",",FALSE,TOCOL(E1:E10,2))"#, Text(r#"1,2,3,TRUE,,4.5,-2,0,abc,10"#)),
        ("B14", r#"=TEXTJOIN(",",FALSE,TOCOL(E1:E10))"#, Text(r#"1,2,3,TRUE,,4.5,-2,0,abc,10"#)),
        ("B15", r#"=TEXTJOIN(",",,TOCOL(E1:E10))"#, Text(r#"1,2,3,TRUE,4.5,-2,0,abc,10"#)),
        ("B16", r#"=TEXTJOIN(",",,TOCOL(E1:E10,0))"#, Text(r#"1,2,3,TRUE,4.5,-2,0,abc,10"#)),
        ("B17", r#"=TEXTJOIN(",",,E1:E10)"#, Text(r#"1,2,3,TRUE,4.5,-2,0,abc,10"#)),
        ("B18", r#"=TEXTJOIN(",",TRUE,TOROW(E1:E10,2,TRUE))"#, Text(r#"1,2,3,TRUE,4.5,-2,0,abc,10"#)),
        ("B19", r#"=TEXTJOIN(",",TRUE,HSTACK(E5,1))"#, Text(r#"1"#)),
        ("B20", r#"=TEXTJOIN(",",TRUE,WRAPROWS(E1:E10,5))"#, Text(r#"1,2,3,TRUE,4.5,-2,0,abc,10"#)),
        ("B21", r#"=TEXTJOIN(",",TRUE,IF(1,E1:E10))"#, Text(r#"1,2,3,TRUE,4.5,-2,0,abc,10"#)),
        ("B22", r#"=TEXTJOIN(",",TRUE,CHOOSECOLS(TOROW(E1:E10,2),5))"#, Text(r#""#)),
        ("B23", r#"=CONCAT(TOCOL(E1:E10,2))"#, Text(r#"123TRUE4.5-20abc10"#)),
        ("B24", r#"=CONCAT(TOCOL(E1:E10))"#, Text(r#"123TRUE4.5-20abc10"#)),
        ("B25", r#"=ARRAYTOTEXT(TOCOL(E1:E10,2))"#, Text(r#"1, 2, 3, TRUE, , 4.5, -2, 0, abc, 10"#)),
        ("B26", r#"=ARRAYTOTEXT(TOCOL(E1:E10))"#, Text(r#"1, 2, 3, TRUE, , 4.5, -2, 0, abc, 10"#)),
        ("B40", r#"=TEXTJOIN("|",FALSE,IFERROR(HSTACK(E5,1),"E"))"#, Text(r#"0|1"#)),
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
