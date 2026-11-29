//! Excel holds the result of * / ^ EXP PRODUCT and the hyperbolic functions as 0 when it is smaller in size than
//! 2.2250738585072014E-308; + - and SUM keep such intermediates. E1 = 1E-307, E2 = 1E-13,
//! E3 = 2.2250738585072014E-308, each formula in B1. Every expected value was measured in Microsoft 365 Excel
//! (en-US, CalculateFull) on a synthetic probe workbook. An expected 0 must be exactly 0; other numbers to 1e-12.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for (r, v) in [1e-307, 1e-13, 2.2250738585072014e-308].into_iter().enumerate() {
        s.cells.set(CellRef::new(r as u32, 4), Cell::value(Value::Number(v)));
    }
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn rows() -> Vec<(&'static str, Value)> {
    vec![
        (r#"=1E-307*1E-13"#, Value::Number(0.0)),
        (r#"=1E-307*1E-13=0"#, Value::Bool(true)),
        (r#"=(1E-307*1E-13)*1E20"#, Value::Number(0.0)),
        (r#"=LOG10(1E-307*1E-13)"#, Value::Error(CellError::Num)),
        (r#"=1E-307/1E13"#, Value::Number(0.0)),
        (r#"=(1E-307/1E13)*1E20"#, Value::Number(0.0)),
        (r#"=E1*E2"#, Value::Number(0.0)),
        (r#"=(E1*E2)*1E20"#, Value::Number(0.0)),
        (r#"=E3/2"#, Value::Number(0.0)),
        (r#"=(E3/2)*1E10"#, Value::Number(0.0)),
        (r#"=E3/2=0"#, Value::Bool(true)),
        (r#"=10^-310"#, Value::Number(0.0)),
        (r#"=(10^-310)*1E20"#, Value::Number(0.0)),
        (r#"=POWER(10,-310)"#, Value::Number(0.0)),
        (r#"=POWER(10,-310)*1E20"#, Value::Number(0.0)),
        (r#"=EXP(-720)"#, Value::Number(0.0)),
        (r#"=EXP(-720)*1E300"#, Value::Number(2.03223080241836e-13)),
        (r#"=EXP(-745)"#, Value::Number(0.0)),
        (r#"=1E-307-0.99999E-307"#, Value::Number(0.0)),
        (r#"=(1E-307-0.99999E-307)*1E20"#, Value::Number(9.999999999836434e-293)),
        (r#"=SUM(1E-307,-0.99999E-307)*1E20"#, Value::Number(9.999999999836434e-293)),
        (r#"=PRODUCT(1E-307,1E-13)*1E20"#, Value::Number(0.0)),
        (r#"=SECH(709)"#, Value::Number(2.433561501246846e-308)),
        (r#"=SECH(709.7)"#, Value::Number(0.0)),
        (r#"=SECH(710)*1E300"#, Value::Number(0.0)),
        (r#"=CSCH(709.7)"#, Value::Number(0.0)),
        (r#"=CSCH(710)*1E300"#, Value::Number(0.0)),
        (r#"=1/9.99E307/100"#, Value::Number(0.0)),
        (r#"=(1/9.99E307/100)*1E20"#, Value::Number(0.0)),
        (r#"=ISNUMBER(1E-307*1E-13)"#, Value::Bool(true)),
        (r#"=SIGN(1E-307*1E-13)"#, Value::Number(0.0)),
        (r#"=SINH(709.7)"#, Value::Number(8.274920138401322e+307)),
        (r#"=SINH(709.78)"#, Value::Number(8.964113971972578e+307)),
        (r#"=SINH(709.79)"#, Value::Error(CellError::Num)),
        (r#"=COSH(709.78)"#, Value::Number(8.964113971972578e+307)),
        (r#"=COSH(709.79)"#, Value::Error(CellError::Num)),
        (r#"=GAMMALN(171.7)*0+EXP(-709)*1E300"#, Value::Number(1.216780750623423e-08)),
    ]
}

fn same(got: &Value, want: &Value) -> bool {
    match (got, want) {
        (Value::Number(g), Value::Number(w)) if *w == 0.0 => *g == 0.0,
        (Value::Number(g), Value::Number(w)) => ((g - w) / w).abs() <= 1e-12,
        _ => got == want,
    }
}

#[test]
fn subnormal_results_match_excel() {
    let mut bad = Vec::new();
    for (f, want) in rows() {
        let got = eval(f);
        if !same(&got, &want) {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows().len(), bad.join("\n"));
}
