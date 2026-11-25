//! A percentage Top 10 AutoFilter keeps floor(numbers x percent / 100) items, at least one, as
//! Excel and our conditional-formatting Top 10 rule do (port of storytold/gridcraft#4612).

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use serde_json::json;

/// The values of the shown data rows 2..=last_row+1 (0-based rows 1..=last_row).
fn visible(s: &Session, last_row: u32) -> Vec<Value> {
    let sh = s.doc().unwrap().wb.sheet(0).unwrap();
    (1..=last_row).filter(|&row| !sh.is_row_hidden(row)).map(|row| sh.value(CellRef::new(row, 0))).collect()
}

fn filtered(values: serde_json::Value, range: &str) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": values})).unwrap();
    s.execute("selection.set", json!({"range": range})).unwrap();
    s.execute("data.filter", json!({"range": range})).unwrap();
    s
}

fn n(v: f64) -> Value {
    Value::number(v)
}

#[test]
fn a_percentage_rank_rounds_down_with_a_minimum_of_one() {
    let mut s = filtered(json!([["Val"], [10], [20], [30], [40], [50], [60]]), "A1:A7");
    // (percent, bottom, rows kept): 6 numbers x 20% = 1.2 -> 1; x 45% = 2.7 -> 2; x 10% = 0.6 -> 1.
    let cases = [
        (20, false, vec![n(60.0)]),
        (45, false, vec![n(50.0), n(60.0)]),
        (20, true, vec![n(10.0)]),
        (10, false, vec![n(60.0)]),
        (50, false, vec![n(40.0), n(50.0), n(60.0)]),
    ];
    for (count, bottom, want) in cases {
        s.execute("data.filterBy", json!({"column": "A", "top": {"count": count, "percent": true, "bottom": bottom}})).unwrap();
        assert_eq!(visible(&s, 6), want, "{} {count}%", if bottom { "Bottom" } else { "Top" });
    }
}

#[test]
fn reapply_keeps_the_rounded_down_rank() {
    let mut s = filtered(json!([["Val"], [10], [20], [30], [40], [50], [60]]), "A1:A7");
    s.execute("data.filterBy", json!({"column": "A", "top": {"count": 20, "percent": true}})).unwrap();
    s.execute("cell.set", json!({"cell": "A2", "input": "100"})).unwrap();
    s.execute("data.reapply", json!({})).unwrap();
    assert_eq!(visible(&s, 6), vec![n(100.0)]);
}

#[test]
fn blanks_and_text_do_not_count_toward_the_percentage() {
    let mut s = filtered(json!([["Val"], [10], [20], [""], ["note"], [30], [40], [50], [60]]), "A1:A9");
    s.execute("data.filterBy", json!({"column": "A", "top": {"count": 20, "percent": true}})).unwrap();
    assert_eq!(visible(&s, 8), vec![n(60.0)], "6 numbers x 20% = 1.2 -> 1");
}
