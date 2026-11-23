//! A shape linked to a cell (`Shape::text_link`, the file's `xdr:sp textlink`) shows the cell's
//! displayed text, follows the cell through structural edits like a formula's reference, and
//! becomes static text when its text is typed.

use serde_json::json;

use super::s;
use crate::Session;

/// A text box on the active sheet linked to `link`; returns its id.
fn linked_box(s: &mut Session, link: &str) -> u32 {
    let id = s.execute("insert.textBox", json!({"at": "D4", "text": "stale"})).unwrap()["shape"].as_u64().unwrap() as u32;
    let wb = std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().wb);
    let si = wb.active_sheet();
    let shape = wb.sheet_mut(si).unwrap().shapes.iter_mut().find(|sh| sh.id == id).unwrap();
    shape.text_link = Some(link.to_string());
    id
}

fn shape(s: &Session, id: u32) -> gridcraft_model::Shape {
    s.doc().unwrap().wb.active().unwrap().shapes.iter().find(|sh| sh.id == id).unwrap().clone()
}

#[test]
fn a_linked_shape_shows_the_cells_formatted_text_and_follows_its_changes() {
    let mut s = s();
    let id = linked_box(&mut s, "$B$2");
    s.execute("cell.set", json!({"cell": "B2", "input": "1234.5"})).unwrap();
    assert_eq!(shape(&s, id).text, "1234.5");
    s.execute("home.numberFormat", json!({"range": "B2", "format": "#,##0.00"})).unwrap();
    assert_eq!(shape(&s, id).text, "1,234.50");
    s.execute("cell.set", json!({"cell": "A1", "input": "7"})).unwrap();
    s.execute("cell.set", json!({"cell": "B2", "input": "=A1*2"})).unwrap();
    s.execute("cell.set", json!({"cell": "A1", "input": "8"})).unwrap();
    assert_eq!(shape(&s, id).text, "16.00");
}

#[test]
fn structural_edits_move_the_link_and_a_deleted_cell_keeps_the_text() {
    let mut s = s();
    let id = linked_box(&mut s, "$B$2");
    s.execute("cell.set", json!({"cell": "B2", "input": "North"})).unwrap();
    s.execute("home.insertRows", json!({"rows": "1:1"})).unwrap();
    assert_eq!(shape(&s, id).text_link.as_deref(), Some("$B$3"));
    s.execute("home.deleteColumns", json!({"cols": "A:A"})).unwrap();
    assert_eq!(shape(&s, id).text_link.as_deref(), Some("$A$3"));
    assert_eq!(shape(&s, id).text, "North");
    s.execute("home.deleteRows", json!({"rows": "3:3"})).unwrap();
    let sh = shape(&s, id);
    assert!(sh.text_link.as_deref().is_some_and(|l| l.contains("#REF!")), "{:?}", sh.text_link);
    assert_eq!(sh.text, "North");
    s.execute("cell.set", json!({"cell": "A1", "input": "later"})).unwrap();
    assert_eq!(shape(&s, id).text, "North");
}

#[test]
fn renaming_the_linked_sheet_renames_the_link() {
    let mut s = s();
    s.execute("home.insertSheet", json!({"name": "Data"})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    let id = linked_box(&mut s, "Data!$A$1");
    let data = s.doc().unwrap().wb.sheet_index("Data").unwrap();
    s.execute("sheet.rename", json!({"sheet": data, "name": "Inputs"})).unwrap();
    assert_eq!(shape(&s, id).text_link.as_deref(), Some("Inputs!$A$1"));
}

#[test]
fn typing_text_replaces_the_link_even_with_the_same_text() {
    let mut s = s();
    let id = linked_box(&mut s, "$A$1");
    s.execute("cell.set", json!({"cell": "A1", "input": "42"})).unwrap();
    assert_eq!(shape(&s, id).text, "42");
    s.execute("shape.setText", json!({"id": id, "text": "42"})).unwrap();
    assert_eq!(shape(&s, id).text_link, None);
    s.execute("cell.set", json!({"cell": "A1", "input": "43"})).unwrap();
    assert_eq!(shape(&s, id).text, "42");
}
