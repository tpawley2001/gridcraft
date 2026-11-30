//! Number-list functions over an ARRAY of references (OFFSET/INDIRECT with array arguments) take each
//! element's top-left cell; AND/OR/XOR give #N/A; AGGREGATE's array form gives #VALUE!; INDEX with one index
//! into a one-column array is a single value.
//!
//! H1:H5 = 1,2,3,4,5, each formula in B1 (dynamic-array formula). Expected values measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str, legacy: bool) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for r in 0..5u32 {
        s.cells.set(CellRef::new(r, 7), Cell::value(Value::Number(f64::from(r + 1))));
    }
    let at = CellRef::new(0, 1);
    let mut f = Formula::new(formula);
    f.legacy = legacy;
    s.cells.set(at, Cell::formula(f));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn rows() -> Vec<(&'static str, Value)> {
    vec![
        (r#"=MIN(OFFSET(H1,{0,2},0))"#, Value::Number(1.0)),
        (r#"=MIN(OFFSET(H1,{0,2},0,2))"#, Value::Number(1.0)),
        (r#"=MIN(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(1.0)),
        (r#"=AVERAGE(OFFSET(H1,{0,2},0,2))"#, Value::Number(2.0)),
        (r#"=AVERAGE(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(2.5)),
        (r#"=PRODUCT(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(4.0)),
        (r#"=SUMSQ(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(17.0)),
        (r#"=STDEV(OFFSET(H1,{0,2},0))"#, Value::Number(std::f64::consts::SQRT_2)),
        (r#"=STDEV(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(2.1213203435596424)),
        (r#"=STDEV.P(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(1.5)),
        (r#"=VAR.S(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(4.5)),
        (r#"=MAXA(OFFSET(H1,{0,2},0,2))"#, Value::Number(3.0)),
        (r#"=MINA(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(1.0)),
        (r#"=AVERAGEA(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(2.5)),
        (r#"=GEOMEAN(OFFSET(H1,{0,2},0))"#, Value::Number(1.7320508075688774)),
        (r#"=GEOMEAN(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(2.0)),
        (r#"=DEVSQ(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(4.5)),
        (r#"=AVEDEV(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(1.5)),
        (r#"=MAX(OFFSET(H1,{0,2},0,2))"#, Value::Number(3.0)),
        (r#"=MAX(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(4.0)),
        (r#"=SUM(OFFSET(H1,{0,2},0,2))"#, Value::Number(4.0)),
        (r#"=SUM(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(5.0)),
        (r#"=SUMPRODUCT(MIN(OFFSET(H1,{0,2},0,2)))"#, Value::Number(1.0)),
        (r#"=MIN(INDIRECT({"H1","H3"}),0)"#, Value::Number(0.0)),
        (r#"=MIN(OFFSET(H1,{0,1;2,3},0))"#, Value::Number(1.0)),
        (r#"=MAX(OFFSET(H1,{0,2},0,{1,3}))"#, Value::Number(3.0)),
        (r#"=MIN(OFFSET(H1,{0,-1},0))"#, Value::Error(CellError::Ref)),
        (r#"=AND(OFFSET(H1,{0,2},0))"#, Value::Error(CellError::NA)),
        (r#"=OR(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Error(CellError::NA)),
        (r#"=XOR(OFFSET(H1,{0,2},0,2))"#, Value::Error(CellError::NA)),
        (r#"=AGGREGATE(14,6,OFFSET(H1,{0,2},0,2),1)"#, Value::Error(CellError::Value)),
        (r#"=TYPE(INDEX({10;20;30},1))"#, Value::Number(1.0)),
        (r#"=TYPE(INDEX(SEQUENCE(3),2))"#, Value::Number(1.0)),
        (r#"=COUNTA(INDIRECT({"H1:H2","H4:H5"}))"#, Value::Number(2.0)),
        (r#"=COUNT(OFFSET(H1,{0,2},0,2))"#, Value::Number(0.0)),
        (r#"=SUM(INDIRECT({"H1","H3"}),1)"#, Value::Number(5.0)),
        (r#"=SUM(OFFSET(H1,{0,2},0),INDIRECT({"H1","H3"}))"#, Value::Number(8.0)),
        (r#"=MAX(OFFSET(H1,{0;2},0))"#, Value::Number(3.0)),
        (r#"=MAX(INDIRECT({"H1","bad!!"}))"#, Value::Error(CellError::Ref)),
        (r#"=MEDIAN(OFFSET(H1,{0,2},0,2))"#, Value::Error(CellError::Value)),
        (r#"=LARGE(OFFSET(H1,{0,2},0,2),2)"#, Value::Error(CellError::Value)),
        (r#"=TYPE(INDEX({10,20,30},1))"#, Value::Number(1.0)),
    ]
}

#[test]
fn reference_array_aggregates_match_excel() {
    let mut bad = Vec::new();
    for (f, want) in rows() {
        let got = eval(f, false);
        if got != want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows().len(), bad.join("\n"));
}
