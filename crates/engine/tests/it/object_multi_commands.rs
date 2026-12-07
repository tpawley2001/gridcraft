//! `object.delete {objects}` and `arrange.align {objects}`: several floating objects in one edit
//! (Excel: Delete and Shape Format > Align act on every selected object, one undo step).

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn book_with_shapes(cells: &[&str]) -> (Session, Vec<u32>) {
    let mut s = Session::new();
    s.new_workbook();
    let mut ids = Vec::new();
    for at in cells {
        let r = s.execute("insert.shape", json!({"kind": "rectangle"})).unwrap();
        let id = r["shape"].as_u64().expect("insert.shape returns the shape id") as u32;
        s.execute("object.move", json!({"kind": "shape", "id": id, "at": at})).unwrap();
        ids.push(id);
    }
    (s, ids)
}

fn objects(ids: &[u32]) -> Json {
    Json::Array(ids.iter().map(|id| json!({"kind": "shape", "id": id})).collect())
}

fn shape_ids(s: &Session) -> Vec<u32> {
    s.doc().unwrap().wb.active().unwrap().shapes.iter().map(|sh| sh.id).collect()
}

/// Left and top edge of a shape in sheet points.
fn left_top(s: &Session, id: u32) -> (f64, f64) {
    let sheet = s.doc().unwrap().wb.active().unwrap();
    let a = &sheet.shapes.iter().find(|sh| sh.id == id).expect("shape").anchor;
    (sheet.col_left(a.cell.col) + f64::from(a.dx), sheet.row_top(a.cell.row) + f64::from(a.dy))
}

#[test]
fn delete_takes_a_list_and_is_one_undo_step() {
    let (mut s, ids) = book_with_shapes(&["B2", "D5", "F9"]);
    s.execute("object.delete", json!({"objects": objects(&[ids[0], ids[2]])})).unwrap();
    assert_eq!(shape_ids(&s), vec![ids[1]]);
    s.execute("edit.undo", json!({})).unwrap();
    let mut back = shape_ids(&s);
    back.sort_unstable();
    assert_eq!(back, ids, "one undo restores both");
}

#[test]
fn delete_with_a_missing_object_removes_nothing() {
    let (mut s, ids) = book_with_shapes(&["B2", "D5"]);
    let r = s.execute("object.delete", json!({"objects": [{"kind": "shape", "id": ids[0]}, {"kind": "shape", "id": 9_999_999}]}));
    assert!(r.is_err());
    assert_eq!(shape_ids(&s).len(), 2);
}

#[test]
fn single_delete_form_is_unchanged() {
    let (mut s, ids) = book_with_shapes(&["B2", "D5"]);
    s.execute("object.delete", json!({"kind": "shape", "id": ids[0]})).unwrap();
    assert_eq!(shape_ids(&s), vec![ids[1]]);
}

#[test]
fn align_takes_an_object_list() {
    let (mut s, ids) = book_with_shapes(&["B2", "D5", "F9"]);
    let before: Vec<(f64, f64)> = ids.iter().map(|id| left_top(&s, *id)).collect();
    assert!(before[0].0 < before[1].0 && before[1].0 < before[2].0, "the shapes start at different columns: {before:?}");
    s.execute("arrange.align", json!({"objects": objects(&ids), "align": "left"})).unwrap();
    for (id, was) in ids.iter().zip(&before) {
        let (left, top) = left_top(&s, *id);
        assert!((left - before[0].0).abs() < 0.01, "shape {id} left {left} != {}", before[0].0);
        assert!((top - was.1).abs() < 0.01, "align left keeps the top edge of shape {id}");
    }
    s.execute("edit.undo", json!({})).unwrap();
    let after: Vec<(f64, f64)> = ids.iter().map(|id| left_top(&s, *id)).collect();
    assert_eq!(after, before, "one undo puts all three back");
}

#[test]
fn align_top_with_the_list_form_and_the_old_form_agree() {
    let (mut a, ids_a) = book_with_shapes(&["B2", "D5"]);
    let (mut b, ids_b) = book_with_shapes(&["B2", "D5"]);
    a.execute("arrange.align", json!({"objects": objects(&ids_a), "align": "top"})).unwrap();
    b.execute("arrange.align", json!({"kind": "shape", "ids": ids_b, "align": "top"})).unwrap();
    for (x, y) in ids_a.iter().zip(&ids_b) {
        assert_eq!(left_top(&a, *x), left_top(&b, *y));
    }
    assert!((left_top(&a, ids_a[0]).1 - left_top(&a, ids_a[1]).1).abs() < 0.01);
}
