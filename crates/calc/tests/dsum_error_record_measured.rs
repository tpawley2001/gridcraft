//! DSUM over a database whose selected records hold an error value in the summed field returns that error, and a
//! criteria range with only a header row is #VALUE!, as measured in Microsoft 365 Excel (en-US, CalculateFull) on a
//! synthetic probe workbook. Text and empty field cells are still skipped. Formulas and values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn num(v: f64) -> Cell {
    Cell::value(Value::Number(v))
}
fn txt(s: &str) -> Cell {
    Cell::value(Value::Text(s.into()))
}

/// Database J1:M6 (Name, Dept, Age, Pay): alice/Ops/34/1000, Abe/Sales/28/#N/A, Bob/Eng/45/2000,
/// carl/Eng/41/"x", ann/Ops/30/(empty). Criteria blocks in P:Q; the formula goes in A1.
fn eval(criteria: &[(u32, u32, &str)], formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    let rows: [[Option<Cell>; 4]; 6] = [
        [Some(txt("Name")), Some(txt("Dept")), Some(txt("Age")), Some(txt("Pay"))],
        [Some(txt("alice")), Some(txt("Ops")), Some(num(34.0)), Some(num(1000.0))],
        [Some(txt("Abe")), Some(txt("Sales")), Some(num(28.0)), Some(Cell::formula(Formula::new("=NA()")))],
        [Some(txt("Bob")), Some(txt("Eng")), Some(num(45.0)), Some(num(2000.0))],
        [Some(txt("carl")), Some(txt("Eng")), Some(num(41.0)), Some(txt("x"))],
        [Some(txt("ann")), Some(txt("Ops")), Some(num(30.0)), None],
    ];
    for (r, row) in rows.into_iter().enumerate() {
        for (c, cell) in row.into_iter().enumerate() {
            if let Some(cell) = cell {
                s.cells.set(CellRef::new(r as u32, 9 + c as u32), cell);
            }
        }
    }
    for &(r, c, v) in criteria {
        s.cells.set(CellRef::new(r, c), txt(v));
    }
    let at = CellRef::new(0, 0);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

const P: u32 = 15;
const Q: u32 = 16;

#[test]
fn dsum_returns_the_error_of_a_selected_record() {
    // Name begins with "a": alice, Abe, ann -> Abe's #N/A propagates.
    assert_eq!(eval(&[(0, P, "Name"), (1, P, "a")], "=DSUM(J1:M6,4,P1:P2)"), Value::Error(CellError::NA));
    // Name <> "" (every record) -> #N/A.
    assert_eq!(eval(&[(0, P, "Name"), (1, P, "<>")], "=DSUM(J1:M6,4,P1:P2)"), Value::Error(CellError::NA));
    // An empty criteria row selects all records -> #N/A.
    assert_eq!(eval(&[(0, P, "Dept")], "=DSUM(J1:M6,4,P1:P2)"), Value::Error(CellError::NA));
}

#[test]
fn dsum_without_the_error_record_sums_numbers_and_skips_text_and_empty() {
    // Dept = Ops OR Eng: alice 1000 + Bob 2000 (carl "x" and ann empty skipped).
    assert_eq!(eval(&[(0, P, "Dept"), (1, P, "Ops"), (2, P, "Eng")], "=DSUM(J1:M6,\"Pay\",P1:P3)"), Value::Number(3000.0));
    // Age > 30 AND Dept = Eng: Bob 2000, carl "x" skipped.
    assert_eq!(eval(&[(0, P, "Age"), (0, Q, "Dept"), (1, P, ">30"), (1, Q, "Eng")], "=DSUM(J1:M6,4,P1:Q2)"), Value::Number(2000.0));
}

#[test]
fn dsum_with_header_only_criteria_is_value_error() {
    assert_eq!(eval(&[(0, P, "Name")], "=DSUM(J1:M6,4,P1:P1)"), Value::Error(CellError::Value));
}

#[test]
fn dcount_is_unchanged_over_the_error_record() {
    // DCOUNT counts numeric Age cells of alice, Abe, ann (all three are numbers).
    assert_eq!(eval(&[(0, P, "Name"), (1, P, "a")], "=DCOUNT(J1:M6,\"Age\",P1:P2)"), Value::Number(3.0));
}
