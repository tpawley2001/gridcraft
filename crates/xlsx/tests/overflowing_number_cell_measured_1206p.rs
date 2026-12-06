//! A stored number whose magnitude overflows a double (`<v>1E309</v>`) loads as `#NULL!`, the way
//! Microsoft 365 Excel loads it (measured from one-cell synthetic workbooks: `1E309`, `1E+309`, `99999E305`, `-1E309`; `=Data!A1` is `#NULL!`,
//! `TYPE` 16, `ERROR.TYPE` 1, `ISBLANK` FALSE). Float words (`INF`, `NaN`) stay lenient: blank.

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

#[test]
fn a_stored_overflowing_number_loads_as_null_error() {
    assert_eq!(a1(r#"<c r="A1"><v>1E309</v></c>"#), Value::Error(CellError::Null));
    assert_eq!(a1(r#"<c r="A1" t="n"><v>1E309</v></c>"#), Value::Error(CellError::Null));
    assert_eq!(a1(r#"<c r="A1"><v> 1e400 </v></c>"#), Value::Error(CellError::Null));
    assert_eq!(a1(r#"<c r="A1"><v>1E+309</v></c>"#), Value::Error(CellError::Null));
    assert_eq!(a1(r#"<c r="A1"><v>99999E305</v></c>"#), Value::Error(CellError::Null));
}

#[test]
fn a_negative_overflow_is_null_too() {
    assert_eq!(a1(r#"<c r="A1"><v>-1E309</v></c>"#), Value::Error(CellError::Null));
    assert_eq!(a1(r#"<c r="A1" t="n"><v>-1E309</v></c>"#), Value::Error(CellError::Null));
}

#[test]
fn underflow_and_negative_zero_load_as_zero() {
    assert_eq!(a1(r#"<c r="A1"><v>1E-400</v></c>"#), Value::Number(0.0));
    assert_eq!(a1(r#"<c r="A1"><v>-0</v></c>"#), Value::Number(0.0));
}

#[test]
fn the_largest_double_still_loads_as_a_number() {
    assert_eq!(a1(r#"<c r="A1"><v>1.7976931348623157E+308</v></c>"#), Value::Number(f64::MAX));
}

#[test]
fn float_words_stay_blank() {
    assert_eq!(a1(r#"<c r="A1"><v>INF</v></c>"#), Value::Empty);
    assert_eq!(a1(r#"<c r="A1"><v>infinity</v></c>"#), Value::Empty);
    assert_eq!(a1(r#"<c r="A1"><v>NaN</v></c>"#), Value::Empty);
}
