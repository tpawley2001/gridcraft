//! F.DIST / F.DIST.RT / FDIST with a huge degree of freedom (1E6..1E10), as measured in Microsoft 365 Excel (en-US,
//! CalculateFull) on a synthetic probe workbook. Excel's results agree with 60-digit arithmetic to ~1e-15, so the
//! tolerance is 1e-12 relative. Formulas only.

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
fn f_distribution_keeps_full_precision_for_huge_degrees_of_freedom() {
    let rows: &[(&str, f64)] = &[
        ("=FDIST(1,1,1000000)", 0.317310749833578),
        ("=F.DIST.RT(1,1,1000000)", 0.317310749833578),
        ("=F.DIST(1,1,1000000,TRUE)", 0.682689250166422),
        ("=F.DIST(1,1,1000000,FALSE)", 0.2419706035338316),
        ("=FDIST(1,2,10000000)", 0.36787947795938347),
        ("=F.DIST.RT(1,2,10000000)", 0.36787947795938347),
        ("=F.DIST(1,2,10000000,TRUE)", 0.6321205220406165),
        ("=F.DIST(1,2,10000000,FALSE)", 0.3678794043835025),
        ("=FDIST(1,2,100000000)", 0.3678794448502367),
        ("=F.DIST.RT(1,2,100000000)", 0.3678794448502367),
        ("=F.DIST(1,2,100000000,TRUE)", 0.6321205551497633),
        ("=F.DIST(1,2,100000000,FALSE)", 0.36787943749264795),
        ("=FDIST(1,2,1000000000)", 0.36787944153932184),
        ("=F.DIST.RT(1,2,1000000000)", 0.36787944153932184),
        ("=F.DIST(1,2,1000000000,TRUE)", 0.6321205584606782),
        ("=F.DIST(1,2,1000000000,FALSE)", 0.36787944080356294),
        ("=FDIST(1,2,10000000000)", 0.36787944120823024),
        ("=F.DIST.RT(1,2,10000000000)", 0.36787944120823024),
        ("=F.DIST(1,2,10000000000,TRUE)", 0.6321205587917698),
        ("=F.DIST(1,2,10000000000,FALSE)", 0.36787944113465443),
        ("=FDIST(1,5,10000000000)", 0.41588018705652774),
        ("=F.DIST.RT(1,5,10000000000)", 0.41588018705652774),
        ("=F.DIST(1,5,10000000000,TRUE)", 0.5841198129434723),
        ("=F.DIST(1,5,10000000000,FALSE)", 0.6102076065943852),
        ("=FDIST(1,1000000,1000000)", 0.5),
        ("=F.DIST.RT(1,1000000,1000000)", 0.5),
        ("=F.DIST(1,1000000,1000000,TRUE)", 0.5),
        ("=F.DIST(1,1000000,1000000,FALSE)", 199.47109033293745),
        ("=FDIST(1,100000000,100000000)", 0.5),
        ("=F.DIST.RT(1,100000000,100000000)", 0.5),
        ("=F.DIST(1,100000000,100000000,TRUE)", 0.5),
        ("=F.DIST(1,100000000,100000000,FALSE)", 1994.7113970203884),
        ("=FDIST(1,1000000000,1000000000)", 0.5),
        ("=F.DIST.RT(1,1000000000,1000000000)", 0.5),
        ("=F.DIST(1,1000000000,1000000000,TRUE)", 0.5),
        ("=F.DIST(1,1000000000,1000000000,FALSE)", 6307.831303473446),
        ("=FDIST(1,10000000000,10000000000)", 0.5),
        ("=F.DIST.RT(1,10000000000,10000000000)", 0.5),
        ("=F.DIST(1,10000000000,10000000000,TRUE)", 0.5),
        ("=F.DIST(1,10000000000,10000000000,FALSE)", 19947.11401957298),
        ("=FDIST(1,10000000000,5)", 0.5841198129434723),
        ("=F.DIST.RT(1,10000000000,5)", 0.5841198129434723),
        ("=F.DIST(1,10000000000,5,TRUE)", 0.41588018705652774),
        ("=F.DIST(1,10000000000,5,FALSE)", 0.6102076065943852),
    ];
    let mut bad = Vec::new();
    for &(formula, expected) in rows {
        match eval(formula) {
            Value::Number(n) if (n - expected).abs() <= expected.abs() * 1e-12 => {}
            other => bad.push(format!("{formula}: expected {expected}, got {other:?}")),
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
