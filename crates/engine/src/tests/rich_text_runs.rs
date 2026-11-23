//! A cell's rich text runs (`Sheet::cell_runs`) follow the cell through edits that move it, are
//! dropped when its content is replaced or its formats cleared, and come back on undo.

use gridcraft_core::CellRef;
use gridcraft_model::{Run, RunFont};
use serde_json::json;

use super::s;
use crate::Session;

fn at(a: &str) -> CellRef {
    CellRef::parse(a).unwrap()
}

fn runs_at(s: &Session) -> Vec<String> {
    s.doc().unwrap().wb.active().unwrap().cell_runs.keys().map(|c| c.a1()).collect()
}

/// Gives the text in `cell` two runs: its first byte bold, the rest as the cell.
fn rich(s: &mut Session, cell: &str) {
    let sh = std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().wb).sheet_mut(0).unwrap();
    let len = sh.value(at(cell)).as_text().map_or(0, |t| t.len() as u32);
    let runs = vec![Run { len: 1, font: RunFont { bold: Some(true), ..RunFont::default() } }, Run { len: len - 1, font: RunFont::default() }];
    sh.cell_runs.insert(at(cell), runs);
}

#[test]
fn typing_over_a_cell_drops_its_runs_and_undo_brings_them_back() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "A1", "input": "bold"})).unwrap();
    rich(&mut s, "A1");
    s.execute("cell.set", json!({"cell": "A1", "input": "plain"})).unwrap();
    assert!(runs_at(&s).is_empty());
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(runs_at(&s), ["A1"]);
}

#[test]
fn runs_follow_inserted_and_deleted_rows_and_columns_sorts_and_cuts() {
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1", "values": [["zed"], ["abc"], ["mid"]]})).unwrap();
    rich(&mut s, "A1");
    s.execute("home.insertRows", json!({"rows": "1:1"})).unwrap();
    assert_eq!(runs_at(&s), ["A2"]);
    s.execute("home.insertColumns", json!({"cols": "A:A"})).unwrap();
    assert_eq!(runs_at(&s), ["B2"]);
    s.execute("data.sortAscending", json!({"range": "B2:B4", "column": "B"})).unwrap();
    assert_eq!(runs_at(&s), ["B4"], "zed sorts last");
    s.execute("edit.cut", json!({"range": "B4"})).unwrap();
    s.execute("edit.paste", json!({"at": "D7"})).unwrap();
    assert_eq!(runs_at(&s), ["D7"]);
    s.execute("home.deleteColumns", json!({"cols": "A:A"})).unwrap();
    assert_eq!(runs_at(&s), ["C7"]);
    s.execute("home.deleteRows", json!({"rows": "7:7"})).unwrap();
    assert!(runs_at(&s).is_empty());
}

#[test]
fn remove_duplicates_moves_the_runs_of_the_rows_it_keeps() {
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1", "values": [["h"], ["a"], ["a"], ["b"]]})).unwrap();
    rich(&mut s, "A4");
    s.execute("data.removeDuplicates", json!({"range": "A1:A4", "header": true})).unwrap();
    assert_eq!(runs_at(&s), ["A3"]);
}

#[test]
fn clearing_formats_clears_the_runs() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "A1", "input": "bold"})).unwrap();
    rich(&mut s, "A1");
    s.execute("edit.clearFormats", json!({"range": "A1"})).unwrap();
    assert!(runs_at(&s).is_empty());
}
