//! Complex-number text functions at the edges: spaces around the number are accepted, the modulus is the
//! unscaled sqrt(x*x + y*y) (overflow #NUM!, underflow 0), IMTAN stays finite for a large imaginary part.
//! Expected values measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe workbooks.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn rows() -> Vec<(&'static str, Value)> {
    vec![
        (r#"=IMREAL(" 1+i")"#, Value::Number(1.0)),
        (r#"=IMAGINARY(" 1+i")"#, Value::Number(1.0)),
        (r#"=IMABS(" 1+i")"#, Value::Number(std::f64::consts::SQRT_2)),
        (r#"=IMARGUMENT(" 1+i")"#, Value::Number(std::f64::consts::FRAC_PI_4)),
        (r#"=IMREAL("1+i ")"#, Value::Number(1.0)),
        (r#"=IMAGINARY("1+i ")"#, Value::Number(1.0)),
        (r#"=IMABS("1+i ")"#, Value::Number(std::f64::consts::SQRT_2)),
        (r#"=IMARGUMENT("1+i ")"#, Value::Number(std::f64::consts::FRAC_PI_4)),
        (r#"=IMLN("1E308")"#, Value::Error(CellError::Num)),
        (r#"=IMSQRT("1E308")"#, Value::Error(CellError::Num)),
        (r#"=IMLOG2("1E308")"#, Value::Error(CellError::Num)),
        (r#"=IMLN("1E-308i")"#, Value::Error(CellError::Num)),
        (r#"=IMLOG2("1E-308i")"#, Value::Error(CellError::Num)),
        (r#"=IMSQRT("1E-308i")"#, Value::Text("0".into())),
        (r#"=IMSQRT("1E-300i")"#, Value::Text("0".into())),
        (r#"=IMSQRT("1E308+1E308i")"#, Value::Error(CellError::Num)),
        (r#"=IMTAN("400i")"#, Value::Text("i".into())),
        (r#"=IMTAN("-400i")"#, Value::Text("-i".into())),
        (r#"=IMPOWER("1E200",2)"#, Value::Error(CellError::Num)),
        (r#"=IMPOWER("1E-200i",2)"#, Value::Text("0".into())),
        (r#"=IMEXP("1E308")"#, Value::Error(CellError::Num)),
        (r#"=IMEXP("1E-308i")"#, Value::Text("1".into())),
        (r#"=IMSQRT("400i")"#, Value::Text("14.142135623731+14.1421356237309i".into())),
        (r#"=IMSQRT("-400i")"#, Value::Text("14.142135623731-14.1421356237309i".into())),
    ]
}

#[test]
fn complex_text_edges_match_excel() {
    let mut bad = Vec::new();
    for (f, want) in rows() {
        let got = eval(f);
        if got != want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows().len(), bad.join("\n"));
}
