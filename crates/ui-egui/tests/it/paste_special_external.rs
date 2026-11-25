//! Paste Special with nothing copied in the app pastes the text another program copied, as
//! Excel's Text paste format does; the app's own copy still wins when there is one.

use std::cell::RefCell;
use std::rc::Rc;

use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_ui_egui::{Services, SheetApp};
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

/// A workbook with `A1:A2` = 2, 3, the selection on D4, and a host clipboard holding `text`.
fn harness(text: &str, copy_in_app: bool) -> (Harness, Rc<RefCell<String>>) {
    let clipboard = Rc::new(RefCell::new(text.to_string()));
    let read = clipboard.clone();
    let services = Services { paste_text: Some(Box::new(move || Some(read.borrow().clone()))), ..Default::default() };
    let mut session = Session::new();
    session.new_workbook();
    session.execute("range.setValues", json!({"range": "A1", "values": [[2], [3]]})).unwrap();
    if copy_in_app {
        session.execute("edit.copy", json!({"range": "A1:A2"})).unwrap();
    }
    session.execute("selection.set", json!({"cell": "D4"})).unwrap();
    let mut h = crate::common::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        crate::common::prepare(SheetApp::new(session, services)),
    );
    h.run_steps(4);
    h.state_mut().open_dialog("pasteSpecial", json!({}));
    h.run_steps(4);
    (h, clipboard)
}

fn value_at(h: &Harness, a1: &str) -> Value {
    let at = CellRef::parse(a1).unwrap();
    h.state().session.active().and_then(|d| d.wb.active().map(|s| s.value(at))).unwrap_or(Value::Empty)
}

fn ok(h: &mut Harness) {
    h.get_by_label_contains("OK").click();
    h.run_steps(4);
}

#[test]
fn ok_with_nothing_copied_in_the_app_pastes_the_text_another_program_copied() {
    let (mut h, _) = harness("x\t1\r\ny\t2\r\n", false);
    ok(&mut h);
    assert!(h.state().dialog.is_none(), "the dialog closes after the paste");
    assert!(h.state().message.is_none(), "no 'clipboard is empty' alert: {:?}", h.state().message);
    assert_eq!(value_at(&h, "D4"), Value::from("x"));
    assert_eq!(value_at(&h, "E4"), Value::number(1.0), "numbers are read as typing them would");
    assert_eq!(value_at(&h, "D5"), Value::from("y"));
    assert_eq!(value_at(&h, "E5"), Value::number(2.0));
}

#[test]
fn the_apps_own_copy_still_wins_over_older_text_from_another_program() {
    let (mut h, _) = harness("stale text from another program", true);
    ok(&mut h);
    assert!(h.state().dialog.is_none());
    assert_eq!(value_at(&h, "D4"), Value::number(2.0), "the copied A1:A2 is pasted");
    assert_eq!(value_at(&h, "D5"), Value::number(3.0));
}
