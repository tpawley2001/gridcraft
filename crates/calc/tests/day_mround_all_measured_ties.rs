//! MROUND results measured in Excel, including binary near-ties. Synthetic formulas only.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

const NUMBERS: &[(&str, f64)] = &[
    ("=MROUND(-7,-2)", -8.0),
    ("=MROUND(5,2)", 6.0),
    ("=MROUND(1.15,0.1)", 1.2000000000000002),
    ("=MROUND(6.05,0.1)", 6.0),
    ("=MROUND(-5,-2)", -6.0),
    ("=MROUND(5,0)", 0.0),
    ("=MROUND(7.5,5)", 10.0),
    ("=MROUND(2.5,5)", 5.0),
    ("=MROUND(12.5,5)", 15.0),
    ("=MROUND(-2.5,-5)", -5.0),
    ("=MROUND(1.3,0.2)", 1.4000000000000001),
    ("=MROUND(0.15,0.1)", 0.2),
    ("=MROUND(2.6749999999999998,0.01)", 2.68),
];

#[test]
fn mround_reproduces_every_measured_excel_result_exactly() {
    for &(formula, expected) in NUMBERS {
        match eval(formula) {
            Value::Number(v) => assert_eq!(v.to_bits(), expected.to_bits(), "{formula}: got {v:?}, want {expected:?}"),
            other => panic!("{formula}: got {other:?}, want {expected}"),
        }
    }
}

#[test]
fn mround_sign_mismatch_is_num_error() {
    for formula in ["=MROUND(7,-2)", "=MROUND(5,-2)", "=MROUND(-5,2)"] {
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NUM!", "{formula}"),
            other => panic!("{formula}: got {other:?}, want #NUM!"),
        }
    }
}

#[test]
fn mround_cell_reference_near_tie_matches_excel() {
    // The input arrives as a stored cell value, as in a real sheet.
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(1, 4), Cell::formula(Formula::new("=2.6749999999999998")));
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new("=MROUND(E2,0.01)")));
    Calc::new().recalc_all(&mut wb);
    assert_eq!(wb.sheet(0).unwrap().value(at), Value::Number(2.68));
}
