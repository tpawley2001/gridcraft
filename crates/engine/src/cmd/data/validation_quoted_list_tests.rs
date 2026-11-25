//! A list validation whose choices contain commas: Excel stores the choices in an `x12ac:list`
//! ([MS-XLSX] 2.4.66) inside `mc:AlternateContent`, with a plain `formula1` fallback. The choices
//! must survive open and save, and the cell must still refuse other values (upstream issue #4496).

use super::*;
use std::io::{Read, Write};

const MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
const X12AC: &str = "http://schemas.microsoft.com/office/spreadsheetml/2011/1/ac";

fn package(rule_body: &str) -> Vec<u8> {
    let sheet = format!(
        r#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData/><dataValidations count="1"><dataValidation type="list" allowBlank="1" showErrorMessage="1" sqref="A1">{rule_body}</dataValidation></dataValidations></worksheet>"#
    );
    let parts: [(&str, &[u8]); 3] = [
        ("xl/workbook.xml", br#"<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Data" sheetId="1" r:id="s"/></sheets></workbook>"#),
        ("xl/_rels/workbook.xml.rels", br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="s" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#),
        ("xl/worksheets/sheet1.xml", sheet.as_bytes()),
    ];
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data) in parts {
        z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(data).unwrap();
    }
    z.finish().unwrap().into_inner()
}

/// The rule as Excel writes it for the choices `1`, `2,3`, `4`.
fn excel_rule() -> String {
    format!(
        r#"<mc:AlternateContent xmlns:x12ac="{X12AC}" xmlns:mc="{MC}"><mc:Choice Requires="x12ac"><x12ac:list>1,"2,3",4</x12ac:list></mc:Choice><mc:Fallback><formula1>"1,2,3,4"</formula1></mc:Fallback></mc:AlternateContent>"#
    )
}

fn open(bytes: &[u8]) -> Workbook {
    gridcraft_xlsx::read_xlsx(bytes).unwrap().0
}

fn items(wb: &Workbook) -> Vec<String> {
    let at = CellRef::parse("A1").unwrap();
    let dv = wb.sheet(0).unwrap().validations.first().expect("the rule is read");
    list_items(wb, 0, at, dv)
}

fn accepts(wb: &Workbook, input: &str) -> bool {
    check_validation(wb, 0, CellRef::parse("A1").unwrap(), input).is_none()
}

/// The saved `<dataValidation …>…</dataValidation>` of sheet 1, with `&quot;` turned back into `"`.
fn saved_rule(bytes: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    zip.by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut xml).unwrap();
    let start = xml.find("<dataValidation ").expect("a dataValidation is written");
    let end = xml[start..].find("</dataValidation>").expect("the rule is closed") + start;
    xml[start..end].replace("&quot;", "\"").replace("&#34;", "\"")
}

#[test]
fn quoted_choices_are_read_from_the_x12ac_list() {
    let wb = open(&package(&excel_rule()));
    assert_eq!(items(&wb), ["1", "2,3", "4"]);
}

#[test]
fn the_cell_accepts_a_choice_with_a_comma_and_refuses_other_values() {
    let wb = open(&package(&excel_rule()));
    assert!(accepts(&wb, "2,3"), "2,3 is one of the choices");
    assert!(accepts(&wb, "4"));
    assert!(!accepts(&wb, "2"), "2 alone is not a choice: it is part of '2,3'");
    assert!(!accepts(&wb, "OTHER"));
}

#[test]
fn save_writes_the_x12ac_list_and_the_formula1_fallback() {
    let saved = gridcraft_xlsx::write_xlsx(&open(&package(&excel_rule()))).unwrap();
    let rule = saved_rule(&saved);
    assert!(rule.contains(r#"<mc:Choice Requires="x12ac">"#), "{rule}");
    assert!(rule.contains(r#"<x12ac:list>1,"2,3",4</x12ac:list>"#), "{rule}");
    assert!(rule.contains(r#"<mc:Fallback><formula1>"1,2,3,4"</formula1></mc:Fallback>"#), "{rule}");
    assert!(rule.contains(X12AC) && rule.contains(MC), "both namespaces are declared on the rule: {rule}");
    assert_eq!(rule.matches("<formula1>").count(), 1, "only the fallback formula1: {rule}");
}

#[test]
fn two_saves_keep_the_same_choices() {
    let once = gridcraft_xlsx::write_xlsx(&open(&package(&excel_rule()))).unwrap();
    let wb = open(&once);
    assert_eq!(items(&wb), ["1", "2,3", "4"]);
    let twice = gridcraft_xlsx::write_xlsx(&wb).unwrap();
    assert_eq!(saved_rule(&twice), saved_rule(&once));
    assert!(!accepts(&open(&twice), "OTHER"));
}

#[test]
fn a_plain_list_reads_and_saves_as_before() {
    let wb = open(&package(r#"<formula1>"a,b,c"</formula1>"#));
    assert_eq!(items(&wb), ["a", "b", "c"]);
    let rule = saved_rule(&gridcraft_xlsx::write_xlsx(&wb).unwrap());
    assert!(!rule.contains("AlternateContent"), "{rule}");
    assert!(rule.contains(r#"<formula1>"a,b,c"</formula1>"#), "{rule}");
}

#[test]
fn an_unknown_choice_falls_back_to_formula1() {
    let body = format!(
        r#"<mc:AlternateContent xmlns:mc="{MC}" xmlns:x99="urn:example:unknown"><mc:Choice Requires="x99"><x99:list>"x,y"</x99:list></mc:Choice><mc:Fallback><formula1>"a,b"</formula1></mc:Fallback></mc:AlternateContent>"#
    );
    let wb = open(&package(&body));
    assert_eq!(items(&wb), ["a", "b"]);
    assert!(!accepts(&wb, "x,y"));
}
