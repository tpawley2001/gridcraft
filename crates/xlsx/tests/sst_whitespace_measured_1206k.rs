//! A shared string's `<t>` without `xml:space="preserve"` loses its leading and trailing whitespace on
//! read, as Excel shows it ([MS-OI29500] 2.1.678: Excel honours `xml:space` on `t`). Each case was
//! measured in Microsoft 365 Excel from a one-cell synthetic workbook.

use std::io::Write;

use gridcraft_core::{CellRef, Value};
use gridcraft_xlsx::read_xlsx;

const CT: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WB: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
const WB_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#;
const SHEET: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c></row></sheetData></worksheet>"#;

/// The text of A1 when shared string 0 is the `<si>` element `si`.
fn a1(si: &str) -> Value {
    let sst = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="1" uniqueCount="1">{si}</sst>"#
    );
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for (name, body) in [
        ("[Content_Types].xml", CT),
        ("_rels/.rels", RELS),
        ("xl/workbook.xml", WB),
        ("xl/_rels/workbook.xml.rels", WB_RELS),
        ("xl/worksheets/sheet1.xml", SHEET),
        ("xl/sharedStrings.xml", sst.as_str()),
    ] {
        z.start_file(name, o).unwrap();
        z.write_all(body.as_bytes()).unwrap();
    }
    let bytes = z.finish().unwrap().into_inner();
    let (wb, _) = read_xlsx(&bytes).expect("the package opens");
    wb.sheets[0].value(CellRef::new(0, 0))
}

fn text(s: &str) -> Value {
    Value::Text(s.into())
}

#[test]
fn unpreserved_text_is_trimmed() {
    assert_eq!(a1("<si><t>  a  </t></si>"), text("a"));
}

#[test]
fn unpreserved_rich_text_runs_are_trimmed_each() {
    assert_eq!(a1("<si><r><t>a </t></r><r><t> b</t></r></si>"), text("ab"));
}

#[test]
fn preserved_text_is_kept() {
    assert_eq!(a1(r#"<si><t xml:space="preserve">  a  </t></si>"#), text("  a  "));
}

#[test]
fn interior_whitespace_and_phonetic_runs_are_unchanged() {
    assert_eq!(a1("<si><t>a\nb</t></si>"), text("a\nb"));
    assert_eq!(a1("<si><t>a\tb</t></si>"), text("a\tb"));
    assert_eq!(a1(r#"<si><t>ab</t><rPh sb="0" eb="1"><t>XY</t></rPh></si>"#), text("ab"));
}
