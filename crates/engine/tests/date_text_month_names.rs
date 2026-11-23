//! Date text with a month name and no separator, or a month name and a year, reads as Excel reads it: in DATEVALUE,
//! text arithmetic and cell entry. Behaviour from storytold/gridcraft#1359 by Harrison-Booth (measured in Excel 365).
//! Expected dates are written relative to YEAR(TODAY()) so the tests hold in any year.

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use serde_json::json;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn eval(s: &mut Session, formula: &str) -> Value {
    s.execute("cell.set", json!({"cell": "A1", "input": formula})).unwrap();
    s.doc().unwrap().wb.active().unwrap().value(CellRef::parse("A1").unwrap())
}

const Y: &str = "YEAR(TODAY())";

/// (text, year expression, month, day): DATEVALUE(text) must equal DATE(year, month, day).
const DATES: &[(&str, &str, u32, u32)] = &[
    ("1Jan", Y, 1, 1),
    ("1 Jan", Y, 1, 1),
    ("1jan", Y, 1, 1),
    ("1January", Y, 1, 1),
    ("15Mar", Y, 3, 15),
    ("2 March", Y, 3, 2),
    ("15-Mar", Y, 3, 15),
    ("Jan1", Y, 1, 1),
    ("Mar 15", Y, 3, 15),
    ("Sept 5", Y, 9, 5),
    ("Janu 5", Y, 1, 5),
    ("Jan 2021", "2021", 1, 1),
    ("Jan2021", "2021", 1, 1),
    ("March 2024", "2024", 3, 1),
    ("Jan-2021", "2021", 1, 1),
    ("1Jan21", "2021", 1, 1),
    ("1Jan2021", "2021", 1, 1),
    ("15Mar2024", "2024", 3, 15),
    ("12JAN2026", "2026", 1, 12),
    ("1 Jan 21", "2021", 1, 1),
    ("1-Jan-2021", "2021", 1, 1),
    ("Jan 21", Y, 1, 21),
    ("Jan 32", "1932", 1, 1),
    ("Jan 1, 2021", "2021", 1, 1),
];

#[test]
fn month_name_date_text_reads_as_a_date() {
    let mut s = session();
    for (text, year, month, day) in DATES {
        let f = format!("=DATEVALUE(\"{text}\")-DATE({year},{month},{day})");
        assert_eq!(eval(&mut s, &f), Value::Number(0.0), "DATEVALUE(\"{text}\") should be {year}-{month}-{day}");
    }
}

#[test]
fn month_name_then_one_or_two_digits_is_a_day_of_the_current_year() {
    let mut s = session();
    for (text, day) in [("Jan-21", 21), ("Jan/21", 21), ("Jan-1", 1)] {
        let f = format!("=DATEVALUE(\"{text}\")-DATE({Y},1,{day})");
        assert_eq!(eval(&mut s, &f), Value::Number(0.0), "DATEVALUE(\"{text}\") should be 1/{day} of this year");
    }
}

#[test]
fn text_excel_does_not_read_as_a_date_is_value_error() {
    let mut s = session();
    for text in ["32Jan", "0Jan", "001Jan", "Jan", "Jan 123", "2021Jan", "Jan.21", "1Jan, 2021", "4.Mar.2026", "4 Mar, 2026"] {
        // ERROR.TYPE(#VALUE!) = 3; a parsed date would make ERROR.TYPE itself #N/A.
        let f = format!("=ERROR.TYPE(DATEVALUE(\"{text}\"))");
        assert_eq!(eval(&mut s, &f), Value::Number(3.0), "DATEVALUE(\"{text}\") should be #VALUE!");
    }
}

#[test]
fn text_arithmetic_and_date_functions_use_the_same_reading() {
    let mut s = session();
    assert_eq!(eval(&mut s, &format!("=\"1Jan\"+0-DATE({Y},1,1)")), Value::Number(0.0), "\"1Jan\"+0");
    assert_eq!(eval(&mut s, "=MONTH(1&\"Feb\")"), Value::Number(2.0), "MONTH(1&\"Feb\")");
    assert_eq!(eval(&mut s, "=YEAR(\"March 2024\")"), Value::Number(2024.0), "YEAR(\"March 2024\")");
    assert_eq!(eval(&mut s, "=VALUE(\"15Mar2024\")"), Value::Number(45366.0), "VALUE(\"15Mar2024\")");
}

#[test]
fn typed_month_name_dates_become_date_numbers() {
    let mut s = session();
    s.execute("cell.set", json!({"cell": "B1", "input": "15Mar2024"})).unwrap();
    s.execute("cell.set", json!({"cell": "B2", "input": "1 Jan"})).unwrap();
    s.execute("cell.set", json!({"cell": "B3", "input": "4 Mar, 2026"})).unwrap();
    let sh = |s: &Session, a: &str| s.doc().unwrap().wb.active().unwrap().value(CellRef::parse(a).unwrap());
    assert_eq!(sh(&s, "B1"), Value::Number(45366.0), "typed 15Mar2024 is 2024-03-15");
    assert_eq!(eval(&mut s, &format!("=B2-DATE({Y},1,1)")), Value::Number(0.0), "typed 1 Jan is 1 January this year");
    assert!(matches!(sh(&s, "B3"), Value::Text(_)), "typed 4 Mar, 2026 stays text");
}
