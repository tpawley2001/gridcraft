//! The reader side of `legacy_lift_under_array_parent_export.rs`: a legacy formula with TEXTSPLIT's text or SWITCH's
//! expression given several values under ROWS, COLUMNS or ARRAYTOTEXT reads with the `@` legacy Excel implies there,
//! so it calculates Excel's legacy value; SWITCH lifted over an array constant under SUM reads unchanged.

use gridcraft_core::CellRef;
use gridcraft_model::{Cell, Formula, Workbook};

/// The formula as the reader leaves it when a file holds it without dynamic-array metadata, in B10.
fn read_legacy(text: &str) -> String {
    let mut wb = Workbook::new();
    let at = CellRef::new(9, 1);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(text)));
    crate::array_formula::apply_legacy(&mut wb, vec![(0, vec![at])], crate::FunctionInfo::default());
    wb.sheet(0).unwrap().cell(at).unwrap().formula.as_ref().unwrap().text.clone()
}

#[test]
fn lifted_single_value_parameters_under_array_parents_read_intersected() {
    for f in [r#"ROWS(TEXTSPLIT({"a,b";"c,d"},","))"#, r#"ARRAYTOTEXT(TEXTSPLIT({"a,b";"c,d"},","),1)"#, "ROWS(SWITCH(G1:G3,4,G1:G2,0))"] {
        let read = read_legacy(f);
        assert!(read.contains('@'), "{f} read as {read}");
    }
}

#[test]
fn switch_lifted_under_sum_reads_unchanged() {
    for f in ["SUM(SWITCH({2,4},4,1,0))", r#"SWITCH(G1:G1,2,"one")"#] {
        let read = read_legacy(f);
        assert!(!read.contains('@'), "{f} read as {read}");
    }
}

#[test]
fn switch_and_ifs_results_pass_references_through() {
    for f in
        ["SUM(SWITCH(1,1,P2:P5))", "AREAS(IFS(TRUE,(P2,P5)))", "AREAS(SWITCH(9,1,P2,(P2,P5)))", "SUM(SWITCH(1,1,P2:P5)*1)", "SUM(IFS(TRUE,P2:P5)*1)"]
    {
        let read = read_legacy(f);
        assert!(!read.contains('@'), "{f} read as {read}");
    }
    // The match values and conditions take one value; a bare result is the cell's and intersected.
    for f in ["SUM(SWITCH(1,P2:P5,P2:P5))", "SUM(IFS(P2:P5,P2:P5))", "SWITCH(1,1,P2:P5)", "IFS(TRUE,P2:P5)"] {
        let read = read_legacy(f);
        assert!(read.contains('@'), "{f} read as {read}");
    }
}
