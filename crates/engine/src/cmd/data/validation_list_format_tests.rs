//! A list rule's dropdown shows its source cells as the grid draws them (number format applied), as
//! Excel's in-cell dropdown does (port of storytold/gridcraft#3147 by Cherif).

use super::*;

fn items(s: &Session, cell: &str) -> Vec<String> {
    let wb = &s.doc().unwrap().wb;
    let at = CellRef::parse(cell).unwrap();
    let dv = wb.active().unwrap().validations.iter().find(|dv| dv.ranges.iter().any(|r| r.contains(at))).unwrap();
    list_items(wb, 0, at, dv)
}

fn accepts(s: &Session, cell: &str, input: &str) -> bool {
    check_validation(&s.doc().unwrap().wb, 0, CellRef::parse(cell).unwrap(), input).is_none()
}

/// K1:K3 hold the serials of 2026-01-01, 2026-02-01, 2026-03-01 formatted `mmm-yy`; M1:M2 hold 1.5 and 2
/// formatted `0.00`.
fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "K1:K3", "values": [[46023], [46054], [46082]]})).unwrap();
    s.execute("home.numberFormat", json!({"range": "K1:K3", "code": "mmm-yy"})).unwrap();
    s.execute("range.setValues", json!({"range": "M1:M2", "values": [[1.5], [2]]})).unwrap();
    s.execute("home.numberFormat", json!({"range": "M1:M2", "code": "0.00"})).unwrap();
    s
}

#[test]
fn a_range_source_lists_its_cells_as_formatted() {
    let mut s = session();
    s.execute("data.validation", json!({"range": "A1", "type": "list", "formula1": "=$K$1:$K$3"})).unwrap();
    s.execute("data.validation", json!({"range": "A2", "type": "list", "formula1": "=$M$1:$M$2"})).unwrap();
    assert_eq!(items(&s, "A1"), ["Jan-26", "Feb-26", "Mar-26"]);
    assert_eq!(items(&s, "A2"), ["1.50", "2.00"]);
}

#[test]
fn a_named_or_offset_source_lists_its_cells_as_formatted() {
    let mut s = session();
    s.execute("formulas.defineName", json!({"name": "Months", "refersTo": "=Sheet1!$K$1:$K$3"})).unwrap();
    s.execute("data.validation", json!({"range": "A1", "type": "list", "formula1": "=Months"})).unwrap();
    s.execute("data.validation", json!({"range": "A2", "type": "list", "formula1": "=OFFSET($K$1,0,0,2,1)"})).unwrap();
    assert_eq!(items(&s, "A1"), ["Jan-26", "Feb-26", "Mar-26"]);
    assert_eq!(items(&s, "A2"), ["Jan-26", "Feb-26"]);
}

#[test]
fn a_literal_or_array_source_is_unchanged() {
    let mut s = session();
    s.execute("data.validation", json!({"range": "A1", "type": "list", "formula1": "\"Jan,Feb\""})).unwrap();
    s.execute("data.validation", json!({"range": "A2", "type": "list", "formula1": "=SEQUENCE(3)"})).unwrap();
    assert_eq!(items(&s, "A1"), ["Jan", "Feb"]);
    assert_eq!(items(&s, "A2"), ["1", "2", "3"]);
}

#[test]
fn the_formatted_label_and_the_value_both_validate() {
    let mut s = session();
    s.execute("data.validation", json!({"range": "A1", "type": "list", "formula1": "=$K$1:$K$3"})).unwrap();
    assert!(accepts(&s, "A1", "Feb-26"), "the dropdown's label");
    assert!(accepts(&s, "A1", "46054"), "the value itself");
    assert!(!accepts(&s, "A1", "Apr-26"), "a month not in the list");
    assert!(!accepts(&s, "A1", "46113"), "a serial not in the list");
}
