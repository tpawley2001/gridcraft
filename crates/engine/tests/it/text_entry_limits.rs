//! Text limits Excel enforces on load (it repairs a file past them, dropping the text), so they
//! are refused at entry: a defined name's comment is at most 255 characters ([MS-OI29500]
//! 2.1.568 j, ECMA-376 18.2.5) and a note's or threaded comment's text at most 32,767 characters
//! (the comment `text` is a rich-text `t` element: [MS-OI29500] 2.1.678 b, ECMA-376 18.7.7).
//! Lengths count UTF-16 code units, like the other entry limits.

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Item", "Price"], ["a", 10], ["b", 20]]})).unwrap();
    s
}

fn define(s: &mut Session, comment: &str) -> Result<Json, String> {
    s.execute("formulas.defineName", json!({"name": "Prices", "refersTo": "=Sheet1!$B$2:$B$3", "comment": comment})).map_err(|e| e.to_string())
}

#[test]
fn name_comment_of_255_is_kept() {
    let mut s = book();
    assert!(define(&mut s, &"k".repeat(255)).is_ok());
}

#[test]
fn name_comment_over_255_is_refused_and_no_name_is_added() {
    let mut s = book();
    assert!(define(&mut s, &"k".repeat(256)).is_err());
    let names = s.execute("formulas.nameManager", json!({})).map(|j| j.to_string()).unwrap_or_default();
    assert!(!names.contains("Prices"), "{names}");
}

#[test]
fn name_comment_over_255_utf16_units_is_refused() {
    let mut s = book();
    // 128 emoji = 128 characters but 256 UTF-16 units.
    assert!(define(&mut s, &"\u{1F600}".repeat(128)).is_err());
}

#[test]
fn note_and_comment_text_of_32767_are_kept() {
    let mut s = book();
    assert!(s.execute("review.newNote", json!({"cell": "B2", "text": "m".repeat(32_767), "author": "P"})).is_ok());
    assert!(s.execute("review.newComment", json!({"cell": "B3", "text": "m".repeat(32_767), "author": "P"})).is_ok());
}

#[test]
fn note_text_over_32767_is_refused() {
    let mut s = book();
    assert!(s.execute("review.newNote", json!({"cell": "B2", "text": "m".repeat(40_000), "author": "P"})).is_err());
}

#[test]
fn comment_and_reply_text_over_32767_are_refused() {
    let mut s = book();
    assert!(s.execute("review.newComment", json!({"cell": "B3", "text": "m".repeat(32_768), "author": "P"})).is_err());
    s.execute("review.newComment", json!({"cell": "B4", "text": "first", "author": "P"})).unwrap();
    assert!(s.execute("review.replyComment", json!({"cell": "B4", "text": "r".repeat(32_768), "author": "P"})).is_err());
}
