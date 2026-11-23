//! File > Print: Ctrl+F2 opens the print preview; Show Margins draws the margins as guides, and
//! dragging one (or moving a focused one with the arrow keys) sets that margin in one undo step.

use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, PointerButton, Pos2};
use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn harness() -> Harness {
    let mut s = Session::new();
    s.new_workbook();
    s.run("range.setValues", json!({"range": "A1", "values": [[1, 2], [3, 4]]})).unwrap();
    crate::support::stepped_harness(s)
}

fn margin(h: &Harness, i: usize) -> f32 {
    h.state().session.active().unwrap().wb.active().unwrap().print.margins[i]
}

fn guide(h: &Harness, label: &str) -> egui::Rect {
    h.get_by(|n| n.role() == Role::Slider && n.label().is_some_and(|l| l.starts_with(label))).rect()
}

fn open_with_margins(h: &mut Harness) {
    h.input_mut().events.push(Event::Key { key: Key::F2, physical_key: Some(Key::F2), pressed: true, repeat: false, modifiers: Modifiers::COMMAND });
    h.run_steps(3);
    assert_eq!(h.state().backstage.as_ref().map(|b| b.page.id()), Some("print"), "Ctrl+F2 opens File > Print");
    assert!(h.query_all_by(|n| n.role() == Role::Slider).next().is_none(), "no guides until Show Margins is on");
    h.get_by_label("Show Margins").click();
    h.run_steps(3);
    h.check_accessibility();
}

#[test]
fn show_margins_draws_six_guides_and_a_drag_sets_one_margin() {
    let mut h = harness();
    open_with_margins(&mut h);
    assert_eq!(h.query_all_by(|n| n.role() == Role::Slider).count(), 6, "left, right, top, bottom, header, footer");
    let before = (0..6).map(|i| margin(&h, i)).collect::<Vec<_>>();
    let undo_before = h.state().session.active().unwrap().undo.len();
    let r = guide(&h, "Left Margin");
    let from = r.center();
    let to = from + egui::vec2(25.0, 0.0);
    let press = |pos: Pos2, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    h.input_mut().events.extend([Event::PointerMoved(from), press(from, true)]);
    h.step();
    for i in 1..=5 {
        h.input_mut().events.push(Event::PointerMoved(from + (to - from) * (i as f32 / 5.0)));
        h.step();
    }
    assert_eq!(margin(&h, 0), before[0], "the margin changes only when the drag ends");
    h.input_mut().events.push(press(to, false));
    h.run_steps(3);
    assert!(margin(&h, 0) > before[0], "dragging the left guide right widens the left margin");
    for (i, was) in before.iter().enumerate().skip(1) {
        assert_eq!(margin(&h, i), *was, "only the dragged margin changes");
    }
    assert_eq!(h.state().session.active().unwrap().undo.len(), undo_before + 1, "one undo step");
    assert!(guide(&h, "Left Margin").center().x > from.x, "the guide follows the new margin");
}

#[test]
fn a_focused_guide_moves_with_the_arrow_keys() {
    let mut h = harness();
    open_with_margins(&mut h);
    let before = margin(&h, 5);
    h.get_by(|n| n.role() == Role::Slider && n.label().is_some_and(|l| l.starts_with("Footer Margin"))).focus();
    h.run_steps(2);
    h.key_press(Key::ArrowUp);
    h.run_steps(3);
    assert!(margin(&h, 5) > before, "moving the footer guide up enlarges the footer margin");
}
