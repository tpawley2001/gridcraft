//! Named cell style names and Allow Edit Ranges titles are 1..255 characters in Excel
//! (`<cellStyle name>` ECMA-376 Part 1 §18.8.7, `<protectedRange name>` §18.3.1.71): longer ones
//! are refused at entry and never written to a saved .xlsx.

use std::io::Read;

use gridcraft_engine::Session;
use serde_json::json;

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1:B2", "values": [["Name", "Qty"], ["a", 1]]})).unwrap();
    s
}

fn styles(s: &Session) -> Vec<String> {
    s.doc().unwrap().wb.cell_styles.iter().map(|(n, _)| n.clone()).collect()
}

fn titles(s: &Session) -> Vec<String> {
    s.doc().unwrap().wb.sheets[0].edit_ranges.iter().map(|r| r.title.clone()).collect()
}

#[test]
fn new_cell_style_name_limits() {
    for bad in [String::new(), "   ".to_string(), "S".repeat(256)] {
        let mut s = book();
        let before = styles(&s);
        let r = s.execute("home.newCellStyle", json!({"name": bad, "fromCell": "A1"}));
        assert!(r.is_err(), "name of {} chars was accepted", bad.len());
        assert_eq!(styles(&s), before);
    }
    let mut s = book();
    let ok = "S".repeat(255);
    s.execute("home.newCellStyle", json!({"name": ok, "fromCell": "A1"})).unwrap();
    assert!(styles(&s).contains(&ok));
}

#[test]
fn edit_range_title_limits() {
    let mut s = book();
    let r = s.execute("review.allowEditRanges", json!({"action": "add", "title": "R".repeat(256), "range": "A2:B2"}));
    assert!(r.is_err(), "a 256-character title was accepted");
    assert!(titles(&s).is_empty());
    let ok = "R".repeat(255);
    s.execute("review.allowEditRanges", json!({"action": "add", "title": ok, "range": "A2:B2"})).unwrap();
    assert_eq!(titles(&s), vec![ok.clone()]);
    let r = s.execute("review.allowEditRanges", json!({"action": "modify", "title": ok, "newTitle": "Q".repeat(256)}));
    assert!(r.is_err(), "a 256-character new title was accepted");
    assert_eq!(titles(&s), vec![ok]);
}

fn part(bytes: &[u8], name: &str) -> String {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut s = String::new();
    archive.by_name(name).unwrap().read_to_string(&mut s).unwrap();
    s
}

/// The `name` attribute of every `<tag ` start tag in `xml` (no entities in these tests).
fn names(xml: &str, tag: &str) -> Vec<String> {
    xml.split(&format!("<{tag} "))
        .skip(1)
        .filter_map(|c| {
            let i = c.find("name=\"")? + 6;
            Some(c[i..i + c[i..].find('"')?].to_string())
        })
        .collect()
}

#[test]
fn long_names_cut_on_save() {
    let mut s = book();
    s.execute("review.allowEditRanges", json!({"action": "add", "title": "Short", "range": "A2:B2"})).unwrap();
    s.execute("home.newCellStyle", json!({"name": "Mine", "fromCell": "A1"})).unwrap();
    // Values longer than Excel allows can still arrive from other formats: set them directly.
    let mut wb = (*s.doc().unwrap().wb).clone();
    std::sync::Arc::make_mut(&mut wb.sheets[0]).edit_ranges[0].title = "R".repeat(300);
    for (n, _) in wb.cell_styles.iter_mut().filter(|(n, _)| n == "Mine") {
        *n = "S".repeat(300);
    }
    for (n, _) in wb.cell_style_ids.iter_mut().filter(|(n, _)| n == "Mine") {
        *n = "S".repeat(300);
    }
    let bytes = gridcraft_xlsx::write_xlsx(&wb).unwrap();
    let sheet = part(&bytes, "xl/worksheets/sheet1.xml");
    assert_eq!(names(&sheet, "protectedRange"), vec!["R".repeat(255)], "{sheet}");
    let st = part(&bytes, "xl/styles.xml");
    let cs = names(&st, "cellStyle");
    assert!(cs.contains(&"S".repeat(255)), "{st}");
    assert!(cs.iter().all(|n| n.chars().count() <= 255), "{st}");
}
