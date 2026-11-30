//! ODDFPRICE/ODDFYIELD with a long odd first period. Values measured in Microsoft 365 Excel
//! (en-US, CalculateFull). In a long first period Excel discounts from settlement to the next
//! quasi-coupon date, not to the first coupon, when settlement lies before the last quasi period.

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

fn check(rows: &[(&str, f64, f64)]) -> Vec<String> {
    let mut bad = Vec::new();
    for (f, want, rel) in rows {
        let got = eval(f);
        let ok = match got {
            Value::Number(n) => (n - want).abs() <= rel * want.abs(),
            _ => false,
        };
        if !ok {
            bad.push(format!("{f}: got {got:?}, expected {want:e}"));
        }
    }
    bad
}

#[test]
fn long_first_period_settlement_two_quasi_periods_before_first_coupon() {
    // Quarterly, issue 2006-10-15, first coupon 2009-03-01, settlement 2008-11-11 (one whole
    // quasi period, 2008-12-01..2009-03-01, between settlement's period and the first coupon).
    let bad = check(&[
        ("=ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,1)", 113.35589787619001, 1e-13),
        // ODDFYIELD inverts the same price.
        ("=ODDFYIELD(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,113.35589787619001,100,4,1)", 0.0625, 1e-9),
    ]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn settlement_in_last_quasi_period_keeps_excel_values() {
    // All measured; they already match and must not move.
    let bad = check(&[
        ("=ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2008,1,15),DATE(2009,3,1),0.0785,0.0625,100,2,1)", 113.48894083961049, 1e-13),
        ("=ODDFYIELD(DATE(2008,11,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,84.5,100,2,1)", 0.10039536851814648, 1e-9),
        ("=ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2008,10,15),DATE(2009,3,1),7.85%,6.25%,100,2,4)", 113.59920582823824, 1e-13),
        ("=ODDFPRICE(DATE(2023,3,15),DATE(2025,7,1),DATE(2022,1,1),DATE(2023,7,1),0.05,0.04,100,2,1)", 102.11047568809803, 1e-13),
        ("=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),0.05,0.04,100,4,1)", 100.75149091528777, 1e-13),
        ("=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),0.05,0.04,100,4,0)", 100.75640446264788, 1e-13),
        ("=ODDFYIELD(DATE(2008,11,11),DATE(2021,3,1),DATE(2008,10,15),DATE(2009,3,1),7.85%,84.5,100,2,0)", 0.10076530248005536, 1e-10),
    ]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
}
