//! Fill Series with type "autofill" fills each lane from its seed cells as a drag of the fill
//! handle would, as Excel's AutoFill series type (from storytold/gridcraft#4116 by jayzed80).

use gridcraft_core::Value;
use serde_json::json;

use super::{s, v};

#[test]
fn fill_series_autofill_continues_the_seed_pattern() {
    // 2, 4 -> 6, 8, 10, 12, not a step-one series.
    let mut s = s();
    s.execute("cell.set", json!({"cell": "A1", "input": "2"})).unwrap();
    s.execute("cell.set", json!({"cell": "A2", "input": "4"})).unwrap();
    s.execute("edit.fillSeries", json!({"range": "A1:A6", "direction": "columns", "type": "autofill"})).unwrap();
    let col: Vec<Value> = ["A1", "A2", "A3", "A4", "A5", "A6"].iter().map(|a| v(&s, a)).collect();
    assert_eq!(col, [2.0, 4.0, 6.0, 8.0, 10.0, 12.0].map(Value::Number));
    // A text seed continues too.
    s.execute("cell.set", json!({"cell": "B1", "input": "Item 9"})).unwrap();
    s.execute("edit.fillSeries", json!({"range": "B1:B3", "direction": "columns", "type": "autofill"})).unwrap();
    assert_eq!(v(&s, "B3"), Value::from("Item 11"));
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(v(&s, "B3"), Value::Empty);
}
