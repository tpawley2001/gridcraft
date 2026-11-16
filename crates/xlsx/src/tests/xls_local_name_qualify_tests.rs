//! A PtgName token points at one Lbl record by index, whatever its scope. When the name is
//! local to another sheet than the formula's, the imported formula text must carry that sheet
//! (`Defs!Loc`), or it would look the name up on its own sheet and calculate to `#NAME?`.

use gridcraft_core::CellRef;

use super::xls_tests::{bof, cat, cell, compound, eof, rec, u16s};
use crate::read_xls;

/// Lbl (0x0018) with workbook scope (`itab` 0) or local to the one-based sheet `itab`.
fn lbl(name: &str, itab: u16, rgce: &[u8]) -> Vec<u8> {
    rec(0x0018, &cat(&[&u16s(&[0]), &[0, name.len() as u8], &u16s(&[rgce.len() as u16, 0, itab]), &[0; 4], &[0], name.as_bytes(), rgce]))
}

/// PtgRef3d through XTI `xti`, absolute row and column.
fn ref3d(xti: u16, r: u16, c: u16) -> Vec<u8> {
    cat(&[&[0x3A], &xti.to_le_bytes(), &u16s(&[r, c])])
}

/// PtgName (value class) with a one-based name index.
fn name_ptg(i: u32) -> Vec<u8> {
    cat(&[&[0x43], &i.to_le_bytes()])
}

fn int(n: u16) -> Vec<u8> {
    cat(&[&[0x1E], &n.to_le_bytes()])
}

/// FORMULA record with a cached 0.
fn formula(r: u16, c: u16, rgce: &[u8]) -> Vec<u8> {
    let p = cat(&[&cell(r, c, 0), &0f64.to_le_bytes(), &[0; 6], &(rgce.len() as u16).to_le_bytes(), rgce]);
    rec(0x0006, &p)
}

fn boundsheet(pos: u32, name: &str) -> Vec<u8> {
    rec(0x0085, &cat(&[&pos.to_le_bytes(), &[0, 0, name.len() as u8, 0], name.as_bytes()]))
}

/// Sheets: 0 "Uses", 1 "My Defs" (a space, so it is quoted). XTI 0 = Uses, 1 = My Defs.
/// Names: 1 Glob (workbook) = 'My Defs'!$B$2; 2 Loc (local to My Defs) = 'My Defs'!$A$1;
/// 3 Twice (workbook) = Loc*2; 4 Own (local to Uses) = Uses!$A$5.
/// Uses: A1 = Loc, A2 = Glob, A3 = Loc+Own. My Defs: A2 = Loc, A3 = Own.
fn workbook() -> gridcraft_model::Workbook {
    let twice = cat(&[&name_ptg(2), &int(2), &[0x05]]);
    let globals = |p0: u32, p1: u32| {
        cat(&[
            &bof(0x0005),
            &boundsheet(p0, "Uses"),
            &boundsheet(p1, "My Defs"),
            &rec(0x01AE, &u16s(&[2, 0x0401])),
            &rec(0x0017, &cat(&[&u16s(&[2]), &u16s(&[0, 0, 0]), &u16s(&[0, 1, 1])])),
            &lbl("Glob", 0, &ref3d(1, 1, 1)),
            &lbl("Loc", 2, &ref3d(1, 0, 0)),
            &lbl("Twice", 0, &twice),
            &lbl("Own", 1, &ref3d(0, 4, 0)),
            &eof(),
        ])
    };
    let loc_plus_own = cat(&[&name_ptg(2), &name_ptg(4), &[0x03]]);
    let uses = cat(&[
        &bof(0x0010),
        &formula(0, 0, &name_ptg(2)),
        &formula(1, 0, &name_ptg(1)),
        &formula(2, 0, &loc_plus_own),
        &rec(0x0203, &cat(&[&cell(4, 0, 0), &5.0f64.to_le_bytes()])),
        &eof(),
    ]);
    let defs = cat(&[
        &bof(0x0010),
        &rec(0x0203, &cat(&[&cell(0, 0, 0), &7.0f64.to_le_bytes()])),
        &formula(1, 0, &name_ptg(2)),
        &formula(2, 0, &name_ptg(4)),
        &eof(),
    ]);
    let len = globals(0, 0).len() as u32;
    let p1 = len + uses.len() as u32;
    read_xls(&compound("Workbook", &cat(&[&globals(len, p1), &uses, &defs]))).unwrap().0
}

fn ftext(wb: &gridcraft_model::Workbook, sheet: usize, a1: &str) -> Option<String> {
    wb.sheets[sheet].cell(CellRef::parse(a1).unwrap()).and_then(|c| c.formula.as_ref()).map(|f| f.text.clone())
}

#[test]
fn a_name_local_to_another_sheet_is_qualified_with_that_sheet() {
    let wb = workbook();
    assert_eq!(ftext(&wb, 0, "A1").as_deref(), Some("'My Defs'!Loc"));
    assert_eq!(ftext(&wb, 0, "A3").as_deref(), Some("'My Defs'!Loc+Own"));
    assert_eq!(ftext(&wb, 1, "A3").as_deref(), Some("Uses!Own"));
}

#[test]
fn workbook_names_and_names_local_to_the_formula_sheet_stay_bare() {
    let wb = workbook();
    assert_eq!(ftext(&wb, 0, "A2").as_deref(), Some("Glob"));
    assert_eq!(ftext(&wb, 1, "A2").as_deref(), Some("Loc"));
}

#[test]
fn a_workbook_name_using_a_sheet_local_name_qualifies_it() {
    let wb = workbook();
    let twice = wb.names.iter().find(|n| n.name == "Twice").map(|n| n.formula.as_str());
    assert_eq!(twice, Some("'My Defs'!Loc*2"));
}
