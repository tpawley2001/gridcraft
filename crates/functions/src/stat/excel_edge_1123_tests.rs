//! Statistical edge cases measured in Excel (SKEW.P, NEGBINOM.DIST, PERCENTRANK.*, BINOM.INV, BETA.INV).
//! From storytold/gridcraft#4035, #4036, #4037, #4061, #4064 by Hamza0101.
use crate::Arg;
use crate::util::testutil::*;
use gridcraft_core::{CellError, Value};

fn arr_row(vals: Vec<Value>) -> Arg {
    av(arr(vec![vals]))
}

#[test]
fn skew_p_needs_three_numbers() {
    is_err(ev("SKEW.P", vec![n(1.0), n(2.0)]), CellError::Div0);
    is_err(ev("SKEW.P", vec![n(1.0)]), CellError::Div0);
    is_err(ev("SKEW.P", vec![arr_row(vec![tv("2"), nv(1.0), nv(3.0)])]), CellError::Div0);
    close(ev("SKEW.P", vec![n(1.0), n(2.0), n(3.0)]), 0.0);
    close_tol(ev("SKEW.P", vec![n(1.0), n(2.0), n(4.0)]), 0.381801774, 1e-9);
}

#[test]
fn negbinom_probability_one_is_num() {
    is_err(ev("NEGBINOM.DIST", vec![n(0.0), n(1.0), n(1.0), b(false)]), CellError::Num);
    is_err(ev("NEGBINOM.DIST", vec![n(0.0), n(1.0), n(1.0), b(true)]), CellError::Num);
    is_err(ev("NEGBINOMDIST", vec![n(0.0), n(1.0), n(1.0)]), CellError::Num);
    is_err(ev("NEGBINOM.DIST", vec![n(1.0), n(1.0), n(1.0), b(false)]), CellError::Num);
    close(ev("NEGBINOM.DIST", vec![n(0.0), n(1.0), n(0.5), b(false)]), 0.5);
    close(ev("NEGBINOM.DIST", vec![n(1.0), n(2.0), n(0.5), b(true)]), 0.5);
}

#[test]
fn percentrank_exc_of_one_number_is_one() {
    close(ev("PERCENTRANK.EXC", vec![arr_row(vec![nv(1.0)]), n(1.0)]), 1.0);
    close(ev("PERCENTRANK.EXC", vec![arr_row(vec![Value::Bool(true), Value::Bool(false), nv(2.0)]), n(2.0)]), 1.0);
    close(ev("PERCENTRANK.EXC", vec![arr_row(vec![nv(1.0), nv(2.0)]), n(1.0)]), 0.333);
    close(ev("PERCENTRANK.EXC", vec![arr_row(vec![nv(1.0), nv(2.0)]), n(2.0)]), 0.666);
    close(ev("PERCENTRANK.INC", vec![arr_row(vec![nv(1.0)]), n(1.0)]), 1.0);
    close(ev("PERCENTRANK", vec![arr_row(vec![nv(1.0)]), n(1.0)]), 1.0);
}

#[test]
fn binom_inv_rejects_probability_bounds() {
    is_err(ev("BINOM.INV", vec![n(10.0), n(0.0), n(0.5)]), CellError::Num);
    is_err(ev("BINOM.INV", vec![n(10.0), n(1.0), n(0.5)]), CellError::Num);
    is_err(ev("BINOM.INV", vec![n(10.0), n(0.3), n(0.0)]), CellError::Num);
    is_err(ev("BINOM.INV", vec![n(10.0), n(0.3), n(1.0)]), CellError::Num);
    is_err(ev("CRITBINOM", vec![n(10.0), n(0.3), n(0.0)]), CellError::Num);
    close(ev("BINOM.INV", vec![n(10.0), n(0.3), n(0.5)]), 3.0);
    close(ev("BINOM.INV", vec![n(10.0), n(1e-12), n(0.5)]), 0.0);
    close(ev("BINOM.INV", vec![n(10.0), n(0.3), n(1e-12)]), 0.0);
}

#[test]
fn beta_inv_rejects_probability_bounds() {
    is_err(ev("BETA.INV", vec![n(0.0), n(0.5), n(0.5)]), CellError::Num);
    is_err(ev("BETA.INV", vec![n(1.0), n(0.5), n(0.5)]), CellError::Num);
    is_err(ev("BETA.INV", vec![n(0.0), n(8.0), n(10.0), n(1.0), n(3.0)]), CellError::Num);
    is_err(ev("BETA.INV", vec![n(1.0), n(8.0), n(10.0), n(1.0), n(3.0)]), CellError::Num);
    is_err(ev("BETAINV", vec![n(0.0), n(2.0), n(3.0)]), CellError::Num);
    is_err(ev("BETAINV", vec![n(1.0), n(2.0), n(3.0)]), CellError::Num);
    close_tol(ev("BETA.INV", vec![n(0.5), n(0.5), n(0.5)]), 0.5, 1e-9);
}
