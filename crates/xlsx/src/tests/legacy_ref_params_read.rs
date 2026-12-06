//! A legacy FORMULATEXT/ISFORMULA of a multi-cell reference, and a one-item array constant as OFFSET's or
//! INDIRECT's position or address, read with the `@` that keeps Excel's legacy value (top-left cell; a
//! reference), and the same formula typed without `@` is saved with dynamic-array metadata, so Excel lifts it.

use gridcraft_core::CellRef;
use gridcraft_model::{Cell, Formula, Workbook};

const FORMULAS: [&str; 5] = ["FORMULATEXT(L1:L3)", "ISFORMULA(K1:K3)", "OFFSET(U1,{2},0)", "ISREF(OFFSET(U1,{2},0))", "SHEET(INDIRECT({\"U2\"}))"];

fn sheet_with(text: &str) -> (Workbook, CellRef) {
    let mut wb = Workbook::new();
    let at = CellRef::new(99, 1);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(text)));
    (wb, at)
}

#[test]
fn read_with_the_implied_at() {
    for f in FORMULAS {
        let (mut wb, at) = sheet_with(f);
        crate::array_formula::apply_legacy(&mut wb, vec![(0, vec![at])], crate::FunctionInfo::default());
        let read = wb.sheet(0).unwrap().cell(at).unwrap().formula.as_ref().unwrap().text.clone();
        assert!(read.contains('@'), "{f} read as {read}");
    }
}

#[test]
fn typed_without_at_saves_as_dynamic() {
    for f in FORMULAS {
        let (wb, at) = sheet_with(f);
        let formula = wb.sheet(0).unwrap().cell(at).unwrap().formula.clone().unwrap();
        let mut names = crate::array_formula::NameCache::default();
        let export = crate::array_formula::export(&wb, 0, at, &formula, crate::FunctionInfo::default(), &mut names);
        assert!(matches!(export, crate::array_formula::Export::Dynamic), "{f} not saved as dynamic");
    }
}

#[test]
fn read_formula_saves_back_as_its_legacy_text() {
    for f in FORMULAS {
        let (mut wb, at) = sheet_with(f);
        crate::array_formula::apply_legacy(&mut wb, vec![(0, vec![at])], crate::FunctionInfo::default());
        let formula = wb.sheet(0).unwrap().cell(at).unwrap().formula.clone().unwrap();
        let mut names = crate::array_formula::NameCache::default();
        let export = crate::array_formula::export(&wb, 0, at, &formula, crate::FunctionInfo::default(), &mut names);
        let saved = match export {
            crate::array_formula::Export::Legacy(e) => gridcraft_formula::print(&e),
            crate::array_formula::Export::Dynamic => "(dynamic)".into(),
            crate::array_formula::Export::Unchanged => "(unchanged)".into(),
        };
        assert_eq!(saved, gridcraft_formula::print(&gridcraft_formula::parse(f).unwrap()), "{f}");
    }
}
