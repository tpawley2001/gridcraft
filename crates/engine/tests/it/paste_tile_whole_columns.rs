//! A copy pasted onto several whole columns, whole rows or a selection over 4,000,000 cells goes into every tile, as
//! Excel; a paste too large to tile is refused, not pasted once without a word. From storytold/gridcraft#3371 by
//! gofercraft.

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn s() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn at(s: &Session, a: &str) -> Value {
    s.doc().unwrap().wb.active().unwrap().value(CellRef::parse(a).unwrap())
}

fn merges(s: &Session) -> Vec<String> {
    let mut m: Vec<String> = s.doc().unwrap().wb.active().unwrap().merges.iter().map(|m| m.a1()).collect();
    m.sort();
    m
}

#[test]
fn a_column_pasted_on_whole_columns_goes_into_each_of_them_once() {
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1:A4", "values": [[1], [2], [3], [4]]})).unwrap();
    s.execute("edit.copy", json!({"range": "A:A"})).unwrap();
    s.execute("selection.set", json!({"range": "B:F"})).unwrap();
    s.execute("edit.paste", json!({})).unwrap();
    for c in ["B", "C", "D", "E", "F"] {
        assert_eq!(at(&s, &format!("{c}1")), Value::number(1.0), "{c}1");
        assert_eq!(at(&s, &format!("{c}4")), Value::number(4.0), "{c}4");
        assert_eq!(at(&s, &format!("{c}5")), Value::Empty, "{c}5: pasted once per column, not repeated down");
    }
    assert_eq!(at(&s, "F1048576"), Value::Empty);
}

#[test]
fn a_row_pasted_on_whole_rows_goes_into_each_of_them_once() {
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1:C1", "values": [[1, 2, 3]]})).unwrap();
    s.execute("edit.copy", json!({"range": "1:1"})).unwrap();
    s.execute("selection.set", json!({"range": "3:6"})).unwrap();
    s.execute("edit.paste", json!({})).unwrap();
    for r in 3..=6 {
        assert_eq!(at(&s, &format!("A{r}")), Value::number(1.0), "A{r}");
        assert_eq!(at(&s, &format!("C{r}")), Value::number(3.0), "C{r}");
        assert_eq!(at(&s, &format!("D{r}")), Value::Empty, "D{r}: not repeated across");
    }
    assert_eq!(at(&s, "A7"), Value::Empty);
}

#[test]
fn a_selection_over_four_million_cells_is_tiled() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "A1", "input": "7"})).unwrap();
    s.execute("cell.set", json!({"cell": "A1000000", "input": "7"})).unwrap();
    s.execute("edit.copy", json!({"range": "A1:A1000000"})).unwrap();
    s.execute("selection.set", json!({"range": "B1:F1000000"})).unwrap();
    s.execute("edit.paste", json!({})).unwrap();
    assert_eq!((at(&s, "C1"), at(&s, "F1"), at(&s, "F1000000")), (Value::number(7.0), Value::number(7.0), Value::number(7.0)), "5,000,000 cells");
}

#[test]
fn merged_areas_in_the_copy_are_merged_in_every_column() {
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1:A3", "values": [[1], [2], [3]]})).unwrap();
    s.execute("home.mergeCells", json!({"range": "A1:A2"})).unwrap();
    s.execute("edit.copy", json!({"range": "A:A"})).unwrap();
    s.execute("selection.set", json!({"range": "B:D"})).unwrap();
    s.execute("edit.paste", json!({})).unwrap();
    assert_eq!(merges(&s), ["A1:A2", "B1:B2", "C1:C2", "D1:D2"]);
    assert_eq!(at(&s, "D3"), Value::number(3.0));
}
