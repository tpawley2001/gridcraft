//! Typed numbers keep the first 15 significant digits (truncated, not rounded), in cell entry and in typed
//! formula literals. Behaviour from storytold/gridcraft#2781 by Harrison-Booth, measured in Excel by the author.

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use serde_json::json;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn typed(s: &mut Session, input: &str) -> Value {
    s.execute("cell.set", json!({"cell": "A1", "input": input})).unwrap();
    s.doc().unwrap().wb.active().unwrap().value(CellRef::parse("A1").unwrap())
}

#[test]
fn typed_numbers_keep_15_significant_digits() {
    let mut s = session();
    for (input, want) in [
        ("12345678901234567890", 12345678901234500000.0),
        ("1234567890123456789", 1234567890123450000.0),
        ("0.12345678901234567", 0.123456789012345),
        ("0.1234567890123456789", 0.123456789012345),
        ("1.234567890123456E+20", 1.23456789012345e20),
        ("1234567890123456", 1234567890123450.0),
        ("-1234567890123456", -1234567890123450.0),
        ("0.000123456789012345678", 0.000123456789012345),
        ("0.1", 0.1),
    ] {
        assert_eq!(typed(&mut s, input), Value::Number(want), "{input}");
    }
}

#[test]
fn typed_formula_literals_keep_15_significant_digits() {
    let mut s = session();
    assert_eq!(typed(&mut s, "=12345678901234567890-12345678901234500000"), Value::Number(0.0));
    assert_eq!(typed(&mut s, "=0.12345678901234567-0.123456789012345"), Value::Number(0.0));
    assert_eq!(typed(&mut s, "=1234567890123456"), Value::Number(1234567890123450.0));
}

#[test]
fn a_typed_literal_excel_cannot_store_is_refused() {
    let mut s = session();
    assert!(s.execute("cell.set", json!({"cell": "A1", "input": "=1E+308"})).is_err(), "=1E+308 is refused like Excel");
    assert!(s.execute("cell.set", json!({"cell": "A1", "input": "=1E-310"})).is_err(), "=1E-310 is refused like Excel");
}
