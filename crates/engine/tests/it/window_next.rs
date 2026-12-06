//! `window.next` (Ctrl+F6) and `window.next {"previous": true}` (Ctrl+Shift+F6) activate the next
//! or previous visible window in the window list's order, wrapping at either end and skipping
//! hidden windows, as Excel's Ctrl+F6 / Ctrl+Shift+F6 do.

use gridcraft_engine::Session;
use serde_json::json;

/// One workbook with three windows on it (`view.newWindow` twice), the last one active.
fn three_windows() -> (Session, [u64; 3]) {
    let mut s = Session::new();
    s.new_workbook();
    let w1 = s.active_window().unwrap();
    let w2 = s.execute("view.newWindow", json!({})).unwrap()["window"].as_u64().unwrap();
    let w3 = s.execute("view.newWindow", json!({})).unwrap()["window"].as_u64().unwrap();
    assert_eq!(s.active_window(), Some(w3));
    (s, [w1, w2, w3])
}

fn next(s: &mut Session) -> Option<u64> {
    s.execute("window.next", json!({})).unwrap();
    s.active_window()
}

fn previous(s: &mut Session) -> Option<u64> {
    s.execute("window.next", json!({"previous": true})).unwrap();
    s.active_window()
}

#[test]
fn next_and_previous_cycle_through_the_window_list_and_wrap() {
    let (mut s, [w1, w2, w3]) = three_windows();
    assert_eq!(next(&mut s), Some(w1), "past the last window Ctrl+F6 wraps to the first");
    assert_eq!(next(&mut s), Some(w2));
    assert_eq!(next(&mut s), Some(w3));
    assert_eq!(previous(&mut s), Some(w2));
    assert_eq!(previous(&mut s), Some(w1));
    assert_eq!(previous(&mut s), Some(w3), "before the first window Ctrl+Shift+F6 wraps to the last");
}

#[test]
fn hidden_windows_are_skipped() {
    let (mut s, [w1, w2, w3]) = three_windows();
    s.execute("view.hideWindow", json!({"window": w2})).unwrap();
    s.execute("window.activate", json!({"window": w1})).unwrap();
    assert_eq!(next(&mut s), Some(w3));
    assert_eq!(previous(&mut s), Some(w1));
    assert_eq!(previous(&mut s), Some(w3));
    assert!(s.window(w2).unwrap().hidden, "Ctrl+F6 never unhides a window");
}

#[test]
fn one_visible_window_stays_put_and_nothing_is_dirtied() {
    let mut s = Session::new();
    s.new_workbook();
    let only = s.active_window().unwrap();
    assert_eq!(next(&mut s), Some(only));
    assert_eq!(previous(&mut s), Some(only));
    assert!(!s.doc().unwrap().is_dirty(), "switching windows is not a document change");
}

#[test]
fn windows_of_different_workbooks_take_part_in_the_cycle() {
    let mut s = Session::new();
    s.new_workbook();
    let a = s.active_window().unwrap();
    s.new_workbook();
    let b = s.active_window().unwrap();
    assert_ne!(a, b);
    assert_eq!(next(&mut s), Some(a));
    assert_eq!(next(&mut s), Some(b));
}

#[test]
fn a_bad_previous_flag_is_refused() {
    let (mut s, [_, _, w3]) = three_windows();
    assert!(s.execute("window.next", json!({"previous": "yes"})).is_err());
    assert_eq!(s.active_window(), Some(w3));
}
