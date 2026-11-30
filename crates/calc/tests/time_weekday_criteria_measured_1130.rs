//! Time text whose minutes/seconds carry (and refuse to carry from hour 24), WEEKDAY/DATEDIF of serials a hair
//! below midnight, criteria tilde and "<>n" edges, and last-period IPMT/PPMT/CUMIPMT precision. Expected values
//! measured in Microsoft 365 Excel (en-US, CalculateFull, 1900 date system) on synthetic probe workbooks.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn text(s: &str) -> Value {
    Value::Text(s.into())
}

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    // K1:K10 (col 10), G1:G10 (col 6), E1:E10 (col 4); None = blank.
    let k: [Option<Value>; 10] = [
        Some(text("apple")),
        Some(text("Apple")),
        Some(text("ap*le")),
        Some(text("a~b")),
        None,
        Some(text("10")),
        Some(Value::Number(10.0)),
        Some(text("b")),
        Some(text("apples")),
        Some(text("x=")),
    ];
    let g = [2.0, 4.0, 4.0, 5.0, 7.0, 9.0, 10.0, 12.0, 15.0, 20.0];
    let e: [Option<Value>; 10] = [
        Some(Value::Number(1.0)),
        Some(Value::Number(2.0)),
        Some(text("3")),
        Some(Value::Bool(true)),
        None,
        Some(Value::Number(4.5)),
        Some(Value::Number(-2.0)),
        Some(Value::Number(0.0)),
        Some(text("abc")),
        Some(Value::Number(10.0)),
    ];
    for r in 0..10u32 {
        if let Some(v) = &k[r as usize] {
            s.cells.set(CellRef::new(r, 10), Cell::value(v.clone()));
        }
        s.cells.set(CellRef::new(r, 6), Cell::value(Value::Number(g[r as usize])));
        if let Some(v) = &e[r as usize] {
            s.cells.set(CellRef::new(r, 4), Cell::value(v.clone()));
        }
    }
    let at = CellRef::new(30, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn num(x: f64) -> Value {
    Value::Number(x)
}

fn err_value() -> Value {
    Value::Error(CellError::Value)
}

fn err_num() -> Value {
    Value::Error(CellError::Num)
}

/// Rows compared exactly.
fn exact_rows() -> Vec<(&'static str, Value)> {
    vec![
        // 1. time text carry
        (r#"=TIMEVALUE("0:120")"#, num(0.08333333333333333)),
        (r#"=MINUTE("0:120")"#, num(0.0)),
        (r#"=HOUR("0:120")"#, num(2.0)),
        (r#"=VALUE("0:120")"#, num(0.08333333333333333)),
        (r#"=TIMEVALUE("0:0:3600")"#, num(0.041666666666666664)),
        (r#"=MINUTE("0:0:3600")"#, num(0.0)),
        (r#"=HOUR("0:0:3600")"#, num(1.0)),
        (r#"=VALUE("0:0:3600")"#, num(0.041666666666666664)),
        (r#"=TIMEVALUE("25:59:60")"#, err_value()),
        (r#"=MINUTE("25:59:60")"#, err_value()),
        (r#"=HOUR("25:59:60")"#, err_value()),
        (r#"=VALUE("25:59:60")"#, err_value()),
        (r#"=TIMEVALUE("24:60")"#, err_value()),
        (r#"=HOUR("0:60 AM")"#, err_value()),
        // 2. WEEKDAY / DATEDIF
        ("=WEEKDAY(45000.99999999)", num(5.0)),
        ("=WEEKDAY(45000.999995)", num(5.0)),
        ("=WEEKDAY(45000.9999943)", num(5.0)),
        ("=WEEKDAY(45000.99999421)", num(4.0)),
        ("=WEEKDAY(59.999999999)", num(4.0)),
        ("=WEEKDAY(60.99999999)", num(5.0)),
        ("=WEEKDAY(0.999999999)", num(1.0)),
        ("=WEEKDAY(2958465.999995)", err_num()),
        ("=WEEKDAY(2958465.999994)", num(6.0)),
        (r#"=DATEDIF(1,2958465.999995,"d")"#, err_num()),
        (r#"=DATEDIF(1,2958465.999994,"d")"#, num(2958464.0)),
        (r#"=DATEDIF(1,45000.99999999,"d")"#, num(44999.0)),
        (r#"=DATEDIF(1,0.999999999,"d")"#, err_num()),
        ("=WEEKNUM(2958465.999995)", num(53.0)),
        // 3. criteria
        (r#"=COUNTIF(K1:K10,"a~~b")"#, num(0.0)),
        (r#"=SUMIFS(G1:G10,K1:K10,"a~~b")"#, num(0.0)),
        (r#"=COUNTIF(K1:K10,"a~b")"#, num(1.0)),
        (r#"=SUMIFS(G1:G10,K1:K10,"a~b")"#, num(5.0)),
        (r#"=COUNTIF(K1:K10,"ap~*le")"#, num(1.0)),
        (r#"=COUNTIFS(E1:E10,"<>3")"#, num(10.0)),
        (r#"=COUNTIFS(E1:E10,"<3")"#, num(4.0)),
    ]
}

/// Rows compared to a relative error of 1e-12.
fn close_rows() -> Vec<(&'static str, f64)> {
    vec![
        ("=VALUE(\"24:59\")", 1.0409722222222222),
        ("=IPMT(0.07,360,360,100000)", -457.94392524574124),
        ("=PPMT(0.07,360,360,100000)", -6542.05607493916),
        ("=IPMT(0.07,360,360,100000,0,1)", -427.98497686517874),
        ("=CUMIPMT(0.07,360,100000,1,360,0)", -2420000.0000665644),
    ]
}

#[test]
fn time_weekday_criteria_match_excel() {
    let mut bad = Vec::new();
    for (f, want) in exact_rows() {
        let got = eval(f);
        if got != want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn last_period_interest_matches_excel() {
    let mut bad = Vec::new();
    for (f, want) in close_rows() {
        match eval(f) {
            Value::Number(got) if ((got - want) / want).abs() <= 1e-12 => {}
            got => bad.push(format!("{f}: got {got:?}, Excel {want}")),
        }
    }
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
}
