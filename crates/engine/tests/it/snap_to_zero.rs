//! Excel's snap to zero: an add or subtract of opposite-sign numbers that cancels to less than
//! 2^-49 of the left operand's binade gives exactly 0, but only at a formula's root, as SUM's last
//! addition and at the root of a LAMBDA body. Inner steps keep the IEEE residue.
//! The first three rows are Microsoft 365 Excel's own saved answers; the rest follow the measured rule
//! (from storytold/gridcraft#249 by MacJedi42).

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn eval(s: &mut Session, formula: &str) -> Value {
    s.execute("cell.set", json!({"cell": "C1", "input": formula})).unwrap();
    s.doc().unwrap().wb.active().unwrap().value(CellRef::parse("C1").unwrap())
}

/// A1 = 0.5000000000000002, A2 = 0.4999999999999998, A3 = 1.0000000000000002: built by formulas, since a typed
/// number keeps only 15 significant digits.
fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    for (cell, input) in [("A1", "=0.5+2^-52"), ("A2", "=0.5-2^-52"), ("A3", "=1+2^-52")] {
        s.execute("cell.set", json!({"cell": cell, "input": input})).unwrap();
    }
    s
}

fn assert_cases(cases: &[(&str, f64)]) {
    let mut s = session();
    for &(f, want) in cases {
        let got = eval(&mut s, f);
        assert!(matches!(got, Value::Number(n) if n.to_bits() == want.to_bits()), "{f}: want {want:e}, got {got:?}");
    }
}

#[test]
fn root_and_sum_cancellations_are_zero_as_excel_saves_them() {
    assert_cases(&[("=0.1+0.2-0.3", 0.0), ("=SUM(0.1,0.2,-0.3)", 0.0), ("=SUM(1.1,2.2,-3.3)", 0.0)]);
}

#[test]
fn the_left_operands_binade_sets_the_threshold() {
    assert_cases(&[("=1-A3", 0.0), ("=A1-A2", 0.0), ("=A2-A1", -4.440892098500626e-16), ("=A3-1", 0.0)]);
}

#[test]
fn inner_steps_keep_the_residue() {
    assert_cases(&[
        ("=1*(0.1+0.2-0.3)", 5.551115123125783e-17),
        ("=-(0.1+0.2-0.3)", -5.551115123125783e-17),
        ("=SUM(0.1,0.2,-0.3,0)", 5.551115123125783e-17),
    ]);
}

#[test]
fn a_lambda_body_root_snaps() {
    assert_cases(&[("=LAMBDA(a,b,a-b)(0.3,0.1+0.2)", 0.0)]);
}
