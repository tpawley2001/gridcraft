//! XLSB short cell records ([MS-XLSB] BrtShortBlank .. BrtShortIsst, record types 12-18): the
//! ordinary cell records without their column field. The column is the one after the previous
//! cell of the row; a short record first in its row is in column A.
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::Workbook;

use super::xlsb_tests::{cell, file, record, row, wide, worksheet};
use crate::{read_xlsb, read_xlsx, write_xlsx};

/// A short cell record: style 0 and no flags, then `value`.
fn short(id: u16, value: &[u8]) -> Vec<u8> {
    let mut data = vec![0u8; 4];
    data.extend(value);
    record(id, &data)
}

/// An RkNumber of an integer (fInt set, not divided by 100).
fn rk_int(n: i32) -> [u8; 4] {
    (((n << 2) | 2) as u32).to_le_bytes()
}

/// An RkNumber of `n / 100` (fInt and fX100 set).
fn rk_cents(n: i32) -> [u8; 4] {
    (((n << 2) | 3) as u32).to_le_bytes()
}

/// The issue's layout: column A in ordinary records, B and C in short ones.
fn sheet_data() -> Vec<u8> {
    [
        row(0),
        cell(6, 0, &wide("abc")),
        short(17, &wide("def")),
        short(18, &0u32.to_le_bytes()),
        row(2),
        cell(2, 0, &rk_int(1)),
        short(13, &rk_int(7)),
        short(13, &rk_cents(125)),
        row(3),
        cell(4, 0, &[0]),
        short(15, &[1]),
        short(15, &[0]),
        row(4),
        cell(5, 0, &0.5f64.to_le_bytes()),
        short(16, &2.5f64.to_le_bytes()),
        short(16, &(-0.125f64).to_le_bytes()),
        row(5),
        cell(3, 0, &[0x0f]),
        short(14, &[0x07]),
        short(14, &[0x2a]),
    ]
    .concat()
}

fn open(data: &[u8]) -> Workbook {
    read_xlsb(&file(&worksheet(data, &[]))).unwrap().0
}

fn at(wb: &Workbook, a1: &str) -> Value {
    wb.sheets[0].value(CellRef::parse(a1).unwrap())
}

fn text(s: &str) -> Value {
    Value::Text(s.into())
}

fn expected() -> Vec<(&'static str, Value)> {
    vec![
        ("A1", text("abc")),
        ("B1", text("def")),
        ("C1", text("shared 🦀 café")),
        ("A3", Value::Number(1.0)),
        ("B3", Value::Number(7.0)),
        ("C3", Value::Number(1.25)),
        ("A4", Value::Bool(false)),
        ("B4", Value::Bool(true)),
        ("C4", Value::Bool(false)),
        ("A5", Value::Number(0.5)),
        ("B5", Value::Number(2.5)),
        ("C5", Value::Number(-0.125)),
        ("A6", Value::Error(CellError::Value)),
        ("B6", Value::Error(CellError::Div0)),
        ("C6", Value::Error(CellError::NA)),
    ]
}

#[test]
fn short_records_open_at_the_column_after_the_previous_cell() {
    let wb = open(&sheet_data());
    for (a1, want) in expected() {
        assert_eq!(at(&wb, a1), want, "{a1}");
    }
    assert_eq!(at(&wb, "D1"), Value::Empty, "nothing past the last short record");
}

#[test]
fn a_short_record_first_in_its_row_is_in_column_a() {
    let wb = open(&[row(1), short(16, &3.0f64.to_le_bytes()), short(17, &wide("x"))].concat());
    assert_eq!(at(&wb, "A2"), Value::Number(3.0));
    assert_eq!(at(&wb, "B2"), text("x"));
}

#[test]
fn a_short_record_continues_after_a_long_record_anywhere_in_the_row() {
    let wb = open(&[row(0), cell(5, 9, &1.0f64.to_le_bytes()), short(16, &2.0f64.to_le_bytes()), cell(5, 20, &3.0f64.to_le_bytes())].concat());
    assert_eq!(at(&wb, "J1"), Value::Number(1.0));
    assert_eq!(at(&wb, "K1"), Value::Number(2.0));
    assert_eq!(at(&wb, "U1"), Value::Number(3.0));
}

#[test]
fn a_new_row_restarts_the_short_column_at_a() {
    let wb = open(&[row(0), cell(5, 4, &1.0f64.to_le_bytes()), row(1), short(16, &2.0f64.to_le_bytes())].concat());
    assert_eq!(at(&wb, "E1"), Value::Number(1.0));
    assert_eq!(at(&wb, "A2"), Value::Number(2.0));
    assert_eq!(at(&wb, "F1"), Value::Empty);
}

#[test]
fn a_short_blank_takes_its_column_so_the_next_short_record_moves_past_it() {
    let wb = open(&[row(0), cell(5, 0, &1.0f64.to_le_bytes()), short(12, &[]), short(16, &2.0f64.to_le_bytes())].concat());
    assert_eq!(at(&wb, "B1"), Value::Empty);
    assert_eq!(at(&wb, "C1"), Value::Number(2.0));
}

#[test]
fn bad_short_records_are_refused_like_their_long_twins() {
    let malformed = [
        // Past the last column (XFD = 16383).
        [row(0), cell(5, 16383, &1.0f64.to_le_bytes()), short(16, &2.0f64.to_le_bytes())].concat(),
        // A long record that goes back to the short record's column.
        [row(0), short(16, &1.0f64.to_le_bytes()), cell(5, 0, &2.0f64.to_le_bytes())].concat(),
        // Before any row header.
        short(16, &1.0f64.to_le_bytes()),
        // Unknown error code, bad Boolean, shared-string index out of range, short payload.
        [row(0), short(14, &[0xff])].concat(),
        [row(0), short(15, &[2])].concat(),
        [row(0), short(18, &1u32.to_le_bytes())].concat(),
        [row(0), short(16, &[0; 3])].concat(),
    ];
    for (i, bad) in malformed.iter().enumerate() {
        assert!(read_xlsb(&file(&worksheet(bad, &[]))).is_err(), "case {i}");
    }
}

#[test]
fn short_record_values_survive_saving_as_xlsx() {
    let wb = open(&sheet_data());
    let (back, _) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    for (a1, want) in expected() {
        assert_eq!(at(&back, a1), want, "{a1}");
    }
}
