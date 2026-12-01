//! Table Design › Header Row: turning it off drops the header row from the table (range starts one row
//! lower, header cells cleared, column names kept, filter buttons gone) and is saved as a header-less
//! table; turning it on brings the row and the names back. Upstream storytold/gridcraft#2147.

use gridcraft_core::{CellRef, RangeRef};
use gridcraft_engine::Session;
use gridcraft_model::Table;
use serde_json::json;

fn session_with_table(at: &str) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": at, "values": [["Item", "Amount"], ["a", 10], ["b", 20], ["c", 30]]})).unwrap();
    let end = {
        let start = CellRef::parse(at).unwrap();
        CellRef::new(start.row + 3, start.col + 1)
    };
    let range = format!("{at}:{}", end.a1());
    s.execute("insert.table", json!({"range": range, "name": "T", "header": true})).unwrap();
    s
}

fn table(s: &Session) -> Table {
    s.doc().unwrap().wb.active().unwrap().tables[0].clone()
}

fn text(s: &mut Session, cell: &str) -> String {
    let c = s.execute("cell.get", json!({"cell": cell})).unwrap();
    c["display"].as_str().or(c["value"].as_str()).unwrap_or("").to_string()
}

fn range(a: &str) -> RangeRef {
    RangeRef::parse(a).unwrap()
}

fn names(t: &Table) -> Vec<String> {
    t.columns.iter().map(|c| c.name.clone()).collect()
}

#[test]
fn header_off_drops_the_header_row_and_keeps_the_names() {
    let mut s = session_with_table("A1");
    s.execute("cell.set", json!({"cell": "D1", "input": "=SUM(T[Amount])"})).unwrap();
    s.execute("table.headerRow", json!({"table": "T", "on": false})).unwrap();
    let t = table(&s);
    assert_eq!(t.range, range("A2:B4"));
    assert!(!t.header_row);
    assert!(!t.filter_button);
    assert_eq!(names(&t), vec!["Item", "Amount"]);
    assert_eq!(text(&mut s, "A1"), "");
    assert_eq!(text(&mut s, "B1"), "");
    assert_eq!(text(&mut s, "D1"), "60");
}

#[test]
fn a_header_less_table_is_saved_without_its_header() {
    let mut s = session_with_table("A1");
    s.execute("table.headerRow", json!({"table": "T", "on": false})).unwrap();
    let bytes = gridcraft_xlsx::write_xlsx(&s.doc().unwrap().wb).unwrap();
    let part = {
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let name = z.file_names().filter_map(|n| n.ok()).find(|n| n.starts_with("xl/tables/")).unwrap().to_string();
        let mut x = String::new();
        std::io::Read::read_to_string(&mut z.by_name(&name).unwrap(), &mut x).unwrap();
        x
    };
    assert!(part.contains("headerRowCount=\"0\""), "{part}");
    assert!(!part.contains("<autoFilter"), "a table without a header row has no filter: {part}");
    let (wb, _) = gridcraft_xlsx::read_xlsx(&bytes).unwrap();
    let t = &wb.active().unwrap().tables[0];
    assert_eq!(t.range, range("A2:B4"));
    assert!(!t.header_row);
    assert_eq!(names(t), vec!["Item", "Amount"]);
}

#[test]
fn header_back_on_restores_the_row_and_the_arrows() {
    let mut s = session_with_table("A1");
    s.execute("table.headerRow", json!({"table": "T", "on": false})).unwrap();
    s.execute("table.headerRow", json!({"table": "T", "on": true})).unwrap();
    let t = table(&s);
    assert_eq!(t.range, range("A1:B4"));
    assert!(t.header_row && t.filter_button);
    assert_eq!(text(&mut s, "A1"), "Item");
    assert_eq!(text(&mut s, "B1"), "Amount");
}

#[test]
fn undo_restores_the_header_in_one_step() {
    let mut s = session_with_table("A1");
    s.execute("table.headerRow", json!({"table": "T", "on": false})).unwrap();
    s.execute("edit.undo", json!({})).unwrap();
    let t = table(&s);
    assert_eq!(t.range, range("A1:B4"));
    assert!(t.header_row);
    assert_eq!(text(&mut s, "A1"), "Item");
}

#[test]
fn header_on_with_a_taken_row_above_shifts_the_table_down() {
    let mut s = session_with_table("A2");
    s.execute("table.headerRow", json!({"table": "T", "on": false})).unwrap();
    assert_eq!(table(&s).range, range("A3:B5"));
    s.execute("cell.set", json!({"cell": "A2", "input": "note"})).unwrap();
    s.execute("table.headerRow", json!({"table": "T", "on": true})).unwrap();
    let t = table(&s);
    assert!(t.header_row);
    assert_eq!(t.range, range("A3:B6"), "a row of cells is inserted for the header");
    assert_eq!(text(&mut s, "A2"), "note", "what sits above the table stays where it is");
    assert_eq!(text(&mut s, "A3"), "Item");
    assert_eq!(text(&mut s, "B6"), "30");
}
