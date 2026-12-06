//! T and HYPERLINK refuse text past 255 characters; VALUETOTEXT/ARRAYTOTEXT whose text would pass 32,767
//! characters are #CALC!. Measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe workbooks
//! (1205di, 1205dj). Formulas and Excel's cached values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// P1.. (column P = 15) hold `=REPT("a",n)` for each n in `lens`; A1 holds `formula`.
fn eval_with(lens: &[usize], formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (i, n) in lens.iter().enumerate() {
        sheet.cells.set(CellRef::new(i as u32, 15), Cell::formula(Formula::new(&format!("=REPT(\"a\",{n})"))));
    }
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn num(lens: &[usize], f: &str, want: f64) {
    assert_eq!(eval_with(lens, f), Value::Number(want), "{f} with P = {lens:?}");
}

fn err(lens: &[usize], f: &str, want: CellError) {
    assert_eq!(eval_with(lens, f), Value::Error(want), "{f} with P = {lens:?}");
}

const LONG: [usize; 8] = [256, 257, 1000, 8192, 16383, 16384, 32766, 32767];

#[test]
fn t_of_a_cell_with_text_past_255_is_empty_text() {
    for n in LONG {
        num(&[n], "=LEN(T(P1))", 0.0);
        assert_eq!(eval_with(&[n], "=ISTEXT(T(P1))"), Value::Bool(true), "ISTEXT(T(P1)) n={n}");
    }
}

#[test]
fn t_of_a_computed_text_past_255_is_value_error() {
    for n in LONG {
        err(&[], &format!("=LEN(T(REPT(\"a\",{n})))"), CellError::Value);
    }
}

#[test]
fn hyperlink_with_a_link_past_255_is_value_error() {
    for n in LONG {
        err(&[n], "=LEN(HYPERLINK(P1))", CellError::Value);
    }
}

#[test]
fn guards_up_to_255_and_long_friendly_names() {
    for n in [254usize, 255] {
        num(&[n], "=LEN(T(P1))", n as f64);
        num(&[], &format!("=LEN(T(REPT(\"a\",{n})))"), n as f64);
        num(&[n], "=LEN(HYPERLINK(P1))", n as f64);
    }
    for n in [254usize, 255, 256, 1000, 32767] {
        num(&[n], "=LEN(HYPERLINK(\"x\",P1))", n as f64);
    }
    // Other text functions keep the 32,767 limit (measured, already right).
    num(&[32767], "=LEN(UPPER(P1))", 32767.0);
    num(&[32767], "=LEN(SUBSTITUTE(P1,\"a\",\"\"))", 0.0);
    num(&[32767], "=LEN(VALUETOTEXT(P1))", 32767.0);
    err(&[], "=LEN(REPT(\"a\",32768))", CellError::Value);
}

#[test]
fn valuetotext_and_arraytotext_past_32767_are_calc() {
    // P1 = 32,767 a's, P2 = 32,766 a's. Wrapped in LEN as measured (Excel: LEN passes the error on).
    let lens = [32767, 32766];
    err(&lens, "=LEN(VALUETOTEXT(P1,1))", CellError::Calc);
    err(&lens, "=LEN(VALUETOTEXT(P2,1))", CellError::Calc);
    err(&lens, "=LEN(ARRAYTOTEXT(P2,1))", CellError::Calc);
    err(&lens, "=LEN(ARRAYTOTEXT({\"a\",\"b\"}&P2))", CellError::Calc);
}
