//! Excel's length limits for data-validation messages (ECMA-376 Part 1 §18.3.1.32: titles 32, input message 255,
//! error message 224 characters) and hyperlink text (§18.3.1.47: tooltip 255, display 2084). A file over a limit makes
//! Excel repair the sheet, dropping the rule or link, so the writer caps each string and keeps the rest.

use std::io::{Read, Write};

use gridcraft_xlsx::{read_xlsx, write_xlsx};

const CT: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WB: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Data" sheetId="1" r:id="rId1"/><sheet name="Plain" sheetId="2" r:id="rId2"/></sheets></workbook>"#;
const WB_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#;

fn rep(c: char, n: usize) -> String {
    std::iter::repeat_n(c, n).collect()
}

fn sheet(extra: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="2"><c r="A2" t="inlineStr"><is><t>go</t></is></c><c r="B2"><v>5</v></c></row></sheetData>{extra}<pageMargins left="0.7" right="0.7" top="0.75" bottom="0.75" header="0.3" footer="0.3"/></worksheet>"#
    )
}

fn package(extra: &str) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for (name, body) in [
        ("[Content_Types].xml", CT.to_string()),
        ("_rels/.rels", RELS.to_string()),
        ("xl/workbook.xml", WB.to_string()),
        ("xl/_rels/workbook.xml.rels", WB_RELS.to_string()),
        ("xl/worksheets/sheet1.xml", sheet(extra)),
        ("xl/worksheets/sheet2.xml", sheet("")),
    ] {
        z.start_file(name, o).unwrap();
        z.write_all(body.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}

/// The saved XML of the `n`th sheet part (1-based).
fn saved_sheet(bytes: &[u8], n: usize) -> String {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut s = String::new();
    archive.by_name(&format!("xl/worksheets/sheet{n}.xml")).unwrap().read_to_string(&mut s).unwrap();
    s
}

/// The value of attribute `name` on the first `<tag ` element of `xml`.
fn attr(xml: &str, tag: &str, name: &str) -> Option<String> {
    let start = xml.find(&format!("<{tag} "))?;
    let el = &xml[start..start + xml[start..].find('>')?];
    let key = format!(" {name}=\"");
    el.find(&key).map(|i| el[i + key.len()..].split('"').next().unwrap().to_string())
}

#[test]
fn validation_titles_and_messages_are_capped_on_save() {
    let dv = format!(
        r#"<dataValidations count="1"><dataValidation type="whole" allowBlank="1" showInputMessage="1" showErrorMessage="1" errorTitle="{}" error="{}" promptTitle="{}" prompt="{}" sqref="B2"><formula1>1</formula1><formula2>9</formula2></dataValidation></dataValidations>"#,
        rep('E', 40),
        rep('e', 300),
        rep('P', 40),
        rep('p', 300)
    );
    let (wb, _) = read_xlsx(&package(&dv)).unwrap();
    let xml = saved_sheet(&write_xlsx(&wb).unwrap(), 1);
    assert_eq!(attr(&xml, "dataValidation", "errorTitle"), Some(rep('E', 32)), "{xml}");
    assert_eq!(attr(&xml, "dataValidation", "promptTitle"), Some(rep('P', 32)), "{xml}");
    assert_eq!(attr(&xml, "dataValidation", "error"), Some(rep('e', 224)), "{xml}");
    assert_eq!(attr(&xml, "dataValidation", "prompt"), Some(rep('p', 255)), "{xml}");
    assert_eq!(attr(&xml, "dataValidation", "sqref").as_deref(), Some("B2"), "the rule itself is kept: {xml}");
    assert!(xml.contains("<formula1>1</formula1>") && xml.contains("<formula2>9</formula2>"), "{xml}");
}

#[test]
fn validation_strings_within_limits_are_unchanged() {
    let dv = format!(
        r#"<dataValidations count="1"><dataValidation type="whole" showInputMessage="1" showErrorMessage="1" errorTitle="{}" error="{}" promptTitle="{}" prompt="{}" sqref="B2"><formula1>1</formula1></dataValidation></dataValidations>"#,
        rep('E', 32),
        rep('e', 224),
        rep('P', 32),
        rep('p', 255)
    );
    let (wb, _) = read_xlsx(&package(&dv)).unwrap();
    let xml = saved_sheet(&write_xlsx(&wb).unwrap(), 1);
    assert_eq!(attr(&xml, "dataValidation", "errorTitle"), Some(rep('E', 32)), "{xml}");
    assert_eq!(attr(&xml, "dataValidation", "error"), Some(rep('e', 224)), "{xml}");
    assert_eq!(attr(&xml, "dataValidation", "promptTitle"), Some(rep('P', 32)), "{xml}");
    assert_eq!(attr(&xml, "dataValidation", "prompt"), Some(rep('p', 255)), "{xml}");
}

#[test]
fn hyperlink_tooltip_and_display_are_capped_on_save() {
    let links =
        format!(r#"<hyperlinks><hyperlink ref="A2" location="Plain!A1" display="{}" tooltip="{}"/></hyperlinks>"#, rep('d', 2100), rep('t', 300));
    let (wb, _) = read_xlsx(&package(&links)).unwrap();
    let xml = saved_sheet(&write_xlsx(&wb).unwrap(), 1);
    assert_eq!(attr(&xml, "hyperlink", "tooltip"), Some(rep('t', 255)), "{xml}");
    let display = attr(&xml, "hyperlink", "display");
    assert!(display.as_ref().is_none_or(|d| d.len() <= 2084 && d.chars().all(|c| c == 'd')), "display over 2084: {:?}", display.map(|d| d.len()));
    assert_eq!(attr(&xml, "hyperlink", "location").as_deref(), Some("Plain!A1"), "the link itself is kept: {xml}");
}
