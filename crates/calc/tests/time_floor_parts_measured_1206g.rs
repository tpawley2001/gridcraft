//! TIME with fractional or negative parts and large totals, as measured in Microsoft 365 Excel (en-US, 1900 date
//! system, CalculateFull) on synthetic probe workbooks: each part rounds down (floor), and the day fraction is
//! `total / 86400` minus its whole days in floating point. Formulas and values only; no workbook bytes.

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

fn check(rows: &[(&str, f64)]) {
    let mut bad = vec![];
    for (f, want) in rows {
        match eval(f) {
            Value::Number(got) if (got - want).abs() <= 1e-9 * want.abs().max(1e-300) || got == *want => {}
            other => bad.push(format!("{f}: got {other:?}, Excel {want:e}")),
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn time_parts_round_down_like_excel() {
    check(&[
        ("=TIME(1,-0.5,0)", 0.04097222222222222),
        ("=TIME(1,0,-0.5)", 0.0416550925925926),
        ("=TIME(1,-0.1,0)", 0.04097222222222222),
        ("=TIME(-0.1,61,0)", 0.0006944444444444445),
        ("=TIME(-1,61,0)", 0.0006944444444444445),
        ("=TIME(2,-0.5,-0.5)", 0.08262731481481482),
        ("=TIME(1,1,-0.5)", 0.04234953703703704),
        ("=TIME(1,-1,-1)", 0.04096064814814815),
        ("=TIME(1.9,1.9,1.9)", 0.04237268518518518),
        ("=TIME(32767.9,0,0)", 0.29166666666674246),
        ("=TIME(24,0,-1)", 0.999988425925926),
    ]);
    assert_eq!(eval("=TIME(-1,60,0)"), Value::Number(0.0));
}

#[test]
fn time_negative_after_rounding_down_is_num() {
    for f in [
        "=TIME(-0.5,0,0)",
        "=TIME(0,-0.5,0)",
        "=TIME(0,0,-0.5)",
        "=TIME(-0.000001,0,0)",
        "=TIME(-1,1E-300,0)",
        "=TIME(0,0,86399.9)",
        "=TIME(32768,0,0)",
        "=TIME(-32767,32767,32767)",
    ] {
        assert_eq!(eval(f), Value::Error(CellError::Num), "{f}");
    }
}

#[test]
fn time_day_fraction_carries_excels_float_rounding() {
    check(&[
        ("=TIME(32767,0,0)", 0.29166666666674246),
        ("=TIME(32766,60,0)", 0.29166666666674246),
        ("=TIME(32767,32767,32767)", 0.4257754629629744),
        ("=TIME(0,32767,32767)", 0.1341087962962959),
        ("=TIME(25,0,0)-1/24", 7.632783294297951e-17),
        ("=TIME(49,0,0)-1/24", -1.457167719820518e-16),
        ("=TIME(32767,0,0)-7/24", 7.577272143066693e-14),
        ("=TIME(0,1441,0)-1/1440", 1.08528637465799e-16),
        ("=TIME(100,0,0)-4/24", 3.0531133177191805e-16),
        ("=TIME(1000,0,0)-16/24", -2.3314683517128287e-15),
        ("=TIME(32760,7,0)-(7/1440)", -7.073855390338224e-14),
    ]);
    for f in ["=TIME(23,59,59)-86399/86400", "=TIME(47,59,59)-86399/86400", "=TIME(24,0,0)", "=TIME(48,0,0)", "=TIME(1,0,0)-1/24"] {
        assert_eq!(eval(f), Value::Number(0.0), "{f}");
    }
}
