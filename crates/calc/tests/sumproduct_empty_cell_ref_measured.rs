//! SUMPRODUCT, SUMX2MY2 and SUMXMY2 given a reference to one empty cell are #VALUE!, while a blank range of
//! several cells, an expression over the empty cell, or a cell holding "" counts as 0, as measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook. Formulas and values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// D6, D7, D8, E6 empty; D9 = 1; E1 = 2; E2 = 3; F1 = ="" ; G1 = "x". The formula goes in B1.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    s.cells.set(CellRef::new(8, 3), Cell::value(Value::Number(1.0)));
    s.cells.set(CellRef::new(0, 4), Cell::value(Value::Number(2.0)));
    s.cells.set(CellRef::new(1, 4), Cell::value(Value::Number(3.0)));
    s.cells.set(CellRef::new(0, 5), Cell::formula(Formula::new("=\"\"")));
    s.cells.set(CellRef::new(0, 6), Cell::value(Value::Text("x".into())));
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn single_empty_cell_references_match_excel() {
    let rows: &[(&str, Value)] = &[
        (r#"=SUMPRODUCT(D6)"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(D6:D7)"#, Value::Number(0.0)),
        (r#"=SUMPRODUCT(D6:E6)"#, Value::Number(0.0)),
        (r#"=SUMPRODUCT(D6:D6)"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(D6,E1)"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(E1,D6)"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(D6,D7)"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(D6:D7,E1:E2)"#, Value::Number(0.0)),
        (r#"=SUMPRODUCT(D8:D9)"#, Value::Number(1.0)),
        (r#"=SUMPRODUCT(D8:D9,E1:E2)"#, Value::Number(3.0)),
        (r#"=SUMPRODUCT(D6*1)"#, Value::Number(0.0)),
        (r#"=SUMPRODUCT(--D6)"#, Value::Number(0.0)),
        (r#"=SUMPRODUCT(+D6)"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT((D6))"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(F1)"#, Value::Number(0.0)),
        (r#"=SUMPRODUCT(G1)"#, Value::Number(0.0)),
        (r#"=SUMPRODUCT(E1)"#, Value::Number(2.0)),
        (r#"=SUMPRODUCT(E1:E2)"#, Value::Number(5.0)),
        (r#"=SUMPRODUCT(INDEX(D6:D7,1))"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(OFFSET(D6,0,0))"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(INDIRECT("D6"))"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(LET(x,D6,x))"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(LET(x,D6:D7,x))"#, Value::Number(0.0)),
        (r#"=SUMPRODUCT(IF(TRUE,D6))"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(N(D6))"#, Value::Number(0.0)),
        (r#"=SUMPRODUCT(--(D6=0))"#, Value::Number(1.0)),
        (r#"=SUMPRODUCT(D6,5)"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT((D6,D7))"#, Value::Error(CellError::Value)),
        (r#"=SUMPRODUCT(CHOOSE(1,D6))"#, Value::Error(CellError::Value)),
        (r#"=ISREF(D6)"#, Value::Bool(true)),
        (r#"=SUM(D6)"#, Value::Number(0.0)),
        (r#"=PRODUCT(D6)"#, Value::Number(0.0)),
        (r#"=MMULT(D6,D6)"#, Value::Error(CellError::Value)),
        (r#"=SUMSQ(D6)"#, Value::Number(0.0)),
        (r#"=SUMX2MY2(D6,D7)"#, Value::Error(CellError::Value)),
        (r#"=SUMXMY2(D6,E1)"#, Value::Error(CellError::Value)),
    ];
    for (f, want) in rows {
        assert_eq!(&eval(f), want, "{f}");
    }
}
