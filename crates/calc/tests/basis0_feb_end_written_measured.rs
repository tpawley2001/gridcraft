//! Basis 0 (US 30/360) from the end of February to a 31st counts the 31st as Excel does: the 31 -> 30 rule
//! looks at the start day as written. Expected results measured in Microsoft 365 Excel (en-US, 1900 date
//! system, CalculateFull) on synthetic probe workbooks (calcprobes1111n/1111p); no workbook bytes are embedded.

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

#[test]
fn basis0_feb_end_to_31st_matches_excel() {
    let rows: &[(&str, f64)] = &[
        ("=DISC(DATE(2024,2,29),DATE(2030,8,31),97.975,100,0)", 0.0031140538231525143),
        ("=INTRATE(DATE(2024,2,29),DATE(2030,8,31),1000000,1014420,0)", 0.0022175138829560017),
        ("=RECEIVED(DATE(2024,2,29),DATE(2030,8,31),1000000,0.0575,0)", 1597213.7493483592),
        ("=PRICEDISC(DATE(2024,2,29),DATE(2030,8,31),0.0525,100,0)", 65.86041666666667),
        ("=YIELDDISC(DATE(2024,2,29),DATE(2030,8,31),99.795,100,0)", 0.0003158974830482771),
        ("=AMORDEGRC(2400,DATE(2024,2,29),DATE(2024,12,31),300,0,0.15,0)", 753.0),
        ("=AMORDEGRC(2400,DATE(2024,2,29),DATE(2024,12,31),300,1,0.15,0)", 618.0),
        ("=AMORLINC(2400,DATE(2024,2,29),DATE(2024,12,31),300,0,0.15,0)", 301.0),
        ("=AMORDEGRC(2400,DATE(2023,2,28),DATE(2023,12,31),300,0,0.15,0)", 753.0),
        ("=AMORDEGRC(2400,DATE(2023,2,28),DATE(2023,12,31),300,1,0.15,0)", 618.0),
        ("=AMORLINC(2400,DATE(2023,2,28),DATE(2023,12,31),300,0,0.15,0)", 301.0),
        ("=AMORDEGRC(2400,DATE(2020,2,29),DATE(2020,12,31),300,0,0.15,0)", 753.0),
        ("=AMORDEGRC(2400,DATE(2020,2,29),DATE(2020,12,31),300,1,0.15,0)", 618.0),
        ("=AMORLINC(2400,DATE(2020,2,29),DATE(2020,12,31),300,0,0.15,0)", 301.0),
    ];
    let mut failures = Vec::new();
    for (formula, want) in rows {
        let got = eval(formula);
        let ok = matches!(got, Value::Number(n) if (n - want).abs() <= 1e-12 * want.abs().max(1.0));
        if !ok {
            failures.push(format!("{formula}: got {got:?}, Excel {want}"));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
}
