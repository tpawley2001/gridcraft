//! F.INV.RT, FINV and F.INV with probabilities far into the tails. `FINV(1E-300,2,3)` (and the kept rows) were
//! measured in Microsoft 365 Excel (en-US, CalculateFull); the other expected values are the exact closed forms of
//! the F distribution when one degree of freedom is 2 (the measured row agrees with its closed form to 1e-14).

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 1);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn f_inv_extreme_tails_match_excel() {
    let rows = [
        ("=FINV(1E-300,2,3)", 1.499_999_999_999_948_1e200),
        ("=F.INV.RT(1E-300,2,3)", 1.499_999_999_999_961_7e200),
        ("=F.INV.RT(1E-100,2,3)", 6.962_383_250_419_109e66),
        ("=F.INV.RT(1E-200,2,3)", 3.231_652_035_047_770_5e133),
        ("=F.INV(1E-100,2,3)", 1e-100),
        ("=F.INV(1E-300,2,3)", 1e-300),
        ("=F.INV.RT(1E-300,4,2)", 1e300),
        ("=F.INV(1E-300,4,2)", 5e-151),
        ("=FINV(1,2,3)", 0.0),
        ("=FINV(0.5,1,1)", 1.0),
    ];
    let mut bad = Vec::new();
    for (f, want) in &rows {
        let got = eval(f);
        let ok = match got {
            Value::Number(n) => (n - want).abs() <= 1e-12 * want.abs(),
            _ => false,
        };
        if !ok {
            bad.push(format!("{f}: got {got:?}, expected {want:e}"));
        }
    }
    if eval("=FINV(0,2,3)") != Value::Error(CellError::Num) {
        bad.push("=FINV(0,2,3): expected #NUM!".into());
    }
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
}
