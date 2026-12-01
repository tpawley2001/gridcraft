//! Turning a table's Total Row on never overwrites the row below the table: a value or formula there, or another
//! table, refuses the command and changes nothing. From storytold/gridcraft#1118 by MarekSpodBiedry.

use gridcraft_core::CellRef;
use gridcraft_engine::Session;
use serde_json::json;

#[test]
fn total_row_refuses_to_overwrite_occupied_row() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["H1", "H2", "H3"], ["1", "2", "3"], ["4", "5", "6"]]})).unwrap();
    // Only the middle column below the table is occupied.
    s.execute("range.setValues", json!({"range": "B4", "values": [["keep"]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:C3", "header": true})).unwrap();
    s.execute("selection.set", json!({"range": "A2"})).unwrap();
    assert!(s.execute("table.totalRow", json!({"on": true})).is_err());
    let sh = s.doc().unwrap().wb.active().unwrap();
    assert!(!sh.tables[0].totals_row);
    assert_eq!(sh.tables[0].range.end.row, 2);
    assert_eq!(sh.value(CellRef::new(3, 1)).display(), "keep");
    // A formula below is protected too. It is entered before the table exists: typed just below
    // the table, it would grow the table instead.
    {
        let mut f = Session::new();
        f.new_workbook();
        f.execute("range.setValues", json!({"range": "A1", "values": [["H1", "H2", "H3"], ["1", "2", "3"], ["4", "5", "6"]]})).unwrap();
        f.execute("cell.set", json!({"cell": "C4", "input": "=A2"})).unwrap();
        f.execute("insert.table", json!({"range": "A1:C3", "header": true})).unwrap();
        f.execute("selection.set", json!({"range": "A2"})).unwrap();
        assert!(f.execute("table.totalRow", json!({"on": true})).is_err());
        let sh = f.doc().unwrap().wb.active().unwrap();
        assert!(!sh.tables[0].totals_row);
        assert!(sh.cell(CellRef::new(3, 2)).is_some_and(|c| c.formula.is_some()));
    }
    s.execute("cell.set", json!({"cell": "B4", "input": ""})).unwrap();
    // A cell outside the table's columns does not block it.
    s.execute("cell.set", json!({"cell": "C4", "input": ""})).unwrap();
    s.execute("cell.set", json!({"cell": "D4", "input": "outside"})).unwrap();
    s.execute("table.totalRow", json!({"on": true})).unwrap();
    let sh = s.doc().unwrap().wb.active().unwrap();
    assert!(sh.tables[0].totals_row);
    assert_eq!(sh.value(CellRef::new(3, 0)).display(), "Total");
    assert_eq!(sh.value(CellRef::new(3, 3)).display(), "outside");
}

#[test]
fn total_row_refuses_when_another_table_is_below() {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["H1", "H2"], ["1", "2"]]})).unwrap();
    s.execute("range.setValues", json!({"range": "A3", "values": [["G1", "G2"], ["3", "4"]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B2", "header": true})).unwrap();
    s.execute("insert.table", json!({"range": "A3:B4", "header": true})).unwrap();
    s.execute("selection.set", json!({"range": "A2"})).unwrap();
    assert!(s.execute("table.totalRow", json!({"on": true})).is_err());
    let sh = s.doc().unwrap().wb.active().unwrap();
    assert!(!sh.tables[0].totals_row);
    assert_eq!(sh.tables[0].range.end.row, 1);
    assert_eq!(sh.tables.len(), 2);
}
