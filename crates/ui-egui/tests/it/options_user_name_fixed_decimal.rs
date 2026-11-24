//! File › Options: the User name field (`options.userName`) and Automatically insert a decimal
//! point with its Places (`options.fixedDecimal`), which the cell editor applies to typed whole
//! numbers and the status bar reports.

use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

/// The Options page in a window tall enough to show the General and Editing sections.
fn options() -> Harness {
    let mut h = crate::common::builder().with_size(egui::vec2(1200.0, 1400.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        crate::common::prepare(SheetApp::new(crate::support::blank_session(), Default::default())),
    );
    h.run_steps(4);
    h.state_mut().run("file.options", json!({})).unwrap();
    h.run_steps(3);
    h
}

fn field(h: &Harness, label: &str) -> egui::Rect {
    h.get_by_role_and_label(Role::TextInput, label).rect()
}

fn shown(h: &Harness, rect: egui::Rect) -> Option<String> {
    h.get_all_by_role(Role::TextInput).find(|n| n.rect() == rect).and_then(|n| n.value())
}

/// Clicks the field, replaces its text with `text` (one keystroke per frame) and presses `key`.
fn retype(h: &mut Harness, rect: egui::Rect, text: &str, key: egui::Key) {
    h.input_mut().events.push(egui::Event::PointerMoved(rect.center()));
    h.run_steps(1);
    h.get_all_by_role(Role::TextInput).find(|n| n.rect() == rect).unwrap().click();
    h.run_steps(2);
    h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::A);
    h.run_steps(1);
    if text.is_empty() {
        h.key_press(egui::Key::Backspace);
        h.run_steps(1);
    }
    for c in text.chars() {
        h.input_mut().events.push(egui::Event::Text(c.to_string()));
        h.run_steps(2);
    }
    h.key_press(key);
    h.run_steps(3);
}

#[test]
fn the_user_name_field_commits_through_the_command_and_esc_or_blank_keep_the_saved_name() {
    let mut h = options();
    h.check_accessibility();
    let name = field(&h, "User name");
    let default = h.state().session.prefs.user_name.clone();
    assert_eq!(shown(&h, name).as_deref(), Some(default.as_str()), "the field shows the saved name");

    retype(&mut h, name, "  Ann Lee ", egui::Key::Enter);
    assert_eq!(h.state().session.prefs.user_name, "Ann Lee", "trimmed by the command");
    assert_eq!(shown(&h, field(&h, "User name")).as_deref(), Some("Ann Lee"));
    let d = h.state().session.active().unwrap();
    assert!(!d.is_dirty() && d.undo.is_empty(), "a preference: the workbook is untouched");

    let r = field(&h, "User name");
    retype(&mut h, r, "Bob", egui::Key::Escape);
    assert_eq!(h.state().session.prefs.user_name, "Ann Lee", "Esc reverts");
    assert_eq!(shown(&h, field(&h, "User name")).as_deref(), Some("Ann Lee"));

    let r = field(&h, "User name");
    retype(&mut h, r, "", egui::Key::Enter);
    assert_eq!(h.state().session.prefs.user_name, "Ann Lee", "an emptied field sends nothing");
    assert!(h.state().message.is_none(), "and reports nothing");
    assert_eq!(shown(&h, field(&h, "User name")).as_deref(), Some("Ann Lee"), "the saved name shows again");
}

#[test]
fn places_is_greyed_while_the_option_is_off_and_commits_while_on() {
    let mut h = options();
    let disabled = |h: &Harness| h.get_by_role_and_label(Role::TextInput, "Places:").accesskit_node().is_disabled();
    assert!(disabled(&h), "off by default, Places greyed");
    assert_eq!(shown(&h, field(&h, "Places:")).as_deref(), Some("2"));

    h.get_by_role_and_label(Role::CheckBox, "Automatically insert a decimal point").click();
    h.run_steps(3);
    assert!(h.state().session.prefs.fixed_decimal);
    assert!(!disabled(&h));

    let r = field(&h, "Places:");
    retype(&mut h, r, "-3", egui::Key::Enter);
    assert_eq!(h.state().session.prefs.fixed_decimal_places, -3);
    for bad in ["101", "2.5", "x"] {
        let r = field(&h, "Places:");
        retype(&mut h, r, bad, egui::Key::Enter);
        assert_eq!(h.state().session.prefs.fixed_decimal_places, -3, "{bad}");
        assert!(h.state_mut().message.take().is_some(), "{bad} is reported");
        h.run_steps(2);
    }
    h.check_accessibility();
}

fn value(app: &SheetApp, a1: &str) -> Value {
    app.session.active().unwrap().wb.active().unwrap().value(CellRef::parse(a1).unwrap())
}

#[test]
fn typed_whole_numbers_get_the_decimal_point_and_the_status_bar_says_so() {
    let mut h = crate::support::blank_harness(4);
    assert!(h.query_by_label("Fixed Decimal").is_none());
    assert!(!gridcraft_ui_egui::tabs::status_modes(h.state()).iter().any(|m| m == "Fixed Decimal"));

    let app = h.state_mut();
    app.begin_edit(Some("2834".into()), false);
    assert!(app.commit_edit(0, 0, false, false));
    assert_eq!(value(app, "A1"), Value::Number(2834.0), "off: entered as typed");

    app.run("options.fixedDecimal", json!({"on": true})).unwrap();
    for (cell, typed, want) in [("A2", "2834", 28.34), ("A3", "-5", -0.05), ("A4", "1.5", 1.5)] {
        app.run("selection.set", json!({"range": cell})).unwrap();
        app.begin_edit(Some(typed.into()), false);
        assert!(app.commit_edit(0, 0, false, false));
        assert_eq!(value(app, cell), Value::Number(want), "{typed}");
    }
    // Ctrl+Enter: each cell of the selection, by its own format.
    app.run("home.numberFormat", json!({"range": "C1", "format": "Text"})).unwrap();
    app.run("selection.set", json!({"range": "B1:C1"})).unwrap();
    app.begin_edit(Some("2834".into()), false);
    assert!(app.commit_edit(0, 0, false, true));
    assert_eq!((value(app, "B1"), value(app, "C1")), (Value::Number(28.34), Value::from("2834")));
    // Commands enter what they're given.
    app.run("cell.set", json!({"cell": "D1", "input": "2834"})).unwrap();
    assert_eq!(value(app, "D1"), Value::Number(2834.0));

    h.run_steps(2);
    assert!(h.query_by_label("Fixed Decimal").is_some(), "the status bar shows the mode");
    assert_eq!(gridcraft_ui_egui::tabs::status_modes(h.state()).last().map(String::as_str), Some("Fixed Decimal"));
    h.state_mut().run("options.fixedDecimal", json!({"on": false})).unwrap();
    h.run_steps(2);
    assert!(h.query_by_label("Fixed Decimal").is_none());
}
