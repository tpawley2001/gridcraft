//! Ctrl+Shift+Page Down / Page Up (`sheet.groupNext` / `sheet.groupPrevious`) select the next or
//! previous visible sheet too, as in Excel: the group is the run of visible sheets from the anchor
//! (the sheet where the run started) to the new active sheet, and the opposite key shrinks it back.

use std::sync::Arc;

use gridcraft_engine::model::{Sheet, Visibility, Workbook};
use gridcraft_engine::{DocState, Session, Trust};
use serde_json::json;

/// One sheet per letter (`V` visible, `H` hidden), sheet `active` active, no group.
fn session(kinds: &str, active: usize) -> Session {
    let mut wb = Workbook::new();
    wb.sheets = kinds
        .chars()
        .enumerate()
        .map(|(i, k)| {
            let mut sh = Sheet::new(format!("{k}{i}"));
            if k == 'H' {
                sh.visibility = Visibility::Hidden;
            }
            Arc::new(sh)
        })
        .collect();
    wb.set_active_sheet(active);
    let mut s = Session::new();
    s.add_document(DocState::new(wb, None, "Book1".into(), Trust::Local));
    s
}

fn state(s: &Session) -> (usize, Vec<usize>) {
    let d = s.doc().unwrap();
    (d.wb.active_sheet(), d.grouped.clone())
}

/// Runs `cmds` (`n` = groupNext, `p` = groupPrevious) and returns the active sheet and the group.
fn run(kinds: &str, active: usize, group: Option<&[usize]>, cmds: &str) -> (usize, Vec<usize>) {
    let mut s = session(kinds, active);
    if let Some(g) = group {
        s.execute("sheet.group", json!({"sheets": g})).unwrap();
    }
    for c in cmds.chars() {
        let id = if c == 'n' { "sheet.groupNext" } else { "sheet.groupPrevious" };
        s.execute(id, json!({})).unwrap();
    }
    state(&s)
}

#[test]
fn next_selects_the_next_sheet_too() {
    assert_eq!(run("VVVV", 0, None, "n"), (1, vec![0, 1]));
    assert_eq!(run("VVVV", 0, None, "nnn"), (3, vec![0, 1, 2, 3]));
}

#[test]
fn previous_selects_the_previous_sheet_too() {
    assert_eq!(run("VVVV", 2, None, "pp"), (0, vec![0, 1, 2]));
}

#[test]
fn the_opposite_key_shrinks_the_run_back_to_the_anchor() {
    assert_eq!(run("VVVV", 0, None, "nnp"), (1, vec![0, 1]));
    assert_eq!(run("VVVV", 0, None, "np"), (0, vec![]));
}

#[test]
fn nothing_changes_at_the_last_visible_sheet() {
    assert_eq!(run("VVVV", 3, None, "n"), (3, vec![]));
    assert_eq!(run("VVHH", 1, None, "n"), (1, vec![]));
    assert_eq!(run("VVVV", 0, None, "p"), (0, vec![]));
}

#[test]
fn hidden_sheets_are_skipped() {
    assert_eq!(run("VHVV", 0, None, "n"), (2, vec![0, 2]));
    assert_eq!(run("VHVV", 3, None, "pp"), (0, vec![0, 2, 3]));
}

#[test]
fn a_ctrl_click_group_becomes_a_run_from_its_far_end() {
    // The anchor is the grouped sheet at the far end from the active one: active 1 is not the
    // highest grouped sheet, so the anchor is the highest (3); Page Down moves to 2, the run is 2..3.
    assert_eq!(run("VVVV", 1, Some(&[3]), "n"), (2, vec![2, 3]));
    // Active 3 is the highest grouped sheet, so the anchor is the lowest (1).
    let mut s = session("VVVV", 3);
    s.execute("sheet.group", json!({"sheets": [1]})).unwrap();
    s.execute("sheet.groupPrevious", json!({})).unwrap();
    assert_eq!(state(&s), (2, vec![1, 2]));
}

#[test]
fn each_sheet_keeps_its_own_selection() {
    let mut s = session("VVV", 0);
    s.execute("selection.set", json!({"cell": "C7"})).unwrap();
    s.execute("sheet.groupNext", json!({})).unwrap();
    s.execute("selection.set", json!({"cell": "B2"})).unwrap();
    s.execute("sheet.groupPrevious", json!({})).unwrap();
    assert_eq!(s.active().unwrap().selection.active.a1(), "C7");
}

#[test]
fn ungroup_ends_a_keyboard_group() {
    let mut s = session("VVVV", 0);
    s.execute("sheet.groupNext", json!({})).unwrap();
    s.execute("sheet.ungroup", json!({})).unwrap();
    assert_eq!(state(&s), (1, vec![]));
}
