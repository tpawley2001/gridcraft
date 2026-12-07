//! `shape.setFill` / `shape.setOutline` (Shape Format > Shape Fill / Shape Outline): change a
//! selected shape's fill and outline colour, turn them off, set the outline weight; one undo step
//! each, carried into the saved .xlsx (`a:solidFill`, `a:noFill`, `a:ln w`, ECMA-376 Part 1 §20.1.2.2.24).

use std::io::Read;

use gridcraft_engine::Session;
use gridcraft_engine::model::{Color, Shape};
use serde_json::{Value as Json, json};

fn book_with(kind: &str) -> (Session, u64) {
    let mut s = Session::new();
    s.new_workbook();
    let r = s.execute("insert.shape", json!({"kind": kind})).unwrap();
    let id = r["shape"].as_u64().expect("insert.shape returns the shape id");
    (s, id)
}

fn shape(s: &Session, id: u64) -> Shape {
    s.doc().unwrap().wb.active().unwrap().shapes.iter().find(|sh| u64::from(sh.id) == id).cloned().expect("shape")
}

fn drawing_xml(s: &Session) -> String {
    let bytes = gridcraft_engine::io::save_bytes(&s.doc().unwrap().wb, "shape.xlsx").unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    zip.by_name("xl/drawings/drawing1.xml").unwrap().read_to_string(&mut xml).unwrap();
    xml
}

/// The shape's `xdr:spPr` element (fill and outline live there, not in the style or text).
fn sp_pr(xml: &str) -> String {
    let start = xml.find("<xdr:spPr").expect("spPr");
    let end = start + xml[start..].find("</xdr:spPr>").expect("spPr end");
    xml[start..end].to_string()
}

#[test]
fn fill_takes_rgb_and_theme_colours() {
    let (mut s, id) = book_with("rectangle");
    s.execute("shape.setFill", json!({"id": id, "color": "#FF0000"})).unwrap();
    let sh = shape(&s, id);
    assert_eq!(sh.fill, Color::Rgb(0xFF0000));
    assert!(!sh.format.no_fill);
    s.execute("shape.setFill", json!({"id": id, "color": {"theme": 5, "tint": 0}})).unwrap();
    assert_eq!(shape(&s, id).fill, Color::Theme(5, 0));
}

#[test]
fn no_fill_keeps_the_colour_and_a_colour_turns_fill_back_on() {
    let (mut s, id) = book_with("rectangle");
    s.execute("shape.setFill", json!({"id": id, "color": "#00FF00"})).unwrap();
    s.execute("shape.setFill", json!({"id": id, "color": "none"})).unwrap();
    let sh = shape(&s, id);
    assert!(sh.format.no_fill);
    assert_eq!(sh.fill, Color::Rgb(0x00FF00), "No Fill does not forget the colour");
    s.execute("shape.setFill", json!({"id": id, "color": "#0000FF"})).unwrap();
    let sh = shape(&s, id);
    assert!(!sh.format.no_fill);
    assert_eq!(sh.fill, Color::Rgb(0x0000FF));
}

#[test]
fn outline_colour_none_and_weight() {
    let (mut s, id) = book_with("oval");
    s.execute("shape.setOutline", json!({"id": id, "color": "#00FF00"})).unwrap();
    assert_eq!(shape(&s, id).line, Color::Rgb(0x00FF00));
    s.execute("shape.setOutline", json!({"id": id, "color": "none"})).unwrap();
    let sh = shape(&s, id);
    assert!(sh.format.no_line);
    assert_eq!(sh.line, Color::Rgb(0x00FF00));
    // A weight turns the outline back on and keeps its colour: 3 pt = 3 * 12700 EMU.
    s.execute("shape.setOutline", json!({"id": id, "weight": 3})).unwrap();
    let sh = shape(&s, id);
    assert!(!sh.format.no_line);
    assert_eq!(sh.format.line_width_emu, Some(38100));
    assert_eq!(sh.line, Color::Rgb(0x00FF00));
    s.execute("shape.setOutline", json!({"id": id, "weight": 0.25})).unwrap();
    assert_eq!(shape(&s, id).format.line_width_emu, Some(3175));
}

#[test]
fn each_change_is_one_undo_step() {
    let (mut s, id) = book_with("rectangle");
    let before = shape(&s, id);
    s.execute("shape.setFill", json!({"id": id, "color": "#123456"})).unwrap();
    s.execute("shape.setOutline", json!({"id": id, "color": "none"})).unwrap();
    s.execute("edit.undo", json!({})).unwrap();
    let sh = shape(&s, id);
    assert_eq!(sh.fill, Color::Rgb(0x123456), "first undo takes back only the outline");
    assert_eq!(sh.format.no_line, before.format.no_line);
    s.execute("edit.undo", json!({})).unwrap();
    let sh = shape(&s, id);
    assert_eq!(sh.fill, before.fill);
    assert_eq!(sh.format.no_fill, before.format.no_fill);
}

#[test]
fn bad_input_is_refused_and_changes_nothing() {
    let (mut s, id) = book_with("rectangle");
    let before = shape(&s, id);
    let bad: [(&str, Json); 8] = [
        ("shape.setFill", json!({"id": id})),
        ("shape.setFill", json!({"id": id, "color": "red-ish"})),
        ("shape.setFill", json!({"id": 99999, "color": "#FF0000"})),
        ("shape.setFill", json!({"color": "#FF0000"})),
        ("shape.setOutline", json!({"id": id})),
        ("shape.setOutline", json!({"id": id, "weight": 0})),
        ("shape.setOutline", json!({"id": id, "weight": 1585})),
        ("shape.setOutline", json!({"id": id, "weight": "thick"})),
    ];
    for (cmd, p) in bad {
        assert!(s.execute(cmd, p.clone()).is_err(), "{cmd} {p} must be refused");
    }
    assert_eq!(shape(&s, id), before);
}

#[test]
fn a_line_has_no_fill_but_takes_an_outline() {
    let (mut s, id) = book_with("line");
    assert!(s.execute("shape.setFill", json!({"id": id, "color": "#FF0000"})).is_err());
    s.execute("shape.setOutline", json!({"id": id, "color": "#FF0000", "weight": 2})).unwrap();
    let sh = shape(&s, id);
    assert_eq!(sh.line, Color::Rgb(0xFF0000));
    assert_eq!(sh.format.line_width_emu, Some(25400));
}

#[test]
fn text_boxes_take_fill_and_outline_too() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("insert.textBox", json!({"text": "hi"})).unwrap();
    let id = u64::from(s.doc().unwrap().wb.active().unwrap().shapes[0].id);
    s.execute("shape.setFill", json!({"id": id, "color": "#FFFF00"})).unwrap();
    s.execute("shape.setOutline", json!({"id": id, "color": "none"})).unwrap();
    let sh = shape(&s, id);
    assert_eq!(sh.fill, Color::Rgb(0xFFFF00));
    assert!(sh.format.no_line);
}

#[test]
fn a_protected_sheet_refuses_the_change() {
    let (mut s, id) = book_with("rectangle");
    s.execute("review.protectSheet", json!({})).unwrap();
    assert!(s.execute("shape.setFill", json!({"id": id, "color": "#FF0000"})).is_err());
    assert!(s.execute("shape.setOutline", json!({"id": id, "color": "none"})).is_err());
}

#[test]
fn the_saved_file_carries_fill_and_outline() {
    let (mut s, id) = book_with("rectangle");
    s.execute("shape.setFill", json!({"id": id, "color": "#FF0000"})).unwrap();
    s.execute("shape.setOutline", json!({"id": id, "color": "#00FF00", "weight": 3})).unwrap();
    let sp = sp_pr(&drawing_xml(&s));
    assert!(sp.contains(r#"<a:solidFill><a:srgbClr val="FF0000"/></a:solidFill>"#), "{sp}");
    assert!(sp.contains(r#"<a:ln w="38100""#), "{sp}");
    assert!(sp.contains(r#"<a:srgbClr val="00FF00"/>"#), "{sp}");

    s.execute("shape.setFill", json!({"id": id, "color": "none"})).unwrap();
    s.execute("shape.setOutline", json!({"id": id, "color": "none"})).unwrap();
    let sp = sp_pr(&drawing_xml(&s));
    assert!(sp.contains("<a:noFill/>"), "{sp}");
    assert!(!sp.contains(r#"<a:srgbClr val="FF0000"/>"#), "no fill colour once filled off: {sp}");
    let ln = &sp[sp.find("<a:ln").expect("a:ln")..];
    assert!(ln.starts_with("<a:ln") && ln.contains("<a:noFill/>"), "outline off: {sp}");
}
