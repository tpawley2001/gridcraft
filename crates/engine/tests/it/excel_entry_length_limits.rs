//! Data validation titles and messages and hyperlink tooltips longer than Excel accepts are refused
//! at entry (ECMA-376 Part 1 §18.3.1.32 and §18.3.1.47 leave lengths open; these are Excel's), and
//! nothing changes.

use gridcraft_engine::Session;
use serde_json::json;

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn rep(n: usize) -> String {
    "x".repeat(n)
}

fn rules(s: &Session) -> usize {
    s.doc().unwrap().wb.sheets[0].validations.len()
}

#[test]
fn over_long_validation_text_is_refused_without_a_change() {
    let mut s = book();
    for (key, max) in [("inputTitle", 32), ("errorTitle", 32), ("inputMessage", 255), ("errorMessage", 224)] {
        let over = json!({"range": "A1", "type": "whole", "operator": "greater", "formula1": "0", key: rep(max + 1)});
        assert!(s.execute("data.validation", over).is_err(), "{key} over its limit is accepted");
        assert_eq!(rules(&s), 0, "a refused {key} still added a rule");
        let at = json!({"range": "A1", "type": "whole", "operator": "greater", "formula1": "0", key: rep(max)});
        s.execute("data.validation", at).unwrap_or_else(|e| panic!("{key} at its limit is refused: {e}"));
        assert_eq!(rules(&s), 1);
        s.execute("data.validation", json!({"range": "A1", "clear": true})).unwrap();
    }
}

#[test]
fn over_long_tooltip_is_refused_without_a_change() {
    let mut s = book();
    let over = json!({"cell": "A1", "target": "https://example.com/", "tooltip": rep(256)});
    assert!(s.execute("insert.link", over).is_err());
    assert!(s.doc().unwrap().wb.sheets[0].hyperlinks.is_empty(), "a refused tooltip still added a link");
    s.execute("insert.link", json!({"cell": "A1", "target": "https://example.com/", "tooltip": rep(255)})).unwrap();
    assert_eq!(s.doc().unwrap().wb.sheets[0].hyperlinks.len(), 1);
}
