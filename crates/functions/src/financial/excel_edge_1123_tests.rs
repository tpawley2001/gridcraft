//! AMORDEGRC, XIRR, CUMIPMT/CUMPRINC and YIELDMAT edge cases measured in Excel.
//! From storytold/gridcraft#4105, #4106 by jayzed80 and #4063, #4065 by Hamza0101.
use crate::Arg;
use crate::util::testutil::*;
use gridcraft_core::{CellError, DateSystem, Value, date::serial_from_ymd};

fn d(y: i64, m: i64, dd: i64) -> Arg {
    n(serial_from_ymd(DateSystem::D1900, y, m, dd).unwrap())
}

fn column(vals: Vec<Value>) -> Arg {
    rf(arr(vals.into_iter().map(|v| vec![v]).collect()))
}

#[test]
fn amordegrc_unrounded_book_value_and_salvage_cap() {
    let a = |cost: f64, end: Arg, salvage: f64, period: f64, basis: f64| {
        ev("AMORDEGRC", vec![n(cost), d(2023, 1, 1), end, n(salvage), n(period), n(0.1), n(basis)])
    };
    close(a(1000.0, d(2024, 1, 1), 900.0, 0.0, 3.0), 100.0);
    close(a(1000.0, d(2023, 6, 30), 900.0, 0.0, 1.0), 100.0);
    close(a(1000.0, d(2024, 1, 1), 0.0, 0.0, 3.0), 250.0);
    let expected = [123.0, 219.0, 164.0, 123.0, 92.0, 69.0, 52.0];
    for (period, want) in expected.iter().enumerate() {
        close(a(1000.0, d(2023, 6, 30), 0.0, period as f64, 1.0), *want);
    }
    let b = |basis: f64| ev("AMORDEGRC", vec![n(2400.0), d(2008, 8, 19), d(2008, 12, 31), n(300.0), n(1.0), n(0.15), n(basis)]);
    close(b(0.0), 776.0);
    close(b(1.0), 776.0);
    is_err(b(2.0), CellError::Num);
    close(b(3.0), 776.0);
    close(b(4.0), 777.0);
}

#[test]
fn xirr_reads_numeric_text_cash_flows() {
    let dates = || column(vec![nv(44927.0), nv(45292.0)]);
    close_tol(ev("XIRR", vec![column(vec![nv(-100.0), tv("110")]), dates(), n(0.1)]), 0.099_999_994_039_535_52, 1e-6);
    close_tol(ev("XIRR", vec![column(vec![tv("-100"), nv(110.0)]), dates(), n(0.1)]), 0.099_999_994_039_535_52, 1e-6);
    is_err(
        ev("XIRR", vec![column(vec![nv(-100.0), tv("110"), tv("abc")]), column(vec![nv(44927.0), nv(45292.0), nv(45292.0)]), n(0.1)]),
        CellError::Value,
    );
}

#[test]
fn cumipmt_logical_type_is_value_error() {
    is_err(ev("CUMIPMT", vec![n(0.1), n(12.0), n(1000.0), n(1.0), n(3.0), b(true)]), CellError::Value);
    close_tol(ev("CUMIPMT", vec![n(0.1), n(12.0), n(1000.0), n(1.0), n(3.0), n(1.0)]), -168.63942938082818, 1e-9);
    close_tol(ev("CUMIPMT", vec![n(0.1), n(12.9), n(1000.0), n(1.0), n(3.0), n(0.0)]), -287.1875617766533, 1e-9);
    close_tol(ev("CUMPRINC", vec![n(0.1), n(12.9), n(1000.0), n(1.0), n(3.0), n(0.0)]), -136.80377586863798, 1e-9);
    close_tol(ev("CUMIPMT", vec![n(0.1), n(12.0), n(1000.0), n(1.5), n(3.5), n(0.0)]), -185.50337231891098, 1e-9);
    close_tol(ev("CUMPRINC", vec![n(0.1), n(12.0), n(1000.0), n(1.5), n(3.5), n(0.0)]), -108.0232578816637, 1e-9);
    close_tol(ev("CUMIPMT", vec![n(0.1), n(12.0), n(1000.0), n(1.0), n(3.0), n(0.0)]), -285.50337231891103, 1e-9);
    is_err(ev("CUMIPMT", vec![n(0.1), n(2.0), n(1000.0), n(1.0), n(2.5), n(0.0)]), CellError::Num);
}

#[test]
fn yieldmat_basis0_end_of_february_span() {
    close_tol(ev("YIELDMAT", vec![d(2025, 2, 28), d(2025, 3, 1), d(2025, 1, 30), n(0.05), n(100.0), n(0.0)]), 0.049806308799122345, 1e-12);
    close_tol(ev("YIELDMAT", vec![d(2008, 3, 15), d(2008, 11, 3), d(2007, 11, 8), n(0.0625), n(100.0123), n(0.0)]), 0.060954333691538673, 1e-12);
}
