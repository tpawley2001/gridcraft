//! The hidden `_xlnm._FilterDatabase` name ([ECMA-376] Part 1 §18.2.5): regenerated from a sheet's
//! AutoFilter on save, and kept as read for a sheet without one (an in-place Advanced Filter's list
//! range), once in both cases.

use super::{CT, ROOT_RELS, make_zip};
use crate::{read_xlsx, write_xlsx};

const NS: &str = r#"xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships""#;

/// One sheet with `sheet_body` and a hidden sheet-local `_xlnm._FilterDatabase` = `name_value`.
fn xlsx(sheet_body: &str, name_value: &str) -> Vec<u8> {
    let wb = format!(
        r#"<?xml version="1.0"?><workbook {NS}><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets><definedNames><definedName name="_xlnm._FilterDatabase" localSheetId="0" hidden="1">{name_value}</definedName></definedNames></workbook>"#
    );
    let rels = r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#;
    let sheet = format!(r#"<?xml version="1.0"?><worksheet {NS}>{sheet_body}</worksheet>"#);
    make_zip(&[
        ("[Content_Types].xml", CT.as_bytes()),
        ("_rels/.rels", ROOT_RELS.as_bytes()),
        ("xl/workbook.xml", wb.as_bytes()),
        ("xl/_rels/workbook.xml.rels", rels.as_bytes()),
        ("xl/worksheets/sheet1.xml", sheet.as_bytes()),
    ])
}

/// The value of every `_xlnm._FilterDatabase` the saved workbook part carries.
fn saved_filter_names(file: &[u8]) -> Vec<String> {
    let (wb, _) = read_xlsx(file).unwrap();
    let saved = write_xlsx(&wb).unwrap();
    let xml = String::from_utf8(crate::package::Package::open(&saved).unwrap().read("xl/workbook.xml").unwrap().unwrap()).unwrap();
    xml.split("<definedName ")
        .skip(1)
        .filter(|d| d.starts_with("name=\"_xlnm._FilterDatabase\""))
        .inspect(|d| assert!(d.contains("hidden=\"1\"") && d.contains("localSheetId=\"0\""), "{d}"))
        .filter_map(|d| d.split('>').nth(1).and_then(|v| v.split('<').next()).map(str::to_string))
        .collect()
}

#[test]
fn an_advanced_filter_list_name_without_an_autofilter_is_kept_once() {
    let file = xlsx(r#"<sheetPr filterMode="1"/><sheetData/>"#, "Sheet1!$A$1:$C$9");
    assert_eq!(saved_filter_names(&file), ["Sheet1!$A$1:$C$9"]);
}

#[test]
fn a_stale_name_gives_way_to_the_current_autofilter_range() {
    let file = xlsx(r#"<sheetData/><autoFilter ref="A1:B4"/>"#, "Sheet1!$A$1:$C$9");
    assert_eq!(saved_filter_names(&file), ["Sheet1!$A$1:$B$4"]);
}
