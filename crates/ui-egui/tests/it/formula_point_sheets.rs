//! Point mode across sheets from the keyboard: Ctrl+Page Down / Ctrl+Page Up show the next / previous sheet without
//! ending the edit, and the arrows then point from the selected cell of the sheet shown, writing a sheet-qualified
//! reference, as Excel does. Driven through real egui key events.

use egui::{Event, Key, Modifiers, vec2};
use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

/// Sheet1 (F8 selected) and Sheet2 (C5 selected), Sheet1 shown, `start` typed into F8.
fn harness(start: &str) -> egui_kittest::Harness<'static, SheetApp> {
    let mut session = Session::new();
    session.new_workbook();
    session.execute("home.insertSheet", json!({})).unwrap();
    session.execute("selection.set", json!({"range": "C5"})).unwrap();
    session.execute("sheet.activate", json!({"sheet": 0})).unwrap();
    session.execute("selection.set", json!({"range": "F8"})).unwrap();
    let mut h = crate::common::builder().with_step_dt(1.0 / 60.0).with_size(vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        crate::common::app(session),
    );
    h.run_steps(4);
    h.state_mut().begin_edit(Some(start.into()), false);
    h.run_steps(2);
    h
}

fn press(h: &mut egui_kittest::Harness<'_, SheetApp>, key: Key, modifiers: Modifiers) {
    h.input_mut().events.push(Event::ModifiersChanged(modifiers));
    h.step();
    for pressed in [true, false] {
        h.input_mut().events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
        h.step();
    }
    h.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    h.run_steps(2);
}

fn ctrl(h: &mut egui_kittest::Harness<'_, SheetApp>, key: Key) {
    press(h, key, Modifiers::COMMAND);
}

fn text(h: &egui_kittest::Harness<'_, SheetApp>) -> String {
    h.state().editor.as_ref().map(|e| e.text.clone()).unwrap_or_else(|| "<no editor>".into())
}

fn shown(h: &egui_kittest::Harness<'_, SheetApp>) -> usize {
    h.state().session.active().unwrap().wb.active_sheet()
}

#[test]
fn ctrl_page_down_shows_the_next_sheet_and_keeps_the_edit() {
    let mut h = harness("=SUM(");
    ctrl(&mut h, Key::PageDown);
    assert_eq!(shown(&h), 1, "Sheet2 is shown");
    assert_eq!(text(&h), "=SUM(", "the edit stays open, nothing committed");
    let wb = &h.state().session.active().unwrap().wb;
    assert!(wb.sheet(0).unwrap().cell(CellRef::parse("F8").unwrap()).is_none(), "F8 is not written yet");
}

#[test]
fn an_arrow_after_ctrl_page_down_points_from_that_sheets_selection() {
    let mut h = harness("=SUM(");
    ctrl(&mut h, Key::PageDown);
    press(&mut h, Key::ArrowDown, Modifiers::NONE);
    assert_eq!(text(&h), "=SUM(Sheet2!C6");
    press(&mut h, Key::ArrowRight, Modifiers::NONE);
    assert_eq!(text(&h), "=SUM(Sheet2!D6", "later arrows continue from the pointed cell");
}

#[test]
fn an_arrow_after_a_tab_switch_points_from_that_sheets_selection() {
    // What a click on Sheet2's tab does in point mode (tabs.rs activate_sheet).
    let mut h = harness("=1+");
    h.state_mut().session.execute("sheet.activate", json!({"sheet": 1})).unwrap();
    h.run_steps(2);
    press(&mut h, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(text(&h), "=1+Sheet2!C4");
}

#[test]
fn ctrl_page_up_returns_and_enter_commits_on_the_first_sheet() {
    let mut h = harness("=SUM(");
    ctrl(&mut h, Key::PageDown);
    press(&mut h, Key::ArrowDown, Modifiers::NONE);
    ctrl(&mut h, Key::PageUp);
    assert_eq!(shown(&h), 0, "Sheet1 is shown again");
    assert_eq!(text(&h), "=SUM(Sheet2!C6", "the edit is still open");
    press(&mut h, Key::Enter, Modifiers::NONE);
    let wb = &h.state().session.active().unwrap().wb;
    assert_eq!(wb.active_sheet(), 0);
    let f8 = wb.sheet(0).unwrap().cell(CellRef::parse("F8").unwrap()).expect("F8 written on Sheet1");
    let formula = f8.formula.as_ref().map(|f| f.text.clone()).unwrap_or_default();
    assert!(formula.contains("Sheet2!C6"), "F8 holds the pointed reference: {formula}");
    assert!(wb.sheet(1).unwrap().cell(CellRef::parse("F8").unwrap()).is_none(), "Sheet2 is untouched");
}

#[test]
fn ctrl_page_down_on_the_last_sheet_keeps_the_edit_where_it_is() {
    let mut h = harness("=SUM(");
    ctrl(&mut h, Key::PageDown);
    ctrl(&mut h, Key::PageDown);
    assert_eq!(shown(&h), 1, "no wrap past the last sheet");
    assert_eq!(text(&h), "=SUM(");
}

#[test]
fn hidden_sheets_are_skipped() {
    let mut h = harness("=SUM(");
    {
        let s = &mut h.state_mut().session;
        // A new sheet goes right after Sheet1 (index 1, pushing Sheet2 to index 2), then is hidden.
        s.execute("home.insertSheet", json!({})).unwrap();
        s.execute("sheet.hide", json!({"sheet": 1})).unwrap();
        s.execute("sheet.activate", json!({"sheet": 0})).unwrap();
    }
    h.run_steps(2);
    ctrl(&mut h, Key::PageDown);
    assert_eq!(shown(&h), 2, "the hidden sheet at index 1 is skipped");
    assert_eq!(text(&h), "=SUM(");
}
