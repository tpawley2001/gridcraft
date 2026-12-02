//! Function Arguments: each argument box has a collapse button, as in Excel; while collapsed, dragging on
//! the sheet fills that argument with the (relative) reference and the formula in the cell follows.

use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers, PointerButton, vec2};
use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::Session;
use gridcraft_engine::core::CellRef;
use gridcraft_ui_egui::{SheetApp, grid::Geo};
use serde_json::{Value as Json, json};

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn harness() -> Harness {
    let mut session = Session::new();
    session.new_workbook();
    session.execute("range.setValues", json!({"range": "A1", "values": [[1], [2], [3]]})).unwrap();
    session.execute("selection.set", json!({"cell": "D1"})).unwrap();
    let app = crate::common::app(session);
    crate::common::harness_with(crate::common::builder().with_os(OperatingSystem::Nix).with_size(vec2(1280.0, 800.0)), app, 4)
}

fn editor_text(h: &Harness) -> Option<String> {
    h.state().editor.as_ref().map(|e| e.text.clone())
}

fn input(h: &Harness, cell: &str) -> String {
    h.state().session.active().unwrap().wb.active().unwrap().input_text(CellRef::parse(cell).unwrap())
}

fn dialog_name(h: &Harness) -> Option<String> {
    h.state().dialog.as_ref().map(|d| d.name().to_string())
}

fn is_collapsed(h: &Harness) -> bool {
    h.state().dialog.as_ref().is_some_and(|d| d.collapsed().is_some())
}

fn arg(h: &Harness, i: usize) -> String {
    h.state().dialog.as_ref().and_then(|d| d.values.get("args").and_then(|a| a.get(i)).and_then(Json::as_str).map(str::to_string)).unwrap_or_default()
}

/// Opens Function Arguments for a new call of `name`, as Insert Function's OK does.
fn new_call(h: &mut Harness, name: &str) {
    h.state_mut().open_dialog("functionArguments", json!({"name": name}));
    h.run_steps(4);
    assert_eq!(dialog_name(h).as_deref(), Some("functionArguments"));
}

fn ok(h: &mut Harness) {
    h.get_by_role_and_label(egui::accesskit::Role::Button, "   OK   ").click();
    h.run_steps(3);
}

fn cell_pos(h: &Harness, cell: &str) -> egui::Pos2 {
    let app = h.state();
    let sheet = app.session.active().unwrap().wb.active().unwrap();
    let geo = Geo::new(sheet, app.grid.rect.unwrap(), app.view().scroll);
    geo.cell_rect(sheet, CellRef::parse(cell).unwrap()).center()
}

fn press(h: &mut Harness, pos: egui::Pos2, pressed: bool) {
    h.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
}

/// Presses on `from`, drags to `to` and releases, as selecting a range with the mouse.
fn drag(h: &mut Harness, from: &str, to: &str) {
    let (a, b) = (cell_pos(h, from), cell_pos(h, to));
    h.input_mut().events.push(Event::PointerMoved(a));
    press(h, a, true);
    h.run_steps(2);
    h.input_mut().events.push(Event::PointerMoved((a + b.to_vec2()) / 2.0));
    h.run_steps(2);
    h.input_mut().events.push(Event::PointerMoved(b));
    h.run_steps(2);
    press(h, b, false);
    h.run_steps(3);
}

fn click_at(h: &mut Harness, pos: egui::Pos2) {
    h.input_mut().events.push(Event::PointerMoved(pos));
    press(h, pos, true);
    press(h, pos, false);
    // The runtime takes one press per frame: the release arrives in the next frame.
    h.run_steps(4);
}

/// Clicks the collapse (or expand) button of the `n`th argument box.
fn click_button(h: &mut Harness, label: &str, n: usize) {
    let rect = h.get_all_by_label(label).nth(n).map(|b| b.rect()).unwrap();
    click_at(h, rect.center());
}

#[test]
fn every_argument_box_has_a_collapse_button() {
    let mut h = harness();
    new_call(&mut h, "ROUND");
    assert_eq!(h.get_all_by_label("Collapse dialog").count(), 2, "Number and Num_digits");
}

#[test]
fn collapsing_shows_one_box_and_expanding_restores_the_dialog() {
    let mut h = harness();
    new_call(&mut h, "ROUND");
    click_button(&mut h, "Collapse dialog", 0);
    assert!(is_collapsed(&h));
    assert_eq!(h.get_all_by_label("Expand dialog").count(), 1);
    assert_eq!(h.query_all_by_label("Collapse dialog").count(), 0, "only the picked box shows while collapsed");
    click_button(&mut h, "Expand dialog", 0);
    assert!(!is_collapsed(&h));
    assert_eq!(dialog_name(&h).as_deref(), Some("functionArguments"));
    assert_eq!(h.get_all_by_label("Collapse dialog").count(), 2);
}

#[test]
fn a_dragged_range_fills_the_argument_as_a_relative_reference() {
    let mut h = harness();
    new_call(&mut h, "SUM");
    click_button(&mut h, "Collapse dialog", 0);
    drag(&mut h, "A1", "A3");
    assert_eq!(arg(&h, 0), "A1:A3");
    assert_eq!(editor_text(&h).as_deref(), Some("=SUM(A1:A3)"));
    assert_eq!(input(&h, "D1"), "", "picking does not enter the draft");
}

#[test]
fn escape_while_collapsed_expands_and_keeps_the_dialog() {
    let mut h = harness();
    new_call(&mut h, "SUM");
    click_button(&mut h, "Collapse dialog", 0);
    assert!(is_collapsed(&h));
    h.key_press(Key::Escape);
    h.run_steps(3);
    assert_eq!(dialog_name(&h).as_deref(), Some("functionArguments"), "Escape expands instead of cancelling");
    assert!(!is_collapsed(&h));
}

#[test]
fn ok_after_a_pick_enters_the_formula_and_leaves_the_picked_cells_alone() {
    let mut h = harness();
    new_call(&mut h, "SUM");
    click_button(&mut h, "Collapse dialog", 0);
    drag(&mut h, "A1", "A3");
    click_button(&mut h, "Expand dialog", 0);
    assert!(!is_collapsed(&h));
    ok(&mut h);
    assert_eq!(dialog_name(&h), None);
    assert_eq!(input(&h, "D1"), "=SUM(A1:A3)");
    assert_eq!(input(&h, "A1"), "1");
    assert_eq!(input(&h, "A3"), "3");
}
