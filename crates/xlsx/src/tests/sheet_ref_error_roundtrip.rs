//! `'Data Sheet'!#REF!` in a cell formula or a defined name survives open + save with its sheet; a bare
//! `#REF!` stays bare (port of storytold/gridcraft#3319).

use super::make_zip;
use crate::{read_xlsx, write_xlsx};
use std::io::Read;

const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

fn package() -> Vec<u8> {
    let ct = r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
    let root = format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="book" Type="{REL}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#
    );
    let wb = format!(
        r#"<workbook xmlns="{MAIN}" xmlns:r="{REL}"><sheets><sheet name="First" sheetId="1" r:id="s1"/><sheet name="Data Sheet" sheetId="2" r:id="s2"/></sheets><definedNames><definedName name="Lost">'Data Sheet'!#REF!</definedName><definedName name="Bare">#REF!</definedName></definedNames></workbook>"#
    );
    let wr = format!(
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="s1" Type="{REL}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="s2" Type="{REL}/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#
    );
    let s1 = format!(
        r#"<worksheet xmlns="{MAIN}"><sheetData><row r="1"><c r="A1" t="e"><f>'Data Sheet'!#REF!</f><v>#REF!</v></c><c r="B1" t="e"><f>SUM(First!#REF!,1)</f><v>#REF!</v></c><c r="C1" t="e"><f>#REF!+1</f><v>#REF!</v></c></row></sheetData></worksheet>"#
    );
    let s2 = format!(r#"<worksheet xmlns="{MAIN}"><sheetData/></worksheet>"#);
    make_zip(&[
        ("[Content_Types].xml", ct.as_bytes()),
        ("_rels/.rels", root.as_bytes()),
        ("xl/workbook.xml", wb.as_bytes()),
        ("xl/_rels/workbook.xml.rels", wr.as_bytes()),
        ("xl/worksheets/sheet1.xml", s1.as_bytes()),
        ("xl/worksheets/sheet2.xml", s2.as_bytes()),
    ])
}

fn part_text(bytes: &[u8], name: &str) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
    s
}

fn saved() -> Vec<u8> {
    let (wb, _) = read_xlsx(&package()).unwrap();
    write_xlsx(&wb).unwrap()
}

#[test]
fn cell_formulas_keep_the_sheet_of_their_ref_error() {
    let out = saved();
    let sheet = part_text(&out, "xl/worksheets/sheet1.xml");
    // Attribute order or escaping of the apostrophe may vary; the formula text may not.
    let sheet = sheet.replace("&apos;", "'");
    assert!(sheet.contains("<f>'Data Sheet'!#REF!</f>"), "{sheet}");
    assert!(sheet.contains("<f>SUM(First!#REF!,1)</f>"), "{sheet}");
    assert!(sheet.contains("<f>#REF!+1</f>"), "{sheet}");
}

#[test]
fn defined_names_keep_the_sheet_of_their_ref_error() {
    let out = saved();
    let book = part_text(&out, "xl/workbook.xml").replace("&apos;", "'");
    assert!(book.contains(r#"name="Lost">'Data Sheet'!#REF!</definedName>"#), "{book}");
    assert!(book.contains(r#"name="Bare">#REF!</definedName>"#), "{book}");
}

#[test]
fn a_reopened_save_reads_the_same_formula_text() {
    let (wb, _) = read_xlsx(&saved()).unwrap();
    let again = write_xlsx(&wb).unwrap();
    let sheet = part_text(&again, "xl/worksheets/sheet1.xml").replace("&apos;", "'");
    assert!(sheet.contains("<f>'Data Sheet'!#REF!</f>"), "{sheet}");
}
