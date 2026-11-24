//! Define Name refuses a name that starts with an R1C1-style reference holding a digit and has a
//! non-ASCII character (`C1244\u{e4}`): Excel can't keep such a name in an `.xlsx` (it repairs the file
//! and drops it). A-style prefixes and ASCII-only names stay accepted.

use serde_json::json;

use crate::Session;

fn define(s: &mut Session, name: &str) -> Result<(), String> {
    s.execute("formulas.defineName", json!({"name": name, "refersTo": "=Sheet1!$A$1"})).map(|_| ()).map_err(|e| e.to_string())
}

#[test]
fn r1c1_prefix_with_non_ascii_is_refused() {
    for name in ["C1244\u{3141}1430", "C1244\u{e4}", "R1C1\u{3141}", "C1244_\u{3141}1430", "RC3\u{e4}"] {
        let mut s = Session::new();
        s.execute("file.new", json!({})).unwrap();
        let err = define(&mut s, name).expect_err(name);
        assert!(err.contains("The name that you entered is not valid."), "{name}: {err}");
        assert!(s.doc().unwrap().wb.names.is_empty(), "{name}");
    }
}

#[test]
fn other_names_are_still_accepted() {
    for name in ["A1\u{3141}", "C\u{3141}1430", "xC1244\u{3141}1430", "C000_V", "\u{3141}1430", "R\u{e4}"] {
        let mut s = Session::new();
        s.execute("file.new", json!({})).unwrap();
        define(&mut s, name).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(s.doc().unwrap().wb.names.len(), 1, "{name}");
    }
}
