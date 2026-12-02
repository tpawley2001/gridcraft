//! Argument and overflow edges measured in Excel: REPLACE/FIXED/NUMBERVALUE/DEGREES/SKEW/CONVERT/ERF.PRECISE/
//! IMARGUMENT/SEQUENCE.
use crate::util::testutil::*;
use gridcraft_core::{CellError, Value};

fn v_err(v: Value) {
    is_err(v, CellError::Value);
}

#[test]
fn replace_refuses_positions_past_the_text_limit() {
    v_err(ev("REPLACE", vec![t("abc"), n(32768.0), n(1.0), t("X")]));
    v_err(ev("REPLACE", vec![t("abc"), n(1.0), n(32768.0), t("X")]));
    // controls
    is_text(ev("REPLACE", vec![t("abc"), n(5.0), n(1.0), t("X")]), "abcX");
    is_text(ev("REPLACE", vec![t("abc"), n(2.0), n(0.0), t("X")]), "aXbc");
    v_err(ev("REPLACE", vec![t("abc"), n(0.0), n(1.0), t("X")]));
}

#[test]
fn fixed_too_large_is_value_error() {
    v_err(ev("FIXED", vec![n(1e300), n(0.0)]));
    v_err(ev("FIXED", vec![n(1234.5), n(128.0)]));
    is_text(ev("FIXED", vec![n(1e15), n(2.0), b(true)]), "1000000000000000.00");
}

#[test]
fn numbervalue_uses_the_first_character_of_a_long_separator() {
    close(ev("NUMBERVALUE", vec![t("1,2"), t(",,")]), 1.2);
    v_err(ev("NUMBERVALUE", vec![t("3"), t("."), t(".")]));
    close(ev("NUMBERVALUE", vec![t("1,,2")]), 12.0);
}

#[test]
fn degrees_does_not_overflow_in_an_intermediate_step() {
    close(ev("DEGREES", vec![n(-1e306)]), -5.729_577_951_308_232e307);
    is_err(ev("DEGREES", vec![n(1e307)]), CellError::Num);
}

#[test]
fn skew_with_overflowing_sums_is_div0() {
    is_err(ev("SKEW", vec![n(1e200), n(-1e200), n(3e200)]), CellError::Div0);
    close(ev("SKEW", vec![n(1.0), n(2.0), n(4.0)]), 0.935_219_529_582_823_5);
    is_err(ev("SKEW", vec![n(1.0), n(1.0), n(1.0)]), CellError::Div0);
}

#[test]
fn convert_and_erf_precise_refuse_logicals() {
    v_err(ev("CONVERT", vec![b(true), t("m"), t("cm")]));
    v_err(ev("CONVERT", vec![rf(Value::Bool(true)), t("m"), t("cm")]));
    v_err(ev("ERF.PRECISE", vec![b(true)]));
    v_err(ev("ERF.PRECISE", vec![rf(Value::Bool(true))]));
    close(ev("ERF.PRECISE", vec![n(-1.0)]), -0.842_700_792_949_714_9);
}

#[test]
fn imargument_negative_zero_imaginary_is_plus_pi() {
    close(ev("IMARGUMENT", vec![t("-1-0i")]), std::f64::consts::PI);
    close(ev("IMARGUMENT", vec![t("-1")]), std::f64::consts::PI);
    close(ev("IMARGUMENT", vec![t("-i")]), -std::f64::consts::FRAC_PI_2);
    is_err(ev("IMARGUMENT", vec![t("0")]), CellError::Div0);
}

fn dims(v: &Value) -> (usize, usize) {
    match v {
        Value::Array(a) => (a.rows, a.cols),
        other => panic!("expected an array, got {other:?}"),
    }
}

#[test]
fn sequence_dimension_limits() {
    v_err(ev("SEQUENCE", vec![n(1_048_577.0)]));
    assert_eq!(dims(&ev("SEQUENCE", vec![n(1_048_576.0)])), (1_048_576, 1));
    assert_eq!(dims(&ev("SEQUENCE", vec![n(1.0), n(16_385.0)])), (1, 16_385));
    // Excel: SEQUENCE(0) is #CALC! (ERROR.TYPE gives 14; the file stores it as #VALUE! plus a
    // rich-value error marker); a negative count is #VALUE!.
    is_err(ev("SEQUENCE", vec![n(0.0)]), CellError::Calc);
    v_err(ev("SEQUENCE", vec![n(-1.0)]));
}
