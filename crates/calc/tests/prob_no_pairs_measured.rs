//! PROB when no (number, number) pair is left, and with a one-cell empty x reference. Measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook (probe 1205zz). Each row is
//! wrapped as IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f)): "E2" #DIV/0!, "E3" #VALUE!, "E6" #NUM!,
//! "E7" #N/A. N1 =1/0, N2 "a", N3 TRUE, N4 2, Z1 blank, P2:P8 10..70 (probe 1205zzc). Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 13), Cell::formula(Formula::new("=1/0")));
    sheet.cells.set(CellRef::new(1, 13), Cell::value(Value::Text("a".into())));
    sheet.cells.set(CellRef::new(2, 13), Cell::value(Value::Bool(true)));
    sheet.cells.set(CellRef::new(3, 13), Cell::value(Value::Number(2.0)));
    for (i, v) in [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0].into_iter().enumerate() {
        sheet.cells.set(CellRef::new(1 + i as u32, 15), Cell::value(Value::Number(v)));
    }
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn check(rows: &[(&str, &str)]) {
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: got {got:?}, Excel {want}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
fn prob_with_no_numeric_pair_left_is_div0_like_excel() {
    check(&[
        ("PROB(\"2\",1,2)", "E2"),
        ("PROB(\"a\",1,2)", "E2"),
        ("PROB(TRUE,1,1)", "E2"),
        ("PROB(\"\",1,2)", "E2"),
        ("PROB(1,\"1\",1)", "E2"),
        ("PROB(1,TRUE,1)", "E2"),
        ("PROB({\"a\"},{1},2)", "E2"),
        ("PROB(N2,1,2)", "E2"),
        ("PROB(N3,1,1)", "E2"),
        ("PROB({\"a\",\"b\"},{0.5,0.5},1)", "E2"),
    ]);
}

#[test]
fn prob_with_a_one_cell_empty_x_reference_is_value_like_excel() {
    check(&[("PROB(Z1,1,2)", "E3")]);
}

#[test]
fn prob_with_a_union_as_x_is_value_like_excel() {
    check(&[("PROB((P2:P3,P7:P8),{0.25;0.25;0.25;0.25},10,60)", "E3")]);
}

#[test]
fn prob_rows_that_already_match_excel_keep_matching() {
    check(&[
        ("PROB(1,1,1)", "{1}"),
        ("PROB({\"a\",1},{0.5,0.5},1)", "E6"),
        ("PROB({\"a\",1},{0,1},1)", "{1}"),
        ("PROB({\"a\",1},{1,0},1)", "E6"),
        ("PROB({TRUE,1},{0,1},1)", "{1}"),
        ("PROB({1,2},{\"a\",1},2)", "{1}"),
        ("PROB({1,2},{TRUE,1},2)", "{1}"),
        ("PROB({1,2},{0.5,0.5},\"a\")", "E3"),
        ("PROB({1,2},{0.5,0.5},1,\"a\")", "E3"),
        ("PROB(N4,1,2)", "{1}"),
        ("PROB(N4:N5,{1;0},2)", "{1}"),
        ("PROB(N2:N4,{0.5;0.5;0},2)", "E6"),
        ("PROB({1,2},N2,2)", "E7"),
        ("PROB({1,2},{0.5,0.5},3)", "{0}"),
        ("PROB({1,2},{0.5,0.5},0,0.5)", "{0}"),
        ("PROB({1,2},{0.5,0.5},2,1)", "{0}"),
        ("PROB({1},{0},1)", "E6"),
        ("PROB({1,2},{0.6,0.6},1)", "E6"),
        ("PROB({1,2,3},{0.5,0.5},1)", "E7"),
    ]);
}
