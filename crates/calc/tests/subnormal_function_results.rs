//! Excel returns exactly 0 instead of a subnormal number from SUMSQ, SUMPRODUCT, VAR.P, ERFC, NORM(.S).DIST and
//! EXPON.DIST (visible when the result is used inside a formula), keeps subnormals from EXP, POISSON.DIST and
//! addition; ERF's upper limit refuses an empty or logical argument. Expected values measured from Microsoft 365
//! Excel's CalculateFull results of a synthetic probe workbook; no Excel-produced bytes are included.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 1);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(&format!("={formula}"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

/// (expression, whether Excel's `(expr)=0` is TRUE)
const ZERO_ROWS: &[(&str, bool)] = &[
    (r#"1E-300*1E-10"#, true),
    (r#"1E-300/1E10"#, true),
    (r#"1E-300*1E-8"#, true),
    (r#"1E-307/2"#, false),
    (r#"1E-307/1000"#, true),
    (r#"2^-1070"#, true),
    (r#"2^-1022"#, false),
    (r#"2^-1023"#, true),
    (r#"POWER(10,-310)"#, true),
    (r#"POWER(2,-1074)"#, true),
    (r#"EXP(-720)"#, false),
    (r#"EXP(-745)"#, false),
    (r#"EXP(-708)"#, false),
    (r#"EXP(-709)"#, false),
    (r#"PRODUCT(1E-300,1E-10)"#, true),
    (r#"SUM(1E-307,-9.99E-308)"#, false),
    (r#"1E-307-9.99E-308"#, false),
    (r#"ABS(-1E-300*1E-10)"#, true),
    (r#"SQRT(1E-300)*1E-10"#, false),
    (r#"SUMSQ(1E-160)"#, true),
    (r#"SUMPRODUCT(1E-300,1E-10)"#, true),
    (r#"AVERAGE(1E-300*1E-10)"#, true),
    (r#"ERFC(27)"#, true),
    (r#"ERFC(26.5)"#, false),
    (r#"ERFC(26)"#, false),
    (r#"ERF.PRECISE(-27)+1"#, true),
    (r#"NORM.S.DIST(-38.5,TRUE)"#, true),
    (r#"NORM.S.DIST(-37.6,TRUE)"#, true),
    (r#"NORM.DIST(38,0,1,FALSE)"#, true),
    (r#"NORM.S.DIST(38,FALSE)"#, true),
    (r#"EXPON.DIST(710,1,FALSE)"#, true),
    (r#"EXPON.DIST(744,1,FALSE)"#, true),
    (r#"POISSON.DIST(0,710,FALSE)"#, false),
    (r#"GAMMA.DIST(800,1,1,FALSE)"#, true),
    (r#"BINOM.DIST(0,1100,0.5,FALSE)"#, true),
    (r#"LOGNORM.DIST(1E-12,0,0.5,FALSE)"#, true),
    (r#"T.DIST(1E100,2,FALSE)"#, false),
    (r#"BESSELK(700,0)"#, false),
    (r#"1/9E307/1000"#, true),
    (r#"MIN(1E-300*1E-10,1)"#, true),
    (r#"ROUND(1E-300*1E-10,320)"#, true),
    (r#"1E-300*1E-10=0"#, false),
    (r#"TANH(1E-300*1E-10)"#, true),
    (r#"SIN(1E-300*1E-10)"#, true),
    (r#"SINH(1E-300)*1E-10"#, true),
    (r#"IMABS(COMPLEX(1E-300*1E-10,0))"#, true),
    (r#"FACT(1)*1E-300*1E-10"#, true),
    (r#"MDETERM({1E-160,0;0,1E-160})"#, true),
    (r#"STDEV.P(1E-300*1E-10,0)"#, true),
    (r#"VAR.P(1E-160,0)"#, true),
    (r#"GEOMEAN(1E-300,1E-10)"#, false),
    (r#"HARMEAN(1E-300,1E-10)"#, false),
    (r#"1E-300*1E-10+0"#, true),
];

#[test]
fn subnormal_results_are_zero_where_excel_flushes() {
    let mut bad = Vec::new();
    for &(expr, zero) in ZERO_ROWS {
        let got = eval(&format!("({expr})=0"));
        if got != Value::Bool(zero) {
            bad.push(format!("({expr})=0: want {zero}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), ZERO_ROWS.len(), bad.join("\n"));
}

#[test]
fn nested_erfc_of_27_reads_as_zero_text() {
    assert_eq!(eval(r#"ERFC(27)&"""#), Value::from("0"));
    assert_eq!(eval(r#"ERFC.PRECISE(27)&"""#), Value::from("0"));
}

#[test]
fn erf_upper_limit_edges() {
    assert_eq!(eval("ERF(1,)"), Value::Error(CellError::NA));
    assert_eq!(eval("ERF(1,TRUE)"), Value::Error(CellError::Value));
    assert_eq!(eval("ERF(TRUE)"), Value::Error(CellError::Value));
    match eval(r#"ERF("1")"#) {
        Value::Number(n) => assert!((n - 0.842_700_792_949_715).abs() < 1e-14, "ERF(\"1\") = {n}"),
        other => panic!("ERF(\"1\") = {other:?}"),
    }
    match eval("ERF(-1,1)") {
        Value::Number(n) => assert!((n - 1.685_401_585_899_43).abs() < 1e-13, "ERF(-1,1) = {n}"),
        other => panic!("ERF(-1,1) = {other:?}"),
    }
}
