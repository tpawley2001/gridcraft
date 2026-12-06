//! Text coerced to a number keeps its first 15 significant digits (truncated, not rounded), and text past
//! Excel's number range is #VALUE! (a subnormal reads as 0), as measured in Microsoft 365 Excel (en-US,
//! CalculateFull) on a synthetic probe workbook. Formulas and Excel's cached values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn coerced(text: &str) -> [String; 4] {
    [format!("=VALUE(\"{text}\")"), format!("=\"{text}\"*1"), format!("=NUMBERVALUE(\"{text}\")"), format!("=SUM(\"{text}\")")]
}

#[test]
fn text_past_fifteen_digits_is_truncated() {
    for (text, want) in [("123456789012345678", 123_456_789_012_345_000.0), ("1.234567890123456789", 1.234_567_890_123_45)] {
        for f in coerced(text) {
            assert_eq!(eval(&f), Value::number(want), "{f}");
        }
    }
}

#[test]
fn text_past_the_number_range_is_value_error() {
    for text in ["1E+308", "1E-400", "1E309"] {
        for f in coerced(text) {
            assert_eq!(eval(&f), Value::Error(CellError::Value), "{f}");
        }
        assert_eq!(eval(&format!("=ISNUMBER(--\"{text}\")")), Value::Bool(false), "{text}");
    }
}

#[test]
fn subnormal_text_reads_as_zero() {
    for f in [r#"=VALUE("1E-309")"#, r#"=NUMBERVALUE("1E-309")"#, r#"=SUM("1E-309")"#] {
        assert_eq!(eval(f), Value::number(0.0), "{f}");
    }
}

/// Guards: these already match Excel.
#[test]
fn exponent_text_shapes_unchanged() {
    for (text, want) in [("1e5", 100_000.0), ("1.E5", 100_000.0), (".5E1", 5.0), ("-1E-5", -0.00001), ("+1E5", 100_000.0)] {
        assert_eq!(eval(&format!("=VALUE(\"{text}\")")), Value::number(want), "{text}");
    }
    for text in ["1E", "E5", "1E+", "1E+5.5", "1 E5", "1E 5", "1D5", "0x10", "1_000"] {
        assert_eq!(eval(&format!("=VALUE(\"{text}\")")), Value::Error(CellError::Value), "{text}");
    }
}
