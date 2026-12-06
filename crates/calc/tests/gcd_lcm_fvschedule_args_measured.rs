//! GCD/LCM given a lone blank cell or a union, and FVSCHEDULE's text schedule, logical principal and union, as
//! measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe workbooks (1205zzr/zzs/zzt). Formulas
//! and Excel's cached values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// U1 blank, U2 "x", U3 TRUE, U4 text "5", U5 ="", U6 6, U7 =1/0, U8 text "0.1";
/// Z1 blank, Z2 6, Z3 text "0.1", Z4 TRUE, Z5 0.1, Z6 text "8".
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    let (u, z) = (20, 25);
    sheet.cells.set(CellRef::new(1, u), Cell::value(Value::from("x")));
    sheet.cells.set(CellRef::new(2, u), Cell::value(Value::Bool(true)));
    sheet.cells.set(CellRef::new(3, u), Cell::value(Value::from("5")));
    sheet.cells.set(CellRef::new(4, u), Cell::formula(Formula::new("=\"\"")));
    sheet.cells.set(CellRef::new(5, u), Cell::value(Value::Number(6.0)));
    sheet.cells.set(CellRef::new(6, u), Cell::formula(Formula::new("=1/0")));
    sheet.cells.set(CellRef::new(7, u), Cell::value(Value::from("0.1")));
    sheet.cells.set(CellRef::new(1, z), Cell::value(Value::Number(6.0)));
    sheet.cells.set(CellRef::new(2, z), Cell::value(Value::from("0.1")));
    sheet.cells.set(CellRef::new(3, z), Cell::value(Value::Bool(true)));
    sheet.cells.set(CellRef::new(4, z), Cell::value(Value::Number(0.1)));
    sheet.cells.set(CellRef::new(5, z), Cell::value(Value::from("8")));
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn close(f: &str, want: f64) {
    match eval(f) {
        Value::Number(n) => assert!((n - want).abs() <= 1e-9 * want.abs().max(1.0), "{f}: {n} vs {want}"),
        v => panic!("{f}: {v:?} vs {want}"),
    }
}

fn err(f: &str, want: CellError) {
    assert_eq!(eval(f), Value::Error(want), "{f}");
}

#[test]
fn gcd_lcm_skip_a_lone_blank_reference() {
    close("=GCD(U1,4)", 4.0);
    close("=GCD(U1:U1,4)", 4.0);
    close("=LCM(U1,4)", 4.0);
    close("=LCM(U1:U1,4)", 4.0);
    close("=GCD(Z2:Z2,Z1)", 6.0);
    close("=LCM(Z1,0)", 0.0);
}

#[test]
fn gcd_lcm_with_nothing_left_is_value() {
    for f in ["=GCD(Z1)", "=LCM(Z1)", "=GCD(Z1,Z1)", "=LCM(Z1,Z1)", "=GCD(Z1:Z1,Z1:Z1)"] {
        err(f, CellError::Value);
    }
}

#[test]
fn gcd_lcm_union_is_value() {
    err("=GCD((U1,U6),4)", CellError::Value);
    err("=LCM((U1,U6),4)", CellError::Value);
}

#[test]
fn gcd_lcm_rows_that_already_match_stay() {
    close("=GCD(Z1:Z2,4)", 2.0);
    close("=LCM(Z1:Z2,4)", 0.0);
    close("=GCD(Z1:Z2,Z6)", 2.0);
    close("=LCM(Z1:Z2,Z6)", 0.0);
    close("=GCD(U4,4)", 1.0);
    close("=LCM(U4,4)", 20.0);
    close("=GCD(Z6:Z6,4)", 4.0);
    close("=GCD(\"6\",4)", 2.0);
    close("=LCM({\"6\"},4)", 12.0);
    close("=LCM(0,4)", 0.0);
    for f in [
        "=GCD(U5,4)",
        "=LCM(U5,4)",
        "=GCD(U2,4)",
        "=GCD(U3,4)",
        "=GCD(\"\",4)",
        "=GCD(TRUE,4)",
        "=LCM({TRUE},4)",
        "=GCD(U1:U2,4)",
        "=GCD(U5:U6,4)",
        "=GCD(Z2:Z6)",
    ] {
        err(f, CellError::Value);
    }
    err("=GCD(U7,4)", CellError::Div0);
}

#[test]
fn fvschedule_one_value_text_schedule_converts() {
    for f in [
        "=FVSCHEDULE(100,\"0.1\")",
        "=FVSCHEDULE(100,\"1E-1\")",
        "=FVSCHEDULE(100,\"10%\")",
        "=FVSCHEDULE(100,\" 0.1 \")",
        "=FVSCHEDULE(100,U8)",
        "=FVSCHEDULE(100,Z3:Z3)",
    ] {
        close(f, 110.0);
    }
    close("=FVSCHEDULE(100,U4)", 600.0);
}

#[test]
fn fvschedule_logical_principal_is_value() {
    for f in ["=FVSCHEDULE(TRUE,0.1)", "=FVSCHEDULE(FALSE,0.1)", "=FVSCHEDULE(Z4,0.1)"] {
        err(f, CellError::Value);
    }
}

#[test]
fn fvschedule_union_is_value() {
    err("=FVSCHEDULE(100,(U1,U6))", CellError::Value);
    err("=FVSCHEDULE(100,(Z5,Z5))", CellError::Value);
    close("=FVSCHEDULE(100,(Z5))", 110.0);
}

#[test]
fn fvschedule_rows_that_already_match_stay() {
    for f in [
        "=FVSCHEDULE(100,\"x\")",
        "=FVSCHEDULE(100,TRUE)",
        "=FVSCHEDULE(100,\"\")",
        "=FVSCHEDULE(100,U2)",
        "=FVSCHEDULE(100,U3)",
        "=FVSCHEDULE(100,U5)",
        "=FVSCHEDULE(100,U1:U2)",
        "=FVSCHEDULE(100,{\"0.1\"})",
        "=FVSCHEDULE(100,{TRUE})",
        "=FVSCHEDULE(100,Z2:Z3)",
        "=FVSCHEDULE(100,Z5:Z6)",
        "=FVSCHEDULE(100,Z4)",
        "=FVSCHEDULE(\"x\",0.1)",
    ] {
        err(f, CellError::Value);
    }
    err("=FVSCHEDULE(100,U7)", CellError::Div0);
    err("=FVSCHEDULE(100,U6:U7)", CellError::Div0);
    close("=FVSCHEDULE(100,U1)", 100.0);
    close("=FVSCHEDULE(100,U1:U1)", 100.0);
    close("=FVSCHEDULE(100,Z1:Z2)", 700.0);
    close("=FVSCHEDULE(U1,0.1)", 0.0);
    close("=FVSCHEDULE(U4,0.1)", 5.5);
    close("=FVSCHEDULE(Z6,0.1)", 8.8);
    close("=FVSCHEDULE(\"100\",0.1)", 110.0);
}
