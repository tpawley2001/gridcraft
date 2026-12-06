//! Odd stored cell values load the way Excel loads them (each case measured in Microsoft 365 Excel
//! from a one-cell synthetic workbook): a subnormal number is 0, a stored `#GETTING_DATA` is `#N/A`,
//! and an ISO date (`t="d"`) before the 1900 epoch is `#VALUE!` (its year is never read as a DATE()
//! argument).

use std::io::Write;

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_xlsx::read_xlsx;

const CT: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WB: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
const WB_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#;

/// A one-sheet package whose A1 is the raw `<c>` element `cell`.
fn package(cell: &str) -> Vec<u8> {
    let sheet = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1">{cell}</row></sheetData></worksheet>"#
    );
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for (name, body) in [
        ("[Content_Types].xml", CT),
        ("_rels/.rels", RELS),
        ("xl/workbook.xml", WB),
        ("xl/_rels/workbook.xml.rels", WB_RELS),
        ("xl/worksheets/sheet1.xml", sheet.as_str()),
    ] {
        z.start_file(name, o).unwrap();
        z.write_all(body.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn a1(cell: &str) -> Value {
    let (wb, _) = read_xlsx(&package(cell)).expect("the package opens");
    wb.sheets[0].value(CellRef::new(0, 0))
}

fn num(v: &Value) -> f64 {
    match v {
        Value::Number(n) => *n,
        other => panic!("expected a number, got {other:?}"),
    }
}

#[test]
fn a_stored_subnormal_number_loads_as_zero() {
    let v = num(&a1(r#"<c r="A1"><v>1E-320</v></c>"#));
    assert_eq!(v.to_bits(), 0.0f64.to_bits(), "Excel loads 1E-320 as 0, got {v:e}");
    let v = num(&a1(r#"<c r="A1" t="n"><v>1E-320</v></c>"#));
    assert_eq!(v.to_bits(), 0.0f64.to_bits(), "t=\"n\" too, got {v:e}");
}

#[test]
fn normal_numbers_are_unchanged() {
    assert_eq!(num(&a1(r#"<c r="A1"><v>2.2250738585072014E-308</v></c>"#)), f64::MIN_POSITIVE);
    assert_eq!(num(&a1(r#"<c r="A1"><v>1.7976931348623157E+308</v></c>"#)), f64::MAX);
    assert_eq!(num(&a1(r#"<c r="A1"><v>1e3</v></c>"#)), 1000.0);
    assert_eq!(num(&a1(r#"<c r="A1"><v>.5</v></c>"#)), 0.5);
}

#[test]
fn a_stored_getting_data_error_loads_as_na() {
    assert_eq!(a1(r#"<c r="A1" t="e"><v>#GETTING_DATA</v></c>"#), Value::Error(CellError::NA));
}

#[test]
fn other_stored_errors_are_unchanged() {
    assert_eq!(a1(r#"<c r="A1" t="e"><v>#N/A</v></c>"#), Value::Error(CellError::NA));
    assert_eq!(a1(r#"<c r="A1" t="e"><v>#DIV/0!</v></c>"#), Value::Error(CellError::Div0));
    assert_eq!(a1(r#"<c r="A1" t="e"><v>#VALUE!</v></c>"#), Value::Error(CellError::Value));
}

#[test]
fn an_iso_date_before_1900_loads_as_value_error() {
    assert_eq!(a1(r#"<c r="A1" t="d"><v>1899-12-31T00:00:00</v></c>"#), Value::Error(CellError::Value));
    assert_eq!(a1(r#"<c r="A1" t="d"><v>1899-12-31</v></c>"#), Value::Error(CellError::Value));
}

#[test]
fn iso_dates_on_or_after_the_epoch_are_unchanged() {
    assert_eq!(num(&a1(r#"<c r="A1" t="d"><v>1900-02-28T00:00:00</v></c>"#)), 59.0);
    assert_eq!(num(&a1(r#"<c r="A1" t="d"><v>2026-01-15T12:00:00</v></c>"#)), 46037.5);
    assert_eq!(num(&a1(r#"<c r="A1" t="d"><v>2026-01-15T12:00:00Z</v></c>"#)), 46037.5);
    assert_eq!(num(&a1(r#"<c r="A1" t="d"><v>2026-01-15</v></c>"#)), 46037.0);
    let t = num(&a1(r#"<c r="A1" t="d"><v>12:30:00</v></c>"#));
    assert!((t - 12.5 / 24.0).abs() < 1e-12, "time-only 12:30 is 0.5208333.., got {t}");
}
