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
