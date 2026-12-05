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

/// Probe 1205zr: every reference-only parameter given a computed array (1x1 or 3x1) lifts over it,
/// one #VALUE! per element; the plain range U1:U3 is the control. FORMULATEXT/ISFORMULA lift over a
/// multi-cell range (one result per cell); PHONETIC of a multi-cell range is a scalar #N/A.
#[test]
fn reference_parameters_lift_over_a_computed_array() {
    check(&[
        ("MAXIFS(IF(SEQUENCE(1),U1),U1:U3,\">1\")", "{#VALUE!}"),
        ("MAXIFS(IF(SEQUENCE(3),U1:U3),U1:U3,\">1\")", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("MAXIFS(U1:U3,U1:U3,\">1\")", "{3}"),
        ("MINIFS(IF(SEQUENCE(1),U1),U1:U3,\">1\")", "{#VALUE!}"),
        ("MINIFS(IF(SEQUENCE(3),U1:U3),U1:U3,\">1\")", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("MINIFS(U1:U3,U1:U3,\">1\")", "{2}"),
        ("AVERAGEIFS(IF(SEQUENCE(1),U1),U1:U3,\">1\")", "{#VALUE!}"),
        ("AVERAGEIFS(IF(SEQUENCE(3),U1:U3),U1:U3,\">1\")", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("AVERAGEIFS(U1:U3,U1:U3,\">1\")", "{2.5}"),
        ("MAXIFS(U1:U3,IF(SEQUENCE(1),U1),\">1\")", "{#VALUE!}"),
        ("MAXIFS(U1:U3,IF(SEQUENCE(3),U1:U3),\">1\")", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("MAXIFS(U1:U3,U1:U3,\">1\")", "{3}"),
        ("AVERAGEIFS(U1:U3,IF(SEQUENCE(1),U1),\">1\")", "{#VALUE!}"),
        ("AVERAGEIFS(U1:U3,IF(SEQUENCE(3),U1:U3),\">1\")", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("AVERAGEIFS(U1:U3,U1:U3,\">1\")", "{2.5}"),
        ("SUMIFS(U1:U3,IF(SEQUENCE(1),U1),\">1\")", "{#VALUE!}"),
        ("SUMIFS(U1:U3,IF(SEQUENCE(3),U1:U3),\">1\")", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("SUMIFS(U1:U3,U1:U3,\">1\")", "{5}"),
        ("SUMIF(IF(SEQUENCE(1),U1),\">1\")", "{#VALUE!}"),
        ("SUMIF(IF(SEQUENCE(3),U1:U3),\">1\")", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("SUMIF(U1:U3,\">1\")", "{5}"),
        ("COUNTIF(IF(SEQUENCE(1),U1),\">1\")", "{#VALUE!}"),
        ("COUNTIF(IF(SEQUENCE(3),U1:U3),\">1\")", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("COUNTIF(U1:U3,\">1\")", "{2}"),
        ("SUBTOTAL(109,IF(SEQUENCE(1),U1))", "{#VALUE!}"),
        ("SUBTOTAL(109,IF(SEQUENCE(3),U1:U3))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("SUBTOTAL(109,U1:U3)", "{6}"),
        ("COUNTBLANK(IF(SEQUENCE(1),U1))", "{#VALUE!}"),
        ("COUNTBLANK(IF(SEQUENCE(3),U1:U3))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("COUNTBLANK(U1:U3)", "{0}"),
        ("RANK(1,IF(SEQUENCE(1),U1))", "{#VALUE!}"),
        ("RANK(1,IF(SEQUENCE(3),U1:U3))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("RANK(1,U1:U3)", "{3}"),
        ("RANK.EQ(1,IF(SEQUENCE(1),U1))", "{#VALUE!}"),
        ("RANK.EQ(1,IF(SEQUENCE(3),U1:U3))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("RANK.EQ(1,U1:U3)", "{3}"),
        ("RANK.AVG(1,IF(SEQUENCE(1),U1))", "{#VALUE!}"),
        ("RANK.AVG(1,IF(SEQUENCE(3),U1:U3))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("RANK.AVG(1,U1:U3)", "{3}"),
        ("OFFSET(IF(SEQUENCE(1),U1),0,0)", "{#VALUE!}"),
        ("OFFSET(IF(SEQUENCE(3),U1:U3),0,0)", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("OFFSET(U1:U3,0,0)", "{3;1;2}"),
        ("CELL(\"row\",IF(SEQUENCE(1),U1))", "{#VALUE!}"),
        ("CELL(\"row\",IF(SEQUENCE(3),U1:U3))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("CELL(\"row\",U1:U3)", "{1}"),
        ("ISREF(IF(SEQUENCE(1),U1))", "{FALSE}"),
        ("ISREF(IF(SEQUENCE(3),U1:U3))", "{FALSE}"),
        ("ISREF(U1:U3)", "{TRUE}"),
        ("FORMULATEXT(IF(SEQUENCE(1),U1))", "{#VALUE!}"),
        ("FORMULATEXT(IF(SEQUENCE(3),U1:U3))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("FORMULATEXT(U1:U3)", "{#N/A;#N/A;#N/A}"),
        ("ISFORMULA(IF(SEQUENCE(1),U1))", "{#VALUE!}"),
        ("ISFORMULA(IF(SEQUENCE(3),U1:U3))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("ISFORMULA(U1:U3)", "{FALSE;FALSE;FALSE}"),
        ("SHEETS(IF(SEQUENCE(1),U1))", "E7"),
        ("SHEETS(IF(SEQUENCE(3),U1:U3))", "E7"),
        ("SHEETS(U1:U3)", "{1}"),
        ("AREAS(IF(SEQUENCE(1),U1))", "{#VALUE!}"),
        ("AREAS(IF(SEQUENCE(3),U1:U3))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("AREAS(U1:U3)", "{1}"),
        ("PHONETIC(IF(SEQUENCE(1),U1))", "{#VALUE!}"),
        ("PHONETIC(IF(SEQUENCE(3),U1:U3))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("PHONETIC(U1:U3)", "E7"),
        ("ROWS(IF(SEQUENCE(1),U1))", "{1}"),
        ("ROWS(IF(SEQUENCE(3),U1:U3))", "{3}"),
        ("ROWS(U1:U3)", "{3}"),
    ]);
}
