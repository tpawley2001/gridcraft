//! FORECAST.ETS / .CONFINT / .SEASONALITY / .STAT argument checks and timeline handling, as measured in Microsoft 365
//! Excel (en-US, CalculateFull) on a synthetic probe workbook (1205dl). Formulas and Excel's cached values only.
//! Rows marked `true` already matched when this test was written (guards); `false` rows are the targets.
#![allow(clippy::excessive_precision)] // Excel's cached values, digit for digit

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Want {
    Num(f64),
    Err(CellError),
}
use Want::{Err, Num};

const Q: [f64; 12] = [3.0, 5.0, 4.0, 6.0, 5.0, 7.0, 6.0, 8.0, 7.0, 9.0, 8.0, 10.0];

fn workbook() -> Workbook {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for i in 0..12u32 {
        let n = f64::from(i + 1);
        let r = if i < 5 { n } else { n + 1.0 };
        let s = if i == 6 { 6.0 } else { n };
        let t = [2.0, 1.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0][i as usize];
        sheet.cells.set(CellRef::new(i, 15), Cell::value(Value::Number(n))); // P
        sheet.cells.set(CellRef::new(i, 16), Cell::value(Value::Number(Q[i as usize]))); // Q
        sheet.cells.set(CellRef::new(i, 17), Cell::value(Value::Number(r))); // R: no 6
        sheet.cells.set(CellRef::new(i, 18), Cell::value(Value::Number(s))); // S: 6 twice, no 7
        sheet.cells.set(CellRef::new(i, 19), Cell::value(Value::Number(t))); // T: unsorted
        let u = if i == 4 { Value::Text("x".into()) } else { Value::Number(n) };
        sheet.cells.set(CellRef::new(i, 20), Cell::value(u)); // U: text at U5
    }
    wb
}

const ROWS: &[(&str, Want, bool)] = &[
    ("=FORECAST.ETS(13,Q1:Q12,P1:P12)", Num(9.0), true),
    ("=FORECAST.ETS.CONFINT(13,Q1:Q12,P1:P12)", Num(0.0), true),
    ("=FORECAST.ETS.SEASONALITY(Q1:Q12,P1:P12)", Num(2.0), true),
    ("=FORECAST.ETS.STAT(Q1:Q12,P1:P12,1)", Num(0.751), true),
    ("=FORECAST.ETS(13,Q1:Q12,R1:R12)", Num(9.9999500789756119), false),
    ("=FORECAST.ETS.CONFINT(13,Q1:Q12,R1:R12)", Err(CellError::Num), false),
    ("=FORECAST.ETS.SEASONALITY(Q1:Q12,R1:R12)", Num(2.0), true),
    ("=FORECAST.ETS.STAT(Q1:Q12,R1:R12,1)", Num(0.1), false),
    ("=FORECAST.ETS(13,Q1:Q12,S1:S12)", Num(9.2478759685423686), false),
    ("=FORECAST.ETS.CONFINT(13,Q1:Q12,S1:S12)", Num(0.74959904272612599), false),
    ("=FORECAST.ETS.SEASONALITY(Q1:Q12,S1:S12)", Num(2.0), false),
    ("=FORECAST.ETS.STAT(Q1:Q12,S1:S12,1)", Num(0.126), false),
    ("=FORECAST.ETS(13,Q1:Q12,T1:T12)", Num(9.2293366670201884), false),
    ("=FORECAST.ETS.CONFINT(13,Q1:Q12,T1:T12)", Num(2.0301522770324554), false),
    ("=FORECAST.ETS.SEASONALITY(Q1:Q12,T1:T12)", Num(2.0), false),
    ("=FORECAST.ETS.STAT(Q1:Q12,T1:T12,1)", Num(0.251), false),
    ("=FORECAST.ETS(13,Q1:Q12,U1:U12)", Num(9.3111327585225236), false),
    ("=FORECAST.ETS.CONFINT(13,Q1:Q12,U1:U12)", Num(0.95194564646285529), false),
    ("=FORECAST.ETS.SEASONALITY(Q1:Q12,U1:U12)", Num(2.0), false),
    ("=FORECAST.ETS.STAT(Q1:Q12,U1:U12,1)", Num(0.251), false),
    ("=FORECAST.ETS(13,Q1:Q12,P1:P12,0)", Num(9.8592580231710052), false),
    ("=FORECAST.ETS(13,Q1:Q12,P1:P12,1)", Num(9.0), true),
    ("=FORECAST.ETS(13,Q1:Q12,P1:P12,2)", Num(9.0), true),
    ("=FORECAST.ETS(13,Q1:Q12,P1:P12,3)", Num(9.8601673052204113), true),
    ("=FORECAST.ETS(13,Q1:Q12,P1:P12,4)", Num(9.0), true),
    ("=FORECAST.ETS(13,Q1:Q12,P1:P12,8)", Num(9.8592580231710052), false),
    ("=FORECAST.ETS(13,Q1:Q12,P1:P12,4.9)", Err(CellError::Num), false),
    ("=FORECAST.ETS(13,Q1:Q12,P1:P12,-1)", Err(CellError::Num), true),
    ("=FORECAST.ETS(13,Q1:Q12,P1:P12,8761)", Num(9.8592580231710052), false),
    ("=FORECAST.ETS(13,Q1:Q12,P1:P12,TRUE)", Num(9.0), true),
    ("=FORECAST.ETS(13,Q1:Q12,P1:P12,\"2\")", Num(9.0), true),
    ("=FORECAST.ETS(13,Q1:Q12,R1:R12,1,0)", Num(9.0621748984028052), false),
    ("=FORECAST.ETS(13,Q1:Q12,R1:R12,1,1)", Num(9.9999500789756119), false),
    ("=FORECAST.ETS(13,Q1:Q12,R1:R12,1,2)", Err(CellError::Num), true),
    ("=FORECAST.ETS(13,Q1:Q12,R1:R12,1,TRUE)", Num(9.9999500789756119), false),
    ("=FORECAST.ETS(13,Q1:Q12,R1:R12,1,-1)", Err(CellError::Num), true),
    ("=FORECAST.ETS(13,Q1:Q12,S1:S12,1,1,0)", Err(CellError::Num), false),
    ("=FORECAST.ETS(13,Q1:Q12,S1:S12,1,1,1)", Num(9.2478759685423686), false),
    ("=FORECAST.ETS(13,Q1:Q12,S1:S12,1,1,2)", Num(1.0758690432615425), false),
    ("=FORECAST.ETS(13,Q1:Q12,S1:S12,1,1,7)", Num(10.485020486592113), false),
    ("=FORECAST.ETS(13,Q1:Q12,S1:S12,1,1,8)", Err(CellError::Num), true),
    ("=FORECAST.ETS(13,Q1:Q12,S1:S12,1,1,1.5)", Err(CellError::Num), false),
    ("=FORECAST.ETS.STAT(Q1:Q12,P1:P12,0)", Err(CellError::Num), true),
    ("=FORECAST.ETS.STAT(Q1:Q12,P1:P12,1)", Num(0.751), true),
    ("=FORECAST.ETS.STAT(Q1:Q12,P1:P12,2)", Num(1E-3), true),
    ("=FORECAST.ETS.STAT(Q1:Q12,P1:P12,3)", Num(1E-3), true),
    ("=FORECAST.ETS.STAT(Q1:Q12,P1:P12,4)", Num(0.0), true),
    ("=FORECAST.ETS.STAT(Q1:Q12,P1:P12,5)", Num(0.0), true),
    ("=FORECAST.ETS.STAT(Q1:Q12,P1:P12,6)", Num(0.0), true),
    ("=FORECAST.ETS.STAT(Q1:Q12,P1:P12,7)", Num(0.0), true),
    ("=FORECAST.ETS.STAT(Q1:Q12,P1:P12,8)", Num(1.0), true),
    ("=FORECAST.ETS.STAT(Q1:Q12,P1:P12,9)", Err(CellError::Num), true),
    ("=FORECAST.ETS(13,Q1:Q2,P1:P2)", Num(27.0), true),
    ("=FORECAST.ETS(13,Q1:Q3,P1:P3)", Num(10.458135000000002), false),
    ("=FORECAST.ETS(0,Q1:Q12,P1:P12)", Err(CellError::Num), true),
    ("=FORECAST.ETS(12,Q1:Q12,P1:P12)", Num(10.0), true),
    ("=FORECAST.ETS(100,Q1:Q12,P1:P12)", Num(54.0), true),
    ("=FORECAST.ETS(13,Q1:Q12,P1:P11)", Err(CellError::NA), true),
    ("=FORECAST.ETS.CONFINT(13,Q1:Q12,P1:P12,0.5)", Num(0.0), true),
    ("=FORECAST.ETS.CONFINT(13,Q1:Q12,P1:P12,1)", Err(CellError::Num), true),
    ("=FORECAST.ETS.CONFINT(13,Q1:Q12,P1:P12,0)", Num(0.0), false),
    ("=FORECAST.ETS.SEASONALITY(Q1:Q3,P1:P3)", Num(0.0), true),
    ("=FORECAST.ETS(13.5,Q1:Q12,P1:P12)", Num(10.0), true),
    ("=FORECAST.ETS({13,14},Q1:Q12,P1:P12)", Num(9.0), true),
];

/// Rows (1-based) whose Excel value depends on Excel's seasonal / three-point parameter search, which these
/// measurements can't pin down (held as P02-327): the seasonal fits on the gappy R and duplicate S timelines
/// and the three-point fit. Checked only by the ignored `held_rows_match_excel`.
const HELD: &[usize] = &[5, 8, 9, 10, 12, 33, 35, 38, 54];

fn check(only_matched: bool) {
    check_rows(|row, matched| matched == only_matched && !HELD.contains(&row));
}

fn check_rows(pick: impl Fn(usize, bool) -> bool) {
    let mut failures = Vec::new();
    for (i, (f, want, matched)) in ROWS.iter().enumerate() {
        if !pick(i + 1, *matched) {
            continue;
        }
        let mut wb = workbook();
        let at = CellRef::new(0, 0);
        wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(f)));
        Calc::new().recalc_all(&mut wb);
        let got = wb.sheet(0).unwrap().value(at);
        let ok = match (want, &got) {
            (Num(w), Value::Number(g)) => (g - w).abs() <= 1e-6 * w.abs().max(1.0),
            (Err(w), Value::Error(g)) => w == g,
            _ => false,
        };
        if !ok {
            let w = match want {
                Num(w) => format!("{w}"),
                Err(e) => format!("{e:?}"),
            };
            failures.push(format!("row {}: {f}: got {got:?}, Excel {w}", i + 1));
        }
    }
    assert!(failures.is_empty(), "{} rows differ:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn guards_rows_that_already_match_excel() {
    check(true);
}

#[test]
fn ets_edges_match_excel() {
    check(false);
}

#[test]
#[ignore = "P02-327: Excel's seasonal / three-point ETS parameter search is not identified yet"]
fn held_rows_match_excel() {
    check_rows(|row, _| HELD.contains(&row));
}
