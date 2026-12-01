//! PROB weights outside [0, 1] and Analysis ToolPak functions that refuse logical arguments, with Excel's
//! measured answers.
use crate::Arg;
use crate::util::testutil::*;
use gridcraft_core::{CellError, Value};

fn prob(x: &[f64], p: &[f64], lo: f64, hi: Option<f64>) -> Value {
    let mut a = vec![av(row(x)), av(row(p)), n(lo)];
    if let Some(h) = hi {
        a.push(n(h));
    }
    ev("PROB", a)
}

#[test]
fn prob_accepts_any_weights_that_total_one() {
    let x3 = [1.0, 2.0, 3.0];
    let w = [0.2, -0.3, 1.1];
    close(prob(&x3, &w, 3.0, None), 1.1);
    close(prob(&x3, &w, 1.0, Some(3.0)), 1.0);
    close(prob(&x3, &w, 1.0, Some(2.0)), -0.1);
    close(prob(&[1.0, 2.0], &[2.0, -1.0], 1.0, None), 2.0);
    close(prob(&[1.0, 2.0], &[2.0, -1.0], 2.0, None), -1.0);
    close(prob(&[1.0, 2.0], &[2.0, -1.0], 1.0, Some(2.0)), 1.0);
    close(prob(&[1.0, 2.0], &[-1.0, 2.0], 1.0, None), -1.0);
    close(prob(&x3, &[0.0, 0.0, 1.0], 3.0, None), 1.0);
    close(prob(&x3, &[0.0, 0.0, 1.0], 1.0, None), 0.0);
    close(prob(&x3, &[0.0, 1.0, 0.0], 2.0, None), 1.0);
    close(prob(&x3, &[1.5, -1.0, 0.5], 1.0, None), 1.5);
    close(prob(&x3, &[1.5, -1.0, 0.5], 2.0, Some(3.0)), -0.5);
    close(prob(&x3, &[-2.0, 1.5, 1.5], 1.0, Some(3.0)), 1.0);
}

#[test]
fn prob_accepts_negative_weights_from_ranges() {
    let x = || rf(col(&[1.0, 2.0, 3.0]));
    let p = || rf(col(&[0.5, -0.5, 1.0]));
    close(ev("PROB", vec![x(), p(), n(1.0)]), 0.5);
    close(ev("PROB", vec![x(), p(), n(2.0)]), -0.5);
    close(ev("PROB", vec![x(), p(), n(1.0), n(3.0)]), 1.0);
}

#[test]
fn prob_still_refuses_weights_not_totalling_one() {
    is_err(prob(&[1.0, 2.0], &[2.0, -0.5], 1.0, None), CellError::Num);
    is_err(prob(&[1.0, 2.0], &[0.0, 0.0], 1.0, None), CellError::Num);
}

fn t_ref() -> Arg {
    rf(Value::Bool(true))
}

#[test]
fn toolpak_functions_refuse_logicals_literal_and_by_reference() {
    // (function, args with the logical in place) for both a TRUE literal and a reference to a cell holding TRUE.
    type Mk = fn(Arg) -> Vec<Arg>;
    let cases: &[(&str, Mk)] = &[
        ("SQRTPI", |l| vec![l]),
        ("MULTINOMIAL", |l| vec![l]),
        ("WEEKNUM", |l| vec![l]),
        ("ERF", |l| vec![l]),
        ("BESSELJ", |l| vec![l, n(0.0)]),
        ("MROUND", |l| vec![l, n(1.0)]),
        ("EDATE", |l| vec![n(1.0), l]),
        ("EFFECT", |l| vec![l, n(4.0)]),
        ("EFFECT", |l| vec![n(0.1), l]),
        ("NOMINAL", |l| vec![l, n(4.0)]),
        ("NOMINAL", |l| vec![n(0.1), l]),
    ];
    for (f, mk) in cases {
        let lit = ev(f, mk(b(true)));
        assert_eq!(lit, Value::Error(CellError::Value), "{f} with a TRUE literal");
        let by_ref = ev(f, mk(t_ref()));
        assert_eq!(by_ref, Value::Error(CellError::Value), "{f} with a reference to TRUE");
    }
}

#[test]
fn ordinary_functions_keep_taking_logicals() {
    for l in [b(true), t_ref()] {
        close(ev("FACT", vec![l.clone()]), 1.0);
        close(ev("SQRT", vec![l.clone()]), 1.0);
        close(ev("GAMMALN", vec![l.clone()]), 0.0);
        close(ev("ISOWEEKNUM", vec![l.clone()]), 52.0);
        close(ev("CEILING.MATH", vec![l.clone()]), 1.0);
        close(ev("COMBIN", vec![l.clone(), n(1.0)]), 1.0);
        close(ev("MOD", vec![l.clone(), n(2.0)]), 1.0);
        close(ev("ROUND", vec![l.clone(), n(0.0)]), 1.0);
        close(ev("DATE", vec![n(2020.0), l.clone(), n(1.0)]), 43831.0);
    }
}
