//! Argument edges of GCD/LCM (operand types), ATAN2 (quotient overflow), number text in the subnormal
//! range (complex-number functions and VALUE), IMSQRT of tiny values and the n limit of
//! PERMUT/PERMUTATIONA/COMBIN/COMBINA, as Excel gives them. Expected values measured in Microsoft 365
//! Excel (en-US, CalculateFull) on synthetic probe workbooks.

use std::f64::consts::{FRAC_PI_2, PI};

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn t(s: &str) -> Value {
    Value::Text(s.into())
}

/// Evaluates `formula` in B1 of a sheet holding the operand columns P..U used by the GCD/LCM rows:
/// P = 4,"x",6; Q = 4,TRUE,6; R = 4,(blank),6; S = 4,"6",8; T = "x","y"; U = TRUE,FALSE.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    let cols: [(u32, [Option<Value>; 3]); 6] = [
        (15, [Some(Value::Number(4.0)), Some(t("x")), Some(Value::Number(6.0))]),
        (16, [Some(Value::Number(4.0)), Some(Value::Bool(true)), Some(Value::Number(6.0))]),
        (17, [Some(Value::Number(4.0)), None, Some(Value::Number(6.0))]),
        (18, [Some(Value::Number(4.0)), Some(t("6")), Some(Value::Number(8.0))]),
        (19, [Some(t("x")), Some(t("y")), None]),
        (20, [Some(Value::Bool(true)), Some(Value::Bool(false)), None]),
    ];
    for (col, vals) in cols {
        for (row, v) in vals.into_iter().enumerate() {
            if let Some(v) = v {
                s.cells.set(CellRef::new(row as u32, col), Cell::value(v));
            }
        }
    }
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn rows() -> Vec<(&'static str, Value)> {
    let v = Value::Error(CellError::Value);
    let n = Value::Error(CellError::Num);
    vec![
        // GCD / LCM operand types
        ("=GCD(P1:P3)", v.clone()),
        ("=GCD(Q1:Q3)", v.clone()),
        ("=GCD(R1:R3)", Value::Number(2.0)),
        ("=GCD(S1:S3)", Value::Number(2.0)),
        ("=GCD(T1:T3)", v.clone()),
        ("=GCD(U1:U3)", v.clone()),
        ("=GCD(R2)", v.clone()),
        ("=GCD(TRUE,4)", v.clone()),
        (r#"=GCD("x",4)"#, v.clone()),
        (r#"=GCD("6",4)"#, Value::Number(2.0)),
        (r#"=GCD({4,"x"})"#, v.clone()),
        ("=GCD({4,TRUE})", v.clone()),
        ("=GCD(P1:P3,2)", v.clone()),
        ("=LCM(P1:P3)", v.clone()),
        ("=LCM(Q1:Q3)", v.clone()),
        ("=LCM(R1:R3)", Value::Number(0.0)),
        ("=LCM(S1:S3)", Value::Number(24.0)),
        ("=LCM(U1:U3)", v.clone()),
        ("=LCM(TRUE,4)", v.clone()),
        (r#"=LCM({4,"x"})"#, v.clone()),
        ("=LCM({4,TRUE})", v.clone()),
        // ATAN2: #NUM! when y/x overflows
        ("=ATAN2(1E-300,1E+300)", n.clone()),
        ("=ATAN2(1E-300,-1E+300)", n.clone()),
        ("=ATAN2(-1E-300,1E+300)", n.clone()),
        ("=ATAN2(-1E-300,-1E+300)", n.clone()),
        ("=ATAN2(1E-200,1E+200)", n.clone()),
        ("=ATAN2(1E-150,1E+150)", Value::Number(FRAC_PI_2)),
        ("=ATAN2(1E-160,1E+150)", n.clone()),
        ("=ATAN2(1,1E+300*1E+8)", Value::Number(FRAC_PI_2)),
        ("=ATAN2(0.5,1E+300*1E+8)", n.clone()),
        ("=ATAN2(0.1,1E+300*1E+8)", n.clone()),
        ("=ATAN2(1E-300,1)", Value::Number(FRAC_PI_2)),
        ("=ATAN2(1E-300,1E+10)", n.clone()),
        ("=ATAN2(1E+300,1E-300)", Value::Number(0.0)),
        ("=ATAN2(-1E+300,1E-300)", Value::Number(PI)),
        ("=ATAN2(-1E+300,-1E-300)", Value::Number(-PI)),
        ("=ATAN2(1E-300,0)", Value::Number(0.0)),
        ("=ATAN2(0,1E-300)", Value::Number(FRAC_PI_2)),
        ("=ATAN2(0,-1E-300)", Value::Number(-FRAC_PI_2)),
        // Subnormal number text; IMSQRT of tiny values
        (r#"=IMSQRT("-1E-310")"#, n.clone()),
        (r#"=IMSQRT("1E-310")"#, n.clone()),
        (r#"=IMSQRT("-1E-308")"#, t("0")),
        (r#"=IMSQRT("-3E-308")"#, t("0")),
        (r#"=IMSQRT("1E-310i")"#, n.clone()),
        (r#"=IMSQRT("-1E-155")"#, t("0")),
        (r#"=IMSQRT("-1E-162")"#, t("0")),
        (r#"=IMSQRT("-1E-170")"#, t("0")),
        (r#"=IMABS("1E-310")"#, n.clone()),
        (r#"=IMREAL("1E-310")"#, n.clone()),
        (r#"=IMSUM("1E-310","1")"#, n.clone()),
        (r#"=VALUE("1E-310")"#, v.clone()),
        (r#"=IMSQRT("-1E-300")"#, t("0")),
        (r#"=IMLN("1E-310")"#, n.clone()),
        // PERMUT / PERMUTATIONA / COMBIN / COMBINA n limit
        ("=PERMUTATIONA(10000000000,30)", n.clone()),
        ("=PERMUTATIONA(10000000000,1)", n.clone()),
        ("=PERMUTATIONA(10000000000,2)", n.clone()),
        ("=PERMUTATIONA(1000000000,2)", Value::Number(1e18)),
        ("=PERMUTATIONA(2^31-1,2)", n.clone()),
        ("=PERMUTATIONA(2^31,2)", n.clone()),
        ("=PERMUTATIONA(2^32-1,2)", n.clone()),
        ("=PERMUTATIONA(2^32,2)", n.clone()),
        ("=PERMUTATIONA(10,308)", Value::Number(1e308)),
        ("=PERMUTATIONA(10,309)", n.clone()),
        ("=PERMUTATIONA(5000000000,2)", n.clone()),
        ("=PERMUT(10000000000,2)", n.clone()),
        ("=PERMUT(1000000000,2)", Value::Number(9.99999999e17)),
        ("=PERMUT(2^31-1,2)", n.clone()),
        ("=PERMUT(2^31,2)", n.clone()),
        ("=PERMUT(2^32,2)", n.clone()),
        ("=PERMUT(10000000000,1)", n.clone()),
        ("=COMBIN(10000000000,2)", n.clone()),
        ("=COMBIN(2^32,2)", n.clone()),
        ("=COMBINA(2^31,2)", n),
    ]
}

#[test]
fn argument_edges_1130_match_excel() {
    let mut bad = Vec::new();
    for (f, want) in rows() {
        let got = eval(f);
        if got != want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows().len(), bad.join("\n"));
}
