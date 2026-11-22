//! Ctrl+Shift+V (Cmd+Shift+V on a Mac) pastes values, keeping the destination's formatting, as Excel for
//! Microsoft 365 does; Ctrl+Alt+V still opens Paste Special.

use egui::{Event, Key, Modifiers};
use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use serde_json::json;

type Harness = egui_kittest::Harness<'static, gridcraft_ui_egui::SheetApp>;

const CTRL_SHIFT: Modifiers = Modifiers { alt: false, ctrl: true, shift: true, mac_cmd: false, command: true };

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "A1", "input": "=1+1"})).unwrap();
    s.execute("cell.set", json!({"cell": "A2", "input": "text"})).unwrap();
    s.execute("home.bold", json!({"range": "A1:A2", "on": true})).unwrap();
    s.execute("home.italic", json!({"range": "C3:C4", "on": true})).unwrap();
    s.execute("selection.set", json!({"range": "A1:A2"})).unwrap();
    s
}

fn key(h: &mut Harness, k: Key, m: Modifiers) {
    h.input_mut().events.push(Event::Key { key: k, physical_key: Some(k), pressed: true, repeat: false, modifiers: m });
    h.input_mut().events.push(Event::Key { key: k, physical_key: Some(k), pressed: false, repeat: false, modifiers: m });
    h.run_steps(3);
}

fn cell(h: &Harness, a1: &str) -> (Value, bool, bool, bool) {
    let d = h.state().session.active().unwrap();
    let sh = d.wb.active().unwrap();
    let c = CellRef::parse(a1).unwrap();
    let st = d.wb.styles.get(sh.style_id(c));
    (sh.value(c), sh.cell(c).is_some_and(|x| x.formula.is_some()), st.font.bold, st.font.italic)
}

#[test]
fn ctrl_shift_v_pastes_values_into_the_destination_format() {
    let mut h = crate::support::harness(book(), 4);
    h.input_mut().events.push(Event::Copy);
    h.run_steps(2);
    h.state_mut().session.execute("selection.set", json!({"range": "C3"})).unwrap();
    let undo_before = h.state().session.active().unwrap().undo.len();
    key(&mut h, Key::V, CTRL_SHIFT);
    assert!(h.state().dialog.is_none(), "no dialog: the values go straight in");
    assert_eq!(cell(&h, "C3"), (Value::Number(2.0), false, false, true), "C3: the value 2, no formula, still italic, not bold");
    assert_eq!(cell(&h, "C4"), (Value::from("text"), false, false, true), "C4: the text, still italic, not bold");
    assert_eq!(h.state().session.active().unwrap().undo.len(), undo_before + 1, "one undo step");
    // The source is untouched.
    assert_eq!(cell(&h, "A1"), (Value::Number(2.0), true, true, false));
}

#[test]
fn ctrl_alt_v_still_opens_paste_special() {
    let mut h = crate::support::harness(book(), 4);
    h.input_mut().events.push(Event::Copy);
    h.run_steps(2);
    h.state_mut().session.execute("selection.set", json!({"range": "C3"})).unwrap();
    key(&mut h, Key::V, Modifiers { alt: true, ctrl: true, shift: false, mac_cmd: false, command: true });
    assert_eq!(h.state().dialog.as_ref().map(|d| d.name().to_string()).as_deref(), Some("pasteSpecial"));
    assert!(cell(&h, "C3").0.is_empty(), "the dialog pastes nothing by itself");
}
