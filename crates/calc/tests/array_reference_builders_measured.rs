//! XLOOKUP with an array lookup value, IF with an array condition and SUMPRODUCT of an array of references, used
//! where a reference is accepted. Measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe
//! workbook (probe 1205zu). Each row is wrapped as IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f)); "E3" is a scalar
//! #VALUE!, "E7" a scalar #N/A. Fixture: U1:U6 = 3, 1, (blank), 2, "x", 5; V1:V6 = 10..60. Formulas and values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    let u =
        [Some(Value::Number(3.0)), Some(Value::Number(1.0)), None, Some(Value::Number(2.0)), Some(Value::Text("x".into())), Some(Value::Number(5.0))];
    for (r, v) in u.into_iter().enumerate() {
        let row = u32::try_from(r).unwrap();
        if let Some(v) = v {
            sheet.cells.set(CellRef::new(row, 20), Cell::value(v));
        }
        sheet.cells.set(CellRef::new(row, 21), Cell::value(Value::Number(10.0 * f64::from(row + 1))));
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

/// Rows 1-3 of the spec, plus every value use of the same expressions (already right: keep them passing).
#[test]
fn array_reference_builders_in_reference_contexts() {
    check(&[
        ("SUM(XLOOKUP({3;2},U1:U6,U1:U6))", "{3}"),
        ("SUM(IF({TRUE;FALSE},U1:U2,U4:U5))", "{3}"),
        ("MAX(XLOOKUP({3;2},U1:U6,U1:U6))", "{3}"),
        ("MAX(IF({TRUE;FALSE},U1:U2,U4:U5))", "{3}"),
        ("AVERAGE(XLOOKUP({3;2},U1:U6,U1:U6))", "{3}"),
        ("AVERAGE(IF({TRUE;FALSE},U1:U2,U4:U5))", "{3}"),
        ("COUNT(XLOOKUP({3;2},U1:U6,U1:U6))", "{1}"),
        ("COUNT(IF({TRUE;FALSE},U1:U2,U4:U5))", "{1}"),
        ("COUNTA(XLOOKUP({3;2},U1:U6,U1:U6))", "{1}"),
        ("COUNTA(IF({TRUE;FALSE},U1:U2,U4:U5))", "{2}"),
        ("SUMPRODUCT(OFFSET(U1,{0;1},0,2))", "{0}"),
        ("SUMPRODUCT(INDIRECT({\"U1:U2\",\"U4:U6\"}))", "{0}"),
        ("SUMPRODUCT(XLOOKUP({3;2},U1:U6,U1:U6))", "{3}"),
        ("SUMPRODUCT(IF({TRUE;FALSE},U1:U2,U4:U5))", "{3}"),
        ("CONCAT(XLOOKUP({3;2},U1:U6,U1:U6))", "{\"3\"}"),
        ("CONCAT(IF({TRUE;FALSE},U1:U2,U4:U5))", "{\"3x\"}"),
        ("TEXTJOIN(\",\",FALSE,XLOOKUP({3;2},U1:U6,U1:U6))", "{\"3\"}"),
        ("TEXTJOIN(\",\",FALSE,IF({TRUE;FALSE},U1:U2,U4:U5))", "{\"3,x\"}"),
        ("PRODUCT(XLOOKUP({3;2},U1:U6,U1:U6))", "{3}"),
        ("PRODUCT(IF({TRUE;FALSE},U1:U2,U4:U5))", "{3}"),
        ("LARGE(XLOOKUP({3;2},U1:U6,U1:U6),1)", "{3}"),
        ("LARGE(IF({TRUE;FALSE},U1:U2,U4:U5),1)", "{3}"),
        ("ISNUMBER(XLOOKUP({3;2},U1:U6,U1:U6))", "{TRUE;TRUE}"),
        ("ISNUMBER(IF({TRUE;FALSE},U1:U2,U4:U5))", "{TRUE;FALSE}"),
        ("XLOOKUP({3;2},U1:U6,U1:U6)+0", "{3;2}"),
        ("IF({TRUE;FALSE},U1:U2,U4:U5)+0", "{3;#VALUE!}"),
        ("ROWS(XLOOKUP({3;2},U1:U6,U1:U6))", "{1}"),
        ("ROWS(IF({TRUE;FALSE},U1:U2,U4:U5))", "{2}"),
        ("COLUMNS(XLOOKUP({3;2},U1:U6,U1:U6))", "{1}"),
        ("COLUMNS(IF({TRUE;FALSE},U1:U2,U4:U5))", "{1}"),
        ("IFERROR(XLOOKUP({3;2},U1:U6,U1:U6),\"e\")", "{3;2}"),
        ("IFERROR(IF({TRUE;FALSE},U1:U2,U4:U5),\"e\")", "{3;\"x\"}"),
        ("ISREF(XLOOKUP({3;2},U1:U6,U1:U6))", "{TRUE}"),
        ("ISREF(IF({TRUE;FALSE},U1:U2,U4:U5))", "{FALSE}"),
        ("SUMIF(XLOOKUP({3;2},U1:U6,U1:U6),\">1\")", "{3}"),
        ("SUMIF(IF({TRUE;FALSE},U1:U2,U4:U5),\">1\")", "{#VALUE!;#VALUE!}"),
        ("VLOOKUP(2,XLOOKUP({3;2},U1:U6,U1:U6),1,FALSE)", "E7"),
        ("VLOOKUP(2,IF({TRUE;FALSE},U1:U2,U4:U5),1,FALSE)", "E7"),
        ("MATCH(2,XLOOKUP({3;2},U1:U6,U1:U6),0)", "E7"),
        ("MATCH(2,IF({TRUE;FALSE},U1:U2,U4:U5),0)", "E7"),
        ("ISBLANK(XLOOKUP({3;2},U1:U6,U1:U6))", "{FALSE;FALSE}"),
        ("ISBLANK(IF({TRUE;FALSE},U1:U2,U4:U5))", "{FALSE;FALSE}"),
        ("LEN(XLOOKUP({3;2},U1:U6,U1:U6))", "{1;1}"),
        ("LEN(IF({TRUE;FALSE},U1:U2,U4:U5))", "{1;1}"),
        ("TOCOL(XLOOKUP({3;2},U1:U6,U1:U6))", "{3;2}"),
        ("TOCOL(IF({TRUE;FALSE},U1:U2,U4:U5))", "{3;\"x\"}"),
        ("MEDIAN(XLOOKUP({3;2},U1:U6,U1:U6))", "{3}"),
        ("MEDIAN(IF({TRUE;FALSE},U1:U2,U4:U5))", "{3}"),
        ("COUNTIF(XLOOKUP({3;2},U1:U6,U1:U6),\"x\")", "{0}"),
        ("COUNTIF(IF({TRUE;FALSE},U1:U2,U4:U5),\"x\")", "{#VALUE!;#VALUE!}"),
        // Control: IF with a scalar condition still hands its reference on.
        ("SUMIF(IF(TRUE,U1:U3),\">1\")", "{3}"),
    ]);
}
