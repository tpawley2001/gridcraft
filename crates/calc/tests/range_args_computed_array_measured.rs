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

fn eval_zs2(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 20), Cell::value(Value::Text("h".into())));
    for (r, v) in [3.0, 1.0, 2.0].into_iter().enumerate() {
        sheet.cells.set(CellRef::new(u32::try_from(r).unwrap() + 1, 20), Cell::value(Value::Number(v)));
    }
    sheet.cells.set(CellRef::new(0, 22), Cell::value(Value::Text("h".into())));
    sheet.cells.set(CellRef::new(1, 22), Cell::value(Value::Text(">1".into())));
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

/// Probe 1205zs2 (U1:U4 = h,3,1,2): ROW/COLUMN/CELL("contents"/"type")/SUBTOTAL(3) given a computed array, plus
/// the plain-range controls (and unaffected functions that already match: ISBLANK/ISTEXT/N/INDEX/COUNT/AGGREGATE/lookups).
#[test]
fn row_column_cell_subtotal_lift_over_a_computed_array() {
    let rows: &[(&str, &str)] = &[
        ("ROW(IF(SEQUENCE(1),U2))", "{#VALUE!}"),
        ("ROW(IF(SEQUENCE(3),U2:U4))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("ROW(U2:U4)", "{2;3;4}"),
        ("COLUMN(IF(SEQUENCE(1),U2))", "{#VALUE!}"),
        ("COLUMN(IF(SEQUENCE(3),U2:U4))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("COLUMN(U2:U4)", "{21}"),
        ("TRIMRANGE(IF(SEQUENCE(1),U2))", "{3}"),
        ("TRIMRANGE(IF(SEQUENCE(3),U2:U4))", "{3;1;2}"),
        ("TRIMRANGE(U2:U4)", "{3;1;2}"),
        ("ISBLANK(IF(SEQUENCE(1),U2))", "{FALSE}"),
        ("ISBLANK(IF(SEQUENCE(3),U2:U4))", "{FALSE;FALSE;FALSE}"),
        ("ISBLANK(U2:U4)", "{FALSE;FALSE;FALSE}"),
        ("ISTEXT(IF(SEQUENCE(1),U2))", "{FALSE}"),
        ("ISTEXT(IF(SEQUENCE(3),U2:U4))", "{FALSE;FALSE;FALSE}"),
        ("ISTEXT(U2:U4)", "{FALSE;FALSE;FALSE}"),
        ("CELL(\"contents\",IF(SEQUENCE(1),U2))", "{#VALUE!}"),
        ("CELL(\"contents\",IF(SEQUENCE(3),U2:U4))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("CELL(\"contents\",U2:U4)", "{3}"),
        ("CELL(\"type\",IF(SEQUENCE(1),U2))", "{#VALUE!}"),
        ("CELL(\"type\",IF(SEQUENCE(3),U2:U4))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("CELL(\"type\",U2:U4)", "{\"v\"}"),
        ("N(IF(SEQUENCE(1),U2))", "{3}"),
        ("N(IF(SEQUENCE(3),U2:U4))", "{3;1;2}"),
        ("N(U2:U4)", "{3}"),
        ("INDEX(IF(SEQUENCE(1),U2),1)", "{3}"),
        ("INDEX(IF(SEQUENCE(3),U2:U4),1)", "{3}"),
        ("INDEX(U2:U4,1)", "{3}"),
        ("COUNT(IF(SEQUENCE(1),U2))", "{1}"),
        ("COUNT(IF(SEQUENCE(3),U2:U4))", "{3}"),
        ("COUNT(U2:U4)", "{3}"),
        ("SUBTOTAL(3,IF(SEQUENCE(1),U2))", "{#VALUE!}"),
        ("SUBTOTAL(3,IF(SEQUENCE(3),U2:U4))", "{#VALUE!;#VALUE!;#VALUE!}"),
        ("SUBTOTAL(3,U2:U4)", "{3}"),
        ("AGGREGATE(14,6,IF(SEQUENCE(1),U2),1)", "{3}"),
        ("AGGREGATE(14,6,IF(SEQUENCE(3),U2:U4),1)", "{3}"),
        ("AGGREGATE(14,6,U2:U4,1)", "{3}"),
        ("XLOOKUP(3,IF(SEQUENCE(1),U2),IF(SEQUENCE(1),U2))", "{3}"),
        ("XLOOKUP(3,IF(SEQUENCE(3),U2:U4),IF(SEQUENCE(3),U2:U4))", "{3}"),
        ("XLOOKUP(3,U2:U4,U2:U4)", "{3}"),
        ("LOOKUP(3,IF(SEQUENCE(1),U2))", "{3}"),
        ("LOOKUP(3,IF(SEQUENCE(3),U2:U4))", "{2}"),
        ("LOOKUP(3,U2:U4)", "{2}"),
        ("MATCH(3,IF(SEQUENCE(1),U2),0)", "{1}"),
        ("MATCH(3,IF(SEQUENCE(3),U2:U4),0)", "{1}"),
        ("MATCH(3,U2:U4,0)", "{1}"),
        ("ISERR(IF(SEQUENCE(1),U2))", "{FALSE}"),
        ("ISERR(IF(SEQUENCE(3),U2:U4))", "{FALSE;FALSE;FALSE}"),
        ("ISERR(U2:U4)", "{FALSE;FALSE;FALSE}"),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval_zs2(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

fn eval_zt(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    // U1:U6 = 3, 1, (blank), 2, "x", 5; V1:V6 = 10, 20, ..., 60.
    let u =
        [Some(Value::Number(3.0)), Some(Value::Number(1.0)), None, Some(Value::Number(2.0)), Some(Value::Text("x".into())), Some(Value::Number(5.0))];
    for (r, v) in u.into_iter().enumerate() {
        if let Some(v) = v {
            sheet.cells.set(CellRef::new(u32::try_from(r).unwrap(), 20), Cell::value(v));
        }
        sheet.cells.set(CellRef::new(u32::try_from(r).unwrap(), 21), Cell::value(Value::Number(10.0 * (r as f64 + 1.0))));
    }
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

/// Probe 1205zt: an ARRAY OF REFERENCES (OFFSET/INDIRECT with an array argument) in a reference parameter is
/// evaluated once per reference (AREAS, CELL, ROW, FORMULATEXT lift too: FORMULATEXT of a constant cell is #N/A).
/// CHOOSE with an array index_num gives VALUES, not references: in a reference-only parameter it is a computed
/// array, so each element is #VALUE! (T of it maps to ""). Plain-function controls (SUM, N, COUNT...) included.
#[test]
fn arrays_of_references_lift_and_choose_with_an_array_index_gives_values() {
    let rows: &[(&str, &str)] = &[
        ("SUMIF(OFFSET(U1,{0;1;2},0),\">1\")", "{3;0;0}"),
        ("SUMIF(OFFSET(U1:U2,{0,2},0),\">1\")", "{3,2}"),
        ("SUMIF(INDIRECT({\"U1\",\"U2:U4\"}),\">1\")", "{3,2}"),
        ("SUMIF(CHOOSE({1;2},U1,U3:U4),\">1\")", "{#VALUE!;#VALUE!}"),
        ("COUNTIF(OFFSET(U1,{0;1;2},0),\">1\")", "{1;0;0}"),
        ("COUNTIF(OFFSET(U1:U2,{0,2},0),\">1\")", "{1,1}"),
        ("COUNTIF(INDIRECT({\"U1\",\"U2:U4\"}),\">1\")", "{1,1}"),
        ("COUNTIF(CHOOSE({1;2},U1,U3:U4),\">1\")", "{#VALUE!;#VALUE!}"),
        ("AVERAGEIF(OFFSET(U1,{0;1;2},0),\">0\")", "{3;1;#DIV/0!}"),
        ("AVERAGEIF(OFFSET(U1:U2,{0,2},0),\">0\")", "{2,2}"),
        ("AVERAGEIF(INDIRECT({\"U1\",\"U2:U4\"}),\">0\")", "{3,1.5}"),
        ("AVERAGEIF(CHOOSE({1;2},U1,U3:U4),\">0\")", "{#VALUE!;#VALUE!}"),
        ("SUMIFS(OFFSET(U1,{0;1;2},0),OFFSET(U1,{0;1;2},0),\">1\")", "{3;0;0}"),
        ("SUMIFS(OFFSET(U1:U2,{0,2},0),OFFSET(U1:U2,{0,2},0),\">1\")", "{3,2}"),
        ("SUMIFS(INDIRECT({\"U1\",\"U2:U4\"}),INDIRECT({\"U1\",\"U2:U4\"}),\">1\")", "{3,2}"),
        ("SUMIFS(CHOOSE({1;2},U1,U3:U4),CHOOSE({1;2},U1,U3:U4),\">1\")", "{#VALUE!;#VALUE!}"),
        ("COUNTIFS(OFFSET(U1,{0;1;2},0),\">0\")", "{1;1;0}"),
        ("COUNTIFS(OFFSET(U1:U2,{0,2},0),\">0\")", "{2,1}"),
        ("COUNTIFS(INDIRECT({\"U1\",\"U2:U4\"}),\">0\")", "{1,2}"),
        ("COUNTIFS(CHOOSE({1;2},U1,U3:U4),\">0\")", "{#VALUE!;#VALUE!}"),
        ("MAXIFS(OFFSET(U1,{0;1;2},0),OFFSET(U1,{0;1;2},0),\">0\")", "{3;1;0}"),
        ("MAXIFS(OFFSET(U1:U2,{0,2},0),OFFSET(U1:U2,{0,2},0),\">0\")", "{3,2}"),
        ("MAXIFS(INDIRECT({\"U1\",\"U2:U4\"}),INDIRECT({\"U1\",\"U2:U4\"}),\">0\")", "{3,2}"),
        ("MAXIFS(CHOOSE({1;2},U1,U3:U4),CHOOSE({1;2},U1,U3:U4),\">0\")", "{#VALUE!;#VALUE!}"),
        ("SUBTOTAL(9,OFFSET(U1,{0;1;2},0))", "{3;1;0}"),
        ("SUBTOTAL(9,OFFSET(U1:U2,{0,2},0))", "{4,2}"),
        ("SUBTOTAL(9,INDIRECT({\"U1\",\"U2:U4\"}))", "{3,3}"),
        ("SUBTOTAL(9,CHOOSE({1;2},U1,U3:U4))", "{#VALUE!;#VALUE!}"),
        ("SUBTOTAL(3,OFFSET(U1,{0;1;2},0))", "{1;1;0}"),
        ("SUBTOTAL(3,OFFSET(U1:U2,{0,2},0))", "{2,1}"),
        ("SUBTOTAL(3,INDIRECT({\"U1\",\"U2:U4\"}))", "{1,2}"),
        ("SUBTOTAL(3,CHOOSE({1;2},U1,U3:U4))", "{#VALUE!;#VALUE!}"),
        ("SUBTOTAL(103,OFFSET(U1,{0;1;2},0))", "{1;1;0}"),
        ("SUBTOTAL(103,OFFSET(U1:U2,{0,2},0))", "{2,1}"),
        ("SUBTOTAL(103,INDIRECT({\"U1\",\"U2:U4\"}))", "{1,2}"),
        ("SUBTOTAL(103,CHOOSE({1;2},U1,U3:U4))", "{#VALUE!;#VALUE!}"),
        ("COUNTBLANK(OFFSET(U1,{0;1;2},0))", "{0;0;1}"),
        ("COUNTBLANK(OFFSET(U1:U2,{0,2},0))", "{0,1}"),
        ("COUNTBLANK(INDIRECT({\"U1\",\"U2:U4\"}))", "{0,1}"),
        ("COUNTBLANK(CHOOSE({1;2},U1,U3:U4))", "{#VALUE!;#VALUE!}"),
        ("SUM(OFFSET(U1,{0;1;2},0))", "{4}"),
        ("SUM(OFFSET(U1:U2,{0,2},0))", "{3}"),
        ("SUM(INDIRECT({\"U1\",\"U2:U4\"}))", "{4}"),
        ("SUM(CHOOSE({1;2},U1,U3:U4))", "{5}"),
        ("N(OFFSET(U1,{0;1;2},0))", "{3;1;0}"),
        ("N(OFFSET(U1:U2,{0,2},0))", "{3,0}"),
        ("N(INDIRECT({\"U1\",\"U2:U4\"}))", "{3,1}"),
        ("N(CHOOSE({1;2},U1,U3:U4))", "{3;2}"),
        ("T(OFFSET(U1,{0;1;2},0))", "{\"\";\"\";\"\"}"),
        ("T(OFFSET(U1:U2,{0,2},0))", "{\"\",\"\"}"),
        ("T(INDIRECT({\"U1\",\"U2:U4\"}))", "{\"\",\"\"}"),
        ("T(CHOOSE({1;2},U1,U3:U4))", "{\"\";\"\"}"),
        ("ROWS(OFFSET(U1,{0;1;2},0))", "{3}"),
        ("ROWS(OFFSET(U1:U2,{0,2},0))", "{1}"),
        ("ROWS(INDIRECT({\"U1\",\"U2:U4\"}))", "{1}"),
        ("ROWS(CHOOSE({1;2},U1,U3:U4))", "{2}"),
        ("AREAS(OFFSET(U1,{0;1;2},0))", "{1;1;1}"),
        ("AREAS(OFFSET(U1:U2,{0,2},0))", "{1,1}"),
        ("AREAS(INDIRECT({\"U1\",\"U2:U4\"}))", "{1,1}"),
        ("AREAS(CHOOSE({1;2},U1,U3:U4))", "{#VALUE!;#VALUE!}"),
        ("ISREF(OFFSET(U1,{0;1;2},0))", "{FALSE}"),
        ("ISREF(OFFSET(U1:U2,{0,2},0))", "{FALSE}"),
        ("ISREF(INDIRECT({\"U1\",\"U2:U4\"}))", "{FALSE}"),
        ("ISREF(CHOOSE({1;2},U1,U3:U4))", "{FALSE}"),
        ("CELL(\"address\",OFFSET(U1,{0;1;2},0))", "{\"$U$1\";\"$U$2\";\"$U$3\"}"),
        ("CELL(\"address\",OFFSET(U1:U2,{0,2},0))", "{\"$U$1\",\"$U$3\"}"),
        ("CELL(\"address\",INDIRECT({\"U1\",\"U2:U4\"}))", "{\"$U$1\",\"$U$2\"}"),
        ("CELL(\"address\",CHOOSE({1;2},U1,U3:U4))", "{#VALUE!;#VALUE!}"),
        ("ROW(OFFSET(U1,{0;1;2},0))", "{1;2;3}"),
        ("ROW(OFFSET(U1:U2,{0,2},0))", "{1,3}"),
        ("ROW(INDIRECT({\"U1\",\"U2:U4\"}))", "{1,2}"),
        ("ROW(CHOOSE({1;2},U1,U3:U4))", "{#VALUE!;#VALUE!}"),
        ("COUNT(OFFSET(U1,{0;1;2},0))", "{0}"),
        ("COUNT(OFFSET(U1:U2,{0,2},0))", "{0}"),
        ("COUNT(INDIRECT({\"U1\",\"U2:U4\"}))", "{0}"),
        ("COUNT(CHOOSE({1;2},U1,U3:U4))", "{2}"),
        ("COUNTA(OFFSET(U1,{0;1;2},0))", "{3}"),
        ("COUNTA(OFFSET(U1:U2,{0,2},0))", "{2}"),
        ("COUNTA(INDIRECT({\"U1\",\"U2:U4\"}))", "{2}"),
        ("COUNTA(CHOOSE({1;2},U1,U3:U4))", "{2}"),
        ("AGGREGATE(9,6,OFFSET(U1,{0;1;2},0))", "E3"),
        ("AGGREGATE(9,6,OFFSET(U1:U2,{0,2},0))", "E3"),
        ("AGGREGATE(9,6,INDIRECT({\"U1\",\"U2:U4\"}))", "E3"),
        ("AGGREGATE(9,6,CHOOSE({1;2},U1,U3:U4))", "E3"),
        ("RANK(2,OFFSET(U1,{0;1;2},0))", "{#N/A;#N/A;#N/A}"),
        ("RANK(2,OFFSET(U1:U2,{0,2},0))", "{#N/A,1}"),
        ("RANK(2,INDIRECT({\"U1\",\"U2:U4\"}))", "{#N/A,1}"),
        ("RANK(2,CHOOSE({1;2},U1,U3:U4))", "{#VALUE!;#VALUE!}"),
        ("SUMIF(OFFSET(U1,{0;1;2},0),\">1\",V1)", "{10;0;0}"),
        ("SUMIF(OFFSET(U1:U2,{0,2},0),\">1\",V1)", "{10,20}"),
        ("SUMIF(INDIRECT({\"U1\",\"U2:U4\"}),\">1\",V1)", "{10,30}"),
        ("SUMIF(CHOOSE({1;2},U1,U3:U4),\">1\",V1)", "{#VALUE!;#VALUE!}"),
        ("ISBLANK(OFFSET(U1,{0;1;2},0))", "{FALSE;FALSE;FALSE}"),
        ("ISBLANK(OFFSET(U1:U2,{0,2},0))", "{FALSE,FALSE}"),
        ("ISBLANK(INDIRECT({\"U1\",\"U2:U4\"}))", "{FALSE,FALSE}"),
        ("ISBLANK(CHOOSE({1;2},U1,U3:U4))", "{FALSE;FALSE}"),
        ("FORMULATEXT(OFFSET(U1,{0;1;2},0))", "{#N/A;#N/A;#N/A}"),
        ("FORMULATEXT(OFFSET(U1:U2,{0,2},0))", "{#N/A,#N/A}"),
        ("FORMULATEXT(INDIRECT({\"U1\",\"U2:U4\"}))", "{#N/A,#N/A}"),
        ("FORMULATEXT(CHOOSE({1;2},U1,U3:U4))", "{#VALUE!;#VALUE!}"),
        ("INDEX(OFFSET(U1,{0;1;2},0),1,1)", "{3}"),
        ("INDEX(OFFSET(U1:U2,{0,2},0),1,1)", "{3;1}"),
        ("INDEX(INDIRECT({\"U1\",\"U2:U4\"}),1,1)", "{3}"),
        ("INDEX(CHOOSE({1;2},U1,U3:U4),1,1)", "{3}"),
        ("OFFSET(OFFSET(U1:U2,{0,2},0),0,1)", "E3"),
        ("OFFSET(INDIRECT({\"U1\",\"U2:U4\"}),0,1)", "E3"),
        ("OFFSET(CHOOSE({1;2},U1,U3:U4),0,1)", "{#VALUE!;#VALUE!}"),
        ("SUMPRODUCT(SUBTOTAL(9,OFFSET(U1,{0;1;2},0)))", "{4}"),
        ("SUMPRODUCT(SUBTOTAL(9,OFFSET(U1:U2,{0,2},0)))", "{6}"),
        ("SUMPRODUCT(SUBTOTAL(9,INDIRECT({\"U1\",\"U2:U4\"})))", "{6}"),
        ("SUMPRODUCT(SUBTOTAL(9,CHOOSE({1;2},U1,U3:U4)))", "E3"),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval_zt(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

/// Probe 1205zv (same fixture as 1205zt): CELL's info_type given an array lifts over it; arrays of references from
/// INDIRECT lift in ROW/COLUMN/CELL; ISFORMULA of a computed array is #VALUE! per element. Controls already match.
#[test]
fn cell_info_type_arrays_and_indirect_reference_arrays_lift() {
    let rows: &[(&str, &str)] = &[
        ("CELL({\"address\",\"row\"},U1)", "{\"$U$1\",1}"),
        ("CELL(IF(SEQUENCE(2),\"type\"),U5)", "{\"l\";\"l\"}"),
        ("CELL({\"contents\"},U4)", "{2}"),
        ("ISFORMULA(IF(SEQUENCE(2),U1))", "{#VALUE!;#VALUE!}"),
        ("ROW(INDIRECT(ADDRESS({1;2},21)))", "{1;2}"),
        ("CELL(\"row\",INDIRECT({\"U1\",\"U2\"}))", "{1,2}"),
        ("COLUMN(INDIRECT({\"U1\",\"U2:V2\"}))", "{21,21}"),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval_zt(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
