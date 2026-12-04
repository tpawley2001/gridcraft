//! Legacy (no dynamic-array metadata) formulas where IFNA/IFERROR take a literal array constant as their value,
//! or IF with a single-value condition returns an array constant into an arithmetic operator, inside a value list
//! (SUM, MAX, AVERAGE, COUNTA, N, LARGE, CONCAT, OR): legacy Excel keeps only the constant's first element.
//! Measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic file written without dynamic-array
//! metadata: `SUM(IFNA({1,#N/A,3},10))` = 1, `SUM(IF(TRUE,{1,2,3},0)*1)` = 1, `CONCAT(IFNA({"a",#N/A},"z"))` = "a",
//! while computed arrays, ranges and array-evaluating parents (SUMPRODUCT, INDEX, ROWS) keep the whole array.

use std::io::{Read, Write};

use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

use crate::package::Package;
use crate::xml::El;
use crate::{read_xlsx, write_xlsx};

/// Legacy Excel gives a different value from the dynamic-array reading.
const INTERSECTED: [&str; 11] = [
    "SUM(IFNA({1,#N/A,3},10))",
    "SUM(IFNA({1,#N/A,3},{10,20,30}))",
    "SUM(IFERROR({1,#DIV/0!,3},10))",
    "SUM(IF(TRUE,{1,2,3},0)*1)",
    "MAX(IFNA({1,#N/A,3},10))",
    "AVERAGE(IFNA({1,#N/A,3},10))",
    "COUNTA(IFNA({1,#N/A,3},10))",
    "SUM(LARGE(IFNA({1,#N/A,3},10),{1,2}))",
    "SUM(N(IFNA({1,#N/A,3},10)))",
    "CONCAT(IFNA({\"a\",#N/A},\"z\"))",
    "OR(IFNA({FALSE,#N/A},TRUE))",
];

/// Legacy Excel gives the same value as the dynamic-array reading (measured).
const SAME_AS_DYNAMIC: [&str; 23] = [
    "SUM(IFNA(H40:H42,10))",
    "SUM(IFNA(K1:K80,10))",
    "SUM(IFERROR(1/{1,0,2},10))",
    "SUM(IFERROR(1/M40:M42,10))",
    "SUM(IFERROR(K1:K80,0))",
    "SUM(IF({1,2,3}>1,1,0))",
    "SUM(IF({TRUE,FALSE,TRUE},{1,2,3},0))",
    "SUM(IF(TRUE,{1,2,3}))",
    "SUM(IF(TRUE,K1:K80))",
    "SUM(IFS({TRUE,FALSE},{1,2},TRUE,5))",
    "SUM(CHOOSE(1,{1,2,3}))",
    "SUM(SWITCH(1,1,{1,2,3},0))",
    "SUM(TEXT({1,2},\"0\")+0)",
    "MIN(IF({1,2,3}>1,{1,2,3}))",
    "COUNT(IFERROR(1/{1,0,2},\"x\"))",
    "SUMPRODUCT(IFNA({1,#N/A,3},10))",
    "ROWS(IFNA({1;2;3},0))",
    "COLUMNS(IF(TRUE,{1,2,3}))",
    "INDEX(IFNA({1,#N/A,3},10),3)",
    "INDEX(IF(TRUE,{1,2,3}),3)",
    "SUM(INDEX(IFNA({1,#N/A,3},10),0))",
    "SUM(SMALL({5,1,3},{1,2}))",
    "TEXTJOIN(\",\",TRUE,IF({1,2,3}>1,\"y\",\"n\"))",
];

fn cell<'a>(sheet: &'a El, address: &str) -> &'a El {
    sheet.child("sheetData").unwrap().kids("row").flat_map(|r| r.kids("c")).find(|c| c.attr("r") == Some(address)).unwrap()
}

/// H40 = 1, H41 = NA(), H42 = 3; K1:K80 = 10 * row; M40:M42 = -1, 0, 2; formula `i` goes in B(i + 1).
fn saved(formulas: &[&str]) -> Vec<u8> {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    s.cells.set(CellRef::new(39, 7), Cell::value(Value::Number(1.0)));
    s.cells.set(CellRef::new(40, 7), Cell::formula(Formula::new("NA()")));
    s.cells.set(CellRef::new(41, 7), Cell::value(Value::Number(3.0)));
    for r in 0..80u32 {
        s.cells.set(CellRef::new(r, 10), Cell::value(Value::Number(f64::from(r + 1) * 10.0)));
    }
    for (i, v) in [-1.0, 0.0, 2.0].into_iter().enumerate() {
        s.cells.set(CellRef::new(39 + i as u32, 12), Cell::value(Value::Number(v)));
    }
    for (i, f) in formulas.iter().enumerate() {
        s.cells.set(CellRef::new(i as u32, 1), Cell::formula(Formula::new(f)));
    }
    write_xlsx(&wb).unwrap()
}

fn sheet_xml(bytes: &[u8]) -> El {
    let mut pkg = Package::open(bytes).unwrap();
    pkg.read_xml("xl/worksheets/sheet1.xml").unwrap().unwrap()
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
            // A dynamic-array formula is saved as a one-cell `<f t="array" ref="..">` with `cm="1"`;
            // a legacy (pre-dynamic-array) file has a plain `<f>` there instead.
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
fn array_constants_legacy_excel_intersects_are_saved_dynamic() {
    let sheet = sheet_xml(&saved(&INTERSECTED));
    let mut bad = Vec::new();
    for (i, f) in INTERSECTED.iter().enumerate() {
        if cell(&sheet, &format!("B{}", i + 1)).attr("cm") != Some("1") {
            bad.push(format!("{f}: saved legacy, but legacy Excel keeps only the array constant's first element"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows:\n{}", bad.len(), INTERSECTED.len(), bad.join("\n"));
}

#[test]
fn legacy_file_reads_with_intersection() {
    let (back, _) = read_xlsx(&as_legacy_file(&saved(&INTERSECTED))).unwrap();
    let sh = back.sheet(0).unwrap();
    let mut bad = Vec::new();
    for (i, f) in INTERSECTED.iter().enumerate() {
        let formula = sh.cell(CellRef::new(i as u32, 1)).and_then(|c| c.formula.as_ref()).unwrap();
        if !formula.text.contains('@') {
            bad.push(format!("{f}: read back as {} (no intersection)", formula.text));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows:\n{}", bad.len(), INTERSECTED.len(), bad.join("\n"));
}

#[test]
fn same_as_dynamic_rows_stay_legacy() {
    // Rows the analysis cannot settle (IFNA/IFERROR over ranges or computed arrays, INDEX over IF/IFNA) may be
    // saved with dynamic-array metadata: that is value-safe. The rest must stay legacy.
    let undecided = [0, 1, 2, 3, 4, 14, 18, 19];
    let bytes = saved(&SAME_AS_DYNAMIC);
    let sheet = sheet_xml(&bytes);
    let mut bad = Vec::new();
    for (i, f) in SAME_AS_DYNAMIC.iter().enumerate() {
        if !undecided.contains(&i) && cell(&sheet, &format!("B{}", i + 1)).attr("cm").is_some() {
            bad.push(format!("{f}: saved with dynamic-array metadata, Excel's legacy reading gives the same value"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows:\n{}", bad.len(), SAME_AS_DYNAMIC.len(), bad.join("\n"));
}

#[test]
fn same_as_dynamic_rows_read_without_intersection() {
    let (back, _) = read_xlsx(&as_legacy_file(&saved(&SAME_AS_DYNAMIC))).unwrap();
    let sh = back.sheet(0).unwrap();
    let mut bad = Vec::new();
    for (i, f) in SAME_AS_DYNAMIC.iter().enumerate() {
        // Row 3 (`SUM(IFERROR(1/M40:M42,10))`) was measured only as a dynamic-array formula; legacy Excel
        // intersects an operation on a range (legacy_range_op_intersect.rs).
        if i == 3 {
            continue;
        }
        let formula = sh.cell(CellRef::new(i as u32, 1)).and_then(|c| c.formula.as_ref()).unwrap();
        // Rows 0, 1, 2, 4 and 14 (a bare range or an operation on an array constant as IFERROR's or IFNA's
        // value) were too: measured as legacy formulas, Excel intersects the range or takes the constant's first
        // element (engine tests/legacy_iferror_value_arg_1202g.rs), so they read back with `@`.
        if [0, 1, 2, 4, 14].contains(&i) {
            if !formula.text.contains('@') {
                bad.push(format!("{f}: read back as {}, but legacy Excel reduces IFERROR's value", formula.text));
            }
            continue;
        }
        // A leading `@INDEX(` is Excel's own display of a legacy INDEX (it may return a reference) and
        // leaves the single value alone; any other `@` intersects the array.
        let inner = formula.text.strip_prefix("@INDEX(").unwrap_or(&formula.text);
        if inner.contains('@') {
            bad.push(format!("{f}: read back as {}, but legacy Excel gives the whole-array value", formula.text));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows:\n{}", bad.len(), SAME_AS_DYNAMIC.len(), bad.join("\n"));
}
