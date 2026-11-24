//! Find and Replace with `*`/`?` replaces the text the pattern matches, as Excel. Behaviour from
//! storytold/gridcraft#2127 (luigiPinna), Excel rules measured by iluebbe in storytold/gridcraft#1455:
//! a `*` takes as few characters as it can, except a trailing `*`, which takes the rest of the text.

use gridcraft_core::{CellRef, Value};
use serde_json::{Value as Json, json};

use super::s;

fn replace_a1(text: &str, params: Json) -> (Json, Value) {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "A1", "input": text})).unwrap();
    let r = s.execute("edit.replace", params).unwrap();
    (r, s.doc().unwrap().wb.active().unwrap().value(CellRef::new(0, 0)))
}

#[test]
fn replace_with_wildcards_replaces_the_matched_text() {
    for (text, what, with, want) in [
        ("hello world", "h*o", "X", "X world"),
        ("hello world", "l*", "X", "heX"),
        ("xaxbyazb", "a?b", "X", "xXyX"),
        ("a*b*c", "~*", "+", "a+b+c"),
        ("\u{130}stanbul", "?", "_", "________"),
        ("10.0.0.1, fe80::1", ",*", "", "10.0.0.1"),
        ("ac abc", "ab*c", "X", "ac X"),
        ("ab a a", "a*b", "X", "X a a"),
    ] {
        let (r, v) = replace_a1(text, json!({"what": what, "with": with}));
        assert_eq!(r["replaced"], json!(1), "{what} in {text}");
        assert_eq!(v, Value::text(want), "{what} in {text}");
    }
}

#[test]
fn replace_with_wildcards_folds_case_as_find_does() {
    let (r, v) = replace_a1("ΚΑΛΟΣ", json!({"what": "λ?ς", "with": "X"}));
    assert_eq!(r["replaced"], json!(1));
    assert_eq!(v, Value::text("ΚΑX"));
}

#[test]
fn wildcard_replace_follows_match_case() {
    let (_, v) = replace_a1("Hello hello", json!({"what": "h?llo", "with": "X"}));
    assert_eq!(v, Value::text("X X"));
    let (_, v) = replace_a1("Hello hello", json!({"what": "h?llo", "with": "X", "matchCase": true}));
    assert_eq!(v, Value::text("Hello X"));
}

#[test]
fn wildcard_replace_with_no_match_leaves_the_cell_uncounted() {
    let (r, v) = replace_a1("abc", json!({"what": "z?", "with": "X"}));
    assert_eq!(r["replaced"], json!(0));
    assert_eq!(v, Value::text("abc"));
}

#[test]
fn wildcard_replace_refuses_text_that_would_grow_past_a_cell() {
    let mut s = s();
    let long = "ab".repeat(16_000);
    s.execute("range.setValues", json!({"range": "A1:A2", "values": [[long.clone()], ["abc"]]})).unwrap();
    for case in [false, true] {
        let err = s.execute("edit.replace", json!({"what": "a?", "with": "x".repeat(1_000), "matchCase": case})).expect_err("too long");
        assert!(err.to_string().contains("too long"), "{err}");
        assert_eq!(s.execute("cell.get", json!({"cell": "A1"})).unwrap()["value"], json!(long));
        assert_eq!(s.execute("cell.get", json!({"cell": "A2"})).unwrap()["value"], json!("abc"));
    }
    let err = s.execute("edit.replace", json!({"what": "?c", "with": "x".repeat(32_767)})).expect_err("32,768 characters");
    assert!(err.to_string().contains("too long"), "{err}");
    s.execute("edit.replace", json!({"what": "?c", "with": "x".repeat(100)})).unwrap();
    assert_eq!(s.execute("cell.get", json!({"cell": "A2"})).unwrap()["value"], json!(format!("a{}", "x".repeat(100))));
}

#[test]
#[allow(clippy::disallowed_methods)] // native-only test: timing the replace
fn wildcard_replace_over_a_long_cell_with_no_match_is_fast() {
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1", "values": [["a".repeat(32_767)]]})).unwrap();
    let t = std::time::Instant::now();
    let r = s.execute("edit.replace", json!({"what": "a*b", "with": "X"})).unwrap();
    assert_eq!(r["replaced"], json!(0));
    assert!(t.elapsed() < std::time::Duration::from_secs(2), "{:?}", t.elapsed());
}
