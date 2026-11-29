//! Intersection (space operator) with a relative whole-row range on the left. `(12:12 H10)` is
//! #NULL! in a workbook Excel saved (its cached result); the other rows follow from the operator's
//! definition (ECMA-376 Part 1, 18.17.2.2): the cells both references cover.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    // B2=1, B3=2, B4=4, H10=7, H12=5
    for (row, col, v) in [(1, 1, 1.0), (2, 1, 2.0), (3, 1, 4.0), (9, 7, 7.0), (11, 7, 5.0)] {
        sheet.cells.set(CellRef::new(row, col), Cell::value(Value::Number(v)));
    }
    let at = CellRef::new(19, 0); // A20
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn relative_row_range_intersections_evaluate() {
    let rows: [(&str, Value); 7] = [
        ("=ROWS(1:3 2:4)", Value::Number(2.0)),
        ("=COLUMNS(1:1 B:C)", Value::Number(2.0)),
        ("=SUM(12:12 H:H)", Value::Number(5.0)),
        ("=SUM(2:3 B:B)", Value::Number(3.0)),
        ("=SUM(2:4 B3:C9)", Value::Number(6.0)),
        ("=(12:12 H10)", Value::Error(CellError::Null)),
        ("=12:12 H10", Value::Error(CellError::Null)),
    ];
    for (f, want) in rows {
        assert_eq!(eval(f), want, "{f}");
    }
}

#[test]
fn absolute_row_range_intersection_unchanged() {
    assert_eq!(eval("=ROWS($1:$3 2:4)"), Value::Number(2.0));
    assert_eq!(eval("=SUM(B:B 3:3)"), Value::Number(2.0));
}
