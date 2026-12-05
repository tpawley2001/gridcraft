//! Text read as a number by VALUE, NUMBERVALUE, DATEVALUE, TIMEVALUE and arithmetic coercion
//! (`--A1`, `A1+0`): fractions with a currency sign or percent, doubled spaces, NUMBERVALUE with
//! AM/PM or non-breaking spaces, Arabic-Indic digits, a time past 24 hours in DATEVALUE.
//! Expected values measured from Microsoft 365 Excel (en-US) full-recalculation results of a
//! synthetic probe workbook; no Excel-produced bytes are included here.
use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Want {
    Num(f64),
    Err,
}
use Want::{Err, Num};

/// (text in A1, formula in B1, Excel's result; `Err` = #VALUE!)
const ROWS: &[(&str, &str, Want)] = &[
    ("1 1/2", "=VALUE(A1)", Num(1.5)),
    ("1 1/2", "=NUMBERVALUE(A1)", Num(46328.0)),
    ("1 1/2", "=NUMBERVALUE(A1,\",\",\".\")", Num(46328.0)),
    ("1 1/2", "=DATEVALUE(A1)", Err),
    ("1 1/2", "=TIMEVALUE(A1)", Err),
    ("1 1/2", "=--A1", Num(1.5)),
    ("1 1/2", "=A1+0", Num(1.5)),
    ("1  1/2", "=VALUE(A1)", Err),
    ("1  1/2", "=NUMBERVALUE(A1)", Num(46328.0)),
    ("1  1/2", "=NUMBERVALUE(A1,\",\",\".\")", Num(46328.0)),
    ("1  1/2", "=DATEVALUE(A1)", Err),
    ("1  1/2", "=TIMEVALUE(A1)", Err),
    ("1  1/2", "=--A1", Err),
    ("1  1/2", "=A1+0", Err),
    ("1 1/2%", "=VALUE(A1)", Num(0.015)),
    ("1 1/2%", "=NUMBERVALUE(A1)", Num(463.28)),
    ("1 1/2%", "=NUMBERVALUE(A1,\",\",\".\")", Num(463.28)),
    ("1 1/2%", "=DATEVALUE(A1)", Err),
    ("1 1/2%", "=TIMEVALUE(A1)", Err),
    ("1 1/2%", "=--A1", Num(0.015)),
    ("1 1/2%", "=A1+0", Num(0.015)),
    ("$1 1/2", "=VALUE(A1)", Num(1.5)),
    ("$1 1/2", "=NUMBERVALUE(A1)", Err),
    ("$1 1/2", "=NUMBERVALUE(A1,\",\",\".\")", Err),
    ("$1 1/2", "=DATEVALUE(A1)", Err),
    ("$1 1/2", "=TIMEVALUE(A1)", Err),
    ("$1 1/2", "=--A1", Num(1.5)),
    ("$1 1/2", "=A1+0", Num(1.5)),
    ("1.5%", "=VALUE(A1)", Num(0.015)),
    ("1.5%", "=NUMBERVALUE(A1)", Num(0.015)),
    ("1.5%", "=NUMBERVALUE(A1,\",\",\".\")", Num(0.15)),
    ("1.5%", "=DATEVALUE(A1)", Err),
    ("1.5%", "=TIMEVALUE(A1)", Err),
    ("1.5%", "=--A1", Num(0.015)),
    ("1.5%", "=A1+0", Num(0.015)),
    ("1\u{a0}5", "=VALUE(A1)", Err),
    ("1\u{a0}5", "=NUMBERVALUE(A1)", Err),
    ("1\u{a0}5", "=NUMBERVALUE(A1,\",\",\".\")", Err),
    ("1\u{a0}5", "=DATEVALUE(A1)", Err),
    ("1\u{a0}5", "=TIMEVALUE(A1)", Err),
    ("1\u{a0}5", "=--A1", Err),
    ("1\u{a0}5", "=A1+0", Err),
    ("1\u{2002}5", "=VALUE(A1)", Err),
    ("1\u{2002}5", "=NUMBERVALUE(A1)", Err),
    ("1\u{2002}5", "=NUMBERVALUE(A1,\",\",\".\")", Err),
    ("1\u{2002}5", "=DATEVALUE(A1)", Err),
    ("1\u{2002}5", "=TIMEVALUE(A1)", Err),
    ("1\u{2002}5", "=--A1", Err),
    ("1\u{2002}5", "=A1+0", Err),
    ("\u{661}\u{662}", "=VALUE(A1)", Num(12.0)),
    ("\u{661}\u{662}", "=NUMBERVALUE(A1)", Num(12.0)),
    ("\u{661}\u{662}", "=NUMBERVALUE(A1,\",\",\".\")", Num(12.0)),
    ("\u{661}\u{662}", "=DATEVALUE(A1)", Err),
    ("\u{661}\u{662}", "=TIMEVALUE(A1)", Err),
    ("\u{661}\u{662}", "=--A1", Num(12.0)),
    ("\u{661}\u{662}", "=A1+0", Num(12.0)),
    ("\u{ff11}\u{ff12}", "=VALUE(A1)", Err),
    ("\u{ff11}\u{ff12}", "=NUMBERVALUE(A1)", Err),
    ("\u{ff11}\u{ff12}", "=NUMBERVALUE(A1,\",\",\".\")", Err),
    ("\u{ff11}\u{ff12}", "=DATEVALUE(A1)", Err),
    ("\u{ff11}\u{ff12}", "=TIMEVALUE(A1)", Err),
    ("\u{ff11}\u{ff12}", "=--A1", Err),
    ("\u{ff11}\u{ff12}", "=A1+0", Err),
    ("1:30 PM", "=VALUE(A1)", Num(0.5625)),
    ("1:30 PM", "=NUMBERVALUE(A1)", Err),
    ("1:30 PM", "=NUMBERVALUE(A1,\",\",\".\")", Err),
    ("1:30 PM", "=DATEVALUE(A1)", Num(0.0)),
    ("1:30 PM", "=TIMEVALUE(A1)", Num(0.5625)),
    ("1:30 PM", "=--A1", Num(0.5625)),
    ("1:30 PM", "=A1+0", Num(0.5625)),
    ("25:00", "=VALUE(A1)", Num(1.0416666666666667)),
    ("25:00", "=NUMBERVALUE(A1)", Num(1.0416666666666667)),
    ("25:00", "=NUMBERVALUE(A1,\",\",\".\")", Num(1.0416666666666667)),
    ("25:00", "=DATEVALUE(A1)", Num(1.0)),
    ("25:00", "=TIMEVALUE(A1)", Num(0.04166666666666674)),
    ("25:00", "=--A1", Num(1.0416666666666667)),
    ("25:00", "=A1+0", Num(1.0416666666666667)),
    ("12:30 AM", "=VALUE(A1)", Num(0.020833333333333332)),
    ("12:30 AM", "=NUMBERVALUE(A1)", Err),
    ("12:30 AM", "=NUMBERVALUE(A1,\",\",\".\")", Err),
    ("12:30 AM", "=DATEVALUE(A1)", Num(0.0)),
    ("12:30 AM", "=TIMEVALUE(A1)", Num(0.020833333333333332)),
    ("12:30 AM", "=--A1", Num(0.020833333333333332)),
    ("12:30 AM", "=A1+0", Num(0.020833333333333332)),
    ("\u{a5}1", "=VALUE(A1)", Err),
    ("\u{a5}1", "=NUMBERVALUE(A1)", Err),
    ("\u{a5}1", "=NUMBERVALUE(A1,\",\",\".\")", Err),
    ("\u{a5}1", "=DATEVALUE(A1)", Err),
    ("\u{a5}1", "=TIMEVALUE(A1)", Err),
    ("\u{a5}1", "=--A1", Err),
    ("\u{a5}1", "=A1+0", Err),
    ("\u{a3}1", "=VALUE(A1)", Err),
    ("\u{a3}1", "=NUMBERVALUE(A1)", Err),
    ("\u{a3}1", "=NUMBERVALUE(A1,\",\",\".\")", Err),
    ("\u{a3}1", "=DATEVALUE(A1)", Err),
    ("\u{a3}1", "=TIMEVALUE(A1)", Err),
    ("\u{a3}1", "=--A1", Err),
    ("\u{a3}1", "=A1+0", Err),
];

fn eval(text: &str, formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 0), Cell::value(Value::from(text)));
    sheet.cells.set(CellRef::new(0, 1), Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(CellRef::new(0, 1))
}

#[test]
fn text_coercion_edges_like_excel() {
    let mut bad = Vec::new();
    for (text, formula, want) in ROWS {
        let got = eval(text, formula);
        let ok = match (want, &got) {
            (Num(w), Value::Number(n)) => (n - w).abs() <= 1e-12 * w.abs().max(1.0),
            (Err, Value::Error(CellError::Value)) => true,
            _ => false,
        };
        if !ok {
            let w = match want {
                Num(w) => format!("{w}"),
                Err => "#VALUE!".into(),
            };
            bad.push(format!("A1={text:?} {formula}: got {got:?}, Excel {w}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), ROWS.len(), bad.join("\n"));
}
