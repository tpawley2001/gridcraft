//! AutoFilter value lists match cells case-insensitively in every script, as Excel does: with "árbol" ticked,
//! "ÁRBOL" stays visible too, while accents still matter. Behaviour from storytold/gridcraft#3341 by AnhNgoo.

use gridcraft_engine::Session;
use gridcraft_engine::cmd::data::filter_values;
use serde_json::json;

fn is_hidden(s: &Session, row: u32) -> bool {
    s.doc().unwrap().wb.active().unwrap().rows.get(&row).is_some_and(|info| info.hidden)
}

fn ticked(s: &Session, label: &str) -> Option<bool> {
    filter_values(&s.doc().unwrap().wb, 0, 0).into_iter().find(|(t, _)| t == label).map(|(_, on)| on)
}

fn words() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Name"], ["ÁRBOL"], ["árbol"], ["ÉCOLE"], ["école"], ["Pino"], ["ecole"]]}))
        .unwrap();
    s.execute("data.filter", json!({"range": "A1:A7"})).unwrap();
    s
}

#[test]
fn accented_value_filter_keeps_both_cases_visible() {
    let mut s = words();
    s.execute("data.filterBy", json!({"column": "A", "values": ["árbol"]})).unwrap();
    for row in [1, 2] {
        assert!(!is_hidden(&s, row), "row {row} (árbol in either case) must stay visible");
    }
    for row in [3, 4, 5, 6] {
        assert!(is_hidden(&s, row), "row {row} must be hidden");
    }
}

#[test]
fn dropdown_ticks_every_case_variant() {
    // The dropdown lists each value once, whatever its case, under the first spelling in the column.
    let mut s = words();
    s.execute("data.filterBy", json!({"column": "A", "values": ["árbol"]})).unwrap();
    let wb = &s.doc().unwrap().wb;
    let choices = filter_values(wb, 0, 0);
    assert_eq!(choices, [("ÁRBOL", true), ("ecole", false), ("ÉCOLE", false), ("Pino", false)].map(|(l, on)| (l.to_string(), on)));
    assert_eq!(ticked(&s, "árbol"), None, "árbol is folded into ÁRBOL's entry");
}

#[test]
fn accents_still_matter() {
    let mut s = words();
    s.execute("data.filterBy", json!({"column": "A", "values": ["ÉCOLE"]})).unwrap();
    for row in [3, 4] {
        assert!(!is_hidden(&s, row), "row {row} (école in either case) must stay visible");
    }
    for row in [1, 2, 5, 6] {
        assert!(is_hidden(&s, row), "row {row} must be hidden (\"ecole\" has no accent)");
    }
}

#[test]
fn custom_equals_agrees_with_the_value_list() {
    let mut s = words();
    s.execute("data.filterBy", json!({"column": "A", "custom": {"op": "=", "value": "árbol"}})).unwrap();
    for row in [1, 2] {
        assert!(!is_hidden(&s, row), "row {row}");
    }
    for row in [3, 4, 5, 6] {
        assert!(is_hidden(&s, row), "row {row}");
    }
}

#[test]
fn ascii_case_numbers_and_blanks_unchanged() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Value"], [42], [""], ["Other"], ["OTHER"], ["x"]]})).unwrap();
    s.execute("data.filter", json!({"range": "A1:A6"})).unwrap();
    s.execute("data.filterBy", json!({"column": "A", "values": ["42", "other"], "blanks": true})).unwrap();
    assert!(!is_hidden(&s, 1), "the number 42 matches \"42\"");
    assert!(!is_hidden(&s, 2), "blank stays visible with (Blanks) ticked");
    assert!(!is_hidden(&s, 3), "Other matches other");
    assert!(!is_hidden(&s, 4), "OTHER matches other");
    assert!(is_hidden(&s, 5), "x is not ticked");
    for (label, want) in [("42", true), ("(Blanks)", true), ("Other", true), ("x", false)] {
        assert_eq!(ticked(&s, label), Some(want), "{label}");
    }
    assert_eq!(ticked(&s, "OTHER"), None, "OTHER is folded into Other's entry");
}
