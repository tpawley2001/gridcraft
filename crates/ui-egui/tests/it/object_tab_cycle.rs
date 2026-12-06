//! Tab / Shift+Tab with a floating object selected select the next / previous object in stacking
//! order (the `arrange.selectionPane` order, bottom first), wrapping, and Ctrl+Alt+5 selects the
//! first one, as in Excel ("Ctrl+Alt+5, then Tab repeatedly: cycle through floating shapes").
//! The active cell never moves while an object takes the key.

use egui::{Event, Key, Modifiers, vec2};
use gridcraft_engine::Session;
use gridcraft_engine::model::{ObjKind, ObjRef};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn id(v: &serde_json::Value, key: &str) -> u32 {
    v[key].as_u64().unwrap() as u32
}

fn harness(s: Session) -> Harness {
    let mut h = egui_kittest::Harness::builder()
        .with_context_setup(gridcraft_ui_egui::framework::install_headless)
        .with_size(vec2(1400.0, 900.0))
        .with_step_dt(1.0 / 60.0)
        .with_os(egui::os::OperatingSystem::Windows)
        .build_ui_state(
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

/// A sheet with three shapes (a rectangle, a text box, an oval) and the active cell on B2.
fn three_shapes() -> Harness {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [[1, 2], [3, 4]]})).unwrap();
    s.execute("insert.shape", json!({"kind": "rectangle", "at": "D4", "width": 100, "height": 60})).unwrap();
    s.execute("insert.textBox", json!({"at": "H4", "width": 120, "height": 50, "text": "Note"})).unwrap();
    s.execute("insert.shape", json!({"kind": "ellipse", "at": "D12", "width": 80, "height": 80})).unwrap();
    s.execute("selection.set", json!({"cell": "B2"})).unwrap();
    harness(s)
}

/// The objects in `arrange.selectionPane` order (bottom of the stack first).
fn stacking(h: &mut Harness) -> Vec<ObjRef> {
    let list = h.state_mut().session.run("arrange.selectionPane", json!({})).unwrap();
    list.as_array().unwrap().iter().map(|it| ObjRef::new(ObjKind::parse(it["kind"].as_str().unwrap()).unwrap(), id(it, "id"))).collect()
}

fn press(h: &mut Harness, key: Key, modifiers: Modifiers) {
    h.input_mut().events.push(Event::ModifiersChanged(modifiers));
    h.input_mut().events.push(Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers });
    h.input_mut().events.push(Event::Key { key, physical_key: Some(key), pressed: false, repeat: false, modifiers });
    h.step();
    h.input_mut().events.push(Event::ModifiersChanged(Modifiers::NONE));
    h.run_steps(2);
}

fn active_cell(h: &Harness) -> String {
    h.state().session.active().unwrap().selection.active.a1()
}

const CTRL_ALT: Modifiers = Modifiers { alt: true, ctrl: true, shift: false, mac_cmd: false, command: true };

#[test]
fn tab_selects_the_next_object_in_stacking_order_and_wraps() {
    let mut h = three_shapes();
    let order = stacking(&mut h);
    assert_eq!(order.len(), 3);
    h.state_mut().selected_object = Some(order[0]);
    h.run_steps(2);
    press(&mut h, Key::Tab, Modifiers::NONE);
    assert_eq!(h.state().selected_object, Some(order[1]));
    press(&mut h, Key::Tab, Modifiers::NONE);
    assert_eq!(h.state().selected_object, Some(order[2]));
    press(&mut h, Key::Tab, Modifiers::NONE);
    assert_eq!(h.state().selected_object, Some(order[0]), "Tab on the top object wraps to the bottom one");
    assert_eq!(active_cell(&h), "B2", "the active cell does not move while an object takes Tab");
}

#[test]
fn shift_tab_selects_the_previous_object_and_wraps() {
    let mut h = three_shapes();
    let order = stacking(&mut h);
    h.state_mut().selected_object = Some(order[1]);
    h.run_steps(2);
    press(&mut h, Key::Tab, Modifiers::SHIFT);
    assert_eq!(h.state().selected_object, Some(order[0]));
    press(&mut h, Key::Tab, Modifiers::SHIFT);
    assert_eq!(h.state().selected_object, Some(order[2]), "Shift+Tab on the bottom object wraps to the top one");
    assert_eq!(active_cell(&h), "B2");
}

#[test]
fn tab_with_a_single_object_keeps_it_selected() {
    let mut s = Session::new();
    s.new_workbook();
    let shape = id(&s.execute("insert.shape", json!({"kind": "rectangle", "at": "D4", "width": 100, "height": 60})).unwrap(), "shape");
    s.execute("selection.set", json!({"cell": "B2"})).unwrap();
    let mut h = harness(s);
    let obj = ObjRef::new(ObjKind::Shape, shape);
    h.state_mut().selected_object = Some(obj);
    h.run_steps(2);
    press(&mut h, Key::Tab, Modifiers::NONE);
    assert_eq!(h.state().selected_object, Some(obj));
    press(&mut h, Key::Tab, Modifiers::SHIFT);
    assert_eq!(h.state().selected_object, Some(obj));
    assert_eq!(active_cell(&h), "B2");
}

#[test]
fn ctrl_alt_5_selects_the_first_object() {
    let mut h = three_shapes();
    let order = stacking(&mut h);
    assert_eq!(h.state().selected_object, None);
    press(&mut h, Key::Num5, CTRL_ALT);
    assert_eq!(h.state().selected_object, Some(order[0]), "Ctrl+Alt+5 selects the bottom object");
    assert_eq!(active_cell(&h), "B2");
    press(&mut h, Key::Tab, Modifiers::NONE);
    assert_eq!(h.state().selected_object, Some(order[1]), "then Tab cycles on");
}

#[test]
fn ctrl_alt_5_on_a_sheet_without_objects_does_nothing() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "B2", "input": "x"})).unwrap();
    s.execute("selection.set", json!({"cell": "B2"})).unwrap();
    let mut h = harness(s);
    press(&mut h, Key::Num5, CTRL_ALT);
    assert_eq!(h.state().selected_object, None);
    assert_eq!(active_cell(&h), "B2");
    let sh = h.state().session.doc().unwrap().wb.active().unwrap().value(gridcraft_engine::core::CellRef::parse("B2").unwrap());
    assert_eq!(sh, gridcraft_engine::core::Value::Text("x".into()), "no strikethrough toggle or edit started");
}

/// Guard: with no object selected, Tab still moves the active cell as before.
#[test]
fn tab_without_an_object_still_moves_the_cell() {
    let mut h = three_shapes();
    press(&mut h, Key::Tab, Modifiers::NONE);
    assert_eq!(h.state().selected_object, None);
    assert_eq!(active_cell(&h), "C2");
    press(&mut h, Key::Tab, Modifiers::SHIFT);
    assert_eq!(active_cell(&h), "B2");
}

/// Guard: Ctrl+5 and Ctrl+Shift+5 (no Alt) are not taken as Ctrl+Alt+5.
#[test]
fn ctrl_5_without_alt_selects_no_object() {
    let mut h = three_shapes();
    press(&mut h, Key::Num5, Modifiers::COMMAND | Modifiers::CTRL);
    assert_eq!(h.state().selected_object, None);
    press(&mut h, Key::Num5, Modifiers::COMMAND | Modifiers::CTRL | Modifiers::SHIFT);
    assert_eq!(h.state().selected_object, None);
    assert_eq!(active_cell(&h), "B2");
}
