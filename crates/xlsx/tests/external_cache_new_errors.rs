//! A linked-workbook cache cell (`externalLink` `<cell t="e">`, ECMA-376 Part 1 §18.14.6) holding one of the newer
//! error texts (`#SPILL!`, `#CALC!`, `#BLOCKED!`, `#CONNECT!`, `#CIRC!`, `#PYTHON!`, `#TIMEOUT!`) makes Excel refuse
//! the whole file (measured on Microsoft 365 Excel). Saving must write those as `#VALUE!`; the classic errors,
//! `#GETTING_DATA` and `#BUSY!` open in Excel and are saved unchanged.

use std::io::{Read, Write};

use gridcraft_xlsx::{read_xlsx, write_xlsx};

const WS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

/// A one-sheet package whose A1 is `=[1]S!$A$1` and whose link cache holds `err` in S!A1.
fn package(err: &str) -> Vec<u8> {
    let ct = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/externalLinks/externalLink1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.externalLink+xml"/></Types>"#;
    let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
    let wb = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="{WS}" xmlns:r="{R}"><sheets><sheet name="Probes" sheetId="1" r:id="rId1"/></sheets><externalReferences><externalReference r:id="rId2"/></externalReferences></workbook>"#
    );
    let wb_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLink" Target="externalLinks/externalLink1.xml"/></Relationships>"#;
    let link_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/externalLinkPath" Target="src.xlsx" TargetMode="External"/></Relationships>"#;
    let sheet = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="{WS}"><sheetData><row r="1"><c r="A1"><f>[1]S!$A$1</f></c><c r="B1"><v>1</v></c></row></sheetData></worksheet>"#
    );
    let link = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><externalLink xmlns="{WS}" xmlns:r="{R}"><externalBook r:id="rId1"><sheetNames><sheetName val="S"/></sheetNames><sheetDataSet><sheetData sheetId="0"><row r="1"><cell r="A1" t="e"><v>{err}</v></cell></row></sheetData></sheetDataSet></externalBook></externalLink>"#
    );
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for (name, body) in [
        ("[Content_Types].xml", ct.to_string()),
        ("_rels/.rels", rels.to_string()),
        ("xl/workbook.xml", wb),
        ("xl/_rels/workbook.xml.rels", wb_rels.to_string()),
        ("xl/externalLinks/_rels/externalLink1.xml.rels", link_rels.to_string()),
        ("xl/worksheets/sheet1.xml", sheet),
        ("xl/externalLinks/externalLink1.xml", link),
    ] {
        z.start_file(name, o).unwrap();
        z.write_all(body.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}

/// Reads the package, saves it, and returns the saved `xl/externalLinks/externalLinkN.xml` parts concatenated.
fn saved_link_parts(err: &str) -> String {
    let (wb, _) = read_xlsx(&package(err)).expect("the package opens");
    let bytes = write_xlsx(&wb).expect("the workbook saves");
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut all = String::new();
    for n in 1..=4 {
        if let Ok(mut f) = z.by_name(&format!("xl/externalLinks/externalLink{n}.xml")) {
            f.read_to_string(&mut all).unwrap();
        }
    }
    assert!(all.contains("<sheetDataSet"), "the link cache is saved for {err}: {all}");
    all
}

#[test]
fn errors_excel_refuses_in_a_link_cache_are_saved_as_value() {
    for err in ["#SPILL!", "#CALC!", "#BLOCKED!", "#CONNECT!", "#CIRC!", "#PYTHON!", "#TIMEOUT!"] {
        let xml = saved_link_parts(err);
        assert!(!xml.contains(err), "{err} must not be saved as error text in a link cache: {xml}");
        assert!(xml.contains("<v>#VALUE!</v>"), "{err} is saved as #VALUE!: {xml}");
    }
}

#[test]
fn errors_excel_accepts_in_a_link_cache_are_saved_unchanged() {
    for err in ["#N/A", "#GETTING_DATA", "#BUSY!", "#DIV/0!", "#REF!", "#NAME?", "#NULL!", "#NUM!", "#VALUE!"] {
        let xml = saved_link_parts(err);
        assert!(xml.contains(&format!("<v>{err}</v>")), "{err} is saved unchanged: {xml}");
    }
}
