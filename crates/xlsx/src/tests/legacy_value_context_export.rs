//! Formulas whose legacy (implicit-intersection) evaluation differs from the dynamic-array one are saved with
//! dynamic-array metadata. Measured in Microsoft 365 Excel on files written without it: `SUM(TRANSPOSE(E1:E3))`
//! came back #VALUE! (ours 60) and `TEXTJOIN("|",FALSE,IFERROR(ADDRESS({1;2},{1,2}),"E"))` came back `$A$1`
//! (ours all four addresses); `TEXTJOIN("|",TRUE,CELL("width",$F$1))` came back `17` (ours `17|FALSE`: CELL("width")
//! returns the width and whether it is the sheet default, and legacy Excel keeps only the width).

use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

use crate::package::Package;
use crate::write_xlsx;
use crate::xml::El;

fn cell<'a>(sheet: &'a El, address: &str) -> &'a El {
    sheet.child("sheetData").unwrap().kids("row").flat_map(|r| r.kids("c")).find(|c| c.attr("r") == Some(address)).unwrap()
}

/// E1:E3 = 10, 20, 30; formula `i` goes in B(i + 1).
fn written(formulas: &[&str]) -> El {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for (i, v) in [10.0, 20.0, 30.0].into_iter().enumerate() {
        s.cells.set(CellRef::new(i as u32, 4), Cell::value(Value::Number(v)));
    }
    for (i, f) in formulas.iter().enumerate() {
        s.cells.set(CellRef::new(i as u32, 1), Cell::formula(Formula::new(f)));
    }
    let bytes = write_xlsx(&wb).unwrap();
    let mut pkg = Package::open(&bytes).unwrap();
    pkg.read_xml("xl/worksheets/sheet1.xml").unwrap().unwrap()
}

#[test]
fn legacy_value_context_arrays_are_saved_dynamic() {
    let formulas = [
        "SUM(TRANSPOSE(E1:E3))",
        "TEXTJOIN(\"|\",FALSE,IFERROR(ADDRESS({1;2},{1,2}),\"E\"))",
        "CONCAT(IFERROR(ADDRESS({1;2},1),\"E\"))",
        "TEXTJOIN(\"|\",TRUE,CELL(\"width\",$F$1))",
        "TEXTJOIN(\"|\",FALSE,IFERROR(CELL(\"width\",$F$1),\"E\"))",
    ];
    let sheet = written(&formulas);
    for (i, f) in formulas.iter().enumerate() {
        assert_eq!(cell(&sheet, &format!("B{}", i + 1)).attr("cm"), Some("1"), "{f} needs dynamic-array metadata");
    }
}

#[test]
fn single_value_uses_stay_legacy() {
    let formulas = ["SUM(E1:E3)", "ADDRESS(1,1)", "TEXTJOIN(\"|\",FALSE,IFERROR(ADDRESS(1,1),\"E\"))", "SUMPRODUCT(E1:E3)", "SUM(INDEX(E1:E3,0))"];
    let sheet = written(&formulas);
    for (i, f) in formulas.iter().enumerate() {
        assert_eq!(cell(&sheet, &format!("B{}", i + 1)).attr("cm"), None, "{f} stays a legacy formula");
    }
}

/// `bytes` with every cell formula of the first sheet rewritten as Excel before dynamic arrays saved it: a plain
/// `<f>` without dynamic-array metadata (a one-cell `t="array"` formula is a Ctrl+Shift+Enter array instead).
fn as_legacy_file(bytes: &[u8]) -> Vec<u8> {
    use std::io::{Read, Write};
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

/// Legacy IFNA/IFERROR over an array constant in a value list, and an IF's array-constant result as an arithmetic
/// operand there, keep only the constant's first element (measured in Excel): the reader puts `@` on the constant,
/// and the reading saves back as the legacy text. A computed array, a range, the IF given straight to the list and
/// array-evaluating parents keep the whole array: read from a legacy file, they get no `@`.
#[test]
fn legacy_array_constants_in_value_lists_read_intersected() {
    let intersected = [
        ("SUM(IFNA({1,#N/A,3},10))", "SUM(IFNA(@{1,#N/A,3},10))"),
        ("SUM(IFNA({1,#N/A,3},{10,20,30}))", "SUM(IFNA(@{1,#N/A,3},{10,20,30}))"),
        ("SUM(IFERROR({1,#DIV/0!,3},10))", "SUM(IFERROR(@{1,#DIV/0!,3},10))"),
        ("SUM(IF(TRUE,{1,2,3},0)*1)", "SUM(IF(TRUE,@{1,2,3},0)*1)"),
        ("MAX(IFNA({1,#N/A,3},10))", "MAX(IFNA(@{1,#N/A,3},10))"),
        ("AVERAGE(IFNA({1,#N/A,3},10))", "AVERAGE(IFNA(@{1,#N/A,3},10))"),
        ("COUNTA(IFNA({1,#N/A,3},10))", "COUNTA(IFNA(@{1,#N/A,3},10))"),
        ("SUM(LARGE(IFNA({1,#N/A,3},10),{1,2}))", "SUM(LARGE(IFNA(@{1,#N/A,3},10),{1,2}))"),
        ("SUM(N(IFNA({1,#N/A,3},10)))", "SUM(N(IFNA(@{1,#N/A,3},10)))"),
        ("CONCAT(IFNA({\"a\",#N/A},\"z\"))", "CONCAT(IFNA(@{\"a\",#N/A},\"z\"))"),
        ("OR(IFNA({FALSE,#N/A},TRUE))", "OR(IFNA(@{FALSE,#N/A},TRUE))"),
        // An operation on a range is intersected (legacy_range_op_intersect.rs); only a bare range keeps its array.
        ("SUM(IFERROR(1/M40:M42,10))", "SUM(IFERROR(1/@M40:M42,10))"),
        // So is a bare range, and an operation on an array constant gives its first element
        // (engine tests/legacy_iferror_value_arg_1202g.rs, measured in Excel).
        ("SUM(IFNA(H40:H42,10))", "SUM(IFNA(@H40:H42,10))"),
        ("SUM(IFNA(K1:K80,10))", "SUM(IFNA(@K1:K80,10))"),
        ("SUM(IFERROR(1/{1,0,2},10))", "SUM(IFERROR(@(1/{1,0,2}),10))"),
        ("SUM(IFERROR(K1:K80,0))", "SUM(IFERROR(@K1:K80,0))"),
        ("COUNT(IFERROR(1/{1,0,2},\"x\"))", "COUNT(IFERROR(@(1/{1,0,2}),\"x\"))"),
    ];
    let whole = [
        "SUM(IF({1,2,3}>1,1,0))",
        "SUM(IF({TRUE,FALSE,TRUE},{1,2,3},0))",
        "SUM(IF(TRUE,{1,2,3}))",
        "SUM(IF(TRUE,K1:K80))",
        "SUM(CHOOSE(1,{1,2,3}))",
        "SUM(TEXT({1,2},\"0\")+0)",
        "MIN(IF({1,2,3}>1,{1,2,3}))",
        "SUMPRODUCT(IFNA({1,#N/A,3},10))",
        "ROWS(IFNA({1;2;3},0))",
        "COLUMNS(IF(TRUE,{1,2,3}))",
        "INDEX(IFNA({1,#N/A,3},10),3)",
        "INDEX(IF(TRUE,{1,2,3}),3)",
        "SUM(INDEX(IFNA({1,#N/A,3},10),0))",
        "SUM(SMALL({5,1,3},{1,2}))",
        "TEXTJOIN(\",\",TRUE,IF({1,2,3}>1,\"y\",\"n\"))",
    ];
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    let formulas: Vec<&str> = intersected.iter().map(|(f, _)| *f).chain(whole).collect();
    for (i, f) in formulas.iter().enumerate() {
        s.cells.set(CellRef::new(i as u32, 1), Cell::formula(Formula::new(f)));
    }
    let (back, _) = crate::read_xlsx(&as_legacy_file(&write_xlsx(&wb).unwrap())).unwrap();
    let text = |i: usize| back.sheet(0).unwrap().cell(CellRef::new(i as u32, 1)).and_then(|c| c.formula.as_ref()).unwrap().text.clone();
    let mut bad = Vec::new();
    for (i, (f, read)) in intersected.iter().enumerate() {
        if text(i) != *read {
            bad.push(format!("{f}: read as {}, expected {read}", text(i)));
        }
    }
    // INDEX over an array keeps the whole-formula `@` Excel shows (`@INDEX({10,20,30},2)`), which reads one value.
    for (i, f) in whole.iter().enumerate() {
        let read = text(intersected.len() + i);
        if read.strip_prefix('@').filter(|_| f.starts_with("INDEX(")).unwrap_or(&read).contains('@') {
            bad.push(format!("{f} keeps the whole array, read as {}", text(intersected.len() + i)));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    // The reading is the legacy formula's: it is saved back without dynamic-array metadata, as it was read.
    let resaved = write_xlsx(&back).unwrap();
    let mut pkg = Package::open(&resaved).unwrap();
    let sheet = pkg.read_xml("xl/worksheets/sheet1.xml").unwrap().unwrap();
    for (i, (f, _)) in intersected.iter().enumerate() {
        let c = cell(&sheet, &format!("B{}", i + 1));
        assert_eq!(c.attr("cm"), None, "{f}");
        let saved = c.child("f").map(|f| f.text.replace("_xlfn.", ""));
        assert_eq!(saved.as_deref(), Some(*f));
    }
}

/// Typed (dynamic-array) IFERROR/IFNA over a bare range in a value list sums the whole range; legacy Excel would
/// intersect it (`SUM(IFNA(H40:H42,10))` is #VALUE! outside rows 40:42, measured), so it keeps its metadata.
#[test]
fn iferror_over_bare_range_in_value_list_saved_dynamic() {
    let formulas = ["SUM(IFNA(E1:E3,10))", "SUM(IFERROR(1/{1,0,2},10))", "SUMPRODUCT(IFNA({1,2,3},10))"];
    let sheet = written(&formulas);
    assert_eq!(cell(&sheet, "B1").attr("cm"), Some("1"), "{}", formulas[0]);
    assert_eq!(cell(&sheet, "B2").attr("cm"), Some("1"), "{}", formulas[1]);
    assert_eq!(cell(&sheet, "B3").attr("cm"), None, "{}", formulas[2]);
}
