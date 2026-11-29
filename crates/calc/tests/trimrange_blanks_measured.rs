//! TRIMRANGE hands on the trimmed range with its interior empty cells still empty, and TOCOL's blank elements are
//! not numbers, as measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// H2 = 1, H4 = 2; H1, H3 and H5 empty. The formula goes in B1.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    s.cells.set(CellRef::new(1, 7), Cell::value(Value::Number(1.0)));
    s.cells.set(CellRef::new(3, 7), Cell::value(Value::Number(2.0)));
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn n(v: f64) -> Value {
    Value::Number(v)
}

#[test]
fn trimrange_and_tocol_blanks_match_excel() {
    let rows: &[(&str, Value)] = &[
        ("=COUNT(TRIMRANGE(H1:H5))", n(2.0)),
        ("=COUNTA(TRIMRANGE(H1:H5))", n(2.0)),
        ("=COUNTA(TRIMRANGE(H1:H5,2))", n(2.0)),
        ("=COUNTA(TRIMRANGE(H1:H5,1))", n(2.0)),
        ("=COUNTBLANK(TRIMRANGE(H1:H5))", n(1.0)),
        ("=TEXTJOIN(\",\",FALSE,TRIMRANGE(H1:H5))", Value::text("1,,2")),
        ("=SUM(--ISBLANK(TRIMRANGE(H1:H5)))", n(1.0)),
        ("=SUM(--(TRIMRANGE(H1:H5)=\"\"))", n(1.0)),
        ("=AVERAGE(TRIMRANGE(H1:H5))", n(1.5)),
        ("=MIN(TRIMRANGE(H1:H5))", n(1.0)),
        ("=COUNT(TOCOL(H1:H5))", n(2.0)),
        // Already right: must stay right.
        ("=ROWS(TRIMRANGE(H1:H5))", n(3.0)),
        ("=SUM(TRIMRANGE(H1:H5))", n(3.0)),
        ("=ISBLANK(INDEX(TRIMRANGE(H1:H5),2))", Value::Bool(true)),
        ("=ISREF(TRIMRANGE(H1:H5))", Value::Bool(true)),
        ("=CELL(\"address\",TRIMRANGE(H1:H5))", Value::text("$H$2")),
        ("=SUM(--(TRIMRANGE(H1:H5)=0))", n(1.0)),
        ("=COUNTA(TOCOL(H1:H5))", n(5.0)),
        ("=COUNT(TAKE(H1:H5,3))", n(1.0)),
        ("=COUNTA(TAKE(H1:H5,3))", n(1.0)),
        ("=COUNTBLANK(DROP(H1:H5,1))", n(2.0)),
        ("=TEXTJOIN(\",\",FALSE,CHOOSEROWS(H1:H5,1,2,3))", Value::text(",1,")),
    ];
    let mut wrong = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if &got != want {
            wrong.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
