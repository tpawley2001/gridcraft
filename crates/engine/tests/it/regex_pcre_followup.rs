//! REGEXTEST / REGEXEXTRACT / REGEXREPLACE: the remaining PCRE2 behaviours, as measured in Microsoft 365
//! Excel (en-US, CalculateFull) on a synthetic probe workbook. Every expected value below is Excel's own
//! cached answer for that formula.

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

fn yes(f: &str) {
    assert_eq!(eval(f), Value::Bool(true), "{f}");
}

fn no(f: &str) {
    assert_eq!(eval(f), Value::Bool(false), "{f}");
}

#[test]
fn pcre2_pattern_syntax() {
    yes(r#"=REGEXTEST("é","[[:alpha:]]")"#);
    no(r#"=REGEXTEST("aaa","a++a")"#);
    yes(r#"=REGEXTEST("a.b","^\Qa.b\E$")"#);
    no(r#"=REGEXTEST("axb","^\Qa.b\E$")"#);
    yes(r#"=REGEXTEST(" ","\h")"#);
    yes(r#"=REGEXTEST(CHAR(10),"\R")"#);
    yes(r#"=REGEXTEST("(())","^(\((?1)*\))$")"#);
    yes(r#"=REGEXTEST("a","\141")"#);
    assert_eq!(eval(r#"=ERROR.TYPE(REGEXTEST("a","\u0061"))"#), Value::Number(3.0));
}

#[test]
fn dollar_and_z_match_before_a_final_newline() {
    yes(r#"=REGEXTEST("ab"&CHAR(10),"b\Z")"#);
    yes(r#"=REGEXTEST("ab"&CHAR(10),"b$")"#);
    yes(r#"=REGEXTEST("ab"&CHAR(13)&CHAR(10),"b$")"#);
}

#[test]
fn regexextract_all_matches_is_one_row() {
    assert_eq!(eval(r#"=ROWS(REGEXEXTRACT("a1b22c333","\d+",1))"#), Value::Number(1.0));
    assert_eq!(eval(r#"=COLUMNS(REGEXEXTRACT("a1b22c333","\d+",1))"#), Value::Number(3.0));
    assert_eq!(eval(r#"=ROWS(REGEXEXTRACT("abc","x*",1))"#), Value::Number(1.0));
    assert_eq!(eval(r#"=IFERROR(ROWS(REGEXEXTRACT("a1b2","\d",1.9)),ERROR.TYPE(REGEXEXTRACT("a1b2","\d",1.9)))"#), Value::Number(1.0));
    assert_eq!(eval(r#"=IFERROR(ROWS(REGEXEXTRACT("a1b2","\d","1")),"E"&ERROR.TYPE(REGEXEXTRACT("a1b2","\d","1")))"#), Value::Number(1.0));
    assert_eq!(eval(r#"=IFERROR(ROWS(REGEXEXTRACT("a1b2","\d",TRUE)),"E"&ERROR.TYPE(REGEXEXTRACT("a1b2","\d",TRUE)))"#), Value::Number(1.0));
}

#[test]
fn regexextract_capture_groups_mode() {
    assert_eq!(eval(r#"=LEN(INDEX(REGEXEXTRACT("ab","(a)(x)?b",2),1,2))"#), Value::Error(CellError::NA));
    no(r#"=ISTEXT(INDEX(REGEXEXTRACT("ab","(a)(x)?b",2),1,2))"#);
    assert_eq!(eval(r#"=REGEXEXTRACT("abc","b",2)"#), Value::Error(CellError::Value));
    assert_eq!(eval(r#"=ERROR.TYPE(REGEXEXTRACT("abc","\d",2))"#), Value::Number(3.0));
}

#[test]
fn regexreplace_empty_matches_after_a_match() {
    assert_eq!(eval(r#"=REGEXREPLACE("ab","b*","-")"#), text("-a--"));
}

#[test]
fn regexreplace_replacement_syntax() {
    assert_eq!(eval(r#"=REGEXREPLACE("abc","b","[$&]")"#), text("a[b]c"));
    assert_eq!(eval(r#"=REGEXREPLACE("abc","b","[$`]")"#), text("a[a]c"));
    assert_eq!(eval(r#"=REGEXREPLACE("abc","b","[$']")"#), text("a[c]c"));
    assert_eq!(eval(r#"=REGEXREPLACE("abc","(b)","[\1]")"#), text("a[b]c"));
    assert_eq!(eval(r#"=LEN(REGEXREPLACE("abc","b","\n"))"#), Value::Number(3.0));
    assert_eq!(eval(r#"=REGEXREPLACE("abc","(b)","[$10]")"#), Value::Error(CellError::Value));
    assert_eq!(eval(r#"=IFERROR(REGEXREPLACE("abc","(b)","[$2]"),"E"&ERROR.TYPE(REGEXREPLACE("abc","(b)","[$2]")))"#), text("E3"));
    assert_eq!(eval(r#"=REGEXREPLACE("abc","b","$")"#), Value::Error(CellError::Value));
    assert_eq!(eval(r#"=IFERROR(REGEXREPLACE("abc","b","$x"),"E"&ERROR.TYPE(REGEXREPLACE("abc","b","$x")))"#), text("E3"));
}
