//! Original synthetic regressions derived from saved CalculateFull observations.
//! No corpus or Excel-produced file bytes; assertions inspect typed values, not XML.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(0, 4), Cell::formula(Formula::new("=5")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(0, 5), Cell::formula(Formula::new("=1")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(1, 4), Cell::formula(Formula::new("=1")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(1, 5), Cell::formula(Formula::new("=2")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(2, 4), Cell::formula(Formula::new("=9")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(2, 5), Cell::formula(Formula::new("=3")));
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
    for (formula, kind, expected) in [
        ("=ERROR.TYPE(BYROW(E1:F3,LAMBDA(r,r*2)))", "number", "3"),
        ("=SUM(BYROW(E1:F3,LAMBDA(r,SUM(r))))", "number", "21"),
        ("=ERROR.TYPE(BYROW(E1:F3,LAMBDA(r,r)))", "number", "14"),
        ("=ERROR.TYPE(BYCOL(E1:F3,LAMBDA(c,c*2)))", "number", "3"),
        ("=ERROR.TYPE(INDEX(BYROW(E1:F3,LAMBDA(r,r*2)),1))", "number", "3"),
        ("=ERROR.TYPE(SUM(BYROW(E1:F3,LAMBDA(r,r*2))))", "number", "3"),
        ("=ROWS(BYROW(E1:F3,LAMBDA(r,r*2)))", "number", "3"),
        ("=ERROR.TYPE(ROWS(BYROW(E1:F3,LAMBDA(r,r*2))))", "error", "#N/A"),
        ("=ERROR.TYPE(BYROW(E1:F3,LAMBDA(r,INDEX(r*2,1,1))))", "error", "#N/A"),
        ("=SUM(BYROW(E1:F3,LAMBDA(r,INDEX(r*2,1,1))))", "number", "30"),
        ("=ERROR.TYPE(BYROW(E1:E3,LAMBDA(r,r*2)))", "error", "#N/A"),
        ("=SUM(BYROW(E1:E3,LAMBDA(r,r*2)))", "number", "30"),
        ("=ERROR.TYPE(BYROW(E1:F3,LAMBDA(r,{1,2})))", "number", "14"),
        ("=TEXTJOIN(\",\",TRUE,BYROW(E1:F3,LAMBDA(r,r*2)))", "error", "#VALUE!"),
        ("=COUNT(BYROW(E1:F3,LAMBDA(r,r*2)))", "number", "0"),
        ("=TYPE(BYROW(E1:F3,LAMBDA(r,r*2)))", "number", "64"),
        ("=ERROR.TYPE(BYROW(E1:F3,LAMBDA(r,1/0)))", "number", "2"),
    ] {
        check(formula, kind, expected);
    }
}

#[test]
fn case_2() {
    for (formula, kind, expected) in [
        ("=ERROR.TYPE(MAP(E1:E3,LAMBDA(x,E1:F1)))", "number", "14"),
        ("=ERROR.TYPE(SCAN(0,E1:E3,LAMBDA(a,x,E1:F1)))", "number", "14"),
        ("=ERROR.TYPE(MAKEARRAY(2,2,LAMBDA(r,c,E1:F1)))", "number", "14"),
        ("=ERROR.TYPE(REDUCE(0,E1:E3,LAMBDA(a,x,E1:F1)))", "number", "3"),
        ("=SUM(REDUCE(0,E1:E3,LAMBDA(a,x,E1:F1)))", "number", "6"),
        ("=ERROR.TYPE(MAP(E1:E3,LAMBDA(x,{1,2})))", "number", "14"),
    ] {
        check(formula, kind, expected);
    }
}
