//! Function Arguments collapsed to one argument box shows only that box, and its expand button
//! brings the whole dialog back.

use egui::os::OperatingSystem;
use egui::{Event, Modifiers, PointerButton, vec2};
use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn harness() -> Harness {
    let mut session = Session::new();
    session.new_workbook();
    session.execute("selection.set", json!({"cell": "D1"})).unwrap();
    let app = crate::common::app(session);
    crate::common::harness_with(crate::common::builder().with_os(OperatingSystem::Nix).with_size(vec2(1280.0, 800.0)), app, 4)
}

fn click(h: &mut Harness, label: &str, n: usize) {
    let pos = h.query_all_by_label(label).nth(n).map(|b| b.rect().center()).unwrap();
    h.input_mut().events.push(Event::PointerMoved(pos));
    h.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(4);
}

fn collapsed(h: &Harness) -> bool {
    h.state().dialog.as_ref().is_some_and(|d| d.name() == "functionArguments" && d.collapsed().is_some())
}

#[test]
fn the_collapsed_dialog_shows_only_the_box_being_picked_into() {
    let mut h = harness();
    h.state_mut().open_dialog("functionArguments", json!({"name": "ROUND"}));
    h.run_steps(4);
    let boxes = h.query_all_by_label("Collapse dialog").count();
    assert!(boxes > 1, "one collapse button per argument");
    click(&mut h, "Collapse dialog", 1);
    assert!(collapsed(&h));
    assert_eq!(h.query_all_by_label("Expand dialog").count(), 1);
    assert_eq!(h.query_all_by_label("Collapse dialog").count(), 0);
    click(&mut h, "Expand dialog", 0);
    assert!(!collapsed(&h));
    assert_eq!(h.query_all_by_label("Collapse dialog").count(), boxes);
}
