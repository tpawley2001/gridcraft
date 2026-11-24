//! The A statistics (MAXA, MINA, AVERAGEA, VARA, VARPA, STDEVA, STDEVPA) treat TRUE/FALSE/text inside an array
//! constant differently from a range or a typed argument. Every expected value was measured in Microsoft 365 Excel.

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

#[allow(dead_code)]
enum E {
    T(&'static str),
    B(bool),
    N(f64),
    Err(&'static str),
}

fn eval(s: &mut Session, formula: &str) -> Value {
    s.execute("cell.set", json!({"cell": "C1", "input": formula})).unwrap();
    s.doc().unwrap().wb.active().unwrap().value(CellRef::parse("C1").unwrap())
}

fn check(s: &mut Session, rows: &[(&str, E)]) {
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(s, f);
        let ok = match (want, &got) {
            (E::T(t), Value::Text(g)) => **g == **t,
            (E::B(b), Value::Bool(g)) => g == b,
            (E::N(n), Value::Number(g)) => (g - n).abs() <= 1e-12 * n.abs().max(1.0),
            (E::Err(e), Value::Error(g)) => g.to_string() == *e,
            _ => false,
        };
        if !ok {
            bad.push(format!("{f} -> {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
fn a_statistics_over_array_constants_ranges_and_arguments() {
    let mut s = Session::new();
    s.new_workbook();
    for (cell, input) in [("E1", "5"), ("E2", "TRUE"), ("E3", "x"), ("E4", "2")] {
        s.execute("cell.set", json!({"cell": cell, "input": input})).unwrap();
    }
    check(
        &mut s,
        &[
            (r##"=MAXA({5,TRUE,"x",2})"##, E::N(5.0)),
            (r##"=MAXA({5,FALSE,3})"##, E::N(5.0)),
            (r##"=MAXA(E1:E4)"##, E::N(5.0)),
            (r##"=MAXA(5,TRUE,2)"##, E::N(5.0)),
            (r##"=MINA({5,TRUE,"x",2})"##, E::N(2.0)),
            (r##"=MINA({5,FALSE,3})"##, E::N(3.0)),
            (r##"=MINA(E1:E4)"##, E::N(0.0)),
            (r##"=MINA(5,TRUE,2)"##, E::N(1.0)),
            (r##"=AVERAGEA({5,TRUE,"x",2})"##, E::N(2.3333333333333335)),
            (r##"=AVERAGEA({5,FALSE,3})"##, E::N(4.0)),
            (r##"=AVERAGEA(E1:E4)"##, E::N(2.0)),
            (r##"=AVERAGEA(5,TRUE,2)"##, E::N(2.6666666666666665)),
            (r##"=VARA({5,TRUE,"x",2})"##, E::N(4.5)),
            (r##"=VARA({5,FALSE,3})"##, E::N(2.0)),
            (r##"=VARA(E1:E4)"##, E::N(4.666666666666667)),
            (r##"=VARA(5,TRUE,2)"##, E::N(4.333333333333334)),
            (r##"=VARPA({5,TRUE,"x",2})"##, E::N(2.25)),
            (r##"=VARPA({5,FALSE,3})"##, E::N(1.0)),
            (r##"=VARPA(E1:E4)"##, E::N(3.5)),
            (r##"=VARPA(5,TRUE,2)"##, E::N(2.888888888888889)),
            (r##"=STDEVA({5,TRUE,"x",2})"##, E::N(2.1213203435596424)),
            (r##"=STDEVA({5,FALSE,3})"##, E::N(std::f64::consts::SQRT_2)),
            (r##"=STDEVA(E1:E4)"##, E::N(2.160246899469287)),
            (r##"=STDEVA(5,TRUE,2)"##, E::N(2.081665999466133)),
            (r##"=STDEVPA({5,TRUE,"x",2})"##, E::N(1.5)),
            (r##"=STDEVPA({5,FALSE,3})"##, E::N(1.0)),
            (r##"=STDEVPA(E1:E4)"##, E::N(1.8708286933869707)),
            (r##"=STDEVPA(5,TRUE,2)"##, E::N(1.699673171197595)),
            (r##"=SUM({5,TRUE,"x",2})"##, E::N(7.0)),
            (r##"=SUM({5,FALSE,3})"##, E::N(8.0)),
            (r##"=SUM(E1:E4)"##, E::N(7.0)),
            (r##"=SUM(5,TRUE,2)"##, E::N(8.0)),
            (r##"=COUNT({5,TRUE,"x",2})"##, E::N(2.0)),
            (r##"=COUNT({5,FALSE,3})"##, E::N(2.0)),
            (r##"=COUNT(E1:E4)"##, E::N(2.0)),
            (r##"=COUNT(5,TRUE,2)"##, E::N(3.0)),
            (r##"=COUNTA({5,TRUE,"x",2})"##, E::N(4.0)),
            (r##"=COUNTA({5,FALSE,3})"##, E::N(3.0)),
            (r##"=COUNTA(E1:E4)"##, E::N(4.0)),
            (r##"=COUNTA(5,TRUE,2)"##, E::N(3.0)),
        ],
    );
}
