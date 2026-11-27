//! Regressions for three small function fixes taken from upstream pull requests
//! (storytold/gridcraft#4252, #4466, #4488). Synthetic formulas only; expected values are
//! Excel's measured answers as recorded in those pull requests.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn number(formula: &str, expected: f64, tol: f64) {
    match eval(formula) {
        Value::Number(v) => assert!((v - expected).abs() <= tol, "{formula}: got {v}, want {expected}"),
        other => panic!("{formula}: got {other:?}, want {expected}"),
    }
}

fn error(formula: &str, expected: &str) {
    match eval(formula) {
        Value::Error(e) => assert_eq!(e.to_string(), expected, "{formula}"),
        other => panic!("{formula}: got {other:?}, want {expected}"),
    }
}

#[test]
fn days360_us_method_treats_1900_02_29_as_february_end() {
    number("=DAYS360(59,61)", 3.0, 0.0);
    number("=DAYS360(60,61)", 1.0, 0.0);
    number("=DAYS360(59,61,TRUE)", 3.0, 0.0);
    number("=DAYS360(60,61,TRUE)", 2.0, 0.0);
    number("=DAYS360(61,62)", 1.0, 0.0);
}

#[test]
fn tbill_functions_return_zero_at_the_zero_price_boundary() {
    number("=TBILLPRICE(44927,44927+180,2)", 0.0, 0.0);
    number("=TBILLEQ(44927,44927+180,2)", 0.0, 0.0);
    for s in [0, 1, 59, 60] {
        number(&format!("=TBILLPRICE({s},{s}+180,2)"), 0.0, 0.0);
        number(&format!("=TBILLEQ({s},{s}+180,2)"), 0.0, 0.0);
    }
    // Controls on either side of the boundary.
    number("=TBILLPRICE(44927,44927+180,0.05)", 97.5, 1e-12);
    number("=TBILLPRICE(44927,44927+180,1)", 50.0, 1e-12);
    number("=TBILLEQ(44927,44927+180,0.05)", 0.051994301994301995, 1e-15);
    number("=TBILLEQ(44927,44927+180,1)", 2.0277777777777777, 1e-15);
}

#[test]
fn t_inv_at_probability_zero_is_div0_only_for_one_degree() {
    error("=T.INV(0,1)", "#DIV/0!");
    error("=T.INV(0,1.9)", "#DIV/0!");
    error("=T.INV(0,2)", "#NUM!");
    error("=T.INV(0,5)", "#NUM!");
    error("=T.INV(-0.1,2)", "#NUM!");
    error("=T.INV(1,2)", "#NUM!");
    number("=T.INV(0.5,2)", 0.0, 1e-7);
}
