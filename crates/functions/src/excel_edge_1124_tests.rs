//! INT, EVEN/ODD, MATCH -1, PROB and DB edge cases with Excel's answers.
//! From storytold/gridcraft#4378, #4343, #4379, #4062 by Hamza0101 and #4406 by NguyenDuc2309.
use crate::util::testutil::*;
use gridcraft_core::{CellError, Value};

fn one(f: &str, x: f64) -> Value {
    ev(f, vec![n(x)])
}

#[test]
fn int_rounds_down_the_15_digit_value() {
    let p = |k: i32| 2f64.powi(k);
    assert_eq!(one("INT", 3.0 - p(-51)), nv(3.0));
    assert_eq!(one("INT", -3.0 - p(-51)), nv(-3.0));
    assert_eq!(one("INT", 3.0 - p(-39)), nv(2.0));
    assert_eq!(one("INT", -3.0 - p(-39)), nv(-4.0));
    assert_eq!(one("INT", 0.1 + 0.2 + 0.7 - 1e-16), nv(1.0));
    assert_eq!(one("INT", 2.999_999_999_999_9), nv(2.0));
    assert_eq!(one("INT", -0.5), nv(-1.0));
    assert_eq!(one("INT", 1e300), nv(1e300));
    assert_eq!(one("INT", f64::MAX), nv(f64::MAX));
    assert_eq!(one("INT", -f64::MAX), nv(-f64::MAX));
    for x in [3.0 - p(-51), -3.0 - p(-51), 3.0 - p(-39), -3.0 - p(-39), 8.9, -8.9, 0.1 + 0.2 + 0.7 - 1e-16] {
        assert_eq!(one("INT", x), one("FLOOR.MATH", x), "INT and FLOOR.MATH agree at {x}");
    }
}

#[test]
fn even_odd_round_the_stored_value() {
    let p = |k: i32| 2f64.powi(k);
    assert_eq!(one("EVEN", 4.0 + p(-50)), nv(6.0));
    assert_eq!(one("ODD", 3.0 + p(-51)), nv(5.0));
    assert_eq!(one("ODD", -3.0 - p(-51)), nv(-5.0));
    assert_eq!(one("EVEN", 4.0), nv(4.0));
    assert_eq!(one("EVEN", 4.0 - p(-51)), nv(4.0));
    assert_eq!(one("ODD", 3.0), nv(3.0));
    assert_eq!(one("ODD", 3.0 - p(-51)), nv(3.0));
    for (f, x, want) in [("EVEN", 1.5, 2.0), ("ODD", 1.5, 3.0), ("EVEN", 0.0, 0.0), ("ODD", 0.0, 1.0), ("ODD", -2.0, -3.0)] {
        assert_eq!(one(f, x), nv(want), "{f}({x})");
    }
    assert_eq!(one("EVEN", p(53) - 1.0), nv(9_007_199_254_740_992.0));
    assert_eq!(one("ODD", p(53)), nv(9_007_199_254_740_991.0));
    assert_eq!(one("EVEN", p(53)), nv(9_007_199_254_740_990.0));
}

#[test]
fn match_descending_duplicates_take_the_first_equal_entry() {
    let m = |x: f64, hay: &[f64], kind: f64| ev("MATCH", vec![n(x), av(row(hay)), n(kind)]);
    assert_eq!(m(1.0, &[2.0, 1.0, 1.0], -1.0), nv(2.0));
    assert_eq!(m(2.0, &[3.0, 2.0, 2.0, 1.0], -1.0), nv(2.0));
    assert_eq!(m(1.0, &[2.0, 1.0], -1.0), nv(2.0));
    assert_eq!(m(1.0, &[1.0, 1.0, 2.0], 1.0), nv(2.0));
    assert_eq!(m(1.0, &[2.0, 1.0, 1.0], 0.0), nv(2.0));
}

#[test]
fn prob_weights_must_total_one_to_15_digits() {
    let x2 = || av(col(&[1.0, 2.0]));
    for w in [0.500_000_01, 0.499_999_99, 0.500_001, 0.499_999_999_999_9] {
        is_err(ev("PROB", vec![x2(), av(col(&[0.5, w])), n(1.0), n(2.0)]), CellError::Num);
        is_err(ev("PROB", vec![x2(), av(col(&[0.5, w])), n(1.0)]), CellError::Num);
    }
    close(ev("PROB", vec![x2(), av(col(&[0.5, 0.5])), n(1.0), n(2.0)]), 1.0);
    close(ev("PROB", vec![x2(), av(col(&[0.5, 0.5])), n(1.0)]), 0.5);
    let ten: Vec<f64> = (0..10).map(f64::from).collect();
    assert_ne!([0.1; 10].iter().sum::<f64>(), 1.0);
    close(ev("PROB", vec![av(col(&ten)), av(col(&[0.1; 10])), n(0.0), n(9.0)]), 1.0);
    assert_ne!([0.7, 0.2, 0.1].iter().sum::<f64>(), 1.0);
    close(ev("PROB", vec![av(col(&[1.0, 2.0, 3.0])), av(col(&[0.7, 0.2, 0.1])), n(1.0)]), 0.7);
}

#[test]
fn db_period_below_one_and_life_under_a_year() {
    let db = |life: f64, period: f64, month: f64| ev("DB", vec![n(1000.0), n(100.0), n(life), n(period), n(month)]);
    close(db(5.0, 0.5, 12.0), 369.0);
    close(db(5.0, 0.5, 6.0), 184.5);
    close(db(2.5, 0.5, 12.0), 602.0);
    close(db(5.0, 1.0, 12.0), 369.0);
    close(db(0.5, 1.0, 6.0), 249.975);
    close(db(0.5, 1.5, 6.0), 249.975);
    is_err(db(0.5, 1.0, 12.0), CellError::Num);
    close(db(0.5, 1.0, 1.0), 832.63125);
    close(db(0.5, 0.1, 1.0), 82.5);
    close(db(0.5, 0.1, 6.0), 495.0);
    close(db(0.5, 0.1, 12.0), 990.0);
    close(db(1.0, 1.0, 6.0), 450.0);
    close(db(1.0, 1.0, 12.0), 900.0);
    is_err(db(0.5, 0.0, 6.0), CellError::Num);
    is_err(db(0.5, -0.1, 6.0), CellError::Num);
    close(ev("DB", vec![n(1_000_000.0), n(100_000.0), n(6.0), n(7.0), n(7.0)]), 15_845.098_473_848_071);
}
