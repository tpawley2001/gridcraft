//! REGEXEXTRACT with an array constant as its text, pattern or return_mode argument uses only the
//! array's first element and returns one value, as measured in Microsoft 365 Excel (en-US,
//! CalculateFull, dynamic-array cell formulas). Every expected value is Excel's cached answer.

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn eval(formula: &str) -> Value {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "A1", "input": formula})).unwrap();
    s.doc().unwrap().wb.sheet(0).unwrap().value(CellRef::parse("A1").unwrap())
}

fn text(v: &str) -> Value {
    Value::Text(v.into())
}

fn num(v: f64) -> Value {
    Value::Number(v)
}

fn check(rows: &[(&str, Value)]) {
    for (f, want) in rows {
        assert_eq!(&eval(f), want, "{f}");
    }
}

#[test]
fn text_array_constant_uses_first_element() {
    check(&[
        (r#"=ARRAYTOTEXT(REGEXEXTRACT({"a1","b"},"\d"))"#, text("1")),
        (r#"=COLUMNS(REGEXEXTRACT({"a1","b"},"\d"))"#, num(1.0)),
        (r#"=SUM(--ISNA(REGEXEXTRACT({"a1","b"},"\d")))"#, num(0.0)),
        (r#"=ARRAYTOTEXT(REGEXEXTRACT({"a1","b"},"(\d)",2))"#, text("1")),
        (r#"=ARRAYTOTEXT(IFNA(REGEXEXTRACT({"a1","b"},"\d"),"na"))"#, text("1")),
        (r#"=ROWS(REGEXEXTRACT({"a1";"b"},"\d"))"#, num(1.0)),
        (r#"=ARRAYTOTEXT(REGEXEXTRACT({"a1","b2"},"\d"))"#, text("1")),
        (r#"=IFERROR(INDEX(REGEXEXTRACT({"a1","b2"},"\d"),1,2),"err")"#, text("err")),
        (r#"=ARRAYTOTEXT(REGEXEXTRACT({"a1","b";"c","d4"},"\d"))"#, text("1")),
        (r#"=COLUMNS(REGEXEXTRACT({"a1","b";"c","d4"},"\d"))"#, num(1.0)),
    ]);
}

#[test]
fn first_element_without_a_match_is_na() {
    check(&[
        (r#"=ARRAYTOTEXT(REGEXEXTRACT({"b","a1"},"\d"))"#, Value::Error(CellError::NA)),
        (r#"=ROWS(REGEXEXTRACT({"b","a1"},"\d"))"#, Value::Error(CellError::NA)),
        (r#"=ARRAYTOTEXT(IFNA(REGEXEXTRACT({"b","a1"},"\d"),"na"))"#, text("na")),
        (r#"=SUM(--ISNA(REGEXEXTRACT({"b","c"},"\d")))"#, num(1.0)),
    ]);
}

#[test]
fn pattern_and_mode_array_constants_use_first_element() {
    check(&[(r#"=ARRAYTOTEXT(REGEXEXTRACT("a1",{"\d","z"}))"#, text("1")), (r#"=ARRAYTOTEXT(REGEXEXTRACT("a1b2","\d",{0,1}))"#, text("1"))]);
}

#[test]
fn scalar_calls_and_modes_unchanged() {
    check(&[
        (r#"=REGEXEXTRACT("a1b2","\d")"#, text("1")),
        (r#"=ARRAYTOTEXT(REGEXEXTRACT("a1b2","\d",1))"#, text("1, 2")),
        (r#"=COLUMNS(REGEXEXTRACT("a1b2","\d",1))"#, num(2.0)),
        (r#"=REGEXEXTRACT("b","\d")"#, Value::Error(CellError::NA)),
    ]);
}
