//! A LAMBDA with an optional parameter read from an .xlsx (declared `_xlop.y`, used `_xlpm.y`)
//! recalculates as Excel does, and saving keeps both spellings.

use std::io::{Read, Write};

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_engine::io;
use serde_json::json;

const NS_MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_PKG_R: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const CT: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml";
const FORMULA: &str = "_xlfn.LAMBDA(_xlpm.x,_xlop.y,_xlfn.ISOMITTED(_xlpm.y))(1)";

fn package() -> Vec<u8> {
    let sheet = format!(
        r#"<?xml version="1.0"?><worksheet xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheetData><row r="1"><c r="A1" t="b"><f t="array" ref="A1">{FORMULA}</f><v>0</v></c></row></sheetData></worksheet>"#
    );
    let parts: Vec<(&str, String)> = vec![
        (
            "[Content_Types].xml",
            format!(
                r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.xml" ContentType="{CT}.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="{CT}.worksheet+xml"/></Types>"#
            ),
        ),
        (
            "_rels/.rels",
            format!(
                r#"<?xml version="1.0"?><Relationships xmlns="{NS_PKG_R}"><Relationship Id="rId1" Type="{NS_R}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#
            ),
        ),
        (
            "xl/workbook.xml",
            format!(
                r#"<?xml version="1.0"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheets><sheet name="Probe" sheetId="1" r:id="rId1"/></sheets></workbook>"#
            ),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            format!(
                r#"<?xml version="1.0"?><Relationships xmlns="{NS_PKG_R}"><Relationship Id="rId1" Type="{NS_R}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#
            ),
        ),
        ("xl/worksheets/sheet1.xml", sheet),
    ];
    let mut out = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut out);
    for (name, body) in &parts {
        zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    out.into_inner()
}

#[test]
fn optional_lambda_parameter_from_xlsx_recalculates_and_saves() {
    let mut s = Session::new();
    s.execute("file.open", json!({"name": "probe.xlsx", "base64": io::base64_encode(&package())})).unwrap();
    s.execute("formulas.calculateNow", json!({})).unwrap();
    let wb = &s.doc().unwrap().wb;
    assert_eq!(wb.sheet(0).unwrap().value(CellRef::new(0, 0)), Value::Bool(true));

    let bytes = io::save_bytes(wb, "out.xlsx").unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    zip.by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut xml).unwrap();
    assert!(xml.contains("_xlop.y"), "parameter not declared with _xlop.: {xml}");
    assert!(xml.contains("ISOMITTED(_xlpm.y)"), "body use not spelled _xlpm.: {xml}");
}

#[test]
fn typed_optional_parameter_must_follow_the_required_ones_and_brackets_elsewhere_stay_table_references() {
    let mut s = Session::new();
    s.execute("file.new", json!({})).unwrap();
    // A required parameter after an optional one is refused at entry.
    assert!(s.execute("cell.set", json!({"cell": "A1", "input": "=LAMBDA([y],x,x)(1,2)"})).is_err());
    // `[y]` in the body, or outside a LAMBDA, is still a structured reference without a table.
    assert!(s.execute("cell.set", json!({"cell": "A2", "input": "=LAMBDA(x,[y]+x)(1)"})).is_err());
    assert!(s.execute("cell.set", json!({"cell": "A3", "input": "=SUM([y])"})).is_err());
    assert!(s.execute("cell.set", json!({"cell": "A4", "input": "=LAMBDA(x,[y],x)(1)"})).is_ok());
}
