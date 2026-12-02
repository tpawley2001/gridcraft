//! Excel requires a font name of 1 to 31 characters (UTF-16 units) in a cell font (`<name val>`, ECMA-376
//! Part 1 §18.8.29) and in a rich-text run (`<rFont val>`, §18.4.5); longer or empty names make Excel repair or
//! refuse the saved file. Every command that takes a font name refuses such a name and changes nothing.
use gridcraft_core::CellRef;
use gridcraft_engine::Session;
use serde_json::json;

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1:A3", "values": [["abc"], ["def"], ["ghi"]]})).unwrap();
    s
}

fn font_name(s: &Session, a1: &str) -> String {
    let wb = &s.doc().unwrap().wb;
    let sheet = wb.active().unwrap();
    wb.styles.get(sheet.style_id(CellRef::parse(a1).unwrap())).font.name.to_string()
}

fn long(n: usize) -> String {
    "C".repeat(n)
}

#[test]
fn font_name_of_31_characters_is_applied() {
    let mut s = book();
    s.execute("home.fontName", json!({"range": "A1", "name": long(31)})).unwrap();
    assert_eq!(font_name(&s, "A1"), long(31));
    s.execute("home.formatCells", json!({"range": "A2", "style": {"font": {"name": long(31)}}})).unwrap();
    assert_eq!(font_name(&s, "A2"), long(31));
}

#[test]
fn font_name_of_32_characters_is_refused() {
    let mut s = book();
    let before = font_name(&s, "A1");
    assert!(s.execute("home.fontName", json!({"range": "A1", "name": long(32)})).is_err());
    assert_eq!(font_name(&s, "A1"), before);
}

#[test]
fn empty_font_name_is_refused() {
    let mut s = book();
    let before = font_name(&s, "A2");
    assert!(s.execute("home.fontName", json!({"range": "A2", "name": ""})).is_err());
    assert_eq!(font_name(&s, "A2"), before);
}

#[test]
fn format_cells_with_a_32_character_font_name_is_refused() {
    let mut s = book();
    let before = font_name(&s, "A1");
    assert!(s.execute("home.formatCells", json!({"range": "A1:A3", "style": {"font": {"name": long(32)}}})).is_err());
    assert_eq!(font_name(&s, "A1"), before);
    assert_eq!(font_name(&s, "A3"), before);
}

#[test]
fn run_font_name_of_32_characters_is_refused() {
    let mut s = book();
    assert!(s.execute("home.fontName", json!({"range": "A3", "name": long(32), "chars": [0, 1]})).is_err());
    assert!(s.execute("home.formatCells", json!({"range": "A3", "style": {"font": {"name": long(32)}}, "chars": [0, 1]})).is_err());
    s.execute("home.fontName", json!({"range": "A3", "name": long(31), "chars": [0, 1]})).unwrap();
}

#[test]
fn font_name_longer_than_31_utf16_units_is_refused() {
    // 16 emoji = 16 chars but 32 UTF-16 units: Excel counts UTF-16 units.
    let mut s = book();
    let name = "\u{1F600}".repeat(16);
    assert!(s.execute("home.fontName", json!({"range": "A1", "name": name})).is_err());
    let ok = "\u{1F600}".repeat(15);
    s.execute("home.fontName", json!({"range": "A1", "name": ok})).unwrap();
}
