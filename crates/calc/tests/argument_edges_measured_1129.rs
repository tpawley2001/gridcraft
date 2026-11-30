//! Argument edges of math, statistics, financial and engineering functions (logical arguments, factorial
//! limits, overflow) as Excel gives them. Expected values measured in Microsoft 365 Excel (en-US,
//! CalculateFull) on synthetic probe workbooks.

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
        (r#"=DELTA(TRUE,1)"#, Value::Error(CellError::Value)),
        (r#"=GESTEP(TRUE)"#, Value::Error(CellError::Value)),
        (r#"=BESSELI("2",TRUE)"#, Value::Error(CellError::Value)),
        (r#"=FACT(-0.5)"#, Value::Error(CellError::Num)),
        (r#"=COMBIN(1029,514)"#, Value::Number(1.4298206864989032e308)),
        (r#"=MULTINOMIAL(170,1)"#, Value::Error(CellError::Num)),
        (r#"=GCD(2^53,6)"#, Value::Number(2.0)),
        (r#"=SERIESSUM(0,-1,1,{1,2})"#, Value::Error(CellError::Num)),
        (r#"=PV(-1,10,-100)"#, Value::Error(CellError::Div0)),
        (r#"=STDEVP(1E+200,1E+200)"#, Value::Error(CellError::Num)),
        (r#"=SKEW.P(1E+300,-1E+300,0)"#, Value::Error(CellError::Div0)),
        (r#"=CHIINV(0.05,10000000000)"#, Value::Error(CellError::Num)),
        (r#"=DELTA("1",1)"#, Value::Number(1.0)),
        (r#"=DELTA(1.0000000000001,1)"#, Value::Number(0.0)),
        (r#"=GESTEP(5,5)"#, Value::Number(1.0)),
        (r#"=FACT(171)"#, Value::Error(CellError::Num)),
        (r#"=FACT(3.9)"#, Value::Number(6.0)),
        (r#"=COMBIN(1030,515)"#, Value::Error(CellError::Num)),
        (r#"=COMBIN(5.9,2.9)"#, Value::Number(10.0)),
        (r#"=MULTINOMIAL(-1,2)"#, Value::Error(CellError::Num)),
        (r#"=GCD(9.9,6.1)"#, Value::Number(3.0)),
        (r#"=GCD(-2,4)"#, Value::Error(CellError::Num)),
        (r#"=LCM(2^30,3^19)"#, Value::Error(CellError::Num)),
        (r#"=LCM(1,"3")"#, Value::Number(3.0)),
    ]
}

#[test]
fn argument_edges_match_excel() {
    let mut bad = Vec::new();
    for (f, want) in rows() {
        let got = eval(f);
        if got != want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows().len(), bad.join("\n"));
}
