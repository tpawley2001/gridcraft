//! Chi-square, Student t, normal and lognormal edges at df 1E10 and at arguments whose square overflows. Expected
//! values were measured in Microsoft 365 Excel (en-US, CalculateFull); every number here also agrees with the exact
//! mathematical value to ~1e-16.

#![allow(clippy::excessive_precision)] // Excel's values are kept digit for digit.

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
            Value::Number(n) => (n - want).abs() <= rel * want.abs().max(1e-300),
            _ => false,
        };
        if !ok {
            bad.push(format!("{f}: got {got:?}, expected {want:e}"));
        }
    }
    bad
}

fn check_err(rows: &[(&str, CellError)]) -> Vec<String> {
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if got != Value::Error(*want) {
            bad.push(format!("{f}: got {got:?}, expected {want:?}"));
        }
    }
    bad
}

#[test]
fn chi_square_cdf_is_exact_at_df_1e10() {
    let bad = check(&[
        ("=CHIDIST(1E10,9999999999)", 0.499_995_298_420_137_07, 1e-12),
        ("=CHISQ.DIST.RT(1E10,9999999999)", 0.499_995_298_420_137_07, 1e-12),
        ("=CHISQ.DIST(1E10,9999999999,TRUE)", 0.500_004_701_579_862_99, 1e-12),
        ("=CHIDIST(1E10,1E10)", 0.499_998_119_368_054_83, 1e-12),
        ("=CHISQ.DIST.RT(1E10,1E10)", 0.499_998_119_368_054_83, 1e-12),
        ("=CHISQ.DIST(1E10,1E10,TRUE)", 0.500_001_880_631_945_17, 1e-12),
    ]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn chi_square_right_tail_quantile_accepts_df_1e10() {
    let bad = check(&[
        ("=CHIINV(0.5,1E10)", 9_999_999_999.333_334, 1e-14),
        ("=CHISQ.INV.RT(0.5,1E10)", 9_999_999_999.333_334, 1e-14),
        ("=CHIINV(0.999,1E10)", 9_999_562_980.855_858, 1e-14),
        ("=CHISQ.INV.RT(0.999,1E10)", 9_999_562_980.855_858, 1e-14),
    ]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn student_t_df_above_1e10_is_num() {
    let bad = check_err(&[
        ("=T.DIST.2T(1,20000000000)", CellError::Num),
        ("=T.DIST.RT(1,20000000000)", CellError::Num),
        ("=T.DIST(1,20000000000,TRUE)", CellError::Num),
        ("=T.DIST.RT(1,50000000000)", CellError::Num),
        ("=T.DIST(1,1E11,TRUE)", CellError::Num),
        ("=T.DIST.2T(1,1E12)", CellError::Num),
    ]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
    let bad = check(&[("=T.DIST.2T(1,1E10)", 0.317_310_507_887_111_13, 1e-12)]);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn student_t_with_overflowing_square_is_num() {
    let bad = check_err(&[
        ("=T.DIST.2T(1E+300,5)", CellError::Num),
        ("=T.DIST.2T(1E+155,1)", CellError::Num),
        ("=TDIST(1E+300,1,2)", CellError::Num),
        ("=T.DIST.RT(1E+300,2)", CellError::Num),
    ]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
    let bad = check(&[("=T.DIST.2T(10000000000,1)", 6.366_197_723_675_814_3e-11, 1e-12)]);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn normal_density_with_overflowing_z_square_is_num() {
    let bad = check_err(&[
        ("=NORM.DIST(1,0,1E-300,FALSE)", CellError::Num),
        ("=NORM.DIST(1,0,1E-200,FALSE)", CellError::Num),
        ("=NORM.DIST(1,0,1E-162,FALSE)", CellError::Num),
        ("=NORM.DIST(1,0,1E-161,FALSE)", CellError::Num),
    ]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
    assert_eq!(eval("=NORM.DIST(1,0,1E-150,FALSE)"), Value::Number(0.0));
    let bad = check(&[
        ("=NORM.DIST(0,0,1E-300,FALSE)", 3.989_422_804_014_326_4e299, 1e-13),
        ("=NORM.DIST(0,0,1E-161,FALSE)", 3.989_422_804_014_326_8e160, 1e-13),
    ]);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn lognormal_density_with_subnormal_variance_is_div0() {
    let bad = check_err(&[("=LOGNORM.DIST(1,0,1E-161,FALSE)", CellError::Div0), ("=LOGNORM.DIST(2,0,1E-161,FALSE)", CellError::Div0)]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
    let bad = check(&[("=LOGNORM.DIST(1,0,1E-161,TRUE)", 0.5, 1e-15), ("=LOGNORM.DIST(1,0,1E-150,FALSE)", 3.989_422_804_014_438_9e149, 1e-12)]);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
