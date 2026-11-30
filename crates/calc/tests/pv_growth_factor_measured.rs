//! PV and FV form the growth factor (1+rate)^nper by square-and-multiply when nper is a whole number, which
//! decides the last bits (and, for a tiny rate, the 9th digit). Expected values were measured in Microsoft 365
//! Excel (en-US, CalculateFull) and are compared exactly.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 1);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn pv_and_fv_growth_factor_matches_excel_bit_for_bit() {
    let rows = [
        ("=PV(1E-10,360,-1000)", 360_000.021_267_423_64),
        ("=PV(0.05,10,-100)", 772.173_492_918_481_3),
        ("=PV(0.05,-10,-100)", -1_257.789_253_554_883),
        ("=PV(-0.5,10,-100,0,1)", 102_300.0),
        ("=PV(0.05,0,-100,50)", -50.0),
        ("=FV(1E-12,360,100000)", -36_003_200.420_964_28),
        ("=FV(-0.5,10,1000)", -1_998.046_875),
        ("=FV(-1,2,100)", -100.0),
    ];
    let mut bad = Vec::new();
    for (f, want) in &rows {
        let got = eval(f);
        if got != Value::Number(*want) {
            bad.push(format!("{f}: got {got:?}, expected {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
}
