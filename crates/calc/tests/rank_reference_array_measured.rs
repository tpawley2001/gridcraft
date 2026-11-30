//! RANK, RANK.EQ and RANK.AVG whose `ref` is an ARRAY of references (OFFSET with array arguments) rank the
//! number once per reference and return an array shaped like the reference array; PERCENTRANK and LARGE over
//! the same stay #VALUE!. H1:H6 = 3,1,2,5,4,6, each formula in B1 (dynamic-array formula). Expected values
//! measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for (r, v) in [3.0, 1.0, 2.0, 5.0, 4.0, 6.0].into_iter().enumerate() {
        s.cells.set(CellRef::new(r as u32, 7), Cell::value(Value::Number(v)));
    }
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn rank_over_an_array_of_references_matches_excel() {
    let rows: &[(&str, Value)] = &[
        ("=INDEX(RANK(3,OFFSET(H1,{0,2},0,2)),1)", Value::Number(1.0)),
        ("=INDEX(RANK(3,OFFSET(H1,{0,2},0,2)),2)", Value::Error(CellError::NA)),
        ("=ROWS(RANK(3,OFFSET(H1,{0,2},0,2)))", Value::Number(1.0)),
        ("=COLUMNS(RANK(3,OFFSET(H1,{0,2},0,2)))", Value::Number(2.0)),
        ("=INDEX(RANK(5,OFFSET(H1,{0,2},0,3)),2)", Value::Number(1.0)),
        ("=INDEX(RANK.EQ(3,OFFSET(H1,{0;3},0,3)),2)", Value::Error(CellError::NA)),
        ("=INDEX(RANK.AVG(3,OFFSET(H1,{0,2},0,2),1),1)", Value::Number(2.0)),
        ("=SUM(RANK(3,OFFSET(H1,{0,2},0,2)))", Value::Error(CellError::NA)),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if &got != want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn unchanged_neighbours_stay_as_excel() {
    let rows: &[(&str, Value)] = &[
        ("=INDEX(PERCENTRANK(OFFSET(H1,{0,2},0,3),2),2)", Value::Error(CellError::Value)),
        ("=INDEX(LARGE(OFFSET(H1,{0,2},0,3),1),2)", Value::Error(CellError::Value)),
        ("=RANK(3,H1:H6)", Value::Number(4.0)),
        ("=RANK.AVG(3,H1:H2,1)", Value::Number(2.0)),
    ];
    for (f, want) in rows {
        assert_eq!(&eval(f), want, "{f}");
    }
}
