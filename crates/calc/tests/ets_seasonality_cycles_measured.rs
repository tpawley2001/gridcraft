//! FORECAST.ETS.SEASONALITY on exactly periodic series seen 2, 2.5, 3 and 4 times (periods 12, 6
//! and 4, with and without a linear trend). Expected periods were measured in Microsoft 365 Excel
//! (en-US, CalculateFull) on a synthetic probe workbook (calcprobes1127b, 2026-11-27); no workbook
//! bytes are embedded.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

struct Case {
    period: usize,
    n: usize,
    trend: f64,
    spike: bool,
    excel: f64,
}

fn wave(period: usize) -> &'static [f64] {
    match period {
        12 => &[0.0, 6.0, 11.0, 14.0, 12.0, 7.0, 1.0, -5.0, -10.0, -13.0, -11.0, -6.0],
        6 => &[0.0, 9.0, 12.0, 4.0, -8.0, -11.0],
        _ => &[0.0, 10.0, 3.0, -9.0],
    }
}

fn seasonality(c: &Case) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for t in 0..c.n {
        let y = if c.spike { 100.0 + if t % 12 == 0 { 50.0 } else { 0.0 } } else { 100.0 + c.trend * t as f64 + wave(c.period)[t % c.period] };
        let r = u32::try_from(t).unwrap();
        sheet.cells.set(CellRef::new(r, 2), Cell::value(Value::Number(y)));
        sheet.cells.set(CellRef::new(r, 3), Cell::value(Value::Number(t as f64 + 1.0)));
    }
    let at = CellRef::new(0, 0);
    let f = format!("=FORECAST.ETS.SEASONALITY(C1:C{n},D1:D{n})", n = c.n);
    sheet.cells.set(at, Cell::formula(Formula::new(&f)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn ets_seasonality_cycle_count_matches_excel() {
    let cases = [
        Case { period: 12, n: 24, trend: 1.0, spike: false, excel: 0.0 },
        Case { period: 12, n: 24, trend: 0.0, spike: false, excel: 0.0 },
        Case { period: 12, n: 30, trend: 1.0, spike: false, excel: 12.0 },
        Case { period: 12, n: 30, trend: 0.0, spike: false, excel: 12.0 },
        Case { period: 12, n: 36, trend: 1.0, spike: false, excel: 12.0 },
        Case { period: 12, n: 36, trend: 0.0, spike: false, excel: 12.0 },
        Case { period: 12, n: 48, trend: 1.0, spike: false, excel: 12.0 },
        Case { period: 12, n: 48, trend: 0.0, spike: false, excel: 12.0 },
        Case { period: 6, n: 12, trend: 1.0, spike: false, excel: 0.0 },
        Case { period: 6, n: 12, trend: 0.0, spike: false, excel: 0.0 },
        Case { period: 6, n: 15, trend: 1.0, spike: false, excel: 6.0 },
        Case { period: 6, n: 15, trend: 0.0, spike: false, excel: 6.0 },
        Case { period: 6, n: 18, trend: 1.0, spike: false, excel: 6.0 },
        Case { period: 6, n: 18, trend: 0.0, spike: false, excel: 6.0 },
        Case { period: 6, n: 24, trend: 1.0, spike: false, excel: 6.0 },
        Case { period: 6, n: 24, trend: 0.0, spike: false, excel: 6.0 },
        Case { period: 4, n: 8, trend: 1.0, spike: false, excel: 0.0 },
        Case { period: 4, n: 8, trend: 0.0, spike: false, excel: 0.0 },
        Case { period: 4, n: 10, trend: 1.0, spike: false, excel: 0.0 },
        Case { period: 4, n: 10, trend: 0.0, spike: false, excel: 0.0 },
        Case { period: 4, n: 12, trend: 1.0, spike: false, excel: 4.0 },
        Case { period: 4, n: 12, trend: 0.0, spike: false, excel: 4.0 },
        Case { period: 4, n: 16, trend: 1.0, spike: false, excel: 4.0 },
        Case { period: 4, n: 16, trend: 0.0, spike: false, excel: 4.0 },
        Case { period: 12, n: 24, trend: 0.0, spike: true, excel: 0.0 },
    ];
    let mut failures = Vec::new();
    for c in &cases {
        let got = seasonality(c);
        if got != Value::Number(c.excel) {
            failures.push(format!("period {} n {} trend {} spike {}: expected {}, got {got:?}", c.period, c.n, c.trend, c.spike, c.excel));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
}
