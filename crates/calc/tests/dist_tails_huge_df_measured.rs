//! Distribution quantiles and CDFs far in the tails and at very large degrees of freedom. Expected values were
//! measured in Microsoft 365 Excel (en-US, CalculateFull); each agrees with the exact mathematical value except
//! `TINV(0.5,1E10)`, where Excel sits 3.7e-07 below it (allowed for with a wider tolerance).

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

#[test]
fn student_t_tails_and_huge_df_match_excel() {
    let bad = check(&[
        ("=TINV(1E-300,1)", 6.366197723675814e+299, 1e-12),
        ("=T.INV.2T(1E-300,1)", 6.366197723675814e+299, 1e-12),
        ("=TINV(1E-300,3)", 1.3016380892071599e+100, 1e-12),
        ("=T.DIST.2T(1,1E10)", 0.3173105078871111, 1e-12),
        ("=TDIST(1,1E10,2)", 0.317_310_507_887_111_1, 1e-12),
        ("=TINV(0.5,1E10)", 0.674_489_502_365_048_2, 1e-6),
        ("=T.DIST.RT(1E6,1)", 3.1830988618368455e-07, 1e-12),
        ("=TDIST(1,1,1)", 0.25, 1e-12),
        ("=T.DIST.2T(0,1)", 1.0, 1e-15),
    ]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
    assert_eq!(eval("=TINV(1,5)"), Value::Number(0.0));
}

#[test]
fn chi_square_and_gamma_quantiles_match_excel() {
    let bad = check(&[
        ("=CHIINV(0.5,1E9)", 999999999.3333334, 1e-14),
        ("=CHIINV(1-1E-16,3)", 5.585_485_757_034_487_6e-11, 1e-10),
        ("=CHIINV(0.5,1)", 0.4549364231195729, 1e-13),
        ("=GAMMAINV(1-1E-16,2,3)", 121.384_702_449_262_39, 1e-12),
        ("=GAMMAINV(1E-300,2,3)", 4.242640687119219e-150, 1e-12),
        ("=GAMMAINV(0.5,1E5,1)", 99999.6666668642, 1e-14),
        ("=GAMMAINV(0.5,1,1)", std::f64::consts::LN_2, 1e-14),
    ]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
    assert_eq!(eval("=CHIINV(1,3)"), Value::Number(0.0));
    assert_eq!(eval("=GAMMAINV(1,2,3)"), Value::Error(CellError::Num));
    assert_eq!(eval("=CHIINV(0,3)"), Value::Error(CellError::Num));
}

#[test]
fn standard_normal_quantile_near_one_matches_excel() {
    let bad = check(&[
        ("=NORMSINV(0.9999999999999)", 7.348754540300042, 1e-13),
        ("=NORM.S.INV(0.9999999999999)", 7.348754540300042, 1e-13),
        ("=NORMSINV(1-1E-16)", 8.209536151601386, 1e-13),
        ("=NORMSINV(1E-300)", -37.0470962993612, 1e-13),
        ("=NORMSINV(0.975)", 1.959_963_984_540_053_6, 1e-14),
    ]);
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
    assert_eq!(eval("=NORMSINV(0)"), Value::Error(CellError::Num));
    assert_eq!(eval("=NORMSINV(1)"), Value::Error(CellError::Num));
}
