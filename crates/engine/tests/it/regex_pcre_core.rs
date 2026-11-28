//! REGEXTEST / REGEXEXTRACT / REGEXREPLACE with PCRE2-only pattern syntax: lookahead, lookbehind,
//! backreferences (numbered and named) and atomic groups. Excel's REGEX functions use the PCRE2 flavour;
//! these constructs mean the same thing in every backtracking engine, so the expected values below are
//! the PCRE2 answers. The `measured_*` test holds rows taken from Excel's own recalculated values.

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

#[test]
fn lookahead_and_lookbehind() {
    assert_eq!(eval(r#"=REGEXTEST("price: 100 USD","\d+(?= USD)")"#), Value::Bool(true));
    assert_eq!(eval(r#"=REGEXTEST("price: 100 EUR","\d+(?= USD)")"#), Value::Bool(false));
    assert_eq!(eval(r#"=REGEXTEST("foobar","foo(?!bar)")"#), Value::Bool(false));
    assert_eq!(eval(r#"=REGEXTEST("foobaz","foo(?!bar)")"#), Value::Bool(true));
    assert_eq!(eval(r#"=REGEXTEST("$42","(?<=\$)\d+")"#), Value::Bool(true));
    assert_eq!(eval(r#"=REGEXTEST("42","(?<=\$)\d+")"#), Value::Bool(false));
    assert_eq!(eval(r#"=REGEXTEST("ABC","(?=b)",1)"#), Value::Bool(true));
}

#[test]
fn backreferences_and_atomic_groups() {
    assert_eq!(eval(r#"=REGEXTEST("hello hello","\b(\w+) \1\b")"#), Value::Bool(true));
    assert_eq!(eval(r#"=REGEXTEST("hello world","\b(\w+) \1\b")"#), Value::Bool(false));
    assert_eq!(eval(r#"=REGEXTEST("abcabc","^(?<w>abc)\k<w>$")"#), Value::Bool(true));
    assert_eq!(eval(r#"=REGEXTEST("aaab","(?>a+)b")"#), Value::Bool(true));
    assert_eq!(eval(r#"=REGEXTEST("aaa","(?>a+)a")"#), Value::Bool(false));
}

#[test]
fn extract_with_pcre_syntax() {
    assert_eq!(eval(r#"=REGEXEXTRACT("Total: 250 USD, 75 USD, 10 EUR","\d+(?= USD)")"#), text("250"));
    assert_eq!(eval(r#"=REGEXEXTRACT("a1 $2 $33 4","(?<=\$)\d+")"#), text("2"));
    assert_eq!(eval(r#"=REGEXEXTRACT("the the cat sat sat","\b(\w+) \1\b")"#), text("the the"));
    assert_eq!(eval(r#"=TEXTJOIN(",",,REGEXEXTRACT("a1 $2 $33 4","(?<=\$)\d+",1))"#), text("2,33"));
}

#[test]
fn replace_with_pcre_syntax() {
    assert_eq!(eval(r#"=REGEXREPLACE("1234567","(?<=\d)(?=(\d{3})+$)",",")"#), text("1,234,567"));
    assert_eq!(eval(r#"=REGEXREPLACE("price 100 USD and 200 EUR","\d+(?= USD)","X")"#), text("price X USD and 200 EUR"));
    assert_eq!(eval(r#"=REGEXREPLACE("aa bb aa","\b(\w)\1\b","<$1>")"#), text("<a> <b> <a>"));
    assert_eq!(eval(r#"=REGEXREPLACE("2026-11-27","(\d+)-(\d+)-(\d+)","$3/$2/$1")"#), text("27/11/2026"));
}

#[test]
fn patterns_no_engine_accepts_stay_value_errors() {
    assert_eq!(eval(r#"=REGEXTEST("a(","(")"#), Value::Error(CellError::Value));
}

#[test]
fn measured_rows_stay_the_same() {
    // Excel's recalculated values (probe rows measured on Microsoft 365).
    assert_eq!(eval(r#"=REGEXTEST("Abc123","^[a-z]+\d+$",1)"#), Value::Bool(true));
    assert_eq!(eval(r#"=ERROR.TYPE(REGEXEXTRACT("abc","\d"))"#), Value::Number(7.0));
    assert_eq!(eval(r#"=REGEXREPLACE("John Smith","(\w+) (\w+)","$2, $1")"#), text("Smith, John"));
    assert_eq!(eval(r#"=REGEXREPLACE("a-b-c","-","+",2)"#), text("a-b+c"));
}
