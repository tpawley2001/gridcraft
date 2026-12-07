//! Shape Format contextual tab: it exists only while a shape is selected (as Excel shows it), not
//! for a selected picture or a cell, and the ribbon falls back to Home when the shape is
//! deselected, as Picture Format and Table Design do.

use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

const TAB: &str = "Shape Format";

fn session_with(kind: &str) -> (Session, u32) {
    let mut session = Session::new();
    session.new_workbook();
    let r = session.execute("insert.shape", json!({"kind": kind})).unwrap();
    (session, r["shape"].as_u64().unwrap() as u32)
}

fn on_tab_with_selection(session: Session, id: Option<u32>) -> Harness {
    let mut h = crate::support::harness(session, 4);
    h.state_mut().select_object_id(id);
    h.state_mut().ui.ribbon_tab = TAB.into();
    h.run_steps(2);
    h
}

#[test]
fn a_selected_shape_keeps_the_shape_format_tab() {
    for kind in ["rectangle", "oval", "line", "textBox"] {
        let (session, id) = session_with(kind);
        let h = on_tab_with_selection(session, Some(id));
        assert_eq!(h.state().ui.ribbon_tab, TAB, "{kind}: the tab exists while the shape is selected");
    }
}

#[test]
fn no_selected_shape_means_no_shape_format_tab() {
    let (session, _) = session_with("rectangle");
    let h = on_tab_with_selection(session, None);
    assert_eq!(h.state().ui.ribbon_tab, "Home");
}

#[test]
fn deselecting_the_shape_returns_to_home() {
    let (session, id) = session_with("rectangle");
    let mut h = on_tab_with_selection(session, Some(id));
    assert_eq!(h.state().ui.ribbon_tab, TAB);
    h.state_mut().select_object_id(None);
    h.run_steps(2);
    assert_eq!(h.state().ui.ribbon_tab, "Home");
}

#[test]
fn deleting_the_shape_returns_to_home() {
    let (session, id) = session_with("rectangle");
    let mut h = on_tab_with_selection(session, Some(id));
    h.state_mut().session.execute("object.delete", json!({"kind": "shape", "id": id})).unwrap();
    h.run_steps(2);
    assert_eq!(h.state().ui.ribbon_tab, "Home");
}

#[test]
fn a_selected_picture_is_not_a_shape() {
    let mut session = Session::new();
    session.new_workbook();
    let png = {
        let img = image::RgbaImage::from_pixel(20, 10, image::Rgba([0, 128, 0, 255]));
        let mut bytes = std::io::Cursor::new(Vec::new());
        img.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
        bytes.into_inner()
    };
    let r = session.execute("insert.picture", json!({"base64": gridcraft_engine::io::base64_encode(&png), "at": "B2"})).unwrap();
    let id = r["image"].as_u64().expect("insert.picture returns the image id") as u32;
    let h = on_tab_with_selection(session, Some(id));
    assert_eq!(h.state().ui.ribbon_tab, "Home", "a picture gets Picture Format, not Shape Format");
}
