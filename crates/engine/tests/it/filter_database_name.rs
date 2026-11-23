//! An .xlsx save writes Excel's hidden built-in `_xlnm._FilterDatabase` name for every worksheet AutoFilter, with the
//! current filter range, and none for sheets without one. Filter-name part of storytold/gridcraft#1072 by BohnBawerick.

use std::io::Read;

use gridcraft_engine::Session;
use gridcraft_engine::io;
use serde_json::json;

fn workbook_xml(s: &Session) -> String {
    let bytes = io::save_bytes(&s.doc().unwrap().wb, "f.xlsx").unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    zip.by_name("xl/workbook.xml").unwrap().read_to_string(&mut xml).unwrap();
    xml
}

/// Every `_xlnm._FilterDatabase` definedName as (localSheetId, hidden, value).
fn filter_names(xml: &str) -> Vec<(Option<String>, bool, String)> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(i) = rest.find("<definedName ") {
        rest = &rest[i..];
        let open_end = rest.find('>').unwrap();
        let open = &rest[..open_end];
        let close = rest.find("</definedName>").unwrap_or(open_end);
        let attr = |k: &str| open.split(&format!(" {k}=\"")).nth(1).and_then(|t| t.split('"').next()).map(str::to_string);
        if attr("name").as_deref() == Some("_xlnm._FilterDatabase") {
            let value = rest[open_end + 1..close].replace("&apos;", "'");
            out.push((attr("localSheetId"), matches!(attr("hidden").as_deref(), Some("1" | "true")), value));
        }
        rest = &rest[open_end..];
    }
    out
}

fn filtered_sheet() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    let rows = json!([["Name", "Qty", "Price"], ["a", 1, 2], ["b", 3, 4], ["c", 5, 6], ["d", 7, 8]]);
    s.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
    s.execute("data.filter", json!({"range": "A1:C5"})).unwrap();
    s
}

#[test]
fn a_sheet_autofilter_saves_its_hidden_filter_database_name() {
    let s = filtered_sheet();
    let names = filter_names(&workbook_xml(&s));
    assert_eq!(names, [(Some("0".to_string()), true, "Sheet1!$A$1:$C$5".to_string())]);
}

#[test]
fn the_name_follows_the_current_filter_range_and_survives_a_reopen_once() {
    let s = filtered_sheet();
    let bytes = io::save_bytes(&s.doc().unwrap().wb, "f.xlsx").unwrap();
    let mut s2 = Session::new();
    s2.execute("file.open", json!({"name": "f.xlsx", "base64": io::base64_encode(&bytes)})).unwrap();
    // Not a user name after the reopen.
    let listed = s2.execute("formulas.nameManager", json!({})).unwrap();
    assert!(!listed.to_string().contains("FilterDatabase"), "{listed}");
    // Saved again: exactly one, not a kept copy beside a regenerated one.
    assert_eq!(filter_names(&workbook_xml(&s2)).len(), 1);
    // The filter moves to a bigger range: the name follows it.
    s2.execute("range.setValues", json!({"range": "A6", "values": [["e", 9, 10]]})).unwrap();
    s2.execute("data.filter", json!({"range": "A1:C5"})).unwrap();
    s2.execute("data.filter", json!({"range": "A1:C6"})).unwrap();
    let names = filter_names(&workbook_xml(&s2));
    assert_eq!(names, [(Some("0".to_string()), true, "Sheet1!$A$1:$C$6".to_string())]);
}

#[test]
fn a_sheet_without_a_filter_writes_none_and_other_sheets_get_their_own_index() {
    let mut s = filtered_sheet();
    s.execute("home.insertSheet", json!({"name": "My Data"})).unwrap();
    s.execute("range.setValues", json!({"range": "B2", "values": [["h1", "h2"], [1, 2]]})).unwrap();
    s.execute("data.filter", json!({"range": "B2:C3"})).unwrap();
    s.execute("home.insertSheet", json!({"name": "Plain"})).unwrap();
    s.execute("range.setValues", json!({"range": "A1", "values": [[1]]})).unwrap();
    let mut names = filter_names(&workbook_xml(&s));
    names.sort();
    let sheets = s.doc().unwrap().wb.sheets.iter().map(|sh| sh.name.clone()).collect::<Vec<_>>();
    let idx = |n: &str| sheets.iter().position(|x| x == n).unwrap().to_string();
    let mut want = vec![(Some(idx("Sheet1")), true, "Sheet1!$A$1:$C$5".to_string()), (Some(idx("My Data")), true, "'My Data'!$B$2:$C$3".to_string())];
    want.sort();
    assert_eq!(names, want);
    // Removing the filter removes the name.
    s.execute("sheet.activate", json!({"sheet": 0})).unwrap();
    s.execute("data.filter", json!({"range": "A1:C5"})).unwrap();
    assert_eq!(filter_names(&workbook_xml(&s)).len(), 1);
}
