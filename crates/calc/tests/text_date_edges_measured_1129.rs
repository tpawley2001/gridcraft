//! ENCODEURL percent-encodes '~'; time text with minutes above 59 is not a time; a serial that rounds past
//! 9999-12-31 is #NUM!; CONVERT's mmHg is 133.322 Pa. Expected values measured in Microsoft 365 Excel (en-US,
//! CalculateFull, 1900 date system) on synthetic probe workbooks.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn rows() -> Vec<(&'static str, Value)> {
    vec![
        (r#"=ENCODEURL("~-._")"#, Value::Text("%7E-._".into())),
        (r#"=ENCODEURL("a b&c=ü/€~")"#, Value::Text("a%20b%26c%3D%C3%BC%2F%E2%82%AC%7E".into())),
        (r#"=MINUTE("25:61")"#, Value::Error(CellError::Value)),
        (r#"=MONTH(2958465.99999999)"#, Value::Error(CellError::Num)),
        (r#"=MINUTE(2958465.99999999)"#, Value::Error(CellError::Num)),
        (r#"=CONVERT(1,"Pa","mmHg")"#, Value::Number(0.007500637554192106)),
        (r#"=ENCODEURL("a b&c=d/é?")"#, Value::Text("a%20b%26c%3Dd%2F%C3%A9%3F".into())),
        (r#"=ENCODEURL("+%")"#, Value::Text("%2B%25".into())),
        (r#"=ENCODEURL("日本")"#, Value::Text("%E6%97%A5%E6%9C%AC".into())),
        (r#"=ENCODEURL(1.5)"#, Value::Text("1.5".into())),
        (r#"=HOUR("25:00")"#, Value::Number(1.0)),
        (r#"=HOUR(2958466)"#, Value::Error(CellError::Num)),
        (r#"=MONTH(2958465)"#, Value::Number(12.0)),
        (r#"=MINUTE(0.99999)"#, Value::Number(59.0)),
        (r#"=MINUTE(0.999999)"#, Value::Number(0.0)),
        (r#"=MONTH("2024-02-30")"#, Value::Error(CellError::Value)),
    ]
}

#[test]
fn text_date_edges_match_excel() {
    let mut bad = Vec::new();
    for (f, want) in rows() {
        let got = eval(f);
        if got != want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows().len(), bad.join("\n"));
}
