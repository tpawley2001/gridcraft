//! Alt+Q and the Q key tip open the command search box, as Excel's Search box (Alt+Q), and the
//! "q" some hosts send with the key press never reaches the cell or the box. Port of
//! storytold/gridcraft#1339.

use egui::{Event, Key, Modifiers, vec2};
use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn harness() -> Harness {
    let mut session = Session::new();
    session.new_workbook();
    session.execute("cell.set", json!({"cell": "A1", "input": "x"})).unwrap();
    session.execute("selection.set", json!({"cell": "A1"})).unwrap();
    let mut h = crate::common::builder().with_size(vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            app.logic(&ui.ctx().clone());
            app.ui(ui);
        },
        crate::common::app(session),
    );
    h.run_steps(6);
    h
}

fn key_event(key: Key, pressed: bool, modifiers: Modifiers) -> Event {
    Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers }
}

fn send(h: &mut Harness, events: impl IntoIterator<Item = Event>) {
    h.input_mut().events.extend(events);
    h.run_steps(2);
}

fn dialog(h: &Harness) -> Option<String> {
    h.state().dialog.as_ref().map(|d| d.name().to_string())
}

fn a1(h: &Harness) -> Value {
    let d = h.state().session.active().unwrap();
    d.wb.active().unwrap().value(CellRef::parse("A1").unwrap())
}

#[test]
fn alt_q_opens_the_search_box_empty_and_leaves_the_cell_alone() {
    let mut h = harness();
    // Alt held, Q pressed with the "q" text some hosts send, then released.
    send(&mut h, [key_event(Key::Q, true, Modifiers::ALT), Event::Text("q".into())]);
    send(&mut h, [key_event(Key::Q, false, Modifiers::ALT)]);
    h.run_steps(4);
    assert_eq!(dialog(&h).as_deref(), Some("commandSearch"), "Alt+Q opens the search box");
    let text = h.state().dialog.as_ref().map(|d| d.search.clone()).unwrap_or_default();
    assert_eq!(text, "", "the q of Alt+Q is not typed into the box");
    assert_eq!(a1(&h), Value::text("x"), "the q of Alt+Q does not start a cell edit");
    assert!(h.state().editor.is_none(), "no cell edit is open");
}

#[test]
fn the_q_key_tip_opens_the_search_box() {
    let mut h = harness();
    // F10 shows the key tips (as a tap of Alt does), then Q.
    send(&mut h, [key_event(Key::F10, true, Modifiers::NONE), key_event(Key::F10, false, Modifiers::NONE)]);
    send(&mut h, [key_event(Key::Q, true, Modifiers::NONE), Event::Text("q".into()), key_event(Key::Q, false, Modifiers::NONE)]);
    h.run_steps(4);
    assert_eq!(dialog(&h).as_deref(), Some("commandSearch"), "key tip Q opens the search box");
    assert_eq!(a1(&h), Value::text("x"));
}
