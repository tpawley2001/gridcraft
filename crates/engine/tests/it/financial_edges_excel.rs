//! Financial functions at the edges: Actual/Actual around 1900 and 9999, PRICEMAT/YIELDMAT basis 0 maturity days,
//! omitted required arguments of the discount-security functions, and intermediate overflow. Expected values are
//! Microsoft Excel's own recalculated answers for the same formulas (measured 2026-11-24).

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

/// (formula, Excel's number)
const NUMBERS: &[(&str, f64)] = &[
    (r#"YEARFRAC(DATE(1900,1,1),DATE(1901,12,31),1)"#, 2.0),
    (r#"YEARFRAC(DATE(1900,3,1),DATE(1901,6,1),1)"#, 1.252054794520548),
    (r#"YEARFRAC(DATE(1900,2,1),DATE(1902,2,1),1)"#, 2.0027397260273974),
    (r#"ACCRINTM(DATE(1900,1,1),DATE(1901,6,30),0.1,1000,1)"#, 149.58904109589042),
    (r#"ACCRINTM(DATE(1900,2,1),DATE(1902,2,1),0.1,1000,1)"#, 200.27397260273975),
    (r#"PRICEMAT(DATE(2025,1,30),DATE(2025,1,31),DATE(2025,1,29),0.05,0.06,0)"#, 99.99722037067896),
    (r#"PRICEMAT(DATE(2025,3,30),DATE(2025,3,31),DATE(2025,2,28),0.05,0.06,0)"#, 99.99715325223573),
    (r#"YIELDMAT(DATE(2025,3,30),DATE(2025,3,31),DATE(2025,2,28),0.05,99.99,0)"#, 0.08565168315517281),
    (r#"YEARFRAC(DATE(2020,1,1),DATE(9999,3,1),1)"#, 7979.162200412745),
    (r#"PRICEMAT(DATE(2025,1,1)+30,DATE(2025,1,1)+120,DATE(2025,1,1),1E+307,1E+305,2)"#, -8.333333333333333e+307),
    (r#"YIELDMAT(DATE(2000,1,2),DATE(2020,1,1),DATE(2000,1,1),1E+307,100,2)"#, -0.04928806133625411),
];

/// (formula, Excel's error)
const ERRORS: &[(&str, &str)] = &[
    (r#"DISC(,DATE(2025,6,1),97,100)"#, "#N/A"),
    (r#"DISC(DATE(2025,1,1),,97,100)"#, "#N/A"),
    (r#"DISC(DATE(2025,1,1),DATE(2025,6,1),,100)"#, "#N/A"),
    (r#"DISC(DATE(2025,1,1),DATE(2025,6,1),97,)"#, "#N/A"),
    (r#"INTRATE(,DATE(2025,6,1),97,100)"#, "#N/A"),
    (r#"PRICEDISC(DATE(2025,1,1),DATE(2025,6,1),,100)"#, "#N/A"),
    (r#"RECEIVED(DATE(2025,1,1),DATE(2025,6,1),97,)"#, "#N/A"),
];

fn values(formulas: &[&str]) -> Vec<Value> {
    let mut s = Session::new();
    s.new_workbook();
    for (i, f) in formulas.iter().enumerate() {
        s.execute("cell.set", json!({"cell": format!("A{}", i + 1), "input": format!("={f}")})).unwrap();
    }
    let sheet = s.doc().unwrap().wb.sheet(0).unwrap();
    (0..formulas.len()).map(|i| sheet.value(CellRef::parse(&format!("A{}", i + 1)).unwrap())).collect()
}

#[test]
fn financial_edge_numbers_match_excel() {
    let got = values(&NUMBERS.iter().map(|c| c.0).collect::<Vec<_>>());
    let mut wrong = Vec::new();
    for ((f, want), got) in NUMBERS.iter().zip(got) {
        let ok = matches!(got, Value::Number(n) if (n - want).abs() <= 1e-9 * want.abs().max(1.0));
        if !ok {
            wrong.push(format!("{f}: Excel {want}, got {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {} differ from Excel:\n{}", wrong.len(), NUMBERS.len(), wrong.join("\n"));
}

#[test]
fn financial_edge_errors_match_excel() {
    let got = values(&ERRORS.iter().map(|c| c.0).collect::<Vec<_>>());
    let mut wrong = Vec::new();
    for ((f, want), got) in ERRORS.iter().zip(got) {
        let ok = matches!(&got, Value::Error(e) if e.as_str() == *want);
        if !ok {
            wrong.push(format!("{f}: Excel {want}, got {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {} differ from Excel:\n{}", wrong.len(), ERRORS.len(), wrong.join("\n"));
}
