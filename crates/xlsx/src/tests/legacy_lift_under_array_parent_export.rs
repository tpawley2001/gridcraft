//! A single-value parameter that is lifted over an array (TEXTSPLIT's text given an array constant, SWITCH's
//! expression given a range) under an array-evaluating parent (ROWS, COLUMNS, ARRAYTOTEXT) is read differently by
//! legacy Excel. Measured in Microsoft 365 Excel on files written without dynamic-array metadata (G1:G3 = 2, 4, 4):
//! `ROWS(TEXTSPLIT({"a,b";"c,d"},","))&"x"&COLUMNS(..)` came back `1x2` (ours `2x1`),
//! `ARRAYTOTEXT(TEXTSPLIT({"a,b";"c,d"},","),1)` came back `{"a","b"}` (ours `{"a";"c"}`) and
//! `ROWS`/`COLUMNS` of `SWITCH(G1:G3,4,..)` came back #VALUE!. Such formulas need dynamic-array metadata;
//! `SWITCH(G1:G1,2,"one")` and `SUM(SWITCH({2,4},4,1,0))` came back as ours with a legacy save.

use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

use crate::package::Package;
use crate::write_xlsx;
use crate::xml::El;

fn cell<'a>(sheet: &'a El, address: &str) -> &'a El {
    sheet.child("sheetData").unwrap().kids("row").flat_map(|r| r.kids("c")).find(|c| c.attr("r") == Some(address)).unwrap()
}

/// G1:G3 = 2, 4, 4 and E1:E3 = 10, 20, 30; formula `i` goes in B(i + 10), below the data rows.
fn written(formulas: &[&str]) -> El {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for (i, v) in [2.0, 4.0, 4.0].into_iter().enumerate() {
        s.cells.set(CellRef::new(i as u32, 6), Cell::value(Value::Number(v)));
    }
    for (i, v) in [10.0, 20.0, 30.0].into_iter().enumerate() {
        s.cells.set(CellRef::new(i as u32, 4), Cell::value(Value::Number(v)));
    }
    for (i, f) in formulas.iter().enumerate() {
        s.cells.set(CellRef::new(i as u32 + 9, 1), Cell::formula(Formula::new(f)));
    }
    let bytes = write_xlsx(&wb).unwrap();
    let mut pkg = Package::open(&bytes).unwrap();
    pkg.read_xml("xl/worksheets/sheet1.xml").unwrap().unwrap()
}

#[test]
fn lifted_single_value_parameters_under_array_parents_are_saved_dynamic() {
    let formulas = [
        r#"ROWS(TEXTSPLIT({"a,b";"c,d"},","))&"x"&COLUMNS(TEXTSPLIT({"a,b";"c,d"},","))"#,
        r#"ARRAYTOTEXT(TEXTSPLIT({"a,b";"c,d"},","),1)"#,
        "ROWS(SWITCH(G1:G3,4,{1,2,3},0))",
        "COLUMNS(SWITCH(G1:G3,4,{1,2,3},0))",
        "ROWS(SWITCH(G1:G3,4,G1:G2,0))",
    ];
    let sheet = written(&formulas);
    for (i, f) in formulas.iter().enumerate() {
        assert_eq!(cell(&sheet, &format!("B{}", i + 10)).attr("cm"), Some("1"), "{f} needs dynamic-array metadata");
    }
}

#[test]
fn controls_stay_legacy() {
    let formulas = [r#"SWITCH(G1:G1,2,"one")"#, "SUM(SWITCH({2,4},4,1,0))", "ROWS(E1:E3)"];
    let sheet = written(&formulas);
    for (i, f) in formulas.iter().enumerate() {
        assert_eq!(cell(&sheet, &format!("B{}", i + 10)).attr("cm"), None, "{f} stays a legacy formula");
    }
}
