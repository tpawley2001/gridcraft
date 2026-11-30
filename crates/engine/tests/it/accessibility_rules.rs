//! Review › Check Accessibility reports, as Excel's Accessibility Checker does, tables without a header
//! row and number formats that show negative numbers only in red.

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn issues(s: &mut Session, issue: &str) -> Vec<Json> {
    let all = s.execute("review.checkAccessibility", json!({})).unwrap();
    all.as_array().unwrap().iter().filter(|i| i["issue"] == issue).cloned().collect()
}

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

#[test]
fn table_without_header_row_is_reported() {
    let mut s = book();
    s.execute("range.setValues", json!({"range": "A1", "values": [[1, 2], [3, 4]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B2", "header": true})).unwrap();
    // No command turns a table's header row off (Excel's Insert Table always adds one); a file
    // whose table has headerRowCount="0" opens like this.
    std::sync::Arc::make_mut(&mut s.active_mut().unwrap().wb).sheet_mut(0).unwrap().tables[0].header_row = false;
    let found = issues(&mut s, "Missing table header");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["sheet"], "Sheet1");
    assert!(found[0]["object"].as_str().is_some_and(|o| !o.is_empty()), "{}", found[0]);
}

#[test]
fn table_with_header_row_is_not_reported() {
    let mut s = book();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Item", "Qty"], ["A", 1]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B2", "header": true})).unwrap();
    assert_eq!(issues(&mut s, "Missing table header"), Vec::<Json>::new());
}

fn red_count(code: &str) -> Option<u64> {
    let mut s = book();
    s.execute("range.setValues", json!({"range": "A1", "values": [[-5], [7], ["text"]]})).unwrap();
    s.execute("selection.set", json!({"range": "A1:A3"})).unwrap();
    s.execute("home.numberFormat", json!({"code": code})).unwrap();
    let found = issues(&mut s, "Negative numbers shown only in red");
    assert!(found.len() <= 1, "{found:?}");
    found.first().map(|i| {
        assert_eq!(i["sheet"], "Sheet1");
        i["count"].as_u64().unwrap()
    })
}

#[test]
fn red_only_negative_formats_are_reported_per_numeric_cell() {
    // A1 = -5 and A2 = 7 are numbers; A3 is text and is not counted.
    for code in ["0;[Red]0", "#,##0.00;[Red]#,##0.00", "0;[RED]0", "0;[Red]0;0"] {
        assert_eq!(red_count(code), Some(2), "{code}");
    }
}

#[test]
fn negative_formats_with_a_sign_or_parentheses_are_not_reported() {
    for code in ["0;[Red]-0", "0;[Red](0)", "0;-0", "0.00", "[Red]0", "0;\"[Red]\"0", "0;[Red]\\-0"] {
        assert_eq!(red_count(code), None, "{code}");
    }
}
