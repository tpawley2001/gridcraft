//! FILTERXML in a formula saved without dynamic-array metadata: legacy Excel gives a value/reference parameter
//! only its first match. Measured in Microsoft 365 Excel (en-US, CalculateFull) with
//! X = "<r><a>1</a><a>2</a><a>4</a></r>": legacy `SUM(FILTERXML(X,"//a"))` is 1 (dynamic: 7), likewise
//! AVERAGE/COUNT/MAX/PRODUCT/COUNTA/SUMSQ/MEDIAN/LARGE 1, STDEV #DIV/0!, CONCAT/TEXTJOIN "1"; ROWS, COLUMNS,
//! SUMPRODUCT, INDEX(..,2) and ARRAYTOTEXT see all three matches (ARRAYTOTEXT is left out of the controls: it reads with a
//! whole-formula `@` today, same value), and SUM over TEXTSPLIT/SEQUENCE/MUNIT sees the
//! whole array.

use gridcraft_core::CellRef;
use gridcraft_model::{Cell, Formula, Workbook};

use crate::package::Package;
use crate::write_xlsx;
use crate::xml::El;

const X: &str = r#""<r><a>1</a><a>2</a><a>4</a></r>""#;

fn fx(template: &str) -> String {
    template.replace("{}", &format!(r#"FILTERXML({X},"//a")"#))
}

const FIRST_MATCH: [&str; 12] = [
    "SUM({})",
    "AVERAGE({})",
    "COUNT({})",
    "MAX({})",
    "PRODUCT({})",
    "CONCAT({})",
    r#"TEXTJOIN(",",TRUE,{})"#,
    "COUNTA({})",
    "SUMSQ({})",
    "MEDIAN({})",
    "STDEV({})",
    "LARGE({},1)",
];

const WHOLE: [&str; 3] = ["ROWS({})", "COLUMNS({})", "SUMPRODUCT({})"];

const OTHER_ARRAYS: [&str; 3] = [r#"SUM(TEXTSPLIT("1,2,4",","))"#, "SUM(SEQUENCE(3))", "SUM(MUNIT(2))"];

/// The formula as the reader leaves it when a file holds it without dynamic-array metadata, in B10.
fn read_legacy(text: &str) -> String {
    let mut wb = Workbook::new();
    let at = CellRef::new(9, 1);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(text)));
    crate::array_formula::apply_legacy(&mut wb, vec![(0, vec![at])], crate::FunctionInfo::default());
    wb.sheet(0).unwrap().cell(at).unwrap().formula.as_ref().unwrap().text.clone()
}

fn cell<'a>(sheet: &'a El, address: &str) -> &'a El {
    sheet.child("sheetData").unwrap().kids("row").flat_map(|r| r.kids("c")).find(|c| c.attr("r") == Some(address)).unwrap()
}

/// Formula `i` goes in B(i + 10).
fn written(formulas: &[String]) -> El {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for (i, f) in formulas.iter().enumerate() {
        s.cells.set(CellRef::new(i as u32 + 9, 1), Cell::formula(Formula::new(f)));
    }
    let bytes = write_xlsx(&wb).unwrap();
    let mut pkg = Package::open(&bytes).unwrap();
    pkg.read_xml("xl/worksheets/sheet1.xml").unwrap().unwrap()
}

#[test]
fn legacy_filterxml_under_value_parameters_reads_intersected() {
    for t in FIRST_MATCH {
        let f = fx(t);
        let read = read_legacy(&f);
        assert!(read.contains('@'), "{f} read as {read}");
    }
}

#[test]
fn legacy_filterxml_under_array_parameters_reads_unchanged() {
    for t in WHOLE {
        let f = fx(t);
        let read = read_legacy(&f);
        assert!(!read.contains('@'), "{f} read as {read}");
    }
    for f in OTHER_ARRAYS {
        let read = read_legacy(f);
        assert!(!read.contains('@'), "{f} read as {read}");
    }
}

#[test]
fn typed_filterxml_under_value_parameters_saves_dynamic() {
    let formulas: Vec<String> = FIRST_MATCH.iter().map(|t| fx(t)).collect();
    let sheet = written(&formulas);
    for (i, f) in formulas.iter().enumerate() {
        assert_eq!(cell(&sheet, &format!("B{}", i + 10)).attr("cm"), Some("1"), "{f} needs dynamic-array metadata");
    }
}

#[test]
fn controls_stay_legacy_on_save() {
    let formulas: Vec<String> = WHOLE.iter().map(|t| fx(t)).chain(OTHER_ARRAYS.iter().map(|f| f.to_string())).collect();
    let sheet = written(&formulas);
    for (i, f) in formulas.iter().enumerate() {
        assert_eq!(cell(&sheet, &format!("B{}", i + 10)).attr("cm"), None, "{f} stays a legacy formula");
    }
}
