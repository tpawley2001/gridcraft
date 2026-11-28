//! Saving `#SPILL!` and `#CALC!`: Excel cannot store them in a cell's `<v>`, so it writes the
//! fallback `#VALUE!` with `t="e"` and a value-metadata index (`vm`) pointing at a rich value of
//! structure type `_error` whose `errorType` names the real error (8 = `#SPILL!`, 13 = `#CALC!`;
//! [MS-XLSX] 2.3.6 rich data, ECMA-376 Part 1 §18.9 metadata). These tests open an Excel-shaped
//! package, save it and check that the errors come back, and that workbooks without such errors
//! get no rich-data parts.

use super::rich_error_values_tests::{error_cell, package};
use crate::{read_xlsx, write_xlsx};
use gridcraft_core::{CellError, CellRef, Value};
use std::io::Read;

fn part(bytes: &[u8], pred: impl Fn(&str) -> bool) -> Option<String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let all: Vec<String> = z.file_names().filter_map(Result::ok).map(|n| n.to_string()).collect();
    let name = all.into_iter().find(|n| pred(n.as_str()))?;
    let mut s = String::new();
    z.by_name(&name).unwrap().read_to_string(&mut s).unwrap();
    Some(s)
}

fn names(bytes: &[u8]) -> Vec<String> {
    let z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    z.file_names().filter_map(Result::ok).map(|n| n.to_string()).collect()
}

/// The `<c r="..">` element for `a1` in the saved sheet XML.
fn cell_xml<'a>(sheet: &'a str, a1: &str) -> &'a str {
    let open = format!(r#"<c r="{a1}""#);
    let start = sheet.find(&open).unwrap_or_else(|| panic!("no cell {a1} in saved sheet"));
    let rest = &sheet[start..];
    let end = rest.find("</c>").map(|e| e + 4).or_else(|| rest.find("/>").map(|e| e + 2)).unwrap();
    &rest[..end]
}

fn value(wb: &gridcraft_model::Workbook, a1: &str) -> Value {
    wb.sheets[0].value(CellRef::parse(a1).unwrap())
}

/// Opens the Excel-shaped package (A1/A2 #SPILL!, A3/A4 #CALC!, A6 a plain #DIV/0!) and saves it.
fn saved() -> Vec<u8> {
    let cells = [
        error_cell("A1", 1, "#VALUE!"),
        error_cell("A2", 2, "#VALUE!"),
        error_cell("A3", 3, "#VALUE!"),
        error_cell("A4", 4, "#VALUE!"),
        error_cell("A6", 0, "#DIV/0!"),
    ]
    .concat();
    let (wb, _) = read_xlsx(&package(&cells)).unwrap();
    assert_eq!(value(&wb, "A1"), Value::Error(CellError::Spill), "precondition: reader");
    write_xlsx(&wb).unwrap()
}

#[test]
fn spill_and_calc_survive_save_and_reopen() {
    let (wb, _) = read_xlsx(&saved()).unwrap();
    assert_eq!(value(&wb, "A1"), Value::Error(CellError::Spill));
    assert_eq!(value(&wb, "A2"), Value::Error(CellError::Spill));
    assert_eq!(value(&wb, "A3"), Value::Error(CellError::Calc));
    assert_eq!(value(&wb, "A4"), Value::Error(CellError::Calc));
    assert_eq!(value(&wb, "A6"), Value::Error(CellError::Div0));
}

#[test]
fn saved_cells_use_value_fallback_and_value_metadata() {
    let bytes = saved();
    let sheet = part(&bytes, |n| n == "xl/worksheets/sheet1.xml").expect("sheet1");
    for a1 in ["A1", "A2", "A3", "A4"] {
        let c = cell_xml(&sheet, a1);
        assert!(c.contains(r#"t="e""#), "{a1}: {c}");
        assert!(c.contains(" vm=\""), "{a1} needs vm: {c}");
        assert!(c.contains("<v>#VALUE!</v>"), "{a1} caches the #VALUE! fallback: {c}");
        assert!(!c.contains("SPILL") && !c.contains("CALC"), "{a1} never writes the new error text: {c}");
    }
    let plain = cell_xml(&sheet, "A6");
    assert!(plain.contains("<v>#DIV/0!</v>") && !plain.contains(" vm=\""), "plain error unchanged: {plain}");

    let metadata = part(&bytes, |n| n == "xl/metadata.xml").expect("xl/metadata.xml");
    assert!(metadata.contains(r#"name="XLRICHVALUE""#), "{metadata}");
    let structures = part(&bytes, |n| n.eq_ignore_ascii_case("xl/richData/rdrichvaluestructure.xml")).expect("structures part");
    assert!(structures.contains(r#"t="_error""#) && structures.contains(r#"<k n="errorType" t="i"/>"#), "{structures}");
    let values = part(&bytes, |n| n.eq_ignore_ascii_case("xl/richData/rdrichvalue.xml")).expect("rich value part");
    assert!(values.contains("<v>8</v>") && values.contains("<v>13</v>"), "errorType 8 and 13: {values}");
    let ct = part(&bytes, |n| n == "[Content_Types].xml").unwrap();
    assert!(ct.contains("application/vnd.ms-excel.rdrichvalue+xml"), "{ct}");
    assert!(ct.contains("application/vnd.ms-excel.rdrichvaluestructure+xml"), "{ct}");
    let rels = part(&bytes, |n| n == "xl/_rels/workbook.xml.rels").unwrap();
    assert!(rels.contains("/relationships/rdRichValue\"") && rels.contains("/relationships/sheetMetadata\""), "{rels}");
}

#[test]
fn workbook_without_spill_or_calc_gets_no_rich_data() {
    let body = r#"<sheetData><row r="1"><c r="A1" t="e"><v>#DIV/0!</v></c><c r="B1" t="e"><v>#VALUE!</v></c></row></sheetData>"#;
    let (wb, _) = read_xlsx(&super::minimal(body, &[], "", "")).unwrap();
    let bytes = write_xlsx(&wb).unwrap();
    let all = names(&bytes);
    assert!(!all.iter().any(|n| n.to_ascii_lowercase().contains("richdata")), "no rich-data parts: {all:?}");
    if let Some(metadata) = part(&bytes, |n| n == "xl/metadata.xml") {
        assert!(!metadata.contains("XLRICHVALUE"), "{metadata}");
    }
    let sheet = part(&bytes, |n| n == "xl/worksheets/sheet1.xml").unwrap();
    assert!(!sheet.contains(" vm=\""), "{sheet}");
}
