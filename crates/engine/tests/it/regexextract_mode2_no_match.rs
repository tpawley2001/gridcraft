//! REGEXEXTRACT with return_mode 2 (capture groups): when the pattern has at least one capturing
//! group and nothing matches, the result is #N/A; a pattern with no capturing group stays #VALUE!
//! whether or not it matches. Measured in Microsoft 365 Excel (en-US, CalculateFull,
//! dynamic-array cell formulas); every expected value is Excel's cached answer.

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

/// Evaluates `formula` in A1 of a new workbook whose H1:I2 hold "a1", "b" / "b", "c3".
fn eval(formula: &str) -> Value {
    let mut s = Session::new();
    s.new_workbook();
    for (cell, input) in [("H1", "a1"), ("I1", "b"), ("H2", "b"), ("I2", "c3")] {
        s.execute("cell.set", json!({"cell": cell, "input": input})).unwrap();
    }
    s.execute("cell.set", json!({"cell": "A1", "input": formula})).unwrap();
    s.doc().unwrap().wb.sheet(0).unwrap().value(CellRef::parse("A1").unwrap())
}

fn text(v: &str) -> Value {
    Value::Text(v.into())
}

fn check(rows: &[(&str, Value)]) {
    for (f, want) in rows {
        assert_eq!(&eval(f), want, "{f}");
    }
}

#[test]
fn group_pattern_without_a_match_is_na() {
    check(&[
        (r#"=REGEXEXTRACT("b","(\d)",2)"#, Value::Error(CellError::NA)),
        (r#"=ERROR.TYPE(REGEXEXTRACT("b","(\d)",2))"#, Value::Number(7.0)),
        (r#"=ARRAYTOTEXT(REGEXEXTRACT({"b","a1"},"(\d)",2))"#, Value::Error(CellError::NA)),
        (r#"=ARRAYTOTEXT(REGEXEXTRACT({"b","c"},"(\d)",2))"#, Value::Error(CellError::NA)),
    ]);
}

#[test]
fn group_pattern_over_a_range_gives_na_per_unmatched_cell() {
    check(&[
        (r#"=ARRAYTOTEXT(REGEXEXTRACT(H1:H2,"(\d)",2))"#, text("1, #N/A")),
        (r#"=ARRAYTOTEXT(REGEXEXTRACT(H1:I1,"(\d)",2))"#, text("1, #N/A")),
        (r#"=ARRAYTOTEXT(REGEXEXTRACT(H1:I2,"(\d)",2))"#, text("1, #N/A, #N/A, 3")),
    ]);
}

#[test]
fn pattern_without_groups_stays_value_error() {
    check(&[
        (r#"=REGEXEXTRACT("abc","b",2)"#, Value::Error(CellError::Value)),
        (r#"=ERROR.TYPE(REGEXEXTRACT("abc","\d",2))"#, Value::Number(3.0)),
        (r#"=ARRAYTOTEXT(REGEXEXTRACT("abc","(x)?b",2))"#, text("#N/A")),
        (r#"=ARRAYTOTEXT(REGEXEXTRACT("a1b2","([a-z])(\d)",2))"#, text("a, 1")),
    ]);
}
