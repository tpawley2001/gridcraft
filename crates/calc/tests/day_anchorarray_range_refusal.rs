//! Original synthetic regressions derived from saved CalculateFull observations.
//! No corpus or Excel-produced file bytes; assertions inspect typed values, not XML.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(0, 4), Cell::formula(Formula::new("=FIND(\"b\",\"a😀bb\",3)")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(1, 4), Cell::formula(Formula::new("=FIND(\"b\",\"a😀bb\",4)")));
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn check(formula: &str, kind: &str, expected: &str) {
    let actual = eval(formula);
    match (kind, actual) {
        ("number", Value::Number(n)) => {
            let want: f64 = expected.parse().unwrap();
            assert!(n.is_finite() && (n - want).abs() <= 1e-12_f64.max(want.abs() * 1e-10), "{formula}: expected {want}, got {n}");
        }
        ("error", Value::Error(e)) => assert_eq!(e.to_string(), expected, "{formula}"),
        ("text", Value::Text(s)) => assert_eq!(s.as_ref(), expected, "{formula}"),
        ("bool", Value::Bool(b)) => assert_eq!(b, expected == "1", "{formula}"),
        (_, other) => panic!("{formula}: expected {kind} {expected}, got {other:?}"),
    }
}

#[test]
fn case_1() {
    for (formula, kind, expected) in [("=ERROR.TYPE(ROWS(ANCHORARRAY(E1:E2)))", "number", "4")] {
        check(formula, kind, expected);
    }
}

#[test]
fn case_2() {
    for (formula, kind, expected) in [
        ("=ROWS(ANCHORARRAY(E1))*10+COLUMNS(ANCHORARRAY(E1))", "number", "11"),
        ("=ANCHORARRAY(E1)", "number", "4"),
        ("=ERROR.TYPE(ANCHORARRAY(Z99))", "number", "4"),
    ] {
        check(formula, kind, expected);
    }
}
