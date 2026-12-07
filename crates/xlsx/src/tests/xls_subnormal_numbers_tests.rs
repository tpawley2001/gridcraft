//! `.xls` cells holding a subnormal double (non-zero, magnitude below 2.2250738585072014e-308)
//! load as +0, as Excel loads them and as the `.xlsx` reader already does (sheet_read.rs).
//! Measured: Microsoft 365 Excel opens real .xls files whose NUMBER records hold
//! 8.70255938018625e-309 and 2.121995791e-314 and its own re-save holds 0 in those cells.
//! Without the rule the value changes from 8.7E-309 to 0 after Save as .xlsx + reopen.
use gridcraft_core::Value;

use super::xls_tests::{cat, cell, one_sheet_with, ptg_ref, rec, u16s, v};
use crate::{read_xls, read_xlsx, write_xlsx};

const SUB: f64 = 8.70255938018625e-309;
const TINY_SUB: f64 = 2.121995791e-314;
const MIN_NORMAL: f64 = 2.2250738585072014e-308;

fn number(r: u16, c: u16, x: f64) -> Vec<u8> {
    rec(0x0203, &cat(&[&cell(r, c, 0), &x.to_le_bytes()]))
}

fn rk(r: u16, c: u16, raw: u32) -> Vec<u8> {
    rec(0x027E, &cat(&[&cell(r, c, 0), &raw.to_le_bytes()]))
}

/// MULRK: row, first column, (xf, rk) pairs, last column.
fn mulrk(r: u16, first: u16, raws: &[u32]) -> Vec<u8> {
    let mut body = u16s(&[r, first]);
    for raw in raws {
        body.extend_from_slice(&0u16.to_le_bytes());
        body.extend_from_slice(&raw.to_le_bytes());
    }
    body.extend_from_slice(&(first + raws.len() as u16 - 1).to_le_bytes());
    rec(0x00BD, &body)
}

/// FORMULA record with a cached number and the given rgce.
fn formula(r: u16, c: u16, cached: f64, rgce: &[u8]) -> Vec<u8> {
    rec(0x0006, &cat(&[&cell(r, c, 0), &cached.to_le_bytes(), &[0; 6], &(rgce.len() as u16).to_le_bytes(), rgce]))
}

/// RK float form: the top 30 bits of a double. 0x0000_0004 has a zero exponent and a non-zero
/// mantissa, i.e. the subnormal f64::from_bits(4 << 32); 0x0000_0005 is that divided by 100.
const RK_SUB: u32 = 0x0000_0004;
const RK_SUB_X100: u32 = 0x0000_0005;
/// RK integer form of 5 (bit 1 set): a guard.
const RK_INT_5: u32 = (5 << 2) | 2;

/// Row 2 (index 1): A2 NUMBER subnormal, B2 NUMBER tiny subnormal, C2 NUMBER -subnormal,
/// D2 NUMBER smallest normal (guard), E2 NUMBER 1E-300 (guard), F2 NUMBER -0.0;
/// row 3: A3 RK subnormal, B3 RK subnormal/100, C3 RK 5 (guard);
/// row 4: MULRK A4:C4 = subnormal, 5, subnormal/100;
/// row 5: A5 = A2 with a subnormal cached value, B5 = D2 with the smallest normal cached (guard).
fn workbook() -> gridcraft_model::Workbook {
    let records = cat(&[
        &number(1, 0, SUB),
        &number(1, 1, TINY_SUB),
        &number(1, 2, -SUB),
        &number(1, 3, MIN_NORMAL),
        &number(1, 4, 1e-300),
        &number(1, 5, -0.0),
        &rk(2, 0, RK_SUB),
        &rk(2, 1, RK_SUB_X100),
        &rk(2, 2, RK_INT_5),
        &mulrk(3, 0, &[RK_SUB, RK_INT_5, RK_SUB_X100]),
        &formula(4, 0, SUB, &ptg_ref(1, 0)),
        &formula(4, 1, MIN_NORMAL, &ptg_ref(1, 3)),
    ]);
    read_xls(&one_sheet_with(&records)).unwrap().0
}

fn num(wb: &gridcraft_model::Workbook, a1: &str) -> f64 {
    match v(wb, 0, a1) {
        Value::Number(n) => n,
        other => panic!("{a1}: expected a number, got {other:?}"),
    }
}

/// Asserts +0 exactly (bit pattern 0), not -0 and not a subnormal.
fn assert_pos_zero(wb: &gridcraft_model::Workbook, a1: &str) {
    let n = num(wb, a1);
    assert_eq!(n.to_bits(), 0, "{a1}: expected +0, got {n:e}");
}

#[test]
fn number_records_holding_a_subnormal_load_as_zero() {
    let wb = workbook();
    for a1 in ["A2", "B2", "C2", "F2"] {
        assert_pos_zero(&wb, a1);
    }
}

#[test]
fn rk_and_mulrk_subnormals_load_as_zero() {
    let wb = workbook();
    for a1 in ["A3", "B3", "A4", "C4"] {
        assert_pos_zero(&wb, a1);
    }
}

#[test]
fn a_formulas_subnormal_cached_value_loads_as_zero() {
    let wb = workbook();
    assert_pos_zero(&wb, "A5");
}

#[test]
fn normal_numbers_are_kept_exactly() {
    let wb = workbook();
    assert_eq!(num(&wb, "D2"), MIN_NORMAL);
    assert_eq!(num(&wb, "E2"), 1e-300);
    assert_eq!(num(&wb, "C3"), 5.0);
    assert_eq!(num(&wb, "B4"), 5.0);
    assert_eq!(num(&wb, "B5"), MIN_NORMAL);
    assert_eq!(num(&wb, "A1"), 7.0);
}

#[test]
fn save_as_xlsx_and_reopen_keeps_every_value() {
    let wb = workbook();
    let (back, report) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    for a1 in ["A1", "A2", "B2", "C2", "D2", "E2", "F2", "A3", "B3", "C3", "A4", "B4", "C4", "A5", "B5"] {
        assert_eq!(v(&back, 0, a1), v(&wb, 0, a1), "{a1} {:?}", report.warnings);
    }
}
