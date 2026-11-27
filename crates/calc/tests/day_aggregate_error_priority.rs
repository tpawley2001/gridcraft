//! Original synthetic calculation regressions, specified from saved CalculateFull probes.
//! No Excel-produced file bytes are included. Assertions inspect typed results, not XML.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(0, 4), Cell::formula(Formula::new("=1/0")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(1, 4), Cell::formula(Formula::new("=VALUE(\"not numeric\")")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(2, 4), Cell::formula(Formula::new("=NA()")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(3, 4), Cell::formula(Formula::new("=SQRT(-1)")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(4, 4), Cell::formula(Formula::new("=INDIRECT(\"A0\")")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(5, 4), Cell::formula(Formula::new("=not_a_defined_name")));
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(6, 4), Cell::formula(Formula::new("=5")));

    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn sumsq_computed_errors_and_controls() {
    {
        let formula = "=SUMSQ(E5,-E2)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#VALUE!", "{formula}"),
            other => panic!("{formula}: expected #VALUE!, got {other:?}"),
        }
    }
    {
        let formula = "=SUMSQ(E5,E2)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#REF!", "{formula}"),
            other => panic!("{formula}: expected #REF!, got {other:?}"),
        }
    }
    {
        let formula = "=SUMSQ(-E5,-E2)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#REF!", "{formula}"),
            other => panic!("{formula}: expected #REF!, got {other:?}"),
        }
    }
    {
        let formula = "=SUMSQ(-E2,-E5)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#VALUE!", "{formula}"),
            other => panic!("{formula}: expected #VALUE!, got {other:?}"),
        }
    }
    {
        let formula = "=SUMSQ(E3,1/0)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#DIV/0!", "{formula}"),
            other => panic!("{formula}: expected #DIV/0!, got {other:?}"),
        }
    }
    {
        let formula = "=SUMSQ(E3:E3,1/0)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#DIV/0!", "{formula}"),
            other => panic!("{formula}: expected #DIV/0!, got {other:?}"),
        }
    }
    {
        let formula = "=SUMSQ(E5,-E6)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NAME?", "{formula}"),
            other => panic!("{formula}: expected #NAME?, got {other:?}"),
        }
    }
    {
        let formula = "=SUMSQ((E5),(E2))";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#REF!", "{formula}"),
            other => panic!("{formula}: expected #REF!, got {other:?}"),
        }
    }
    {
        let formula = "=SUMSQ(E5,IF(TRUE,E2))";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#REF!", "{formula}"),
            other => panic!("{formula}: expected #REF!, got {other:?}"),
        }
    }
    {
        let formula = "=SUMSQ(E5:E5,-E2)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#VALUE!", "{formula}"),
            other => panic!("{formula}: expected #VALUE!, got {other:?}"),
        }
    }
    {
        let formula = "=SUMSQ({1,2},E5,-E2)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#VALUE!", "{formula}"),
            other => panic!("{formula}: expected #VALUE!, got {other:?}"),
        }
    }
}

#[test]
fn median_computed_errors_and_controls() {
    {
        let formula = "=MEDIAN(E5,-E2)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#VALUE!", "{formula}"),
            other => panic!("{formula}: expected #VALUE!, got {other:?}"),
        }
    }
    {
        let formula = "=MEDIAN(E5,E2)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#REF!", "{formula}"),
            other => panic!("{formula}: expected #REF!, got {other:?}"),
        }
    }
    {
        let formula = "=MEDIAN(-E5,-E2)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#REF!", "{formula}"),
            other => panic!("{formula}: expected #REF!, got {other:?}"),
        }
    }
    {
        let formula = "=MEDIAN(-E2,-E5)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#VALUE!", "{formula}"),
            other => panic!("{formula}: expected #VALUE!, got {other:?}"),
        }
    }
    {
        let formula = "=MEDIAN(E3,1/0)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#DIV/0!", "{formula}"),
            other => panic!("{formula}: expected #DIV/0!, got {other:?}"),
        }
    }
    {
        let formula = "=MEDIAN(E3:E3,1/0)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#DIV/0!", "{formula}"),
            other => panic!("{formula}: expected #DIV/0!, got {other:?}"),
        }
    }
    {
        let formula = "=MEDIAN(E5,-E6)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#NAME?", "{formula}"),
            other => panic!("{formula}: expected #NAME?, got {other:?}"),
        }
    }
    {
        let formula = "=MEDIAN((E5),(E2))";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#REF!", "{formula}"),
            other => panic!("{formula}: expected #REF!, got {other:?}"),
        }
    }
    {
        let formula = "=MEDIAN(E5,IF(TRUE,E2))";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#REF!", "{formula}"),
            other => panic!("{formula}: expected #REF!, got {other:?}"),
        }
    }
    {
        let formula = "=MEDIAN(E5:E5,-E2)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#VALUE!", "{formula}"),
            other => panic!("{formula}: expected #VALUE!, got {other:?}"),
        }
    }
    {
        let formula = "=MEDIAN({1,2},E5,-E2)";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#VALUE!", "{formula}"),
            other => panic!("{formula}: expected #VALUE!, got {other:?}"),
        }
    }
}
