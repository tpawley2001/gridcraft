//! RECEIVED as measured in Microsoft 365 Excel (en-US, 1900 date system, CalculateFull) on synthetic probe workbooks.
//! Excel's denominator is 1 - (discount * days) / year, evaluated in that order: a denominator that is exactly zero is
//! #NUM!, not a huge number from rounding. No workbook bytes are embedded; formulas and values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

enum Want {
    Num(f64, f64),
    Err(CellError),
}

#[test]
fn received_matches_excel() {
    use Want::*;
    let rows: &[(&str, Want)] = &[
        ("=RECEIVED(DATE(2008,2,15),DATE(2017,11,15),1000000,0.0575,0)", Num(2275960.170697013, 1e-12)),
        ("=RECEIVED(DATE(2008,2,15),DATE(2017,11,15),1000000,0.0575,1)", Num(2275409.938178364, 1e-12)),
        ("=RECEIVED(DATE(2008,2,15),DATE(2017,11,15),1000000,0.0575,2)", Num(2318952.606406107, 1e-12)),
        ("=RECEIVED(DATE(2008,2,15),DATE(2017,11,15),1000000,0.0575,3)", Num(2277797.712841475, 1e-12)),
        ("=RECEIVED(DATE(2008,2,15),DATE(2017,11,15),1000000,0.0575,4)", Num(2275960.170697013, 1e-12)),
        ("=RECEIVED(DATE(2024,2,29),DATE(2030,8,31),1000000,0.0575,0)", Num(1597213.7493483592, 1e-12)),
        ("=RECEIVED(DATE(2024,2,29),DATE(2030,8,31),1000000,0.0575,1)", Num(1597064.4493890777, 1e-12)),
        ("=RECEIVED(DATE(2024,2,29),DATE(2030,8,31),1000000,0.0575,2)", Num(1611188.8111888112, 1e-12)),
        ("=RECEIVED(DATE(2024,2,29),DATE(2030,8,31),1000000,0.0575,3)", Num(1597811.21751026, 1e-12)),
        ("=RECEIVED(DATE(2024,2,29),DATE(2030,8,31),1000000,0.0575,4)", Num(1597213.7493483592, 1e-12)),
        ("=RECEIVED(DATE(2025,5,15),DATE(2035,11,15),1000000,0.0575,0)", Num(2523659.305993691, 1e-12)),
        ("=RECEIVED(DATE(2025,5,15),DATE(2035,11,15),1000000,0.0575,1)", Num(2525255.7002131105, 1e-12)),
        ("=RECEIVED(DATE(2025,5,15),DATE(2035,11,15),1000000,0.0575,2)", Num(2581940.7588037015, 1e-12)),
        ("=RECEIVED(DATE(2025,5,15),DATE(2035,11,15),1000000,0.0575,3)", Num(2527175.7945025275, 1e-12)),
        ("=RECEIVED(DATE(2025,5,15),DATE(2035,11,15),1000000,0.0575,4)", Num(2523659.305993691, 1e-12)),
        ("=RECEIVED(DATE(2023,1,31),DATE(2024,3,31),1000000,0.0575,0)", Num(1071907.1013845468, 1e-12)),
        ("=RECEIVED(DATE(2023,1,31),DATE(2024,3,31),1000000,0.0575,1)", Num(1071651.090342679, 1e-12)),
        ("=RECEIVED(DATE(2023,1,31),DATE(2024,3,31),1000000,0.0575,2)", Num(1072825.4796051406, 1e-12)),
        ("=RECEIVED(DATE(2023,1,31),DATE(2024,3,31),1000000,0.0575,3)", Num(1071756.285556983, 1e-12)),
        ("=RECEIVED(DATE(2023,1,31),DATE(2024,3,31),1000000,0.0575,4)", Num(1071907.1013845468, 1e-12)),
        ("=RECEIVED(DATE(2026,11,11),DATE(2027,2,28),1000000,0.0575,0)", Num(1017387.4338521538, 1e-12)),
        ("=RECEIVED(DATE(2026,11,11),DATE(2027,2,28),1000000,0.0575,1)", Num(1017471.235530653, 1e-12)),
        ("=RECEIVED(DATE(2026,11,11),DATE(2027,2,28),1000000,0.0575,2)", Num(1017718.1910059155, 1e-12)),
        ("=RECEIVED(DATE(2026,11,11),DATE(2027,2,28),1000000,0.0575,3)", Num(1017471.235530653, 1e-12)),
        ("=RECEIVED(DATE(2026,11,11),DATE(2027,2,28),1000000,0.0575,4)", Num(1017387.4338521538, 1e-12)),
        ("=RECEIVED(DATE(2022,3,1),DATE(2022,9,1),1000000,0.0575,1)", Num(1029851.5885108064, 1e-12)),
        ("=RECEIVED(DATE(2023,11,1),DATE(2024,4,1),1000000,0.0575,1)", Num(1024463.9758159324, 1e-12)),
        ("=RECEIVED(DATE(2024,1,10),DATE(2024,2,10),1000000,0.0575,1)", Num(1004894.053690446, 1e-12)),
        ("=RECEIVED(DATE(2024,3,1),DATE(2024,12,1),1000000,0.0575,1)", Num(1045154.3815812957, 1e-12)),
        ("=RECEIVED(DATE(2023,3,1),DATE(2024,3,1),1000000,0.0575,1)", Num(1061007.9575596817, 1e-12)),
        ("=RECEIVED(DATE(2023,2,28),DATE(2024,2,29),1000000,0.0575,1)", Num(1061096.5147842243, 1e-12)),
        ("=RECEIVED(DATE(2024,2,29),DATE(2025,2,28),1000000,0.0575,1)", Num(1060831.1293069092, 1e-12)),
        ("=RECEIVED(DATE(2023,3,1),DATE(2024,3,2),1000000,0.0575,1)", Num(1061273.6735893844, 1e-12)),
        ("=RECEIVED(DATE(2021,6,1),DATE(2023,1,1),1000000,0.0575,1)", Num(1100367.0402387646, 1e-12)),
        ("=RECEIVED(DATE(2023,12,31),DATE(2024,1,1),1000000,0.0575,1)", Num(1000157.5590675244, 1e-12)),
        ("=RECEIVED(DATE(2025,1,1),DATE(2025,6,1),97,)", Err(CellError::NA)),
        ("=RECEIVED(DATE(2000,1,1),DATE(2000,1,1)+3,1000,365/3,3)", Err(CellError::Num)),
        ("=RECEIVED(DATE(2000,1,1),DATE(2000,1,1)+48,1000,365/48,3)", Err(CellError::Num)),
        ("=RECEIVED(DATE(2000,1,1),DATE(2000,1,1)+3,1000,121,3)", Num(182500.00000000076, 1e-15)),
    ];
    let mut failures = Vec::new();
    for (formula, want) in rows {
        let got = eval(formula);
        let ok = match want {
            Num(w, tol) => matches!(got, Value::Number(n) if (n - w).abs() <= tol * w.abs().max(1.0)),
            Err(e) => matches!(&got, Value::Error(g) if g == e),
        };
        if !ok {
            failures.push(format!("{formula}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
}
