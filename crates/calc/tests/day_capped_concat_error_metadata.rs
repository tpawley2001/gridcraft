//! Original synthetic regressions derived from saved CalculateFull observations.
//! No corpus or Excel-produced file bytes; assertions inspect typed values, not XML.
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
        ("=LEN(REPT(\"x\",20000)&REPT(\"x\",20000))", "number", "32767"),
        ("=ERROR.TYPE(REPT(\"x\",20000)&REPT(\"x\",20000))", "number", "3"),
        ("=LEN(REPT(\"x\",32767)&\"y\")", "number", "32767"),
        ("=ERROR.TYPE(REPT(\"x\",32767)&\"y\")", "number", "3"),
        ("=LEN(CONCATENATE(REPT(\"x\",20000),REPT(\"x\",20000)))", "number", "32767"),
        ("=ERROR.TYPE(CONCATENATE(REPT(\"x\",20000),REPT(\"x\",20000)))", "number", "3"),
        ("=LEN(TEXT(REPT(\"x\",20000)&REPT(\"x\",20000),\"@\"))", "error", "#VALUE!"),
        ("=LEN(REPT(\"x\",32767)&1)", "number", "32767"),
        ("=ERROR.TYPE(REPT(\"x\",32767)&1)", "number", "3"),
        ("=LEN(TRIM(REPT(\"x\",32767)&\" \"))", "number", "32767"),
        ("=ERROR.TYPE(TRIM(REPT(\"x\",32767)&\" \"))", "number", "3"),
    ] {
        check(formula, kind, expected);
    }
}

#[test]
fn case_2() {
    for (formula, kind, expected) in [
        ("=LEN(REPT(\"x\",32766)&\"y\")", "number", "32767"),
        ("=ERROR.TYPE(REPT(\"x\",32768))", "number", "3"),
        ("=LEN(REPT(\"x\",32767))", "number", "32767"),
        ("=ERROR.TYPE(CONCAT(REPT(\"x\",20000),REPT(\"x\",20000)))", "number", "14"),
        ("=LEN(CONCAT(REPT(\"x\",20000),REPT(\"x\",12767)))", "number", "32767"),
        ("=ERROR.TYPE(TEXTJOIN(\"\",TRUE,REPT(\"x\",20000),REPT(\"x\",20000)))", "number", "14"),
        ("=LEN(LEFT(REPT(\"x\",20000)&REPT(\"x\",20000),5))", "number", "5"),
        ("=RIGHT(REPT(\"x\",32760)&\"abcdefghij\",3)", "text", "efg"),
        ("=ERROR.TYPE(RIGHT(REPT(\"x\",32760)&\"abcdefghij\",3))", "error", "#N/A"),
        ("=LEN(SUBSTITUTE(REPT(\"x\",20000),\"x\",\"xx\"))", "error", "#VALUE!"),
        ("=ERROR.TYPE(SUBSTITUTE(REPT(\"x\",20000),\"x\",\"xx\"))", "number", "3"),
        ("=LEN(REPLACE(REPT(\"x\",32767),1,0,\"y\"))", "error", "#VALUE!"),
        ("=ERROR.TYPE(REPLACE(REPT(\"x\",32767),1,0,\"y\"))", "number", "3"),
        ("=LEN(REPT(\"x\",20000)&REPT(\"x\",20000)&\"\")", "number", "32767"),
        ("=IF(LEN(REPT(\"x\",20000)&REPT(\"x\",20000))>32767,\"over\",\"cut\")", "text", "cut"),
        ("=LEN(REPT(\"x\",32767)&\"\")", "number", "32767"),
        ("=LEN(1&REPT(\"x\",32767))", "number", "32767"),
        ("=LEFT(1&REPT(\"x\",32767),2)", "text", "1x"),
    ] {
        check(formula, kind, expected);
    }
}
