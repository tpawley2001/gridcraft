//! Tables never hold merged cells: Excel removes a table that contains one when it opens the file
//! (from storytold/gridcraft#2331 by nihilist-narwhal).

use super::s;
use crate::Session;
use gridcraft_core::RangeRef;
use serde_json::json;

fn base() -> Session {
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1:D4", "values": [["A", "B", "C", "D"], [1, 2, 3, 4], [5, 6, 7, 8], [9, 10, 11, 12]]})).unwrap();
    s
}

fn merges(s: &Session) -> Vec<RangeRef> {
    s.doc().unwrap().wb.active().unwrap().merges.clone()
}

fn r(a1: &str) -> RangeRef {
    RangeRef::parse(a1).unwrap()
}

#[test]
fn merging_cells_in_a_table_is_refused_but_unmerging_is_allowed() {
    let mut s = base();
    s.execute("insert.table", json!({"range": "A1:C4"})).unwrap();
    for id in ["home.mergeCells", "home.mergeCenter", "home.mergeAcross"] {
        // Inside, on the header row, and straddling the table's right edge.
        for range in ["A2:B2", "A1:B1", "C3:D3"] {
            let e = s.execute(id, json!({"range": range})).unwrap_err().to_string();
            assert!(e.contains("You can't merge cells in a table."), "{id} {range}: {e}");
        }
    }
    assert!(merges(&s).is_empty());
    // Next to the table (not touching it) a merge still works.
    s.execute("home.mergeCells", json!({"range": "E2:F2"})).unwrap();
    assert_eq!(merges(&s), vec![r("E2:F2")]);
    // Unmerge is never refused, so a sheet that already has one can be fixed.
    let wb = std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().wb);
    let i = wb.active_sheet();
    wb.sheet_mut(i).unwrap().merges.push(r("A3:B3"));
    s.execute("home.unmergeCells", json!({"range": "A3:B3"})).unwrap();
    assert_eq!(merges(&s), vec![r("E2:F2")]);
}

#[test]
fn a_new_table_unmerges_the_cells_it_covers_and_undo_brings_them_back() {
    for id in ["insert.table", "home.formatAsTable"] {
        let mut s = base();
        s.execute("home.mergeCells", json!({"range": "A2:B2"})).unwrap();
        s.execute("home.mergeCells", json!({"range": "C3:D4"})).unwrap();
        s.execute("home.mergeCells", json!({"range": "F1:G1"})).unwrap();
        s.execute(id, json!({"range": "A1:C4", "style": "TableStyleMedium2"})).unwrap();
        assert_eq!(merges(&s), vec![r("F1:G1")], "{id}");
        assert_eq!(s.doc().unwrap().wb.active().unwrap().tables.len(), 1, "{id}");
        s.execute("edit.undo", json!({})).unwrap();
        assert_eq!(merges(&s).len(), 3, "{id}");
        assert!(s.doc().unwrap().wb.active().unwrap().tables.is_empty(), "{id}");
        s.execute("edit.redo", json!({})).unwrap();
        assert_eq!(merges(&s), vec![r("F1:G1")], "{id}");
    }
}

#[test]
fn resizing_a_table_over_merged_cells_is_refused() {
    // Upstream settled on Excel's refusal (storytold/gridcraft 91f9b8707); the merges stay.
    let mut s = base();
    s.execute("insert.table", json!({"range": "A1:B4", "name": "T"})).unwrap();
    s.execute("home.mergeCells", json!({"range": "C2:D2"})).unwrap();
    s.execute("home.mergeCells", json!({"range": "F2:G2"})).unwrap();
    let e = s.execute("table.resize", json!({"table": "T", "range": "A1:C4"})).unwrap_err().to_string();
    assert!(e.contains("can't overlap merged cells"), "{e}");
    assert_eq!(merges(&s), vec![r("C2:D2"), r("F2:G2")]);
}

#[test]
fn merged_cells_pasted_into_a_table_arrive_unmerged() {
    let mut s = base();
    s.execute("insert.table", json!({"range": "A1:C4", "name": "T"})).unwrap();
    s.execute("home.mergeCells", json!({"range": "E2:F3"})).unwrap();
    s.execute("edit.copy", json!({"range": "E2:F3"})).unwrap();
    s.execute("edit.paste", json!({"at": "A2"})).unwrap();
    s.execute("edit.paste", json!({"at": "H2"})).unwrap();
    assert_eq!(merges(&s), vec![r("E2:F3"), r("H2:I3")]);
}

#[test]
fn a_saved_table_holds_no_merged_cells() {
    let mut s = base();
    s.execute("home.mergeCells", json!({"range": "A2:B2"})).unwrap();
    s.execute("home.mergeCells", json!({"range": "F1:G1"})).unwrap();
    s.execute("insert.table", json!({"range": "A1:C4"})).unwrap();
    let saved = s.execute("file.saveBytes", json!({"format": "xlsx"})).unwrap();
    let bytes = crate::io::base64_decode(saved["base64"].as_str().unwrap()).unwrap();
    let (back, _) = crate::io::open_bytes("t.xlsx", &bytes).unwrap();
    let sh = back.active().unwrap();
    assert_eq!(sh.tables.len(), 1);
    assert_eq!(sh.tables[0].range, r("A1:C4"));
    assert_eq!(sh.merges, vec![r("F1:G1")]);
}
