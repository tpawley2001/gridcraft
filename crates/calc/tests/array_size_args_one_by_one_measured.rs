//! A 1x1 array (constant `{2}` or computed `SEQUENCE(1)*2`) as a size, count or offset argument of
//! array-building and reference functions, against a one-cell reference (N2) control. Measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook (probe 1205zn). Each row
//! is wrapped as IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f)); "E3" #VALUE!.
//! Fixture: N2 = 2, U1:U3 = 1,2,3, V1:V3 = 4,5,6. Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(1, 13), Cell::value(Value::Number(2.0)));
    for r in 0..3u32 {
        sheet.cells.set(CellRef::new(r, 20), Cell::value(Value::Number(f64::from(r + 1))));
        sheet.cells.set(CellRef::new(r, 21), Cell::value(Value::Number(f64::from(r + 4))));
    }
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn one_by_one_array_size_arguments_match_excel() {
    let rows: &[(&str, &str)] = &[
        ("OFFSET(U1,SEQUENCE(1)*2,0)", "E3"),
        ("OFFSET(U1,0,SEQUENCE(1)*2)", "E3"),
        ("OFFSET(U1,0,0,{2})", "E3"),
        ("OFFSET(U1,0,0,SEQUENCE(1)*2)", "E3"),
        ("OFFSET(U1,0,0,1,{2})", "E3"),
        ("OFFSET(U1,0,0,1,SEQUENCE(1)*2)", "E3"),
        ("ROWS(OFFSET(U1,0,0,{2}))", "{1}"),
        ("ROWS(OFFSET(U1,0,0,SEQUENCE(1)*2))", "{1}"),
        ("ISREF(INDEX(U1:U3,{2}))", "{TRUE}"),
        ("ISREF(OFFSET(U1,{2},0))", "{FALSE}"),
        ("ISREF(OFFSET(U1,SEQUENCE(1)*2,0))", "{FALSE}"),
        ("ROW(INDEX(U1:U3,{2}))", "{#VALUE!}"),
        ("ROW(INDEX(U1:U3,SEQUENCE(1)*2))", "{#VALUE!}"),
        ("CELL(\"address\",INDEX(U1:U3,{2}))", "{\"$U$2\"}"),
        ("CELL(\"address\",INDEX(U1:U3,SEQUENCE(1)*2))", "{#VALUE!}"),
        ("INDIRECT(\"U\"&{2})", "E3"),
        ("INDIRECT(\"U\"&SEQUENCE(1)*2)", "E3"),
        ("COLUMNS(OFFSET(U1,0,0,1,{2}))", "{1}"),
        ("COLUMNS(OFFSET(U1,0,0,1,SEQUENCE(1)*2))", "{1}"),
        ("TAKE(U1:U3,{2})", "E3"),
        ("TAKE(U1:U3,SEQUENCE(1)*2)", "E3"),
        ("DROP(U1:U3,{2})", "E3"),
        ("DROP(U1:U3,SEQUENCE(1)*2)", "E3"),
        ("EXPAND(U1,{2})", "{1}"),
        ("EXPAND(U1,SEQUENCE(1)*2)", "{1}"),
        ("SEQUENCE({2})", "{1}"),
        ("SEQUENCE(SEQUENCE(1)*2)", "{1}"),
        ("RANDARRAY({2})*0", "{0}"),
        ("RANDARRAY(SEQUENCE(1)*2)*0", "{0}"),
        ("MUNIT({2})", "{1}"),
        ("MUNIT(SEQUENCE(1)*2)", "{1}"),
        ("OFFSET(U1,N2,0)", "{3}"),
        ("OFFSET(U1,0,0,N2)", "{1;2}"),
        ("ROWS(OFFSET(U1,0,0,N2))", "{2}"),
        ("ISREF(INDEX(U1:U3,N2))", "{TRUE}"),
        ("INDIRECT(\"U\"&N2)", "{2}"),
        ("TAKE(U1:U3,N2)", "{1;2}"),
        ("EXPAND(U1,N2)", "{1;#N/A}"),
        ("SEQUENCE(N2)", "{1;2}"),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
