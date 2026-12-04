//! A package part may name an 8-bit encoding in its XML declaration (XML 1.0 §4.3.3), e.g.
//! `encoding="ISO-8859-1"`. Excel reads such a part in that encoding; the reader must too instead of
//! calling the sheet damaged and dropping every row.

use std::io::Write;

use gridcraft_core::{CellRef, Value};
use gridcraft_xlsx::read_xlsx;

const CT: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WB: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Plan1" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
const WB_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#;

/// The XML declaration with `label` as its encoding.
fn decl(label: &str) -> Vec<u8> {
    format!(r#"<?xml version="1.0" encoding="{label}" standalone="yes"?>"#).into_bytes()
}

/// A worksheet whose A1 is the inline string `a1` (CDATA), A2 a number and A3 shared string 0;
/// `a1` is raw bytes in the part's encoding.
fn sheet(label: &str, a1: &[u8]) -> Vec<u8> {
    let mut x = decl(label);
    x.extend_from_slice(br#"<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t><![CDATA["#);
    x.extend_from_slice(a1);
    x.extend_from_slice(
        br#"]]></t></is></c></row><row r="2"><c r="A2"><v>7</v></c></row><row r="3"><c r="A3" t="s"><v>0</v></c></row></sheetData></worksheet>"#,
    );
    x
}

fn shared(label: &str, s0: &[u8]) -> Vec<u8> {
    let mut x = decl(label);
    x.extend_from_slice(br#"<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="1" uniqueCount="1"><si><t>"#);
    x.extend_from_slice(s0);
    x.extend_from_slice(b"</t></si></sst>");
    x
}

fn package(sheet1: &[u8], sst: &[u8]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for (name, body) in [
        ("[Content_Types].xml", CT.as_bytes()),
        ("_rels/.rels", RELS.as_bytes()),
        ("xl/workbook.xml", WB.as_bytes()),
        ("xl/_rels/workbook.xml.rels", WB_RELS.as_bytes()),
        ("xl/worksheets/sheet1.xml", sheet1),
        ("xl/sharedStrings.xml", sst),
    ] {
        z.start_file(name, o).unwrap();
        z.write_all(body).unwrap();
    }
    z.finish().unwrap().into_inner()
}

/// Reads the package and returns (A1, A2, A3) of the first sheet, asserting no damage warning.
fn read(bytes: &[u8]) -> (Value, Value, Value) {
    let (wb, report) = read_xlsx(bytes).expect("the package opens");
    assert!(!report.warnings.iter().any(|w| w.contains("damaged")), "no damage warning: {:?}", report.warnings);
    let s = &wb.sheets[0];
    (s.value(CellRef::new(0, 0)), s.value(CellRef::new(1, 0)), s.value(CellRef::new(2, 0)))
}

fn text(s: &str) -> Value {
    Value::Text(s.into())
}

#[test]
fn latin1_declared_parts_keep_every_cell() {
    // "Série" / "Nº Nota" in ISO-8859-1 bytes; Excel shows é and º.
    for label in ["ISO-8859-1", "iso-8859-1", "latin1"] {
        let b = package(&sheet(label, b"S\xE9rie"), &shared(label, b"N\xBA Nota"));
        assert_eq!(read(&b), (text("Série"), Value::Number(7.0), text("Nº Nota")), "label {label}");
    }
}

#[test]
fn windows_1252_declared_part_maps_0x80_to_euro() {
    let b = package(&sheet("windows-1252", b"\x80 5"), &shared("windows-1252", b"caf\xE9"));
    assert_eq!(read(&b), (text("€ 5"), Value::Number(7.0), text("café")));
}

#[test]
fn windows_1251_declared_part_reads_cyrillic() {
    // "Привет" in Windows-1251.
    let b = package(&sheet("windows-1251", b"\xCF\xF0\xE8\xE2\xE5\xF2"), &shared("windows-1251", b"\xE4\xE0"));
    assert_eq!(read(&b), (text("Привет"), Value::Number(7.0), text("да")));
}

#[test]
fn ascii_only_and_utf8_parts_are_unchanged() {
    let b = package(&sheet("ISO-8859-1", b"plain"), &shared("ISO-8859-1", b"text"));
    assert_eq!(read(&b), (text("plain"), Value::Number(7.0), text("text")));
    let b = package(&sheet("UTF-8", "Série".as_bytes()), &shared("UTF-8", "Nº".as_bytes()));
    assert_eq!(read(&b), (text("Série"), Value::Number(7.0), text("Nº")));
}
