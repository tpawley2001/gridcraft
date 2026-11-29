//! VDB with fractional start/end periods, as measured in Microsoft 365 Excel (en-US, CalculateFull) on a
//! synthetic probe workbook: cost 1000, salvage 100, life 5. When switching to straight line is allowed and
//! the start period is fractional, Excel slices the schedule at 0, f, f+1, ... (f = fractional part of start).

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
fn vdb_fractional_periods_match_excel() {
    let rows: &[(&str, f64)] = &[
        ("=VDB(1000,100,5,0,0.5)", 200.0),
        ("=VDB(1000,100,5,0,0.5,2,TRUE)", 200.0),
        ("=VDB(1000,100,5,0,0.5,10)", 450.0),
        ("=VDB(1000,100,5,0.25,0.75)", 180.0),
        ("=VDB(1000,100,5,0.25,0.75,2,TRUE)", 200.0),
        ("=VDB(1000,100,5,0.25,0.75,10)", 337.5),
        ("=VDB(1000,100,5,0.5,1)", 160.0),
        ("=VDB(1000,100,5,0.5,1,2,TRUE)", 200.0),
        ("=VDB(1000,100,5,0.5,1,10)", 225.0),
        ("=VDB(1000,100,5,0,1)", 400.0),
        ("=VDB(1000,100,5,0,1,2,TRUE)", 400.0),
        ("=VDB(1000,100,5,0,1,10)", 900.0),
        ("=VDB(1000,100,5,0.5,1.5)", 320.0),
        ("=VDB(1000,100,5,0.5,1.5,2,TRUE)", 320.0),
        ("=VDB(1000,100,5,0.5,1.5,10)", 450.0),
        ("=VDB(1000,100,5,1.5,2.5)", 192.0),
        ("=VDB(1000,100,5,1.5,2.5,2,TRUE)", 192.0),
        ("=VDB(1000,100,5,1.5,2.5,10)", 0.0),
        ("=VDB(1000,100,5,4.5,5)", 1.8400000000000034),
        ("=VDB(1000,100,5,4.5,5,2,TRUE)", 14.799999999999997),
        ("=VDB(1000,100,5,4.5,5,10)", 0.0),
    ];
    let mut bad = Vec::new();
    for &(f, want) in rows {
        match eval(f) {
            Value::Number(got) if (got - want).abs() <= 1e-9 * want.abs().max(1.0) => {}
            other => bad.push(format!("{f}: want {want}, got {other:?}")),
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
