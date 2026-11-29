//! ODS formulas that are legal in OpenDocument but break the SpreadsheetML formula grammar
//! ([MS-XLSX] 2.2.2: a constant where only a reference may stand) are imported as their saved values,
//! because Microsoft 365 Excel refuses to open a whole .xlsx that holds one. Grammar-legal formulas
//! with the same functions keep recalculating. Original ODS packages assembled in Rust.

use gridcraft_core::{CellRef, Value};

use super::make_zip;
use crate::{read_ods, read_xlsx, write_xlsx};

const MIME: &[u8] = b"application/vnd.oasis.opendocument.spreadsheet";
const MANIFEST: &[u8] = br#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"><manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.spreadsheet"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/></manifest:manifest>"#;

/// Row 1-3: the numbers 1, 2, 3 in column A. Rows 4..: one formula cell per row in column A.
fn ods(cells: &[String]) -> Vec<u8> {
    let mut rows = String::new();
    for n in 1..=3 {
        rows.push_str(&format!(r#"<table:table-row><table:table-cell office:value-type="float" office:value="{n}"/></table:table-row>"#));
    }
    for c in cells {
        rows.push_str(&format!("<table:table-row>{c}</table:table-row>"));
    }
    let content = format!(
        r#"<?xml version="1.0"?><office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:of="urn:oasis:names:tc:opendocument:xmlns:of:1.2"><office:body><office:spreadsheet><table:table table:name="Sheet1">{rows}</table:table></office:spreadsheet></office:body></office:document-content>"#
    );
    make_zip(&[("mimetype", MIME), ("META-INF/manifest.xml", MANIFEST), ("content.xml", content.as_bytes())])
}

fn float_cell(formula: &str, value: f64) -> String {
    format!(
        r#"<table:table-cell table:formula="{formula}" office:value-type="float" office:value="{value}"><text:p>{value}</text:p></table:table-cell>"#
    )
}

fn string_cell(formula: &str, value: &str) -> String {
    format!(r#"<table:table-cell table:formula="{formula}" office:value-type="string"><text:p>{value}</text:p></table:table-cell>"#)
}

/// (cell XML, saved value, formula kept after import)
fn cases() -> Vec<(String, Value, bool)> {
    vec![
        (float_cell("of:=RANK(2;{1;2;3})", 2.0), Value::Number(2.0), false),
        (string_cell("of:=PHONETIC(&quot;abc&quot;)", "abc"), Value::Text("abc".into()), false),
        (float_cell("of:=COUNTIF({1;2;3};2)", 1.0), Value::Number(1.0), false),
        (float_cell("of:=RANK(2;[.A1:.A3])", 2.0), Value::Number(2.0), true),
        (float_cell("of:=COUNTIF([.A1:.A3];2)", 1.0), Value::Number(1.0), true),
        (float_cell("of:=SUM({1;2;3})", 6.0), Value::Number(6.0), true),
    ]
}

#[test]
fn ods_formulas_outside_the_file_grammar_keep_their_saved_values() {
    let cases = cases();
    let cells: Vec<String> = cases.iter().map(|c| c.0.clone()).collect();
    let (wb, _report) = read_ods(&ods(&cells)).unwrap();
    for (i, (xml, value, kept)) in cases.iter().enumerate() {
        let at = CellRef::new(3 + i as u32, 0);
        let cell = wb.sheets[0].cell(at).expect("cell imported");
        assert_eq!(cell.formula.is_some(), *kept, "{xml}: formula kept = {kept}");
        assert_eq!(wb.sheets[0].value(at), *value, "{xml}: value");
    }
}

#[test]
fn ods_formulas_outside_the_file_grammar_are_not_written_to_xlsx() {
    let cases = cases();
    let cells: Vec<String> = cases.iter().map(|c| c.0.clone()).collect();
    let (wb, _report) = read_ods(&ods(&cells)).unwrap();
    let (back, _) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    for (i, (xml, value, kept)) in cases.iter().enumerate() {
        let at = CellRef::new(3 + i as u32, 0);
        let cell = back.sheets[0].cell(at).expect("cell saved");
        assert_eq!(cell.formula.is_some(), *kept, "{xml}: formula in the saved .xlsx = {kept}");
        assert_eq!(back.sheets[0].value(at), *value, "{xml}: saved value");
    }
}
