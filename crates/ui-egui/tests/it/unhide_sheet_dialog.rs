//! Unhide Sheet lists the hidden sheets; several can be selected with Ctrl+click and OK unhides
//! just those, as in Excel.

use egui::{Event, Modifiers, PointerButton};
use egui_kittest::kittest::Queryable;
use gridcraft_engine::model::Visibility;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn visibility(h: &Harness) -> Vec<Visibility> {
    h.state().session.active().unwrap().wb.sheets.iter().map(|s| s.visibility).collect()
}

fn click(h: &mut Harness, label: &str, modifiers: Modifiers) {
    let pos = h.get_by_label(label).rect().center();
    h.input_mut().events.push(Event::ModifiersChanged(modifiers));
    h.input_mut().events.extend([
        Event::PointerMoved(pos),
        Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers },
        Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers },
    ]);
    h.run_steps(3);
    h.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    h.run_steps(1);
}

/// Sheet1 visible; Second, Third and Fourth hidden; the Unhide dialog open.
fn three_hidden() -> Harness {
    let mut s = crate::support::blank_session();
    for name in ["Second", "Third", "Fourth"] {
        s.execute("home.insertSheet", json!({"name": name})).unwrap();
    }
    s.execute("sheet.activate", json!({"sheet": 0})).unwrap();
    for i in 1..=3 {
        s.execute("sheet.hide", json!({"sheet": i})).unwrap();
    }
    let mut h = crate::support::harness(s, 4);
    h.state_mut().run("sheet.unhide", json!({})).unwrap();
    h.run_steps(6);
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name.as_str()), Some("unhideSheet"));
    h
}

#[test]
fn ctrl_click_selects_two_hidden_sheets_and_ok_unhides_both() {
    let mut h = three_hidden();
    click(&mut h, "Second", Modifiers::NONE);
    click(&mut h, "Fourth", Modifiers::COMMAND);
    h.get_by_label("   OK   ").click();
    h.run_steps(6);
    assert!(h.state().dialog.is_none());
    assert_eq!(visibility(&h), [Visibility::Visible, Visibility::Visible, Visibility::Hidden, Visibility::Visible]);
    // One undo step brings both back to hidden.
    h.state_mut().run("edit.undo", json!({})).unwrap();
    assert_eq!(visibility(&h)[1..], [Visibility::Hidden; 3]);
}

#[test]
fn shift_click_selects_a_run_and_ctrl_click_off_everything_disables_ok() {
    let mut h = three_hidden();
    click(&mut h, "Fourth", Modifiers::SHIFT);
    let values = &h.state().dialog.as_ref().unwrap().values;
    assert_eq!(values["sheets"], json!(["Second", "Third", "Fourth"]));
    click(&mut h, "Fourth", Modifiers::NONE);
    click(&mut h, "Fourth", Modifiers::COMMAND);
    h.get_by_label("   OK   ").click();
    h.run_steps(6);
    assert!(h.state().dialog.is_some(), "OK with nothing selected does nothing");
    assert_eq!(visibility(&h)[1..], [Visibility::Hidden; 3]);
}

#[test]
fn down_then_enter_unhides_the_second_hidden_sheet() {
    let mut h = three_hidden();
    h.key_press(egui::Key::ArrowDown);
    h.run_steps(3);
    h.key_press(egui::Key::Enter);
    h.run_steps(6);
    assert!(h.state().dialog.is_none());
    assert_eq!(visibility(&h), [Visibility::Visible, Visibility::Hidden, Visibility::Visible, Visibility::Hidden]);
}
