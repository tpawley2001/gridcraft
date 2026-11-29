//! Array-shape functions keep an empty source cell as an empty element (INDEX of it is blank), SORT puts empty
//! elements last, and DROP of a reference stays a reference. D6:D8 empty, G1 = 5, each formula in B1
//! (dynamic-array formula). Every expected value was measured in Microsoft 365 Excel (en-US, CalculateFull)
//! on a synthetic probe workbook.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    s.cells.set(CellRef::new(0, 6), Cell::value(Value::Number(5.0)));
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn rows() -> Vec<(&'static str, Value)> {
    vec![
        (r#"=INDEX(VSTACK(D6,G1),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(VSTACK(D6,G1),1))"#, Value::Bool(true)),
        (r#"=ROWS(VSTACK(D6,G1))*10+COLUMNS(VSTACK(D6,G1))"#, Value::Number(21.0)),
        (r#"=TYPE(INDEX(VSTACK(D6,G1),1))"#, Value::Number(64.0)),
        (r#"=INDEX(HSTACK(D6,G1),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(HSTACK(D6,G1),1))"#, Value::Bool(true)),
        (r#"=ROWS(HSTACK(D6,G1))*10+COLUMNS(HSTACK(D6,G1))"#, Value::Number(12.0)),
        (r#"=TYPE(INDEX(HSTACK(D6,G1),1))"#, Value::Number(1.0)),
        (r#"=INDEX(TAKE(D6:D8,1),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(TAKE(D6:D8,1),1))"#, Value::Bool(true)),
        (r#"=ROWS(TAKE(D6:D8,1))*10+COLUMNS(TAKE(D6:D8,1))"#, Value::Number(11.0)),
        (r#"=TYPE(INDEX(TAKE(D6:D8,1),1))"#, Value::Number(1.0)),
        (r#"=INDEX(DROP(D6:D8,1),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(DROP(D6:D8,1),1))"#, Value::Bool(true)),
        (r#"=ROWS(DROP(D6:D8,1))*10+COLUMNS(DROP(D6:D8,1))"#, Value::Number(21.0)),
        (r#"=TYPE(INDEX(DROP(D6:D8,1),1))"#, Value::Number(1.0)),
        (r#"=INDEX(CHOOSEROWS(D6:D8,1),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(CHOOSEROWS(D6:D8,1),1))"#, Value::Bool(true)),
        (r#"=ROWS(CHOOSEROWS(D6:D8,1))*10+COLUMNS(CHOOSEROWS(D6:D8,1))"#, Value::Number(11.0)),
        (r#"=TYPE(INDEX(CHOOSEROWS(D6:D8,1),1))"#, Value::Number(1.0)),
        (r#"=INDEX(EXPAND(D6,2),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(EXPAND(D6,2),1))"#, Value::Bool(true)),
        (r#"=ROWS(EXPAND(D6,2))*10+COLUMNS(EXPAND(D6,2))"#, Value::Number(21.0)),
        (r#"=TYPE(INDEX(EXPAND(D6,2),1))"#, Value::Number(64.0)),
        (r#"=INDEX(SORT(VSTACK(D6,G1)),1)&"|""#, Value::Text("5|".into())),
        (r#"=ISBLANK(INDEX(SORT(VSTACK(D6,G1)),1))"#, Value::Bool(false)),
        (r#"=ROWS(SORT(VSTACK(D6,G1)))*10+COLUMNS(SORT(VSTACK(D6,G1)))"#, Value::Number(21.0)),
        (r#"=TYPE(INDEX(SORT(VSTACK(D6,G1)),1))"#, Value::Number(64.0)),
        (r#"=INDEX(TOROW(D6:D8),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(TOROW(D6:D8),1))"#, Value::Bool(true)),
        (r#"=ROWS(TOROW(D6:D8))*10+COLUMNS(TOROW(D6:D8))"#, Value::Number(13.0)),
        (r#"=TYPE(INDEX(TOROW(D6:D8),1))"#, Value::Number(1.0)),
        (r#"=INDEX(TOCOL(D6:D8),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(TOCOL(D6:D8),1))"#, Value::Bool(true)),
        (r#"=ROWS(TOCOL(D6:D8))*10+COLUMNS(TOCOL(D6:D8))"#, Value::Number(31.0)),
        (r#"=TYPE(INDEX(TOCOL(D6:D8),1))"#, Value::Number(64.0)),
        (r#"=INDEX(VSTACK(D6:D7),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(VSTACK(D6:D7),1))"#, Value::Bool(true)),
        (r#"=ROWS(VSTACK(D6:D7))*10+COLUMNS(VSTACK(D6:D7))"#, Value::Number(21.0)),
        (r#"=TYPE(INDEX(VSTACK(D6:D7),1))"#, Value::Number(64.0)),
        (r#"=INDEX(IF(TRUE,D6:D7),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(IF(TRUE,D6:D7),1))"#, Value::Bool(true)),
        (r#"=INDEX(FILTER(D6:D8,{1;1;1}),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(FILTER(D6:D8,{1;1;1}),1))"#, Value::Bool(true)),
        (r#"=ROWS(FILTER(D6:D8,{1;1;1}))*10+COLUMNS(FILTER(D6:D8,{1;1;1}))"#, Value::Number(31.0)),
        (r#"=TYPE(INDEX(FILTER(D6:D8,{1;1;1}),1))"#, Value::Number(64.0)),
        (r#"=INDEX(UNIQUE(D6:D8),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(UNIQUE(D6:D8),1))"#, Value::Bool(true)),
        (r#"=ROWS(UNIQUE(D6:D8))*10+COLUMNS(UNIQUE(D6:D8))"#, Value::Number(11.0)),
        (r#"=TYPE(INDEX(UNIQUE(D6:D8),1))"#, Value::Number(1.0)),
        (r#"=INDEX(WRAPROWS(D6:D8,1),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(WRAPROWS(D6:D8,1),1))"#, Value::Bool(true)),
        (r#"=ROWS(WRAPROWS(D6:D8,1))*10+COLUMNS(WRAPROWS(D6:D8,1))"#, Value::Number(31.0)),
        (r#"=TYPE(INDEX(WRAPROWS(D6:D8,1),1))"#, Value::Number(64.0)),
        (r#"=INDEX(TRANSPOSE(D6:D8),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(TRANSPOSE(D6:D8),1))"#, Value::Bool(true)),
        (r#"=INDEX(INDEX(D6:D8,0,1),1)&"|""#, Value::Text("|".into())),
        (r#"=ISBLANK(INDEX(INDEX(D6:D8,0,1),1))"#, Value::Bool(true)),
    ]
}

#[test]
fn shape_functions_keep_blanks_as_excel() {
    let mut bad = Vec::new();
    for (f, want) in rows() {
        let got = eval(f);
        if got != want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows().len(), bad.join("\n"));
}
