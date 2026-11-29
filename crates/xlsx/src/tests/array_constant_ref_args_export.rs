//! A formula that feeds an array constant to INDEX's, OFFSET's or INDIRECT's single-value parameters is saved with
//! dynamic-array metadata. Written as a legacy formula, Microsoft 365 Excel evaluates it with implicit intersection
//! and shows another value (measured: `SUM(INDEX(H1:H3,{1,3}))` came back 1 instead of 4).

use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

use crate::package::Package;
use crate::write_xlsx;
use crate::xml::El;

fn cell<'a>(sheet: &'a El, address: &str) -> &'a El {
    sheet.child("sheetData").unwrap().kids("row").flat_map(|r| r.kids("c")).find(|c| c.attr("r") == Some(address)).unwrap()
}

fn written(formulas: &[&str]) -> El {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for (i, v) in [1.0, 2.0, 3.0].into_iter().enumerate() {
        s.cells.set(CellRef::new(i as u32, 7), Cell::value(Value::Number(v)));
    }
    for (i, f) in formulas.iter().enumerate() {
        s.cells.set(CellRef::new(i as u32, 1), Cell::formula(Formula::new(f)));
    }
    let bytes = write_xlsx(&wb).unwrap();
    let mut pkg = Package::open(&bytes).unwrap();
    pkg.read_xml("xl/worksheets/sheet1.xml").unwrap().unwrap()
}

#[test]
fn array_constants_in_reference_function_scalar_params_are_dynamic() {
    let formulas = [
        "SUM(INDEX(H1:H3,{1,3}))",
        "TEXTJOIN(\",\",,INDEX(H1:H3,{1,3}))",
        "CONCAT(INDEX(H1:H3,{1,3}))",
        "COUNT(INDEX(H1:H3,{1,3}))",
        "COUNTA(INDEX(H1:H3,{1,3}))",
        "MAX(INDEX(H1:H3,{1,3}))",
        "SUMPRODUCT(--(INDEX(H1:H3,{1,3})))",
        "SUMPRODUCT(--(OFFSET(H1,{0,2},0)))",
        "SUMPRODUCT(--(INDIRECT({\"H1\",\"H3\"})))",
        "SUM(INDEX(H1:H3,1,{1,1}))",
    ];
    let sheet = written(&formulas);
    for (i, f) in formulas.iter().enumerate() {
        let address = format!("B{}", i + 1);
        assert_eq!(cell(&sheet, &address).attr("cm"), Some("1"), "{f} needs dynamic-array metadata");
    }
}

#[test]
fn scalar_uses_stay_legacy() {
    let formulas = ["SUM(INDEX(H1:H3,0))", "INDEX(H1:H3,2)", "SUM(OFFSET(H1,0,0,3))", "SUM(INDIRECT(\"H1:H3\"))", "SUM(H1:H3)"];
    let sheet = written(&formulas);
    for (i, f) in formulas.iter().enumerate() {
        let address = format!("B{}", i + 1);
        assert_eq!(cell(&sheet, &address).attr("cm"), None, "{f} stays a legacy formula");
    }
}
