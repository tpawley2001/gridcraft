//! ADDRESS sheet_text quoting, as measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe
//! workbook. Formulas only; expected values are Excel's cached results.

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

fn text(formula: &str, expected: &str) {
    match eval(formula) {
        Value::Text(s) => assert_eq!(s.as_ref(), expected, "{formula}"),
        other => panic!("{formula}: expected {expected:?}, got {other:?}"),
    }
}

#[test]
fn boolean_looking_sheet_name_is_quoted() {
    text("=ADDRESS(1,1,1,TRUE,\"TRUE\")", "'TRUE'!$A$1");
}

#[test]
fn other_sheet_names_keep_excel_quoting() {
    let rows = [
        ("Sheet1", "Sheet1!$A$1"),
        ("My Sheet", "'My Sheet'!$A$1"),
        ("O'Brien", "'O''Brien'!$A$1"),
        ("", "!$A$1"),
        ("[Book1]Sheet1", "[Book1]Sheet1!$A$1"),
        ("1abc", "'1abc'!$A$1"),
        ("A1", "'A1'!$A$1"),
        ("Sheet-1", "'Sheet-1'!$A$1"),
        ("Über", "Über!$A$1"),
        ("_x", "_x!$A$1"),
        ("a.b", "a.b!$A$1"),
        ("RC", "'RC'!$A$1"),
    ];
    for (sheet, expected) in rows {
        text(&format!("=ADDRESS(1,1,1,TRUE,\"{}\")", sheet.replace('"', "\"\"")), expected);
    }
    text("=ADDRESS(1,1,1,TRUE,5)", "'5'!$A$1");
    text("=ADDRESS(1,1,4,FALSE,\"R1C1\")", "'R1C1'!R[1]C[1]");
}
