//! Home › Cell Styles: a cell remembers the named cell style it is based on (`Style::cell_style`),
//! as Excel does: applying a style sets the link, direct formatting on top keeps it, Normal and
//! Clear Formats remove it, and Undo restores it.

use gridcraft_core::CellRef;
use gridcraft_engine::Session;
use serde_json::json;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

/// The named style A1 is based on (`None` = Normal).
fn link(s: &Session) -> Option<String> {
    let wb = &s.doc().unwrap().wb;
    let sheet = wb.active().unwrap();
    sheet.cell(CellRef::new(0, 0)).map(|c| wb.styles.get(c.style)).and_then(|st| st.cell_style.clone())
}

fn apply(s: &mut Session, name: &str) {
    s.execute("home.cellStyle", json!({"range": "A1", "name": name})).unwrap();
}

#[test]
fn a_new_cell_is_normal() {
    let mut s = session();
    s.execute("cell.set", json!({"cell": "A1", "input": "x"})).unwrap();
    assert_eq!(link(&s), None);
}

#[test]
fn applying_a_style_links_the_cell_to_it() {
    let mut s = session();
    s.execute("cell.set", json!({"cell": "A1", "input": "x"})).unwrap();
    apply(&mut s, "Good");
    assert_eq!(link(&s).as_deref(), Some("Good"));
    apply(&mut s, "Heading 1");
    assert_eq!(link(&s).as_deref(), Some("Heading 1"));
}

#[test]
fn direct_formatting_keeps_the_link() {
    let mut s = session();
    s.execute("cell.set", json!({"cell": "A1", "input": "x"})).unwrap();
    apply(&mut s, "Good");
    s.execute("home.bold", json!({"range": "A1"})).unwrap();
    assert_eq!(link(&s).as_deref(), Some("Good"));
}

#[test]
fn a_number_format_style_links_and_keeps_other_formatting() {
    let mut s = session();
    s.execute("cell.set", json!({"cell": "A1", "input": "5"})).unwrap();
    s.execute("home.bold", json!({"range": "A1"})).unwrap();
    apply(&mut s, "Currency");
    assert_eq!(link(&s).as_deref(), Some("Currency"));
    let c = s.execute("cell.get", json!({"cell": "A1"})).unwrap();
    assert_eq!(c["style"]["font"]["bold"], true, "Currency only sets the number format");
}

#[test]
fn normal_and_clear_formats_remove_the_link() {
    let mut s = session();
    s.execute("cell.set", json!({"cell": "A1", "input": "x"})).unwrap();
    apply(&mut s, "Good");
    apply(&mut s, "Normal");
    assert_eq!(link(&s), None);
    apply(&mut s, "Bad");
    s.execute("edit.clearFormats", json!({"range": "A1"})).unwrap();
    assert_eq!(link(&s), None);
}

#[test]
fn undo_restores_the_previous_link() {
    let mut s = session();
    s.execute("cell.set", json!({"cell": "A1", "input": "x"})).unwrap();
    apply(&mut s, "Good");
    apply(&mut s, "Neutral");
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(link(&s).as_deref(), Some("Good"));
}

#[test]
fn the_link_survives_xlsx_save_and_open() {
    let mut s = session();
    s.execute("cell.set", json!({"cell": "A1", "input": "x"})).unwrap();
    apply(&mut s, "Good");
    let bytes = gridcraft_xlsx::write_xlsx(&s.doc().unwrap().wb).unwrap();
    let (wb, _) = gridcraft_xlsx::read_xlsx(&bytes).unwrap();
    let st = wb.styles.get(wb.sheets[0].cell(CellRef::new(0, 0)).unwrap().style);
    assert_eq!(st.cell_style.as_deref(), Some("Good"));
}
