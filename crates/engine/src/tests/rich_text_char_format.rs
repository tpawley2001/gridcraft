//! Formatting part of a cell's text, as in Excel's in-cell editor: the Home > Font commands take
//! `chars: [start, len]` (character offsets into the cell's text) and change only those
//! characters' run fonts (`Sheet::cell_runs`); `cell.set` can commit runs with the text
//! (P06-175, port of storytold/gridcraft#908).

use gridcraft_core::CellRef;
use gridcraft_model::{Run, RunFont};
use serde_json::json;

use super::s;
use crate::Session;

fn at(a: &str) -> CellRef {
    CellRef::parse(a).unwrap()
}

fn runs(s: &Session, cell: &str) -> Option<Vec<Run>> {
    s.doc().unwrap().wb.sheet(0).unwrap().cell_runs.get(&at(cell)).cloned()
}

/// Whether the cell's own font (not a run) is bold.
fn cell_bold(s: &mut Session, cell: &str) -> bool {
    s.execute("cell.get", json!({"cell": cell})).unwrap()["style"]["font"]["bold"] == json!(true)
}

fn is_bold(r: &Run) -> bool {
    r.font.bold == Some(true)
}

/// (len, bold) per run, adjacent equal runs merged, so the test doesn't depend on how runs split.
fn bold_spans(rs: &[Run]) -> Vec<(u32, bool)> {
    let mut out: Vec<(u32, bool)> = Vec::new();
    for r in rs {
        match out.last_mut() {
            Some((len, b)) if *b == is_bold(r) => *len += r.len,
            _ => out.push((r.len, is_bold(r))),
        }
    }
    out
}

#[test]
fn bold_on_a_character_range_bolds_only_those_characters() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "A1", "input": "plain BOLD"})).unwrap();
    s.execute("home.bold", json!({"range": "A1", "chars": [6, 4]})).unwrap();
    let rs = runs(&s, "A1").expect("A1 has runs");
    assert_eq!(bold_spans(&rs), vec![(6, false), (4, true)]);
    assert!(!cell_bold(&mut s, "A1"), "the cell's own font stays regular");
}

#[test]
fn char_offsets_count_characters_and_runs_count_bytes() {
    let mut s = s();
    // "héllo " is 6 characters, 7 bytes; "wörld" is 5 characters, 6 bytes.
    s.execute("cell.set", json!({"cell": "B2", "input": "héllo wörld"})).unwrap();
    s.execute("home.bold", json!({"range": "B2", "chars": [6, 5]})).unwrap();
    assert_eq!(bold_spans(&runs(&s, "B2").unwrap()), vec![(7, false), (6, true)]);
}

#[test]
fn a_toggle_follows_excels_all_covered_rule() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "A1", "input": "abcdefghij"})).unwrap();
    s.execute("home.bold", json!({"range": "A1", "chars": [2, 3]})).unwrap();
    // Part of the selection is bold: the toggle makes all of it bold.
    s.execute("home.bold", json!({"range": "A1", "chars": [0, 10]})).unwrap();
    assert_eq!(bold_spans(&runs(&s, "A1").unwrap()), vec![(10, true)]);
    // All of it is bold now: the toggle makes all of it regular.
    s.execute("home.bold", json!({"range": "A1", "chars": [0, 10]})).unwrap();
    assert!(runs(&s, "A1").map_or(true, |rs| rs.iter().all(|r| !is_bold(r))), "no character stays bold");
}

#[test]
fn font_color_and_size_on_characters() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "C3", "input": "red and big"})).unwrap();
    s.execute("home.fontColor", json!({"range": "C3", "chars": [0, 3], "color": "#FF0000"})).unwrap();
    s.execute("home.fontSize", json!({"range": "C3", "chars": [8, 3], "size": 20})).unwrap();
    let rs = runs(&s, "C3").unwrap();
    assert_eq!(rs.iter().map(|r| r.len).sum::<u32>(), 11, "runs cover the text exactly");
    assert!(rs[0].font.color.is_some() && rs[0].len == 3, "first 3 characters coloured: {rs:?}");
    let last = rs.last().unwrap();
    assert_eq!((last.len, last.font.size), (3, Some(20.0)), "last 3 characters at 20 pt: {rs:?}");
}

#[test]
fn a_char_range_past_the_text_is_refused_and_changes_nothing() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "A1", "input": "short"})).unwrap();
    let e = s.execute("home.bold", json!({"range": "A1", "chars": [3, 9]})).unwrap_err().to_string();
    assert!(e.contains("home.bold"), "the error names the command: {e}");
    assert_eq!(runs(&s, "A1"), None);
    assert!(!cell_bold(&mut s, "A1"));
}

#[test]
fn undo_takes_back_a_character_format() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "A1", "input": "plain BOLD"})).unwrap();
    s.execute("home.bold", json!({"range": "A1", "chars": [6, 4]})).unwrap();
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(runs(&s, "A1"), None, "undo removes the runs");
}

#[test]
fn cell_set_commits_runs_with_the_text_and_refuses_runs_that_do_not_cover_it() {
    let mut s = s();
    let bold = serde_json::to_value(RunFont { bold: Some(true), ..RunFont::default() }).unwrap();
    s.execute("cell.set", json!({"cell": "D4", "input": "ab cd", "runs": [{"len": 3}, {"len": 2, "font": bold}]})).unwrap();
    assert_eq!(bold_spans(&runs(&s, "D4").unwrap()), vec![(3, false), (2, true)]);
    // Runs of 4 bytes for a 5-byte text: refused, the cell keeps its text and runs.
    let e = s.execute("cell.set", json!({"cell": "D4", "input": "xy zw", "runs": [{"len": 4}]})).unwrap_err().to_string();
    assert!(e.contains("cell.set"), "{e}");
    assert_eq!(s.doc().unwrap().wb.sheet(0).unwrap().value(at("D4")).as_text().map(|t| t.to_string()).as_deref(), Some("ab cd"));
    assert_eq!(bold_spans(&runs(&s, "D4").unwrap()), vec![(3, false), (2, true)]);
    // Without `runs`, an edit drops them (as today).
    s.execute("cell.set", json!({"cell": "D4", "input": "plain"})).unwrap();
    assert_eq!(runs(&s, "D4"), None);
}
