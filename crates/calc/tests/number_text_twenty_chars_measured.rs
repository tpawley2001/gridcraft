//! Number -> text below 1 switches to E notation past 20 characters (sign not counted), as measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe workbooks. Complex-number text keeps
//! 21 characters. Formulas and Excel's cached values only.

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

fn text(formula: &str, want: &str) {
    assert_eq!(eval(formula), Value::text(want), "{formula}");
}

#[test]
fn concatenation_past_twenty_characters_is_e_notation() {
    for (x, want) in [
        ("1.23456789012345E-5", "1.23456789012345E-05"),
        ("9.99999999999999E-5", "9.99999999999999E-05"),
        ("6.92361330972509E-5", "6.92361330972509E-05"),
        ("-6.92361330972509E-5", "-6.92361330972509E-05"),
        ("-1.23456789012345E-5", "-1.23456789012345E-05"),
        ("2.22222222185642E-05", "2.22222222185642E-05"),
        ("1/3*1E-4", "3.33333333333333E-05"),
    ] {
        text(&format!("=({x})&\"\""), want);
        text(&format!("=CONCAT({x})"), want);
        text(&format!("=VALUETOTEXT({x})"), want);
        text(&format!("=TEXTJOIN(\",\",TRUE,{x})"), want);
        text(&format!("=ARRAYTOTEXT({x},1)"), &format!("{{{want}}}"));
        text(&format!("=IMREAL(COMPLEX({x},1))&\"\""), want);
    }
    assert_eq!(eval("=LEN((1.23456789012345E-5)&\"\")"), Value::number(20.0));
    assert_eq!(eval("=LEN((-1.23456789012345E-5)&\"\")"), Value::number(21.0));
    text("=ATAN2(45000,1)&\"\"", "2.22222222185642E-05");
}

/// Guards: these already match Excel.
#[test]
fn twenty_characters_or_fewer_stay_decimal() {
    for (x, want) in [
        ("1.23456789012345E-4", "0.000123456789012345"),
        ("9.99999999999999E-4", "0.000999999999999999"),
        ("1.2345678901234E-5", "0.000012345678901234"),
        ("1.23456E-5", "0.0000123456"),
        ("1E-5", "0.00001"),
        ("-1.2E-5", "-0.000012"),
        ("0.000099999", "0.000099999"),
        ("1.23456E-12", "0.00000000000123456"),
        ("1.2E-12", "0.0000000000012"),
        ("1.23456789012345E-6", "1.23456789012345E-06"),
        ("1/3*1E-5", "3.33333333333333E-06"),
        ("9.99999999999999E19", "99999999999999900000"),
        ("1E20", "1E+20"),
        ("1.23456789012345E15", "1234567890123450"),
    ] {
        text(&format!("=({x})&\"\""), want);
    }
}

/// Guards: complex-number text keeps decimals up to 21 characters (measured).
#[test]
fn complex_number_text_keeps_twenty_one_characters() {
    text("=COMPLEX(6.92361330972509E-5,1)", "0.0000692361330972509+i");
    text("=COMPLEX(1,6.92361330972509E-5)", "1+0.0000692361330972509i");
    text("=COMPLEX(6.92361330972509E-5,0)", "0.0000692361330972509");
    text("=COMPLEX(1.23456789012345E-5,1)", "0.0000123456789012345+i");
    text("=COMPLEX(-6.92361330972509E-5,1)", "-0.0000692361330972509+i");
    text("=COMPLEX(1,-6.92361330972509E-5)", "1-0.0000692361330972509i");
    text("=IMSUM(COMPLEX(2.41377759972715E-4,1),\"0\")", "0.000241377759972715+i");
}
