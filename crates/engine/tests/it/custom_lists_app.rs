//! Custom Lists kept with the application's options (File > Options > Advanced > Edit Custom Lists):
//! add, replace, delete and import from cells, used by AutoFill, kept out of the workbook
//! (port of storytold/gridcraft#2850).

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn text(s: &Session, cell: &str) -> Value {
    s.doc().unwrap().wb.active().unwrap().value(CellRef::parse(cell).unwrap())
}

fn lists(s: &mut Session) -> serde_json::Value {
    s.execute("options.customLists", json!({})).unwrap()["lists"].clone()
}

fn medals(s: &mut Session) {
    s.execute("options.addCustomList", json!({"items": ["Bronze", "Silver", "Gold"]})).unwrap();
}

#[test]
fn add_replace_delete() {
    let mut s = session();
    assert_eq!(lists(&mut s), json!([]));
    let r = s.execute("options.addCustomList", json!({"items": [" North ", "", "South"]})).unwrap();
    assert_eq!(r["index"], 0);
    assert_eq!(lists(&mut s), json!([["North", "South"]]), "items trimmed, empty ones dropped");
    medals(&mut s);
    s.execute("options.replaceCustomList", json!({"index": 0, "items": ["East", "West"]})).unwrap();
    assert_eq!(lists(&mut s), json!([["East", "West"], ["Bronze", "Silver", "Gold"]]));
    s.execute("options.deleteCustomList", json!({"index": 0})).unwrap();
    assert_eq!(lists(&mut s), json!([["Bronze", "Silver", "Gold"]]));
    // Bad input is refused and changes nothing.
    assert!(s.execute("options.addCustomList", json!({"items": ["", "  "]})).is_err());
    assert!(s.execute("options.deleteCustomList", json!({"index": 5})).is_err());
    assert!(s.execute("options.replaceCustomList", json!({"index": 3, "items": ["a"]})).is_err());
    assert!(s.execute("options.replaceCustomList", json!({"index": 0, "items": []})).is_err());
    assert_eq!(lists(&mut s), json!([["Bronze", "Silver", "Gold"]]));
}

#[test]
fn lists_live_in_the_prefs_and_survive_a_restart() {
    let mut s = session();
    medals(&mut s);
    let saved = serde_json::to_value(&s.prefs).unwrap();
    assert_eq!(saved["customLists"], json!([["Bronze", "Silver", "Gold"]]));
    let mut next = Session::new();
    next.prefs = serde_json::from_value(saved).unwrap();
    assert_eq!(lists(&mut next), json!([["Bronze", "Silver", "Gold"]]));
    // Prefs saved before this option existed still load, with no lists.
    let old: gridcraft_engine::Prefs = serde_json::from_value(json!({"userName": "x"})).unwrap();
    assert!(serde_json::to_value(&old).unwrap()["customLists"].as_array().is_none_or(|a| a.is_empty()));
}

#[test]
fn autofill_continues_a_saved_list_both_ways_and_wraps() {
    let mut s = session();
    medals(&mut s);
    s.execute("cell.set", json!({"cell": "A3", "input": "Silver"})).unwrap();
    s.execute("edit.autoFill", json!({"source": "A3", "target": "A3:A7"})).unwrap();
    let down: Vec<Value> = ["A4", "A5", "A6", "A7"].iter().map(|c| text(&s, c)).collect();
    assert_eq!(down, ["Gold", "Bronze", "Silver", "Gold"].map(Value::from));
    s.execute("edit.autoFill", json!({"source": "A3", "target": "A1:A3"})).unwrap();
    assert_eq!([text(&s, "A1"), text(&s, "A2")], ["Gold", "Bronze"].map(Value::from));
    // Across a row too.
    s.execute("cell.set", json!({"cell": "C1", "input": "Bronze"})).unwrap();
    s.execute("edit.autoFill", json!({"source": "C1", "target": "C1:E1"})).unwrap();
    assert_eq!([text(&s, "D1"), text(&s, "E1")], ["Silver", "Gold"].map(Value::from));
}

#[test]
fn import_from_a_column_skips_blanks() {
    let mut s = session();
    s.execute("range.setValues", json!({"range": "B2", "values": [["Low"], [""], ["Mid"], ["High"]]})).unwrap();
    let r = s.execute("options.importCustomList", json!({"range": "B2:B5"})).unwrap();
    assert_eq!(r["index"], 0);
    assert_eq!(lists(&mut s), json!([["Low", "Mid", "High"]]));
    // A row works as well; a block of several rows and columns is refused.
    s.execute("range.setValues", json!({"range": "D1", "values": [["Q1", "Q2", "Q3"]]})).unwrap();
    s.execute("options.importCustomList", json!({"range": "D1:F1"})).unwrap();
    assert_eq!(lists(&mut s)[1], json!(["Q1", "Q2", "Q3"]));
    assert!(s.execute("options.importCustomList", json!({"range": "B2:D5"})).is_err());
    // Only blanks: nothing to import.
    assert!(s.execute("options.importCustomList", json!({"range": "H1:H4"})).is_err());
    assert_eq!(lists(&mut s).as_array().unwrap().len(), 2);
}

#[test]
fn saved_lists_are_not_written_into_the_workbook() {
    let mut s = session();
    medals(&mut s);
    assert!(s.doc().unwrap().wb.custom_lists.is_empty(), "app lists stay out of the file");
}
