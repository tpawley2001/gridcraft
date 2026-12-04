//! Allow Edit Ranges titles (`<protectedRange name>`, ECMA-376 Part 1 §18.3.1.71): Excel's 255 limit counts
//! UTF-16 code units (an astral character such as an emoji is 2). Longer titles are refused at entry.

use gridcraft_engine::Session;
use serde_json::json;

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1:B2", "values": [["Name", "Qty"], ["a", 1]]})).unwrap();
    s
}

fn titles(s: &Session) -> Vec<String> {
    s.doc().unwrap().wb.sheets[0].edit_ranges.iter().map(|r| r.title.clone()).collect()
}

const EMO: &str = "\u{1F600}";

#[test]
fn add_counts_utf16_units() {
    let mut s = book();
    // 128 emoji = 128 characters but 256 UTF-16 units: refused.
    let r = s.execute("review.allowEditRanges", json!({"action": "add", "title": EMO.repeat(128), "range": "A2:B2"}));
    assert!(r.is_err(), "a 256-unit title was accepted");
    assert!(titles(&s).is_empty());
    // "a" + 127 emoji = 255 units: accepted.
    let ok = format!("a{}", EMO.repeat(127));
    s.execute("review.allowEditRanges", json!({"action": "add", "title": ok, "range": "A2:B2"})).unwrap();
    assert_eq!(titles(&s), vec![ok]);
}

#[test]
fn modify_counts_utf16_units() {
    let mut s = book();
    s.execute("review.allowEditRanges", json!({"action": "add", "title": "Old", "range": "A2:B2"})).unwrap();
    let r = s.execute("review.allowEditRanges", json!({"action": "modify", "title": "Old", "newTitle": format!("ab{}", EMO.repeat(127))}));
    assert!(r.is_err(), "a 256-unit new title was accepted");
    assert_eq!(titles(&s), vec!["Old".to_string()]);
}
