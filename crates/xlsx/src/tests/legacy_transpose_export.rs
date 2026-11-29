//! In a legacy (non-dynamic) formula Excel implicitly intersects TRANSPOSE's argument even under SUMPRODUCT, MMULT
//! or INDEX(...,0), and MAX's LEN(range) argument even when MAX sits in SUMPRODUCT, so these formulas must be saved
//! with dynamic-array metadata. Measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic file written
//! without it: the first list came back #VALUE!, the second list matched our values.

use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

use crate::package::Package;
use crate::write_xlsx;
use crate::xml::El;

fn cell<'a>(sheet: &'a El, address: &str) -> &'a El {
    sheet.child("sheetData").unwrap().kids("row").flat_map(|r| r.kids("c")).find(|c| c.attr("r") == Some(address)).unwrap()
}

/// E1:E3 = 10,20,30, F1:F3 = 1,2,3, G1:G3 = a,bb,ccc; formula `i` goes in B(i + 17).
fn written(formulas: &[&str]) -> El {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for i in 0..3u32 {
        s.cells.set(CellRef::new(i, 4), Cell::value(Value::Number(f64::from(i + 1) * 10.0)));
        s.cells.set(CellRef::new(i, 5), Cell::value(Value::Number(f64::from(i + 1))));
        s.cells.set(CellRef::new(i, 6), Cell::value(Value::Text(["a", "bb", "ccc"][i as usize].into())));
    }
    for (i, f) in formulas.iter().enumerate() {
        s.cells.set(CellRef::new(i as u32 + 16, 1), Cell::formula(Formula::new(f)));
    }
    let bytes = write_xlsx(&wb).unwrap();
    let mut pkg = Package::open(&bytes).unwrap();
    pkg.read_xml("xl/worksheets/sheet1.xml").unwrap().unwrap()
}

#[test]
fn transpose_and_nested_value_lists_are_saved_dynamic() {
    let formulas = [
        "SUM(MMULT(TRANSPOSE(F1:F3),E1:E3))",
        "SUMPRODUCT(TRANSPOSE(F1:F3)*{1,1,1})",
        "SUM(MMULT(F1:F3,TRANSPOSE(F1:F3)))",
        "SUM(INDEX(TRANSPOSE(F1:F3),0))",
        "SUMPRODUCT(MMULT(TRANSPOSE(F1:F3),E1:E3))",
        "SUMPRODUCT(MAX(LEN(G1:G3)))",
    ];
    let sheet = written(&formulas);
    for (i, f) in formulas.iter().enumerate() {
        assert_eq!(cell(&sheet, &format!("B{}", i + 17)).attr("cm"), Some("1"), "{f} needs dynamic-array metadata");
    }
}

#[test]
fn measured_legacy_matches_stay_legacy() {
    let formulas = [
        "SUM(FREQUENCY(E1:E3,{15,25}))",
        "MAX(FREQUENCY(E1:E3,{15,25}))",
        "SUM(INDEX(E1:E3*F1:F3,0))",
        "SUM(SUMIF(G1:G3,{\"a\",\"ccc\"},E1:E3))",
        "SUM(SMALL(E1:E3,{1,2}))",
        "SUM(CHOOSE({1,2},E1,E2))",
        "LOOKUP(2,1/(E1:E3>15),G1:G3)",
        "SUMPRODUCT(LEN(G1:G3))",
        "MAX(INDEX(LEN(G1:G3),0))",
        "SUM(CHOOSE({1,2},E1:E3,F1:F3))",
        "AGGREGATE(14,6,E1:E3/(F1:F3>1),1)",
    ];
    let sheet = written(&formulas);
    for (i, f) in formulas.iter().enumerate() {
        assert_eq!(cell(&sheet, &format!("B{}", i + 17)).attr("cm"), None, "{f} stays a legacy formula");
    }
}
