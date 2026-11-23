//! Unhide Sheet as in Excel: the dialog lists only Hidden sheets (never Very Hidden ones), several
//! can be unhidden at once, and that is one undo step.

use std::sync::Arc;

use gridcraft_engine::{Session, UiRequest, model::Visibility};
use serde_json::{Value as Json, json};

/// Sheet1, Second, Third, Fourth; `hidden` hidden with sheet.hide, `very` set Very Hidden (an
/// imported state: sheet.hide only makes Hidden sheets).
fn workbook(hidden: &[usize], very: &[usize]) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    for name in ["Second", "Third", "Fourth"] {
        s.execute("home.insertSheet", json!({"name": name})).unwrap();
    }
    s.execute("sheet.activate", json!({"sheet": 0})).unwrap();
    for &i in hidden {
        s.execute("sheet.hide", json!({"sheet": i})).unwrap();
    }
    let wb = Arc::make_mut(&mut s.active_mut().unwrap().wb);
    for &i in very {
        Arc::make_mut(&mut wb.sheets[i]).visibility = Visibility::VeryHidden;
    }
    s
}

fn visibility(s: &Session) -> Vec<Visibility> {
    s.active().unwrap().wb.sheets.iter().map(|sh| sh.visibility).collect()
}

fn dialog_sheets(s: &mut Session) -> Json {
    let reqs = s.take_ui_requests();
    reqs.iter()
        .find_map(|q| match q {
            UiRequest::Dialog(name, args) if name == "unhideSheet" => Some(args["sheets"].clone()),
            _ => None,
        })
        .expect("the Unhide dialog opens")
}

#[test]
fn the_dialog_lists_hidden_sheets_but_never_very_hidden_ones() {
    let mut s = workbook(&[1, 2], &[3]);
    s.take_ui_requests();
    s.execute("sheet.unhide", json!({})).unwrap();
    assert_eq!(dialog_sheets(&mut s), json!(["Second", "Third"]));
}

#[test]
fn only_very_hidden_sheets_means_nothing_to_unhide() {
    let mut s = workbook(&[], &[2, 3]);
    let before = visibility(&s);
    let err = s.execute("sheet.unhide", json!({})).expect_err("no Hidden sheet").to_string();
    assert!(err.contains("No sheets are hidden"), "{err}");
    assert_eq!(visibility(&s), before);
}

#[test]
fn several_sheets_unhide_at_once_in_one_undo_step() {
    let mut s = workbook(&[1, 2, 3], &[]);
    s.execute("sheet.unhide", json!({"sheets": ["Second", "Fourth"]})).unwrap();
    assert_eq!(visibility(&s), [Visibility::Visible, Visibility::Visible, Visibility::Hidden, Visibility::Visible]);
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(visibility(&s), [Visibility::Visible, Visibility::Hidden, Visibility::Hidden, Visibility::Hidden]);
}

#[test]
fn a_list_naming_a_missing_sheet_changes_nothing() {
    let mut s = workbook(&[1, 2], &[]);
    let before = visibility(&s);
    assert!(s.execute("sheet.unhide", json!({"sheets": ["Second", "Nope"]})).is_err());
    assert_eq!(visibility(&s), before);
}

#[test]
fn one_sheet_by_name_still_unhides_and_activates_it() {
    let mut s = workbook(&[1, 2], &[]);
    s.execute("sheet.unhide", json!({"sheet": "Third"})).unwrap();
    assert_eq!(visibility(&s)[2], Visibility::Visible);
    assert_eq!(s.active().unwrap().wb.active_sheet(), 2);
}
