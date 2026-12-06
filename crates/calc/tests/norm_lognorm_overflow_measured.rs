//! NORM.DIST cumulative and LOGNORM.DIST density at the edges of the double range, as measured in Microsoft 365
//! Excel (en-US, CalculateFull) on synthetic probe workbooks (1205dd/1205de/1205df). Formulas and Excel's cached
//! values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

/// Relative comparison (the densities here run from 1E-308 to 1E307).
fn close(f: &str, want: f64) {
    match eval(f) {
        Value::Number(n) if want == 0.0 => assert_eq!(n, 0.0, "{f}"),
        Value::Number(n) => assert!((n - want).abs() <= 1e-12 * want.abs(), "{f}: {n:e} vs {want:e}"),
        v => panic!("{f}: {v:?} vs {want:e}"),
    }
}

fn err(f: &str, want: CellError) {
    assert_eq!(eval(f), Value::Error(want), "{f}");
}

#[test]
fn norm_dist_cumulative_with_an_overflowing_z_is_num() {
    for f in [
        "=NORM.DIST(1E300,0,1E-300,TRUE)",
        "=NORM.DIST(-1E300,0,1E-300,TRUE)",
        "=NORM.DIST(1E300,0,1E-9,TRUE)",
        "=NORM.DIST(-1E300,0,1E-9,TRUE)",
        "=NORM.DIST(9E307,-9E307,1,TRUE)",
        "=NORM.DIST(-9E307,9E307,1,TRUE)",
        "=NORM.DIST(-9E307,9E307,3,TRUE)",
        "=NORM.DIST(9E307,-9E307,1E10,TRUE)",
        "=NORMDIST(9E307,-9E307,1,TRUE)",
    ] {
        err(f, CellError::Num);
    }
}

#[test]
fn lognorm_density_overflowing_variance_is_div0() {
    for f in [
        "=LOGNORM.DIST(1,0,9.5E153,FALSE)",
        "=LOGNORM.DIST(2.718281828,1,9.5E153,FALSE)",
        "=LOGNORM.DIST(1,0,1.3E154,FALSE)",
        "=LOGNORM.DIST(2.718281828,1,1.35E154,FALSE)",
        "=LOGNORM.DIST(1,0,1E155,FALSE)",
        "=LOGNORM.DIST(1,0,1E200,FALSE)",
        "=LOGNORM.DIST(1,0,1E300,FALSE)",
    ] {
        err(f, CellError::Div0);
    }
}

#[test]
fn lognorm_density_overflowing_z_squared_is_num() {
    for f in [
        "=LOGNORM.DIST(1,-1E300,1,FALSE)",
        "=LOGNORM.DIST(1,1E300,1,FALSE)",
        "=LOGNORM.DIST(1E-300,1E300,1,FALSE)",
        "=LOGNORM.DIST(2,-1E155,1,FALSE)",
        "=LOGNORM.DIST(2,-1E154,0.5,FALSE)",
        "=LOGNORM.DIST(1E-10,0,1E-153,FALSE)",
    ] {
        err(f, CellError::Num);
    }
}

#[test]
fn lognorm_density_with_a_vanishing_exponential_is_zero() {
    close("=LOGNORM.DIST(1E-300,0,1E-100,FALSE)", 0.0);
    close("=LOGNORM.DIST(1E-300,0,1E-150,FALSE)", 0.0);
}

#[test]
fn edges_that_already_agree() {
    // NORM.DIST cumulative within range.
    close("=NORM.DIST(1E300,0,1E-8,TRUE)", 1.0);
    close("=NORM.DIST(-1E300,0,1E-8,TRUE)", 0.0);
    close("=NORM.DIST(1,0,1E300,TRUE)", 0.5);
    close("=NORM.DIST(1E300,-1E300,1,TRUE)", 1.0);
    close("=NORM.DIST(1,1E300,1,TRUE)", 0.0);
    close("=NORM.DIST(1E-300,0,1E-300,TRUE)", 0.841_344_746_068_543);
    err("=NORM.DIST(1,0,1E-308,TRUE)", CellError::Num);
    err("=NORM.DIST(1E300,0,1E-300,FALSE)", CellError::Num);
    err("=STANDARDIZE(9E307,-9E307,1)", CellError::Num);
    close("=NORM.DIST(1,0,1E300,FALSE)", 3.989_422_804_014_327e-301);
    // LOGNORM.DIST density in range, and the existing sd² underflow rule.
    close("=LOGNORM.DIST(1,0,9.4E153,FALSE)", 4.244_066_812_781_353e-155);
    close("=LOGNORM.DIST(2.718281828,1,9.4E153,FALSE)", 1.561_304_927_643_958e-155);
    close("=LOGNORM.DIST(1,0,1E153,FALSE)", 3.989_422_804_014_421e-154);
    close("=LOGNORM.DIST(1,0,1.5E-154,FALSE)", 2.659_615_202_676_354e153);
    close("=LOGNORM.DIST(2.718281828,1,1.5E-154,FALSE)", 0.0);
    close("=LOGNORM.DIST(1E-300,-690.775527898214,1E-5,FALSE)", 3.989_422_804_014_467e304);
    close("=LOGNORM.DIST(1E-300,-690.775527898214,1E-8,FALSE)", 3.989_422_801_693_852e307);
    err("=LOGNORM.DIST(1E-300,-690.775527898214,1E-9,FALSE)", CellError::Num);
    close("=LOGNORM.DIST(1E300,690.775527898214,1E7,FALSE)", 3.989_422_804_014_663e-308);
    close("=LOGNORM.DIST(1E300,690.775527898214,1E10,FALSE)", 0.0);
    close("=LOGNORM.DIST(2,-1E154,1,FALSE)", 0.0);
    close("=LOGNORM.DIST(2,-1E154,2,FALSE)", 0.0);
    close("=LOGNORM.DIST(1E-10,0,1E-150,FALSE)", 0.0);
    close("=LOGNORM.DIST(1E300,0,1E-150,FALSE)", 0.0);
    close("=LOGNORM.DIST(1E-200,0,1E-120,FALSE)", 0.0);
    for f in ["=LOGNORM.DIST(1,0,1.48E-154,FALSE)", "=LOGNORM.DIST(1,0,1E-300,FALSE)", "=LOGNORM.DIST(1E300,0,1E-300,FALSE)"] {
        err(f, CellError::Div0);
    }
    // Cumulative LOGNORM is unchanged at the same edges.
    close("=LOGNORM.DIST(1,-1E300,1,TRUE)", 1.0);
    close("=LOGNORM.DIST(1,0,1E300,TRUE)", 0.5);
    close("=LOGNORMDIST(1,0,1E300)", 0.5);
    close("=LOGNORM.DIST(1E-300,0,1E-300,TRUE)", 0.0);
}
