//! A num / percent / percentile `cfvo` (ECMA-376 Part 1 §18.3.1.11) whose `val` is a formula keeps its type through open
//! and save instead of turning into `type="formula"`. From storytold/gridcraft#1885 (issue #1848).

use std::io::Read;

use super::minimal;
use crate::{read_xlsx, write_xlsx};

fn sheet_xml(bytes: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    zip.by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut s).unwrap();
    s
}

const NAMES: &str = r#"<definedNames><definedName name="Income">Data!$A$1</definedName></definedNames>"#;

/// Opens a one-sheet package holding `rules` (the `<conditionalFormatting>` elements) and saves it twice.
fn resave(rules: &str) -> String {
    let rows: String = (1..=6).map(|r| format!(r#"<row r="{r}"><c r="A{r}"><v>{}</v></c><c r="B{r}"><v>{r}</v></c></row>"#, r * 10)).collect();
    let body = format!("<sheetData>{rows}</sheetData>{rules}");
    let (wb, _) = read_xlsx(&minimal(&body, &[], "", NAMES)).unwrap();
    let (back, _) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    sheet_xml(&write_xlsx(&back).unwrap())
}

fn assert_has(xml: &str, needle: &str) {
    assert!(xml.contains(needle), "missing {needle} in {xml}");
}

#[test]
fn colour_scale_stops_with_formulas_keep_their_type() {
    let xml = resave(
        r#"<conditionalFormatting sqref="B1:B6"><cfRule type="colorScale" priority="1"><colorScale><cfvo type="percent" val="$A$2"/><cfvo type="num" val="$A$1*2"/><cfvo type="percentile" val="$A$3"/><color rgb="FFF8696B"/><color rgb="FFFFEB84"/><color rgb="FF63BE7B"/></colorScale></cfRule></conditionalFormatting>"#,
    );
    assert_has(&xml, r#"<cfvo type="percent" val="$A$2"/>"#);
    assert_has(&xml, r#"<cfvo type="num" val="$A$1*2"/>"#);
    assert_has(&xml, r#"<cfvo type="percentile" val="$A$3"/>"#);
    assert!(!xml.contains(r#"type="formula""#), "{xml}");
}

#[test]
fn a_number_stop_naming_a_defined_name_keeps_its_type() {
    let xml = resave(
        r#"<conditionalFormatting sqref="B1:B6"><cfRule type="colorScale" priority="1"><colorScale><cfvo type="num" val="0"/><cfvo type="num" val="Income"/><color rgb="FFFFFFFF"/><color rgb="FF63BE7B"/></colorScale></cfRule></conditionalFormatting>"#,
    );
    assert_has(&xml, r#"<cfvo type="num" val="0"/>"#);
    assert_has(&xml, r#"<cfvo type="num" val="Income"/>"#);
    assert!(!xml.contains(r#"type="formula""#), "{xml}");
}

#[test]
fn data_bar_bounds_with_formulas_keep_their_type() {
    let xml = resave(
        r#"<conditionalFormatting sqref="B1:B6"><cfRule type="dataBar" priority="1"><dataBar><cfvo type="num" val="-SUM($A$1:$A$2)"/><cfvo type="num" val="SUM($A$5:$A$6)"/><color rgb="FF638EC6"/></dataBar></cfRule></conditionalFormatting>"#,
    );
    assert_has(&xml, r#"<cfvo type="num" val="-SUM($A$1:$A$2)"/>"#);
    assert_has(&xml, r#"<cfvo type="num" val="SUM($A$5:$A$6)"/>"#);
    assert!(!xml.contains(r#"type="formula""#), "{xml}");
}

#[test]
fn numeric_and_formula_stops_are_unchanged() {
    let xml = resave(
        r#"<conditionalFormatting sqref="B1:B6"><cfRule type="colorScale" priority="1"><colorScale><cfvo type="percent" val="10"/><cfvo type="formula" val="$A$4"/><cfvo type="max"/><color rgb="FFF8696B"/><color rgb="FFFFEB84"/><color rgb="FF63BE7B"/></colorScale></cfRule></conditionalFormatting>"#,
    );
    assert_has(&xml, r#"<cfvo type="percent" val="10"/>"#);
    assert_has(&xml, r#"<cfvo type="formula" val="$A$4"/>"#);
    assert_has(&xml, r#"<cfvo type="max"/>"#);
}
