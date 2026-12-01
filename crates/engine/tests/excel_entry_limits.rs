//! Excel's entry limits: a number format code must be shorter than 255 characters ([MS-OI29500] note on
//! numFmt), and typed formulas nest at most 64 levels of function calls ("Excel specifications and limits").
//! Formulas read from files keep loading deeper than that.
use gridcraft_core::{CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn code(len: usize) -> String {
    // 0.00" uuu…" : 7 characters of frame plus the u's.
    format!("0.00\" {}\"", "u".repeat(len - 7))
}

fn nested(levels: usize) -> String {
    format!("={}1{}", "ABS(".repeat(levels), ")".repeat(levels))
}

fn value(s: &Session, a1: &str) -> Value {
    s.doc().unwrap().wb.active().unwrap().cells.get(CellRef::parse(a1).unwrap()).map(|c| c.value.clone()).unwrap_or(Value::Empty)
}

fn fmt_code(s: &Session, a1: &str) -> String {
    let wb = &s.doc().unwrap().wb;
    let sheet = wb.active().unwrap();
    wb.styles.get(sheet.style_id(CellRef::parse(a1).unwrap())).num_fmt.as_str().to_string()
}

#[test]
fn number_format_code_of_254_characters_is_accepted() {
    let mut s = book();
    let c = code(254);
    assert_eq!(c.chars().count(), 254);
    s.execute("home.numberFormat", json!({"range": "A1", "code": c})).unwrap();
    assert_eq!(fmt_code(&s, "A1"), c);
}

#[test]
fn number_format_code_of_255_characters_is_refused() {
    let mut s = book();
    let c = code(255);
    assert_eq!(c.chars().count(), 255);
    assert!(s.execute("home.numberFormat", json!({"range": "A1", "code": c})).is_err());
    assert_eq!(fmt_code(&s, "A1"), "General");
}

#[test]
fn typed_formula_with_64_nested_functions_is_accepted() {
    let mut s = book();
    s.execute("range.setValues", json!({"range": "A1", "values": [[nested(64)]], "parse": true})).unwrap();
    assert_eq!(value(&s, "A1"), Value::Number(1.0));
    let grouped = format!("=(({}))", &nested(64)[1..]);
    s.execute("range.setValues", json!({"range": "A2", "values": [[grouped]], "parse": true})).unwrap();
    assert_eq!(value(&s, "A2"), Value::Number(1.0));
}

#[test]
fn typed_formula_with_65_nested_functions_is_refused() {
    let mut s = book();
    assert!(s.execute("range.setValues", json!({"range": "A1", "values": [[nested(65)]], "parse": true})).is_err());
    assert_eq!(value(&s, "A1"), Value::Empty);
}

#[test]
fn formulas_from_files_still_load_past_64_levels() {
    assert!(gridcraft_formula::parse(&nested(70)).is_ok());
}

/// Excel counts the limit in UTF-16 code units, like its other text limits: a character outside the
/// Basic Multilingual Plane (an emoji) counts twice.
fn emoji_code(units: usize) -> String {
    // 0.00" …" : 7 units of frame, then emoji (2 units each) and one 'u' when the count is odd.
    let body = units - 7;
    format!("0.00\" {}{}\"", "\u{1F600}".repeat(body / 2), "u".repeat(body % 2))
}

#[test]
fn number_format_code_limit_counts_utf16_units() {
    let mut s = book();
    let ok = emoji_code(254);
    assert_eq!(ok.encode_utf16().count(), 254);
    s.execute("home.numberFormat", json!({"range": "A1", "code": ok})).unwrap();
    assert_eq!(fmt_code(&s, "A1"), ok);
    let long = emoji_code(255);
    assert_eq!(long.encode_utf16().count(), 255);
    assert!(long.chars().count() < 255);
    assert!(s.execute("home.numberFormat", json!({"range": "A2", "code": long})).is_err());
    assert_eq!(fmt_code(&s, "A2"), "General");
}
