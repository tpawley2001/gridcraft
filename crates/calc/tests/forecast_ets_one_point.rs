//! FORECAST.ETS, FORECAST.ETS.CONFINT, FORECAST.ETS.SEASONALITY and FORECAST.ETS.STAT with a single data point are
//! #DIV/0!. Every expected value was measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe.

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
fn forecast_ets_one_point_matches_excel() {
    let rows = [
        ("=FORECAST.ETS(1,{1},{1})", Value::Error(CellError::Div0)),
        ("=FORECAST.ETS(1,1,1)", Value::Error(CellError::Div0)),
        ("=FORECAST.ETS(2,{5},{1})", Value::Error(CellError::Div0)),
        ("=FORECAST.ETS.CONFINT(1,{1},{1})", Value::Error(CellError::Div0)),
        ("=FORECAST.ETS.SEASONALITY({1},{1})", Value::Error(CellError::Div0)),
        ("=FORECAST.ETS.STAT({1},{1},8)", Value::Error(CellError::Div0)),
        ("=FORECAST.ETS.STAT({1,2,3},{1,2,3},9)", Value::Error(CellError::Num)),
        ("=FORECAST.ETS(3,{1,2},{1,2})", Value::Number(3.0)),
        ("=FORECAST.ETS.SEASONALITY({1,2},{1,2})", Value::Number(0.0)),
    ];
    let mut bad = Vec::new();
    for (f, want) in &rows {
        let got = eval(f);
        if got != *want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
