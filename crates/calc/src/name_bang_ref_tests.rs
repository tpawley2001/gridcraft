//! A defined name whose formula is a bang reference (`!$B$2`, [MS-XLSX] 2.2.2.5) reads the sheet of
//! the cell that uses it, as names read from .xls same-sheet links are written.

use std::sync::Arc;

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, DefinedName, Formula, Sheet, Workbook};

use crate::Calc;

fn c(s: &str) -> CellRef {
    CellRef::parse(s).unwrap()
}

struct T {
    wb: Workbook,
    calc: Calc,
}

impl T {
    /// Sheet1 with 1 and 2 in B2:B3, Sheet2 with 10 and 20, and workbook names over bang references.
    fn new() -> T {
        let mut wb = Workbook::new();
        wb.sheets.clear();
        for (name, nums) in [("Sheet1", [1.0, 2.0]), ("Sheet2", [10.0, 20.0])] {
            let mut sheet = Sheet::new(name);
            sheet.set_value(c("B2"), Value::Number(nums[0]));
            sheet.set_value(c("B3"), Value::Number(nums[1]));
            wb.sheets.push(Arc::new(sheet));
        }
        for (name, formula) in [("Cell", "!$B$2"), ("Pair", "!$B$2:$B$3"), ("Total", "SUM(!$B$2:$B$3)"), ("Gone", "!#REF!")] {
            wb.names.push(DefinedName { name: name.into(), scope: None, formula: formula.into(), comment: String::new(), hidden: false });
        }
        let mut calc = Calc::new();
        calc.rebuild(&wb);
        T { wb, calc }
    }
    fn set(&mut self, sheet: usize, at: &str, input: &str) {
        let cell = if input.starts_with('=') { Cell::formula(Formula::new(input)) } else { Cell::value(Value::Number(input.parse().unwrap())) };
        self.wb.sheet_mut(sheet).unwrap().cells.set(c(at), cell);
        self.calc.cells_changed(&mut self.wb, &[(sheet, c(at))]);
    }
    fn get(&self, sheet: usize, at: &str) -> Value {
        self.wb.sheet(sheet).unwrap().value(c(at))
    }
}

#[test]
fn a_bang_name_reads_the_sheet_that_uses_it() {
    let mut t = T::new();
    for sheet in [0, 1] {
        t.set(sheet, "C1", "=Cell");
        t.set(sheet, "C2", "=SUM(Pair)");
        t.set(sheet, "C3", "=Total");
    }
    assert_eq!(t.get(0, "C1"), t.get(0, "B2"));
    assert_eq!(t.get(1, "C1"), t.get(1, "B2"));
    assert_ne!(t.get(0, "C1"), t.get(1, "C1"));
    for sheet in [0, 1] {
        assert_eq!(t.get(sheet, "C2"), t.get(sheet, "C3"));
    }
    assert_ne!(t.get(0, "C3"), t.get(1, "C3"));
}

#[test]
fn a_bang_name_recalculates_when_its_cell_on_the_using_sheet_changes() {
    let mut t = T::new();
    t.set(1, "C1", "=Cell");
    let before = t.get(1, "C1");
    t.set(1, "B2", "99");
    assert_ne!(t.get(1, "C1"), before);
    assert_eq!(t.get(1, "C1"), t.get(1, "B2"));
}

#[test]
fn a_bang_ref_error_name_is_ref() {
    let mut t = T::new();
    t.set(1, "C1", "=Gone");
    assert_eq!(t.get(1, "C1"), Value::Error(CellError::Ref));
}
