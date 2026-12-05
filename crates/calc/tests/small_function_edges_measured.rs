//! PHI / NORM.S.DIST density overflow, ISPMT evaluation order, DECIMAL leading whitespace and the DATESTRING
//! argument, as measured in Microsoft 365 Excel (en-US, 1900 date system, CalculateFull) on synthetic probe
//! workbooks. Formulas and Excel's cached values only.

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

fn exact(f: &str, want: f64) {
    match eval(f) {
        Value::Number(n) => assert!(n == want, "{f}: {n:?} vs {want:?}"),
        v => panic!("{f}: {v:?}"),
    }
}

fn err(f: &str, want: CellError) {
    assert_eq!(eval(f), Value::Error(want), "{f}");
}

#[test]
fn phi_and_standard_density_overflow_is_num() {
    exact("=PHI(1.34E+154)", 0.0);
    exact("=NORM.S.DIST(1.3E+154,FALSE)", 0.0);
    for f in ["=PHI(1.35E+154)", "=PHI(-1.35E+154)", "=PHI(1E+200)", "=PHI(9.99E+307)", "=NORM.S.DIST(1E+155,FALSE)", "=NORM.S.DIST(1E+200,FALSE)"] {
        err(f, CellError::Num);
    }
    exact("=GAUSS(1E+200)", 0.5);
    exact("=GAUSS(-1E+200)", -0.5);
}

#[test]
fn ispmt_uses_excels_order() {
    exact("=ISPMT(0.1,1,1E+300,100)", -10.000000000000002);
    exact("=ISPMT(0.1,1E+300,2,100)", 5.000000000000001e300);
    exact("=ISPMT(0.1,1,2,9E+307)", -4.5000000000000006e306);
    exact("=ISPMT(0.1,3,2,9E+307)", 4.5000000000000006e306);
    exact("=ISPMT(1,1,1E+307,10)", -10.0);
    exact("=ISPMT(0.1,1,-1,100)", -20.0);
    exact("=ISPMT(0.1,1,0.5,100)", 10.0);
    exact("=ISPMT(0.1,1E+307,1E+307,100)", 0.0);
    exact("=ISPMT(0.1,1,1,100)", 0.0);
    err("=ISPMT(0.1,1,0,100)", CellError::Div0);
}

#[test]
fn ispmt_intermediate_overflow_is_num() {
    for f in [
        "=ISPMT(0.1,1,1E+307,100)",
        "=ISPMT(0.1,1,1E+307,1000)",
        "=ISPMT(0.1,1,1E+306,1000)",
        "=ISPMT(0.1,1,1E+306,2000)",
        "=ISPMT(1,1,1E+307,20)",
        "=ISPMT(0.1,1,9E+307,10)",
        "=ISPMT(0.1,1,9E+307,11)",
        "=ISPMT(0.1,1,-9E+307,100)",
        "=ISPMT(0.1,1,1E+307,1E+307)",
        "=ISPMT(1E+300,1,1E+10,2)",
        "=ISPMT(0,1,9E+307,100)",
        "=ISPMT(0.1,0,9E+307,100)",
        "=ISPMT(0.1,9E+307,2,100)",
        "=ISPMT(2,1,2,9E+307)",
    ] {
        err(f, CellError::Num);
    }
}

#[test]
fn decimal_skips_only_leading_spaces_and_tabs() {
    for f in [r#"=DECIMAL(" FF",16)"#, r#"=DECIMAL("  FF",16)"#, r#"=DECIMAL(CHAR(9)&"FF",16)"#] {
        exact(f, 255.0);
    }
    for f in [r#"=DECIMAL(" ",10)"#, r#"=DECIMAL("  ",10)"#, r#"=DECIMAL("",16)"#, r#"=DECIMAL(" 0",10)"#] {
        exact(f, 0.0);
    }
    for f in [
        r#"=DECIMAL("FF ",16)"#,
        r#"=DECIMAL("FF  ",16)"#,
        r#"=DECIMAL(" FF ",16)"#,
        r#"=DECIMAL("FF"&CHAR(9),16)"#,
        r#"=DECIMAL("11 ",2)"#,
        r#"=DECIMAL("z ",36)"#,
        r#"=DECIMAL("0 ",10)"#,
        r#"=DECIMAL(CHAR(160)&"FF",16)"#,
        r#"=DECIMAL("FF"&CHAR(160),16)"#,
        r#"=DECIMAL(CHAR(10)&"FF",16)"#,
        r#"=DECIMAL("FF"&CHAR(10),16)"#,
        r#"=DECIMAL(CHAR(13)&"7",10)"#,
        r#"=DECIMAL("F F",16)"#,
        r#"=DECIMAL(" -1",10)"#,
    ] {
        err(f, CellError::Num);
    }
    exact(r#"=DECIMAL("zz",36)"#, 1295.0);
}

#[test]
fn datestring_reads_its_argument_as_a_number_first() {
    for f in [
        r#"=DATESTRING("a")"#,
        r#"=DATESTRING("")"#,
        r#"=DATESTRING(" ")"#,
        r#"=DATESTRING("TRUE")"#,
        r##"=DATESTRING("#N/A")"##,
        r#"=DATESTRING("1e400")"#,
    ] {
        err(f, CellError::Value);
    }
    for f in [
        "=DATESTRING(1)",
        r#"=DATESTRING("1")"#,
        r#"=DATESTRING("1/1/2024")"#,
        r#"=DATESTRING("$5")"#,
        r#"=DATESTRING("5%")"#,
        "=DATESTRING(TRUE)",
        "=DATESTRING(45000.9)",
        "=DATESTRING(2958466)",
    ] {
        err(f, CellError::NA);
    }
    assert_eq!(eval(r#"=ISNA(DATESTRING("a"))"#), Value::Bool(false));
}
