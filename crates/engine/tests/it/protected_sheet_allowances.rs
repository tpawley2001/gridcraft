//! A protected sheet refuses the changes its Protect Sheet allowances do not tick, as Excel:
//! conditional formatting needs "Format cells", notes and comments need "Edit objects", and a new
//! hyperlink needs "Insert hyperlinks" (even on an unlocked cell). Each refused command leaves the
//! sheet and the undo list as they were; with the allowance ticked the same command works.
//! Ports of storytold/gridcraft#4119, #4118 and #4117 by jayzed80.

use gridcraft_core::CellRef;
use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn s() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn undo_len(s: &Session) -> usize {
    s.doc().unwrap().undo.len()
}

/// Runs `cmd`, which must be refused with a message about the protected sheet, and leaves the
/// workbook (the same shared copy) and the undo list untouched.
fn refused(s: &mut Session, cmd: &str, params: Json) {
    let before = s.doc().unwrap().wb.clone();
    let undo = undo_len(s);
    let err = s.execute(cmd, params.clone()).expect_err(&format!("{cmd} {params} should be refused"));
    assert!(err.to_string().to_lowercase().contains("protected"), "{cmd}: {err}");
    assert!(std::sync::Arc::ptr_eq(&s.doc().unwrap().wb, &before), "{cmd} {params} changed the workbook");
    assert_eq!(undo_len(s), undo, "{cmd} {params} added an undo step");
}

fn cf_count(s: &Session) -> usize {
    s.doc().unwrap().wb.sheets[0].cond_formats.len()
}

fn cf_rule(op: &str) -> Json {
    json!({"range": "B1", "rule": {"type": "cellIs", "operator": op, "value": 4, "preset": "lightRedFill"}})
}

#[test]
fn conditional_formats_need_format_cells() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "B1", "input": "8"})).unwrap();
    s.execute("home.conditionalFormat", cf_rule("greater")).unwrap();
    s.execute("review.protectSheet", json!({})).unwrap();
    refused(&mut s, "home.conditionalFormat", cf_rule("less"));
    refused(&mut s, "home.manageRules", json!({"delete": 0}));
    refused(&mut s, "home.clearRules", json!({"sheet": true}));
    refused(&mut s, "home.clearRules", json!({"range": "B1"}));
    assert_eq!(cf_count(&s), 1);
    // Listing the rules changes nothing and stays available.
    s.execute("home.manageRules", json!({})).unwrap();

    s.execute("review.unprotectSheet", json!({})).unwrap();
    s.execute("review.protectSheet", json!({"formatCells": true})).unwrap();
    s.execute("home.conditionalFormat", cf_rule("less")).unwrap();
    assert_eq!(cf_count(&s), 2);
    s.execute("home.manageRules", json!({"delete": 0})).unwrap();
    assert_eq!(cf_count(&s), 1);
}

#[test]
fn notes_and_comments_need_edit_objects() {
    let mut s = s();
    s.execute("review.newNote", json!({"cell": "B1", "text": "Original", "author": "QA"})).unwrap();
    s.execute("review.protectSheet", json!({})).unwrap();
    refused(&mut s, "review.newNote", json!({"cell": "A1", "text": "New note", "author": "QA"}));
    refused(&mut s, "review.newNote", json!({"cell": "B1", "text": "Updated", "author": "QA"}));
    refused(&mut s, "review.newComment", json!({"cell": "A1", "text": "New comment"}));
    let comments = &s.doc().unwrap().wb.active().unwrap().comments;
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[&CellRef::parse("B1").unwrap()].text, "Original");

    // "Edit objects" ticked: notes can be added again.
    s.execute("review.unprotectSheet", json!({})).unwrap();
    s.execute("review.protectSheet", json!({"editObjects": true})).unwrap();
    assert!(s.doc().unwrap().wb.sheets[0].protection.as_ref().unwrap().objects);
    s.execute("review.newNote", json!({"cell": "A1", "text": "Allowed", "author": "QA"})).unwrap();
    assert_eq!(s.doc().unwrap().wb.active().unwrap().comments.len(), 2);
}

#[test]
fn new_hyperlinks_need_insert_hyperlinks_even_on_unlocked_cells() {
    let mut s = s();
    s.execute("home.lockCell", json!({"range": "A1:A2", "on": false})).unwrap();
    s.execute("review.protectSheet", json!({})).unwrap();
    refused(&mut s, "insert.link", json!({"cell": "A1", "target": "https://example.com/"}));
    assert!(s.doc().unwrap().wb.sheets[0].hyperlinks.is_empty());
    // Typing into the unlocked cell is still allowed: only the link is refused.
    s.execute("cell.set", json!({"cell": "A2", "input": "text"})).unwrap();

    s.execute("review.unprotectSheet", json!({})).unwrap();
    s.execute("review.protectSheet", json!({"insertHyperlinks": true})).unwrap();
    assert!(s.doc().unwrap().wb.sheets[0].protection.as_ref().unwrap().insert_hyperlinks);
    s.execute("insert.link", json!({"cell": "A1", "target": "https://example.com/"})).unwrap();
    assert_eq!(s.doc().unwrap().wb.sheets[0].hyperlinks.len(), 1);
}

#[test]
fn protect_sheet_takes_every_allowance_of_excels_dialog() {
    let mut s = s();
    s.execute("review.protectSheet", json!({"editObjects": true, "editScenarios": true, "insertHyperlinks": true, "usePivotTables": true})).unwrap();
    let p = s.doc().unwrap().wb.sheets[0].protection.clone().unwrap();
    assert!(p.objects && p.scenarios && p.insert_hyperlinks && p.pivot_tables, "{p:?}");
    // Not named: not allowed (Excel's dialog leaves these four unticked).
    s.execute("review.unprotectSheet", json!({})).unwrap();
    s.execute("review.protectSheet", json!({})).unwrap();
    let p = s.doc().unwrap().wb.sheets[0].protection.clone().unwrap();
    assert!(!p.objects && !p.scenarios && !p.insert_hyperlinks && !p.pivot_tables, "{p:?}");
}

#[test]
fn an_unprotected_sheet_allows_all_of_them() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "B1", "input": "8"})).unwrap();
    s.execute("home.conditionalFormat", cf_rule("greater")).unwrap();
    s.execute("review.newNote", json!({"cell": "A1", "text": "n", "author": "QA"})).unwrap();
    s.execute("insert.link", json!({"cell": "C1", "target": "https://example.com/"})).unwrap();
    assert_eq!(cf_count(&s), 1);
}
