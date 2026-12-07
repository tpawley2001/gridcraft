//! Several floating objects selected at once (Ctrl+click / Shift+click in Excel): the selection
//! list, toggling an object in and out, plain selection dropping the others, and Delete removing
//! them all in one undo step.

use gridcraft_engine::Session;
use gridcraft_engine::model::{ObjKind, ObjRef};
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn three_shapes() -> (Harness, [ObjRef; 3]) {
    let mut session = Session::new();
    session.new_workbook();
    let mut ids = Vec::new();
    for kind in ["rectangle", "oval", "textBox"] {
        let r = session.execute("insert.shape", json!({"kind": kind})).unwrap();
        ids.push(ObjRef::new(ObjKind::Shape, r["shape"].as_u64().unwrap() as u32));
    }
    let mut h = crate::support::harness(session, 4);
    h.state_mut().select_object_id(None);
    h.run_steps(2);
    (h, [ids[0], ids[1], ids[2]])
}

fn shape_count(h: &Harness) -> usize {
    h.state().session.doc().unwrap().wb.active().unwrap().shapes.len()
}

#[test]
fn toggling_adds_objects_with_the_newest_as_primary() {
    let (mut h, [a, b, c]) = three_shapes();
    assert!(h.state().selected_objects().is_empty());
    h.state_mut().toggle_object_selection(a);
    assert_eq!(h.state().selected_objects(), vec![a]);
    h.state_mut().toggle_object_selection(b);
    assert_eq!(h.state().selected_objects(), vec![b, a]);
    assert_eq!(h.state().selected_object, Some(b));
    h.state_mut().toggle_object_selection(c);
    assert_eq!(h.state().selected_objects(), vec![c, b, a]);
    h.run_steps(2);
    assert_eq!(h.state().selected_objects(), vec![c, b, a], "the selection survives a frame");
}

#[test]
fn toggling_a_selected_object_takes_it_out() {
    let (mut h, [a, b, c]) = three_shapes();
    for o in [a, b, c] {
        h.state_mut().toggle_object_selection(o);
    }
    h.state_mut().toggle_object_selection(b);
    assert_eq!(h.state().selected_objects(), vec![c, a]);
    h.state_mut().toggle_object_selection(c);
    assert_eq!(h.state().selected_objects(), vec![a], "the next object becomes the primary");
    assert_eq!(h.state().selected_object, Some(a));
    h.state_mut().toggle_object_selection(a);
    assert!(h.state().selected_objects().is_empty());
    assert_eq!(h.state().selected_object, None);
}

#[test]
fn a_plain_selection_drops_the_other_objects() {
    let (mut h, [a, b, c]) = three_shapes();
    for o in [a, b] {
        h.state_mut().toggle_object_selection(o);
    }
    h.state_mut().select_object_id(Some(c.id));
    h.run_steps(2);
    assert_eq!(h.state().selected_objects(), vec![c]);
    for o in [a, b] {
        h.state_mut().toggle_object_selection(o);
    }
    // Code that assigns the primary directly (about 50 places do) must not leave stale extras.
    h.state_mut().selected_object = Some(c);
    h.run_steps(2);
    assert_eq!(h.state().selected_objects(), vec![c]);
    h.state_mut().selected_object = None;
    h.run_steps(2);
    assert!(h.state().selected_objects().is_empty());
}

#[test]
fn delete_removes_every_selected_object_in_one_undo_step() {
    let (mut h, [a, b, c]) = three_shapes();
    for o in [a, c] {
        h.state_mut().toggle_object_selection(o);
    }
    assert!(h.state_mut().delete_selected_object());
    h.run_steps(2);
    assert_eq!(shape_count(&h), 1);
    assert!(h.state().session.doc().unwrap().wb.active().unwrap().has_object(b), "the unselected shape stays");
    assert!(h.state().selected_objects().is_empty());
    h.state_mut().run("edit.undo", json!({})).unwrap();
    h.run_steps(2);
    assert_eq!(shape_count(&h), 3, "one undo brings both back");
}
