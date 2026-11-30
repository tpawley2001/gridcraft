//! Under SUMPRODUCT, a value-list parameter (SUM, MAX, AVERAGE, ...) keeps the array context for operators, IF,
//! INDEX's array argument, reference functions and criteria functions; only a nested function's scalar parameter
//! (LEN, ABS, N, CHOOSE's values, TRANSPOSE) intersects its range. Measured in Microsoft 365 Excel (en-US,
//! CalculateFull) on a synthetic file written without dynamic-array metadata, formulas in B5:B34: the first list
//! gave the same values as the dynamic-array reading, the second list gave #VALUE!.

use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

use crate::package::Package;
use crate::xml::El;
use crate::{read_xlsx, write_xlsx};

fn cell<'a>(sheet: &'a El, address: &str) -> &'a El {
    sheet.child("sheetData").unwrap().kids("row").flat_map(|r| r.kids("c")).find(|c| c.attr("r") == Some(address)).unwrap()
}

/// E1:E3 = 10,20,30, F1:F3 = 1,2,3, G1:G3 = a,bb,ccc; formula `i` goes in B(i + 5).
fn saved(formulas: &[&str]) -> Vec<u8> {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for i in 0..3u32 {
        s.cells.set(CellRef::new(i, 4), Cell::value(Value::Number(f64::from(i + 1) * 10.0)));
        s.cells.set(CellRef::new(i, 5), Cell::value(Value::Number(f64::from(i + 1))));
        s.cells.set(CellRef::new(i, 6), Cell::value(Value::Text(["a", "bb", "ccc"][i as usize].into())));
    }
    for (i, f) in formulas.iter().enumerate() {
        s.cells.set(CellRef::new(i as u32 + 4, 1), Cell::formula(Formula::new(f)));
    }
    write_xlsx(&wb).unwrap()
}

fn sheet_xml(bytes: &[u8]) -> El {
    let mut pkg = Package::open(bytes).unwrap();
    pkg.read_xml("xl/worksheets/sheet1.xml").unwrap().unwrap()
}

const SAME_AS_DYNAMIC: [&str; 25] = [
    "SUMPRODUCT(MAX((E1:E3>15)*F1:F3))",
    "SUMPRODUCT(MAX(E1:E3*F1:F3))",
    "SUMPRODUCT(SUM(E1:E3*F1:F3))",
    "SUMPRODUCT(MIN(E1:E3+0))",
    "SUMPRODUCT(MAX(-E1:E3))",
    "SUMPRODUCT(COUNT(1/(E1:E3>15)))",
    "SUMPRODUCT(AVERAGE(E1:E3/F1:F3))",
    "SUMPRODUCT(MAX(INDEX(LEN(G1:G3),0)))",
    "SUMPRODUCT(MAX(E1:E3))",
    "SUMPRODUCT(MAX(IF(E1:E3>15,F1:F3)))",
    "SUMPRODUCT(LARGE(E1:E3*F1:F3,1))",
    "SUMPRODUCT(SUMIF(G1:G3,G1:G3,E1:E3))",
    "SUMPRODUCT(COUNTIF(G1:G3,G1:G3&\"\"))",
    "SUMPRODUCT(PRODUCT(F1:F3+1))",
    "SUMPRODUCT(MAX(--(G1:G3=\"bb\")))",
    "SUMPRODUCT(MAX((E1:E3)))",
    "SUMPRODUCT(MAX(OFFSET(E1,0,0,3)*1))",
    "SUMPRODUCT(COUNTA(E1:E3&\"\"))",
    "SUMPRODUCT(MAX(E1:E3*F1:F3),1)",
    "SUMPRODUCT(SUM(E1:E3)*F1:F3)",
    "SUMPRODUCT((MAX(E1:E3*F1:F3)>50)*1)",
    "SUMPRODUCT(MAX(ROW(E1:E3)))",
    "SUMPRODUCT(STDEV(E1:E3*1))",
    "SUMPRODUCT(MEDIAN(E1:E3*F1:F3))",
    "SUMPRODUCT(AND(E1:E3>5))",
];

const LEGACY_VALUE_ERROR: [&str; 6] = [
    "SUMPRODUCT(SUM(LEN(G1:G3)))",
    "SUMPRODUCT(MAX(CHOOSE(1,E1:E3*F1:F3)))",
    "SUMPRODUCT(MAX(ABS(E1:E3-21)))",
    "SUMPRODUCT(MAX(N(+E1:E3)))",
    "SUMPRODUCT(SUM(TRANSPOSE(F1:F3)))",
    "SUMPRODUCT(MAX(LEN(G1:G3)))",
];

#[test]
fn operators_under_value_lists_stay_legacy() {
    let bytes = saved(&SAME_AS_DYNAMIC);
    let sheet = sheet_xml(&bytes);
    let mut bad = Vec::new();
    for (i, f) in SAME_AS_DYNAMIC.iter().enumerate() {
        if cell(&sheet, &format!("B{}", i + 5)).attr("cm").is_some() {
            bad.push(format!("{f}: saved with dynamic-array metadata, Excel's legacy reading gives the same value"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows:\n{}", bad.len(), SAME_AS_DYNAMIC.len(), bad.join("\n"));
}

#[test]
fn legacy_reading_inserts_no_intersection_for_operators() {
    let (back, _) = read_xlsx(&saved(&SAME_AS_DYNAMIC)).unwrap();
    let sh = back.sheet(0).unwrap();
    let mut bad = Vec::new();
    for (i, f) in SAME_AS_DYNAMIC.iter().enumerate() {
        let formula = sh.cell(CellRef::new(i as u32 + 4, 1)).and_then(|c| c.formula.as_ref()).unwrap();
        if formula.text.contains('@') {
            bad.push(format!("{f}: read back as {}", formula.text));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows:\n{}", bad.len(), SAME_AS_DYNAMIC.len(), bad.join("\n"));
}

#[test]
fn nested_scalar_parameters_are_saved_dynamic() {
    let sheet = sheet_xml(&saved(&LEGACY_VALUE_ERROR));
    for (i, f) in LEGACY_VALUE_ERROR.iter().enumerate() {
        assert_eq!(cell(&sheet, &format!("B{}", i + 5)).attr("cm"), Some("1"), "{f}: Excel's legacy reading is #VALUE!");
    }
}
