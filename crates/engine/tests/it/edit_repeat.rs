//! `edit.repeat` (F4) runs the last menu command again on the current selection, as Excel's
//! Repeat does. From storytold/gridcraft#2087.

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn s() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn fill(s: &mut Session, cell: &str) -> Json {
    s.execute("cell.get", json!({"cell": cell})).unwrap()["style"]["fill"].clone()
}

#[test]
fn repeat_runs_the_last_menu_command_on_the_new_selection() {
    let mut s = s();
    assert!(s.execute("edit.repeat", json!({})).is_err(), "nothing to repeat yet");
    s.execute("selection.set", json!({"range": "A1"})).unwrap();
    s.execute("home.fillColor", json!({"color": "#FFFF00"})).unwrap();
    s.execute("selection.set", json!({"range": "C3:D4"})).unwrap();
    let r = s.execute("edit.repeat", json!({})).unwrap();
    assert_eq!(r["repeated"], "home.fillColor");
    let yellow = fill(&mut s, "A1");
    assert_eq!(yellow["fg"]["Rgb"], 0xFFFF00);
    for cell in ["C3", "C4", "D3", "D4"] {
        assert_eq!(fill(&mut s, cell), yellow, "{cell}");
    }
    assert_ne!(fill(&mut s, "E5"), yellow, "only the selection is filled");
    // The repeat is its own undo step; undoing it leaves the first fill.
    s.execute("edit.undo", json!({})).unwrap();
    assert_ne!(fill(&mut s, "C3"), yellow);
    assert_eq!(fill(&mut s, "A1"), yellow);
}

#[test]
fn targeted_commands_and_typing_are_not_repeatable() {
    let mut s = s();
    s.execute("selection.set", json!({"range": "A1"})).unwrap();
    s.execute("home.fillColor", json!({"color": "#FFFF00"})).unwrap();
    // A command aimed at a named range is not repeated; typing is not either.
    s.execute("home.italic", json!({"range": "F1"})).unwrap();
    s.execute("cell.set", json!({"cell": "F2", "input": "x"})).unwrap();
    s.execute("selection.set", json!({"range": "B2"})).unwrap();
    assert_eq!(s.execute("edit.repeat", json!({})).unwrap()["repeated"], "home.fillColor");
    assert_eq!(fill(&mut s, "B2"), fill(&mut s, "A1"));
}

#[test]
fn the_repeat_is_journaled_once() {
    let mut s = s();
    s.execute("selection.set", json!({"range": "A1"})).unwrap();
    s.execute("home.bold", json!({})).unwrap();
    s.execute("selection.set", json!({"range": "B1"})).unwrap();
    let n = s.journal.len();
    s.execute("edit.repeat", json!({})).unwrap();
    assert_eq!(s.journal.len(), n + 1, "only the repeated command is journaled");
}
