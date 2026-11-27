//! Original synthetic regressions derived from saved CalculateFull observations.
//! No corpus or Excel-produced file bytes; assertions inspect typed values, not XML.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(0, 4), Cell::formula(Formula::new("=112")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(1, 4), Cell::formula(Formula::new("=118")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(2, 4), Cell::formula(Formula::new("=132")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(3, 4), Cell::formula(Formula::new("=129")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(4, 4), Cell::formula(Formula::new("=121")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(5, 4), Cell::formula(Formula::new("=135")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(6, 4), Cell::formula(Formula::new("=148")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(7, 4), Cell::formula(Formula::new("=148")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(8, 4), Cell::formula(Formula::new("=136")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(9, 4), Cell::formula(Formula::new("=119")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(10, 4), Cell::formula(Formula::new("=104")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(11, 4), Cell::formula(Formula::new("=118")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(12, 4), Cell::formula(Formula::new("=115")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(13, 4), Cell::formula(Formula::new("=126")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(14, 4), Cell::formula(Formula::new("=141")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(15, 4), Cell::formula(Formula::new("=135")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(16, 4), Cell::formula(Formula::new("=125")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(17, 4), Cell::formula(Formula::new("=149")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(18, 4), Cell::formula(Formula::new("=170")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(19, 4), Cell::formula(Formula::new("=170")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(20, 4), Cell::formula(Formula::new("=158")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(21, 4), Cell::formula(Formula::new("=133")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(22, 4), Cell::formula(Formula::new("=114")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(23, 4), Cell::formula(Formula::new("=140")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(0, 5), Cell::formula(Formula::new("=45292")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(1, 5), Cell::formula(Formula::new("=45322")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(2, 5), Cell::formula(Formula::new("=45352")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(3, 5), Cell::formula(Formula::new("=45382")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(4, 5), Cell::formula(Formula::new("=45412")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(5, 5), Cell::formula(Formula::new("=45442")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(6, 5), Cell::formula(Formula::new("=45472")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(7, 5), Cell::formula(Formula::new("=45502")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(8, 5), Cell::formula(Formula::new("=45532")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(9, 5), Cell::formula(Formula::new("=45562")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(10, 5), Cell::formula(Formula::new("=45592")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(11, 5), Cell::formula(Formula::new("=45622")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(12, 5), Cell::formula(Formula::new("=45652")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(13, 5), Cell::formula(Formula::new("=45682")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(14, 5), Cell::formula(Formula::new("=45712")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(15, 5), Cell::formula(Formula::new("=45742")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(16, 5), Cell::formula(Formula::new("=45772")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(17, 5), Cell::formula(Formula::new("=45802")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(18, 5), Cell::formula(Formula::new("=45832")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(19, 5), Cell::formula(Formula::new("=45862")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(20, 5), Cell::formula(Formula::new("=45892")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(21, 5), Cell::formula(Formula::new("=45922")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(22, 5), Cell::formula(Formula::new("=45952")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(23, 5), Cell::formula(Formula::new("=45982")));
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
    for (formula, kind, expected) in [("=ISNUMBER(FORECAST.ETS(45292,E1:E24,F1:F24))", "bool", "1")] {
        check(formula, kind, expected);
    }
}

#[test]
fn case_2() {
    for (formula, kind, expected) in [("=ISNUMBER(FORECAST.ETS(45292+30*24,E1:E24,F1:F24,0))", "bool", "1")] {
        check(formula, kind, expected);
    }
}
