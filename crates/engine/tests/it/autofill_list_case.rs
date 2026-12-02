//! AutoFill from one day, month or quarter entry follows the entry's case: all lowercase continues
//! in lowercase, all capitals in capitals, anything else in the list's own spelling.

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use serde_json::json;

fn fill(seed: &str) -> Vec<String> {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "A1", "input": seed})).unwrap();
    s.execute("edit.autoFill", json!({"source": "A1", "target": "A1:A4"})).unwrap();
    let sh = s.doc().unwrap().wb.sheet(0).unwrap();
    (1..4)
        .map(|r| match sh.value(CellRef::new(r, 0)) {
            Value::Text(t) => t.to_string(),
            other => format!("{other:?}"),
        })
        .collect()
}

#[test]
fn lowercase_days_continue_in_lowercase() {
    assert_eq!(fill("mon"), ["tue", "wed", "thu"]);
    assert_eq!(fill("monday"), ["tuesday", "wednesday", "thursday"]);
}

#[test]
fn lowercase_months_continue_in_lowercase() {
    assert_eq!(fill("jan"), ["feb", "mar", "apr"]);
    assert_eq!(fill("december"), ["january", "february", "march"]);
}

#[test]
fn lowercase_quarters_continue_in_lowercase() {
    assert_eq!(fill("q1"), ["q2", "q3", "q4"]);
    assert_eq!(fill("q4"), ["q1", "q2", "q3"]);
}

#[test]
fn capitalised_and_all_caps_entries_are_unchanged() {
    assert_eq!(fill("Mon"), ["Tue", "Wed", "Thu"]);
    assert_eq!(fill("MON"), ["TUE", "WED", "THU"]);
}
