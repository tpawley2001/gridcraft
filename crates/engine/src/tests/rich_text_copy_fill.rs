//! A cell's rich text runs (`Sheet::cell_runs`) are kept by a copy/paste and by a fill, as in
//! Excel: paste all repeats them, values/formulas/operations paste flat text, a fill that copies
//! the text copies them and a series fill re-bases them by position.

use gridcraft_core::CellRef;
use gridcraft_model::{Run, RunFont};
use serde_json::json;

use super::s;
use crate::Session;

fn at(a: &str) -> CellRef {
    CellRef::parse(a).unwrap()
}

fn bold() -> RunFont {
    RunFont { bold: Some(true), ..RunFont::default() }
}

fn runs(s: &Session, sheet: usize, cell: &str) -> Option<Vec<Run>> {
    s.doc().unwrap().wb.sheet(sheet).unwrap().cell_runs.get(&at(cell)).cloned()
}

fn text(s: &Session, sheet: usize, cell: &str) -> String {
    s.doc().unwrap().wb.sheet(sheet).unwrap().value(at(cell)).as_text().map(|t| t.to_string()).unwrap_or_default()
}

/// Sets `cell` to `input` and gives its text the runs `lens` (alternating plain, bold, plain...).
fn rich(s: &mut Session, cell: &str, input: &str, lens: &[u32]) -> Vec<Run> {
    s.execute("cell.set", json!({"cell": cell, "input": input})).unwrap();
    let r: Vec<Run> = lens.iter().enumerate().map(|(i, &len)| Run { len, font: if i % 2 == 1 { bold() } else { RunFont::default() } }).collect();
    let sh = std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().wb).sheet_mut(0).unwrap();
    sh.cell_runs.insert(at(cell), r.clone());
    r
}

#[test]
fn copy_paste_repeats_the_runs_on_every_pasted_cell() {
    let mut s = s();
    let r = rich(&mut s, "A1", "big deal", &[4, 4]);
    s.execute("edit.copy", json!({"range": "A1"})).unwrap();
    s.execute("edit.paste", json!({"at": "C3"})).unwrap();
    assert_eq!(runs(&s, 0, "C3"), Some(r.clone()));
    s.execute("edit.paste", json!({"at": "E1:F2"})).unwrap();
    for c in ["E1", "E2", "F1", "F2"] {
        assert_eq!(text(&s, 0, c), "big deal", "{c}");
        assert_eq!(runs(&s, 0, c), Some(r.clone()), "{c}");
    }
    assert_eq!(runs(&s, 0, "A1"), Some(r), "the source keeps its runs");
}

#[test]
fn transposed_and_other_sheet_pastes_keep_the_runs() {
    let mut s = s();
    let r1 = rich(&mut s, "A1", "ab", &[1, 1]);
    let r2 = rich(&mut s, "A2", "xyz", &[2, 1]);
    s.execute("edit.copy", json!({"range": "A1:A2"})).unwrap();
    s.execute("edit.pasteSpecial", json!({"what": "all", "transpose": true, "at": "C1"})).unwrap();
    assert_eq!(runs(&s, 0, "C1"), Some(r1.clone()));
    assert_eq!(runs(&s, 0, "D1"), Some(r2.clone()));
    s.execute("sheet.add", json!({})).unwrap();
    s.execute("edit.paste", json!({"at": "B2"})).unwrap();
    let other = s.doc().unwrap().wb.active_sheet();
    assert_ne!(other, 0);
    assert_eq!(runs(&s, other, "B2"), Some(r1));
    assert_eq!(runs(&s, other, "B3"), Some(r2));
}

#[test]
fn values_formulas_and_operations_paste_flat_text() {
    let mut s = s();
    rich(&mut s, "A1", "big deal", &[4, 4]);
    s.execute("edit.copy", json!({"range": "A1"})).unwrap();
    s.execute("edit.pasteSpecial", json!({"what": "values", "at": "B1"})).unwrap();
    assert_eq!(text(&s, 0, "B1"), "big deal");
    assert_eq!(runs(&s, 0, "B1"), None);
    s.execute("edit.pasteSpecial", json!({"what": "values", "link": true, "at": "B2"})).unwrap();
    assert_eq!(runs(&s, 0, "B2"), None, "a link is a formula: its result never has runs");
    s.execute("edit.pasteSpecial", json!({"what": "formulas", "at": "B3"})).unwrap();
    assert_eq!(runs(&s, 0, "B3"), None);
}

#[test]
fn paste_formats_keeps_the_destinations_own_runs() {
    let mut s = s();
    rich(&mut s, "A1", "plain text", &[10]);
    let own = rich(&mut s, "B1", "mine", &[2, 2]);
    s.execute("edit.copy", json!({"range": "A1"})).unwrap();
    s.execute("edit.pasteSpecial", json!({"what": "formats", "at": "B1"})).unwrap();
    assert_eq!(runs(&s, 0, "B1"), Some(own));
}

#[test]
fn copy_fills_copy_the_runs_and_undo_removes_them() {
    let mut s = s();
    let r = rich(&mut s, "A1", "big deal", &[4, 4]);
    s.execute("edit.fillDown", json!({"range": "A1:A3"})).unwrap();
    assert_eq!(runs(&s, 0, "A2"), Some(r.clone()));
    assert_eq!(runs(&s, 0, "A3"), Some(r.clone()));
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(runs(&s, 0, "A2"), None);
    assert_eq!(runs(&s, 0, "A3"), None);
    s.execute("edit.autoFill", json!({"source": "A1", "target": "A1:D1"})).unwrap();
    for c in ["B1", "C1", "D1"] {
        assert_eq!(text(&s, 0, c), "big deal", "{c}");
        assert_eq!(runs(&s, 0, c), Some(r.clone()), "{c}");
    }
}

#[test]
fn a_series_fill_rebases_the_runs_by_position() {
    let mut s = s();
    // "Item " plain, "9" bold.
    rich(&mut s, "A1", "Item 9", &[5, 1]);
    s.execute("edit.autoFill", json!({"source": "A1", "target": "A1:A2"})).unwrap();
    assert_eq!(text(&s, 0, "A2"), "Item 10");
    assert_eq!(runs(&s, 0, "A2"), Some(vec![Run { len: 5, font: RunFont::default() }, Run { len: 2, font: bold() }]));
}

#[test]
fn filled_rebases_runs_on_the_changed_middle() {
    use gridcraft_model::runs::filled;
    let plain = RunFont::default();
    let r = vec![Run { len: 5, font: plain.clone() }, Run { len: 1, font: bold() }, Run { len: 2, font: plain.clone() }];
    // "Item 9 x" -> "Item 10 x": the bold run grows to cover "10".
    assert_eq!(
        filled(&r, "Item 9 x", "Item 10 x"),
        Some(vec![Run { len: 5, font: plain.clone() }, Run { len: 2, font: bold() }, Run { len: 2, font: plain.clone() }])
    );
    // Same text: same runs.
    assert_eq!(filled(&r, "Item 9 x", "Item 9 x"), Some(r.clone()));
    // Runs that don't cover the old text: None.
    assert_eq!(filled(&r, "short", "shorter"), None);
}
