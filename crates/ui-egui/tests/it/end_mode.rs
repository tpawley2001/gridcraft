//! End mode: End, then an arrow jumps like Ctrl+arrow (Shift+arrow extends like Ctrl+Shift+arrow,
//! Home goes to the last used cell like Ctrl+End), for one movement only, as in Excel.
//! Parts from storytold/gridcraft#2521.

use egui::{Event, Key, Modifiers};
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

/// Ctrl on Windows and Linux sets both `ctrl` and `command`.
const CTRL: Modifiers = Modifiers { alt: false, ctrl: true, shift: false, mac_cmd: false, command: true };

/// A1:B3 numbers, C1 a formula (used range A1:C3), A1 selected.
fn harness() -> Harness {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [[1.5, 2], [3, 4], [5, 6]]})).unwrap();
    s.execute("cell.set", json!({"cell": "C1", "input": "=A1*2"})).unwrap();
    s.execute("selection.set", json!({"range": "A1"})).unwrap();
    crate::support::harness(s, 4)
}

fn key(h: &mut Harness, k: Key, m: Modifiers) {
    h.input_mut().events.push(Event::Key { key: k, physical_key: Some(k), pressed: true, repeat: false, modifiers: m });
    h.input_mut().events.push(Event::Key { key: k, physical_key: Some(k), pressed: false, repeat: false, modifiers: m });
    h.run_steps(2);
}

fn end(h: &mut Harness) {
    key(h, Key::End, Modifiers::NONE);
}

fn active(h: &Harness) -> String {
    h.state().session.active().unwrap().selection.active.a1()
}

fn selection(h: &Harness) -> String {
    h.state().session.active().unwrap().selection.current().a1()
}

#[test]
fn end_then_an_arrow_jumps_once() {
    let mut h = harness();
    end(&mut h);
    assert!(h.state().grid.end_mode);
    assert_eq!(active(&h), "A1", "End alone does not move");
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert!(!h.state().grid.end_mode);
    assert_eq!(active(&h), "A3");
    // One movement only: the next arrow is a single step.
    key(&mut h, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(active(&h), "A2");
}

#[test]
fn end_then_right_stops_at_the_data_edge() {
    let mut h = harness();
    end(&mut h);
    key(&mut h, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(active(&h), "C1");
}

#[test]
fn escape_and_a_second_end_turn_it_off() {
    let mut h = harness();
    end(&mut h);
    key(&mut h, Key::Escape, Modifiers::NONE);
    assert!(!h.state().grid.end_mode);
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(active(&h), "A2");
    end(&mut h);
    end(&mut h);
    assert!(!h.state().grid.end_mode);
    assert_eq!(active(&h), "A2");
}

#[test]
fn a_held_end_key_toggles_once() {
    let mut h = harness();
    let press = |repeat| Event::Key { key: Key::End, physical_key: Some(Key::End), pressed: true, repeat, modifiers: Modifiers::NONE };
    h.input_mut().events.extend([press(false), press(true), press(true)]);
    h.run_steps(2);
    assert!(h.state().grid.end_mode);
}

#[test]
fn a_modified_shortcut_ends_it_before_the_arrow() {
    let mut h = harness();
    end(&mut h);
    key(&mut h, Key::End, CTRL);
    assert!(!h.state().grid.end_mode);
    let landed = h.state().session.active().unwrap().selection.active;
    key(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(h.state().session.active().unwrap().selection.active.row, landed.row + 1);
}

#[test]
fn end_then_shift_arrow_extends_to_the_data_edge() {
    let mut h = harness();
    end(&mut h);
    key(&mut h, Key::ArrowDown, Modifiers::SHIFT);
    assert!(!h.state().grid.end_mode);
    assert_eq!(selection(&h), "A1:A3");
    assert_eq!(active(&h), "A1", "the active cell stays on the anchor");
}

#[test]
fn end_then_home_goes_to_the_last_used_cell() {
    let mut h = harness();
    end(&mut h);
    key(&mut h, Key::Home, Modifiers::NONE);
    assert!(!h.state().grid.end_mode);
    assert_eq!(active(&h), "C3");
}

#[test]
fn losing_window_focus_ends_it() {
    let mut h = harness();
    end(&mut h);
    h.input_mut().events.push(Event::WindowFocused(false));
    h.run_steps(2);
    assert!(!h.state().grid.end_mode);
}

#[test]
fn a_message_taking_the_keyboard_ends_it() {
    let mut h = harness();
    end(&mut h);
    h.state_mut().message = Some(("Message".into(), "x".into()));
    h.run_steps(2);
    assert!(!h.state().grid.end_mode);
}

#[test]
fn clipboard_events_end_it() {
    for event in [Event::Copy, Event::Cut, Event::Paste("x".into())] {
        let mut h = harness();
        end(&mut h);
        h.input_mut().events.push(event.clone());
        h.run_steps(2);
        assert!(!h.state().grid.end_mode, "{event:?}");
        h.state_mut().session.execute("selection.set", json!({"range": "A1"})).unwrap();
        h.run_steps(2);
        key(&mut h, Key::ArrowDown, Modifiers::NONE);
        assert_eq!(active(&h), "A2", "{event:?}");
    }
}
