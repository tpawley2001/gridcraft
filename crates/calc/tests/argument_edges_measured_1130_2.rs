//! Argument and overflow edges measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe
//! workbooks: logical arguments refused, range text checks before sign checks, large/small magnitudes in
//! rounding, moments, correlation, cash-flow and complex-number functions.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn t(s: &str) -> Value {
    Value::Text(s.into())
}

fn num(x: f64) -> Value {
    Value::Number(x)
}

/// Evaluates `formula` in B1 of a sheet holding E1:E10 = 1, 2, "3", TRUE, (blank), 4.5, -2, 0, "abc", 10
/// and G1:G10 = 2, 4, 4, 5, 7, 9, 10, 12, 15, 20.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    let e = [
        Some(num(1.0)),
        Some(num(2.0)),
        Some(t("3")),
        Some(Value::Bool(true)),
        None,
        Some(num(4.5)),
        Some(num(-2.0)),
        Some(num(0.0)),
        Some(t("abc")),
        Some(num(10.0)),
    ];
    let g = [2.0, 4.0, 4.0, 5.0, 7.0, 9.0, 10.0, 12.0, 15.0, 20.0];
    for (row, v) in e.into_iter().enumerate() {
        if let Some(v) = v {
            s.cells.set(CellRef::new(row as u32, 4), Cell::value(v));
        }
    }
    for (row, v) in g.into_iter().enumerate() {
        s.cells.set(CellRef::new(row as u32, 6), Cell::value(num(v)));
    }
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn same(got: &Value, want: &Value) -> bool {
    match (got, want) {
        (Value::Number(a), Value::Number(b)) => a == b || (a - b).abs() <= 1e-12 * b.abs().max(1e-300),
        _ => got == want,
    }
}

fn check(rows: &[(&str, Value)]) {
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if !same(&got, want) {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
fn argument_type_and_domain_edges() {
    let v = Value::Error(CellError::Value);
    let n = Value::Error(CellError::Num);
    check(&[
        ("=QUOTIENT(TRUE,1)", v.clone()),
        (r#"=QUOTIENT("7",2)"#, num(3.0)),
        ("=ERFC(TRUE)", v.clone()),
        (r#"=ERFC("1")"#, num(0.15729920705028513)),
        ("=FACTDOUBLE(-1.5)", n.clone()),
        ("=FACTDOUBLE(-1)", num(1.0)),
        ("=FACTDOUBLE(5.9)", num(15.0)),
        ("=ISEVEN(1E+300)", Value::Bool(true)),
        ("=ISEVEN(9E15)", Value::Bool(true)),
        ("=MULTINOMIAL(E1:E10)", v.clone()),
        ("=MULTINOMIAL(-1,2)", n),
        (r#"=TEXTSPLIT("",",")"#, v),
    ]);
}

#[test]
fn magnitude_edges_in_rounding_and_moments() {
    let d = Value::Error(CellError::Div0);
    let n = Value::Error(CellError::Num);
    check(&[
        ("=ROUNDDOWN(1E+300,-300)", num(1e300)),
        ("=ROUNDDOWN(2.5,-1E10)", num(0.0)),
        ("=ROUNDDOWN(-2.55,1)", num(-2.5)),
        ("=KURT(1E+200,1,2,3)", d.clone()),
        ("=KURT(5,5,5,5)", d.clone()),
        ("=KURT(1,2,3,4)", num(-1.1999999999999975)),
        ("=VARP(1E+154,1E+154+1E+139)", n.clone()),
        ("=VARPA(1E+154,-1E+154)", n.clone()),
        ("=CORREL(G1:G10,G1:G10*1E-160)", d.clone()),
        ("=CORREL({1,2,3},{1E+300,2E+300,3E+300})", n),
        ("=ZTEST({5},1,2)", d.clone()),
        ("=ZTEST({5},1)", d),
    ]);
}

#[test]
fn cash_flow_edges() {
    let d = Value::Error(CellError::Div0);
    let n = Value::Error(CellError::Num);
    check(&[
        ("=FVSCHEDULE(1E+300,{1E10})", num(0.0)),
        ("=FVSCHEDULE(1,{0.1,0.2})", num(1.32)),
        ("=MIRR({-100,50,60},0.1,-1)", d.clone()),
        ("=MIRR({-100,50,60},-1,0.12)", num(0.077032961426900748)),
        ("=MIRR({-100,50,60},0.1,0.12)", num(0.077032961426900748)),
        ("=PDURATION(1E-300,1,2)", d),
        ("=PDURATION(0,1,2)", n),
        ("=PDURATION(0.1,1,2)", num(7.2725408973417132)),
    ]);
}

#[test]
fn complex_number_overflow_and_underflow() {
    let v = Value::Error(CellError::Value);
    let n = Value::Error(CellError::Num);
    check(&[
        (r#"=IMSUM("9E307","9E307")"#, v.clone()),
        (r#"=IMSUM("1+i","2-3i",4)"#, t("7-2i")),
        (r#"=IMPRODUCT("1e200","1e200")"#, v),
        (r#"=IMDIV("1","1E-300+1E-300i")"#, t("5E+299-5E+299i")),
        (r#"=IMDIV("3+4j","1-2j")"#, t("-1+2j")),
        (r#"=IMDIV("1E300+1E300i","1E-300i")"#, n.clone()),
        (r#"=IMDIV("1+i","0")"#, n),
    ]);
}
