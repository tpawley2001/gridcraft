//! Range (reference) parameters of the criteria functions, SUBTOTAL and COUNTBLANK given a computed
//! array value such as `IF(SEQUENCE(1),U1)` instead of a reference. Measured in Microsoft 365 Excel
//! (en-US, CalculateFull) on a synthetic probe workbook (probe 1205zq). Each row is wrapped as
//! IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f)); "E3" is a scalar #VALUE!.
//! Fixture: U1:U3 = 3,1,2. Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (r, v) in [3.0, 1.0, 2.0].into_iter().enumerate() {
        sheet.cells.set(CellRef::new(u32::try_from(r).unwrap(), 20), Cell::value(Value::Number(v)));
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
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
fn computed_array_in_a_range_parameter_is_value_error() {
    check(&[
        ("SUMIF(IF(SEQUENCE(1),U1),\">1\")", "{#VALUE!}"),
        ("SUMIF(U1:U3,\">1\",IF(SEQUENCE(1),U1))", "{#VALUE!}"),
        ("COUNTIF(IF(SEQUENCE(1),U1),\">1\")", "{#VALUE!}"),
        ("AVERAGEIF(IF(SEQUENCE(1),U1),\">1\")", "{#VALUE!}"),
        ("SUMIFS(IF(SEQUENCE(1),U1),U1,\">1\")", "{#VALUE!}"),
        ("COUNTIFS(IF(SEQUENCE(1),U1),\">1\")", "{#VALUE!}"),
        ("SUBTOTAL(9,IF(SEQUENCE(1),U1))", "{#VALUE!}"),
        ("COUNTBLANK(IF(SEQUENCE(1),U1))", "{#VALUE!}"),
    ]);
}

/// References (also ones built from a constant 1x1 array index) stay references.
#[test]
fn references_in_range_parameters_still_work() {
    check(&[
        ("SUMIF(INDEX(U1:U3,{1}),\">1\")", "{3}"),
        ("SUBTOTAL(9,INDEX(U1:U3,{1}))", "{3}"),
        ("SUMIF(OFFSET(U1,{0},0),\">1\")", "{3}"),
        ("COUNTIF(OFFSET(U1,0,0,{3}),\">1\")", "{2}"),
        ("AGGREGATE(9,0,IF(SEQUENCE(1),U1))", "E3"),
        ("SUMIF(U1:U3,\">1\")", "{5}"),
        ("COUNTIF(U1:U3,\">1\")", "{2}"),
    ]);
}
