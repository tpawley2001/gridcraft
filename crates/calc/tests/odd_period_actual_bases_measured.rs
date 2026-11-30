//! ODDLPRICE/ODDLYIELD/ODDFPRICE/ODDFYIELD on actual/360 and actual/365. Rows marked "measured" were measured in
//! Microsoft 365 Excel (en-US, CalculateFull); the 2023 rows are Excel's values quoted in upstream issue #3959.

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
fn odd_periods_on_actual_360_and_365_match_excel() {
    let bad = check(&[
        // measured
        ("=ODDLYIELD(DATE(2008,4,20),DATE(2008,6,15),DATE(2007,12,24),0.0375,99.875,100,1,3)", 0.04517988549187201, 1e-12),
        ("=ODDLPRICE(45000,45200,44900,0.05,0.06,100,4,3)", 99.42913126181297, 1e-13),
        ("=ODDLYIELD(45000.7,45200.2,44900,0.05,98,100,2,2)", 0.08706307491287688, 1e-12),
        // upstream issue #3959
        ("=ODDLPRICE(DATE(2023,2,1),DATE(2023,4,1),DATE(2023,1,1),0.05,0.04,100,1,1)", 100.157877308959, 1e-12),
        ("=ODDLPRICE(DATE(2023,2,1),DATE(2023,4,1),DATE(2023,1,1),0.05,0.04,100,1,2)", 100.157877308959, 1e-12),
        ("=ODDLPRICE(DATE(2023,2,1),DATE(2023,4,1),DATE(2023,1,1),0.05,0.04,100,1,3)", 100.157877308959, 1e-12),
        ("=ODDFPRICE(DATE(2023,2,1),DATE(2025,7,1),DATE(2022,1,1),DATE(2023,7,1),0.05,0.04,100,2,2)", 102.126937578431, 1e-12),
        ("=ODDFPRICE(DATE(2023,2,1),DATE(2025,7,1),DATE(2022,1,1),DATE(2023,7,1),0.05,0.04,100,2,1)", 102.194911009281, 1e-12),
        ("=ODDFYIELD(DATE(2023,2,1),DATE(2025,7,1),DATE(2022,1,1),DATE(2023,7,1),0.05,102.126937578431,100,2,2)", 0.04, 1e-9),
    ]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn odd_periods_on_other_bases_keep_excel_values() {
    // All measured; they already match and must not move.
    let bad = check(&[
        ("=ODDFYIELD(DATE(2008,11,11),DATE(2021,3,1),DATE(2008,10,15),DATE(2009,3,1),0.0575,84.5,100,2,0)", 0.07724554159729888, 1e-10),
        ("=ODDFYIELD(DATE(2008,11,11),DATE(2021,3,1),DATE(2008,10,15),DATE(2009,3,1),0.0575,300,100,2,0)", -0.05446377788356615, 1e-9),
        ("=ODDLYIELD(DATE(2008,4,20),DATE(2008,6,15),DATE(2007,12,24),0.0375,99.875,100,2,0)", 0.04519223562916916, 1e-12),
        ("=ODDLPRICE(DATE(2008,2,7),DATE(2008,6,15),DATE(2007,10,15),0.0375,0.0405,100,2,0)", 99.87828601472134, 1e-13),
        ("=ODDLPRICE(DATE(2008,2,7),DATE(2008,6,15),DATE(2007,10,15),0.0375,0.0405,100,4,4)", 99.87828601472134, 1e-13),
        ("=ODDLPRICE(DATE(2008,2,7),DATE(2008,6,15),DATE(2007,10,15),0,0.0405,100,2,1)", 98.59263060493043, 1e-13),
        ("=ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2008,10,15),DATE(2009,3,1),0.0785,0.0625,100,2,1)", 113.59771747407883, 1e-13),
        ("=ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2008,10,15),DATE(2009,3,1),0.0785,0.0625,100,1,2)", 113.4977485341544, 1e-13),
        ("=ODDLPRICE(45000,45200,44900,0.05,0.06,100,2)", 99.42884298113479, 1e-13),
        ("=ODDLPRICE(45000,45200,44900,0.05,0.06,100,2,1)", 99.42604316567629, 1e-13),
        ("=ODDLPRICE(45000,45200,44700,0.05,0.06,100,1,4)", 99.34273007675202, 1e-13),
        ("=ODDLYIELD(45000,45200,44900,0.05,98,100,2)", 0.08726799831167806, 1e-12),
        ("=ODDLYIELD(45000,45200,44900,0.05,98,100,2,1)", 0.08706307491287688, 1e-12),
        ("=ODDLYIELD(45000,45200,44700,0.05,101,100,1,4)", 0.03009449022738046, 1e-12),
        ("=ODDLYIELD(45000,45200,44900,0,98,100,2)", 0.03748438150770512, 1e-12),
    ]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
    for f in [
        "=ODDLYIELD(DATE(2008,4,20),DATE(2008,6,15),DATE(2008,5,24),0.0375,99.875,100,2,0)",
        "=ODDLPRICE(45000,45200,45100,0.05,0.06,100,2)",
        "=ODDLPRICE(45000,45200,44900,0.05,0.06,100,3)",
    ] {
        assert_eq!(eval(f), Value::Error(CellError::Num), "{f}");
    }
}
