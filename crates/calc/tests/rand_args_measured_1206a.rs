//! RANDBETWEEN and RANDARRAY argument handling, measured in Microsoft 365 Excel (en-US, CalculateFull) on
//! synthetic probe workbooks. Only deterministic answers are asserted exactly; random ones by range/shape.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// P5 holds TRUE, P4 is blank; evaluates `formula` in A1 and returns A1's value.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(4, 15), Cell::value(Value::Bool(true)));
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn num(formula: &str) -> f64 {
    match eval(formula) {
        Value::Number(n) => n,
        other => panic!("{formula}: expected a number, got {other:?}"),
    }
}

#[test]
fn randbetween_without_whole_number_between_bounds_is_rounded_up_bottom() {
    for (f, want) in [
        ("RANDBETWEEN(1.5,1.6)", 2.0),
        ("RANDBETWEEN(1.2,1.9)", 2.0),
        ("RANDBETWEEN(-1.5,-1.2)", -1.0),
        ("RANDBETWEEN(2.0000000001,2.9999999999)", 3.0),
        ("RANDBETWEEN(2.5,2.5)", 3.0),
        ("RANDBETWEEN(-0.5,0.5)", 0.0),
        ("RANDBETWEEN(1.5,2.7)", 2.0),
        ("RANDBETWEEN(-1.7,-0.2)", -1.0),
        ("SUM(RANDBETWEEN(SEQUENCE(40,1,1.5,0),2.7))", 80.0),
    ] {
        assert_eq!(num(f), want, "{f}");
    }
    for _ in 0..20 {
        let v = num("RANDBETWEEN(1.2,3.5)");
        assert!(v == 2.0 || v == 3.0, "RANDBETWEEN(1.2,3.5) = {v}");
    }
}

#[test]
fn randbetween_logicals_value_omitted_na() {
    for (f, want) in [
        ("RANDBETWEEN(TRUE,TRUE)", CellError::Value),
        ("RANDBETWEEN(P5,P5)", CellError::Value),
        ("RANDBETWEEN(,)", CellError::NA),
        ("RANDBETWEEN(2,)", CellError::NA),
        ("RANDBETWEEN(,0)", CellError::NA),
        // guards (already as Excel)
        ("RANDBETWEEN(3,2.5)", CellError::Num),
        ("RANDBETWEEN(5,1)", CellError::Num),
        ("RANDBETWEEN(\"a\",1)", CellError::Value),
        ("RANDBETWEEN(#N/A,1)", CellError::NA),
        ("RANDBETWEEN(1,#DIV/0!)", CellError::Div0),
    ] {
        assert_eq!(eval(f), Value::Error(want), "{f}");
    }
    assert_eq!(num("RANDBETWEEN(\"3\",\"3\")"), 3.0);
    assert_eq!(num("RANDBETWEEN(P4,P4)"), 0.0);
    assert_eq!(num("RANDBETWEEN(2.5,3)"), 3.0);
}

#[test]
fn randarray_past_sheet_size_is_value() {
    assert_eq!(eval("RANDARRAY(1048577)"), Value::Error(CellError::Value));
    assert_eq!(eval("RANDARRAY(1,16385)"), Value::Error(CellError::Value));
    assert_eq!(eval("ERROR.TYPE(RANDARRAY(1048577))"), Value::Number(3.0));
}

#[test]
fn randarray_lifts_array_arguments() {
    assert_eq!(num("COLUMNS(RANDARRAY({1,2}))"), 2.0);
    assert_eq!(num("ROWS(RANDARRAY({1,2}))"), 1.0);
    assert_eq!(num("ROWS(RANDARRAY({1;2},{2,1}))"), 2.0);
    assert_eq!(num("COLUMNS(RANDARRAY({1;2},{2,1}))"), 2.0);
    assert_eq!(eval(r#"ARRAYTOTEXT(RANDARRAY(1,1,{1,5},{1,5}))"#), Value::Text("1, 5".into()));
    assert_eq!(eval(r#"ARRAYTOTEXT(RANDARRAY(2,1,{1,5},{1,5},TRUE))"#), Value::Text("1, 5".into()));
}

#[test]
fn randarray_guards_already_as_excel() {
    for (f, want) in [
        ("RANDARRAY(0)", CellError::Calc),
        ("RANDARRAY(1,0)", CellError::Calc),
        ("RANDARRAY(-1)", CellError::Value),
        ("RANDARRAY(1,1,5,1)", CellError::Value),
        ("RANDARRAY(1,1,2.5,2.9,TRUE)", CellError::Value),
        ("RANDARRAY(\"a\")", CellError::Value),
    ] {
        assert_eq!(eval(f), Value::Error(want), "{f}");
    }
    assert_eq!(num("RANDARRAY(1,1,1,,TRUE)"), 1.0);
    assert_eq!(num("ROWS(RANDARRAY(2.7,1.9))"), 2.0);
    assert_eq!(num("COLUMNS(RANDARRAY(2.7,1.9))"), 1.0);
    assert_eq!(num("RANDARRAY(,,3,3)"), 3.0);
    let s = num("SUM(RANDARRAY(60,1,,,TRUE))");
    assert!((0.0..=60.0).contains(&s) && s.fract() == 0.0, "whole-number draws in 0..1: {s}");
}
