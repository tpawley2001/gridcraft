//! Ctrl+Shift+Page Down / Page Up on the grid select the next / previous sheet too (they extend the
//! sheet group, as in Excel); Ctrl+Page Down / Page Up without Shift still just switch sheets.

use egui::{Event, Key, Modifiers};
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type H = egui_kittest::Harness<'static, SheetApp>;

fn harness() -> H {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("home.insertSheet", json!({})).unwrap();
    s.execute("home.insertSheet", json!({})).unwrap();
    s.execute("sheet.activate", json!({"sheet": 0})).unwrap();
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        SheetApp::new(s, Default::default()),
    );
    h.run_steps(4);
    h
}

fn key(h: &mut H, k: Key, m: Modifiers) {
    h.input_mut().events.push(Event::Key { key: k, physical_key: Some(k), pressed: true, repeat: false, modifiers: m });
    h.input_mut().events.push(Event::Key { key: k, physical_key: Some(k), pressed: false, repeat: false, modifiers: m });
    h.run_steps(2);
}

fn state(h: &H) -> (usize, Vec<usize>) {
    let d = h.state().session.active().unwrap();
    (d.wb.active_sheet(), d.grouped.clone())
}

#[test]
fn ctrl_shift_page_down_and_up_extend_and_shrink_the_group() {
    let mut h = harness();
    let cs = Modifiers::COMMAND | Modifiers::SHIFT;
    key(&mut h, Key::PageDown, cs);
    assert_eq!(state(&h), (1, vec![0, 1]));
    key(&mut h, Key::PageDown, cs);
    assert_eq!(state(&h), (2, vec![0, 1, 2]));
    key(&mut h, Key::PageUp, cs);
    assert_eq!(state(&h), (1, vec![0, 1]));
}

#[test]
fn ctrl_page_down_without_shift_still_switches_sheets_only() {
    let mut h = harness();
    key(&mut h, Key::PageDown, Modifiers::COMMAND);
    assert_eq!(state(&h), (1, vec![]));
    key(&mut h, Key::PageUp, Modifiers::COMMAND);
    assert_eq!(state(&h), (0, vec![]));
}
