//! SMALL/LARGE rank rounding and error order, QUARTILE.INC negative quart, FREQUENCY error and empty bins,
//! measured in Excel. From storytold/gridcraft#4338, #4341, #4340, #4342.
use crate::Arg;
use crate::aggregate_values_k;
use crate::util::testutil::*;
use gridcraft_core::{CellError, Value};

fn c(v: &[f64]) -> Arg {
    rf(arr(vec![v.iter().map(|x| nv(*x)).collect()]))
}

#[test]
fn large_and_small_check_the_rank_before_rounding_it() {
    let d = || c(&[10.0, 20.0, 30.0, 40.0]);
    let vals = [nv(10.0), nv(20.0), nv(30.0), nv(40.0)];
    let rows: [(f64, Option<f64>, Option<f64>); 9] = [
        (0.1, None, None),
        (0.9999, None, None),
        (1.0, Some(10.0), Some(40.0)),
        (1.0001, Some(10.0), Some(30.0)),
        (1.1, Some(10.0), Some(30.0)),
        (2.5, Some(20.0), Some(20.0)),
        (3.9, Some(30.0), Some(10.0)),
        (4.0, Some(40.0), Some(10.0)),
        (4.1, None, None),
    ];
    for (k, small, large) in rows {
        for (f, want, code) in [("SMALL", small, 15), ("LARGE", large, 14)] {
            for got in [ev(f, vec![d(), n(k)]), aggregate_values_k(code, &vals, &nv(k))] {
                match want {
                    Some(w) => close(got, w),
                    None => is_err(got, CellError::Num),
                }
            }
        }
    }
}

#[test]
fn large_and_small_return_the_rank_error_before_a_data_error() {
    let data = |e: CellError| rf(arr(vec![vec![nv(10.0), nv(20.0), Value::Error(e), nv(40.0)]]));
    let rank = |e: CellError| rf(Value::Error(e));
    for f in ["LARGE", "SMALL"] {
        is_err(ev(f, vec![data(CellError::NA), rank(CellError::Div0)]), CellError::Div0);
        is_err(ev(f, vec![data(CellError::Div0), rank(CellError::NA)]), CellError::NA);
        is_err(ev(f, vec![data(CellError::NA), n(1.0)]), CellError::NA);
        is_err(ev(f, vec![c(&[10.0, 20.0, 30.0, 40.0]), rank(CellError::Div0)]), CellError::Div0);
    }
    close(ev("LARGE", vec![c(&[10.0, 20.0, 30.0, 40.0]), n(1.0)]), 40.0);
}

#[test]
fn quartile_inc_refuses_negative_fractions() {
    let d = || c(&[10.0, 20.0, 30.0, 40.0]);
    let vals = [nv(10.0), nv(20.0), nv(30.0), nv(40.0)];
    for q in [-0.9999, -0.1, -0.0001, -1.0] {
        is_err(ev("QUARTILE.INC", vec![d(), n(q)]), CellError::Num);
        is_err(ev("QUARTILE", vec![d(), n(q)]), CellError::Num);
        is_err(aggregate_values_k(17, &vals, &nv(q)), CellError::Num);
    }
    for q in [0.0, 0.0001, 0.9999] {
        close(ev("QUARTILE.INC", vec![d(), n(q)]), 10.0);
        close(ev("QUARTILE", vec![d(), n(q)]), 10.0);
        close(aggregate_values_k(17, &vals, &nv(q)), 10.0);
    }
    is_err(ev("QUARTILE.INC", vec![d(), n(5.0)]), CellError::Num);
}

#[test]
fn frequency_skips_error_bins_and_counts_against_zero_without_bins() {
    let col = |v: Vec<Value>| rf(arr(v.into_iter().map(|x| vec![x]).collect()));
    let counts = |f: Value| rows_of(&f).into_iter().flatten().collect::<Vec<_>>();
    let data = || c(&[-1.0, 0.0, 1.0]);
    for bins in [vec![Value::Empty, Value::Empty], vec![tv("a"), tv("")]] {
        assert_eq!(counts(ev("FREQUENCY", vec![data(), col(bins)])), vec![nv(2.0), nv(1.0)]);
    }
    assert_eq!(counts(ev("FREQUENCY", vec![data(), col(vec![nv(0.0), Value::Empty])])), vec![nv(2.0), nv(1.0)]);
    let bins = col(vec![nv(0.0), Value::Error(CellError::NA)]);
    assert_eq!(counts(ev("FREQUENCY", vec![data(), bins])), vec![nv(2.0), nv(1.0)]);
    let bins = col(vec![nv(-1.0), Value::Error(CellError::Div0), nv(4.0)]);
    assert_eq!(counts(ev("FREQUENCY", vec![c(&[-1.0, 1.0, 4.0, 8.0]), bins])), vec![nv(1.0), nv(2.0), nv(1.0)]);
    let data = col(vec![nv(-1.0), Value::Error(CellError::NA), nv(1.0)]);
    is_err(ev("FREQUENCY", vec![data, c(&[0.0])]), CellError::NA);
}
