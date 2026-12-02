//! Legacy (no dynamic-array metadata) formulas where IFERROR/IFNA take an operation on a range as their value
//! inside a value list: legacy Excel intersects the range. Measured in Microsoft 365 Excel (CalculateFull) on a
//! synthetic file written without dynamic-array metadata: with E1:E10 = 3,5,5,8,1,9,5,2,8,4,
//! `SUM(IFERROR(1/(E1:E10-5),0))` in B113 is 0 (row 113 is outside the range: #VALUE!, caught), while the
//! dynamic-array reading of the same text is the whole-array sum, -1.1666...

use std::io::{Read, Write};

use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

use crate::package::Package;
use crate::xml::El;
use crate::{read_xlsx, write_xlsx};

const E: [f64; 10] = [3.0, 5.0, 5.0, 8.0, 1.0, 9.0, 5.0, 2.0, 8.0, 4.0];

/// E1:E10 as above, M40:M42 = -1, 0, 2; B113 and B4 hold the formulas under test.
fn saved() -> Vec<u8> {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for (i, v) in E.into_iter().enumerate() {
        s.cells.set(CellRef::new(i as u32, 4), Cell::value(Value::Number(v)));
    }
    for (i, v) in [-1.0, 0.0, 2.0].into_iter().enumerate() {
        s.cells.set(CellRef::new(39 + i as u32, 12), Cell::value(Value::Number(v)));
    }
    s.cells.set(CellRef::new(112, 1), Cell::formula(Formula::new("SUM(IFERROR(1/(E1:E10-5),0))")));
    s.cells.set(CellRef::new(3, 1), Cell::formula(Formula::new("SUM(IFERROR(1/M40:M42,10))")));
    write_xlsx(&wb).unwrap()
}

fn sheet_xml(bytes: &[u8]) -> El {
    let mut pkg = Package::open(bytes).unwrap();
    pkg.read_xml("xl/worksheets/sheet1.xml").unwrap().unwrap()
}

fn cell<'a>(sheet: &'a El, address: &str) -> &'a El {
    sheet.child("sheetData").unwrap().kids("row").flat_map(|r| r.kids("c")).find(|c| c.attr("r") == Some(address)).unwrap()
}

/// The same package with every cell's dynamic-array marker removed: a file from pre-dynamic-array Excel.
fn as_legacy_file(bytes: &[u8]) -> Vec<u8> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for i in 0..archive.len() {
        let mut part = archive.by_index(i).unwrap();
        let name = part.name().unwrap().to_string();
        let mut body = Vec::new();
        part.read_to_end(&mut body).unwrap();
        if name == "xl/worksheets/sheet1.xml" {
            let mut xml = String::from_utf8(body).unwrap().replace(" cm=\"1\"", "");
            while let Some(start) = xml.find("<f t=\"array\"") {
                let end = start + xml[start..].find('>').unwrap();
                xml.replace_range(start..=end, "<f>");
            }
            body = xml.into_bytes();
        }
        z.start_file(name, o).unwrap();
        z.write_all(&body).unwrap();
    }
    z.finish().unwrap().into_inner()
}

#[test]
fn typed_range_operation_under_iferror_is_saved_dynamic() {
    // Without dynamic-array metadata Excel would intersect the range and show a different value.
    let sheet = sheet_xml(&saved());
    for address in ["B113", "B4"] {
        assert_eq!(cell(&sheet, address).attr("cm"), Some("1"), "{address}: saved legacy, but legacy Excel intersects the range");
    }
}

#[test]
fn legacy_range_operation_under_iferror_reads_intersected() {
    let (back, _) = read_xlsx(&as_legacy_file(&saved())).unwrap();
    let sh = back.sheet(0).unwrap();
    for (row, f) in [(112u32, "SUM(IFERROR(1/(E1:E10-5),0))"), (3, "SUM(IFERROR(1/M40:M42,10))")] {
        let formula = sh.cell(CellRef::new(row, 1)).and_then(|c| c.formula.as_ref()).unwrap();
        assert!(formula.text.contains('@'), "{f}: read back as {} (no intersection); legacy Excel gives 0 for B113", formula.text);
    }
}
