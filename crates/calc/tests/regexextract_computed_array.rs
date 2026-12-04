//! REGEXEXTRACT over an array computed by another function lifts element by element; only an
//! array constant written in the formula gives its first element. Expected values measured from
//! Excel's CalculateFull results (synthetic probe workbook); no Excel-produced bytes are included.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// H1 = "a1", H2 = "b"; evaluates `formula` in A1.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 7), Cell::value(Value::from("a1")));
    sheet.cells.set(CellRef::new(1, 7), Cell::value(Value::from("b")));
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn assert_number(formula: &str, expected: f64) {
    match eval(formula) {
        Value::Number(n) => assert!((n - expected).abs() < 1e-9, "{formula}: expected {expected}, got {n}"),
        other => panic!("{formula}: expected {expected}, got {other:?}"),
    }
}

fn assert_text(formula: &str, expected: &str) {
    match eval(formula) {
        Value::Text(s) => assert_eq!(s.as_ref() as &str, expected, "{formula}"),
        other => panic!("{formula}: expected {expected:?}, got {other:?}"),
    }
}

const COMPUTED: [&str; 3] = ["H1:H2&\"\"", "TRIM(H1:H2)", "VSTACK(H1,H2)"];

#[test]
fn computed_array_text_lifts_per_element() {
    for x in COMPUTED {
        assert_number(&format!("=TYPE(REGEXEXTRACT({x},\"\\d\"))"), 64.0);
        assert_number(&format!("=COUNTA(REGEXEXTRACT({x},\"\\d\"))"), 2.0);
        assert_number(&format!("=SUM(--ISNA(REGEXEXTRACT({x},\"\\d\")))"), 1.0);
        assert_text(&format!("=ARRAYTOTEXT(IFNA(REGEXEXTRACT({x},\"\\d\"),\"na\"),1)"), "{\"1\";\"na\"}");
    }
    assert_number("=ROWS(REGEXEXTRACT(VSTACK(H1,H2),\"\\d\"))", 2.0);
}

#[test]
fn array_constant_still_gives_first_element() {
    assert_text("=ARRAYTOTEXT(REGEXEXTRACT({\"a1\";\"b\"},\"\\d\"),1)", "{\"1\"}");
}

#[test]
fn range_still_lifts() {
    assert_number("=COUNTA(REGEXEXTRACT(H1:H2,\"\\d\"))", 2.0);
}
