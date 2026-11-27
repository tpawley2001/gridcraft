//! FILTERXML core behaviour: element and attribute values, predicates, several matches spilling down a
//! column, numeric text becoming numbers, and `#VALUE!` for no match or input that is not well-formed.
//! Cases follow storytold/gridcraft#3126 (Daniel Lubryka); only behaviour documented for Excel's FILTERXML
//! is asserted here (XPath functions such as count()/concat() are left to measured tests).

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn session_with(formula: &str) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "Z1", "input": "<feed><entry><title>First</title></entry><entry><title>Second</title></entry></feed>"}))
        .unwrap();
    s.execute("cell.set", json!({"cell": "A1", "input": formula})).unwrap();
    s
}

fn at(s: &Session, cell: &str) -> Value {
    s.doc().unwrap().wb.sheet(0).unwrap().value(CellRef::parse(cell).unwrap())
}

fn eval(formula: &str) -> Value {
    at(&session_with(formula), "A1")
}

fn text(v: &str) -> Value {
    Value::Text(v.into())
}

#[test]
fn single_matches() {
    assert_eq!(eval(r#"=FILTERXML("<r><a>hello</a></r>","//a")"#), text("hello"));
    assert_eq!(eval(r#"=FILTERXML("<r><i id='x7'/></r>","//i/@id")"#), text("x7"));
    assert_eq!(eval(r#"=FILTERXML("<r><p k='a'>p</p><p k='b'>q</p></r>","//p[@k='b']")"#), text("q"));
    assert_eq!(eval(r#"=FILTERXML("<r><p>a</p><p>b</p><p>c</p></r>","//p[2]")"#), text("b"));
    assert_eq!(eval(r#"=FILTERXML("<r><p>a</p><p>b</p><p>c</p></r>","//p[last()]")"#), text("c"));
    assert_eq!(eval(r#"=FILTERXML("<r><a><b>deep</b></a></r>","/r/a/b")"#), text("deep"));
    assert_eq!(eval(r#"=FILTERXML("<r><a>x &amp; y</a></r>","//a")"#), text("x & y"));
    assert_eq!(eval(r#"=FILTERXML(Z1,"/feed/entry[1]/title")"#), text("First"));
}

#[test]
fn numeric_text_is_a_number() {
    assert_eq!(eval(r#"=FILTERXML("<r><n>42</n></r>","//n")"#), Value::Number(42.0));
    assert_eq!(eval(r#"=FILTERXML("<r><n>42</n></r>","//n")+1"#), Value::Number(43.0));
}

#[test]
fn several_matches_spill_down_one_column() {
    assert_eq!(eval(r#"=ROWS(FILTERXML("<r><p>1</p><p>2</p></r>","//p"))"#), Value::Number(2.0));
    assert_eq!(eval(r#"=COLUMNS(FILTERXML("<r><p>1</p><p>2</p></r>","//p"))"#), Value::Number(1.0));
    assert_eq!(eval(r#"=SUM(FILTERXML("<r><n>1</n><n>2</n><n>3</n></r>","//n"))"#), Value::Number(6.0));
    let s = session_with(r#"=FILTERXML("<r><p>a</p><p>b</p><p>c</p></r>","//p")"#);
    assert_eq!(at(&s, "A1"), text("a"));
    assert_eq!(at(&s, "A2"), text("b"));
    assert_eq!(at(&s, "A3"), text("c"));
    let s = session_with(r#"=FILTERXML("<r><b>1</b><a>2</a><b>3</b></r>","//a|//b")"#);
    assert_eq!(at(&s, "A1"), Value::Number(1.0));
    assert_eq!(at(&s, "A2"), Value::Number(2.0));
    assert_eq!(at(&s, "A3"), Value::Number(3.0));
}

#[test]
fn no_match_or_bad_input_is_value_error() {
    let e = Value::Error(CellError::Value);
    assert_eq!(eval(r#"=FILTERXML("<r><a>1</a></r>","//zzz")"#), e);
    assert_eq!(eval(r#"=FILTERXML("<r><a></r>","//a")"#), e);
    assert_eq!(eval(r#"=FILTERXML("<r><a>1</a></r>","//a[")"#), e);
    assert_eq!(eval(r#"=FILTERXML("","//a")"#), e);
    assert_eq!(eval(r#"=FILTERXML("<!DOCTYPE r [<!ENTITY e 'x'>]><r>&e;</r>","/r")"#), e);
    assert_eq!(eval(r#"=IFERROR(FILTERXML("<r/>","//a"),"none")"#), text("none"));
}
