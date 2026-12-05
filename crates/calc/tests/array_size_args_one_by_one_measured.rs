//! A 1x1 array (constant `{2}` or computed `SEQUENCE(1)*2`) as a size, count or offset argument of
//! array-building and reference functions, against a one-cell reference (N2) control. Measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook (probes 1205zn/1205zo). Each row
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
        ("AREAS(INDEX(U1:U3,{1}))", "{1}"),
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

/// Probe 1205zo fixture: U1:U5 = 3,1,2,5,4; N2 = 2, N3 = 0, N4 = -1.
fn eval_option(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (r, v) in [(1u32, 2.0), (2, 0.0), (3, -1.0)] {
        sheet.cells.set(CellRef::new(r, 13), Cell::value(Value::Number(v)));
    }
    for (r, v) in [3.0, 1.0, 2.0, 5.0, 4.0].into_iter().enumerate() {
        sheet.cells.set(CellRef::new(u32::try_from(r).unwrap(), 20), Cell::value(Value::Number(v)));
    }
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

/// The same lifting for option arguments of array functions (UNIQUE by_col, WRAPROWS count, TOCOL
/// ignore, SORTBY order): a 1x1 array there keeps only the first element. SORT, CHOOSECOLS,
/// CHOOSEROWS and FILTER are controls that already match (they do not lift). Probe 1205zo.
#[test]
fn one_by_one_array_option_arguments_match_excel() {
    let rows: &[(&str, &str)] = &[
        ("UNIQUE(U1:U5,{0})", "{3}"),
        ("UNIQUE(U1:U5,SEQUENCE(1)*0)", "{3}"),
        ("WRAPROWS(U1:U5,{2})", "{3}"),
        ("WRAPROWS(U1:U5,SEQUENCE(1)*2)", "{3}"),
        ("TOCOL(U1:U5,{0})", "{3}"),
        ("TOCOL(U1:U5,SEQUENCE(1)*0)", "{3}"),
        ("SORTBY(U1:U5,U1:U5,{-1})", "{5}"),
        ("SORTBY(U1:U5,U1:U5,SEQUENCE(1)*-1)", "{5}"),
        ("UNIQUE(U1:U5,N3)", "{3;1;2;5;4}"),
        ("WRAPROWS(U1:U5,N2)", "{3,1;2,5;4,#N/A}"),
        ("TOCOL(U1:U5,N3)", "{3;1;2;5;4}"),
        ("SORTBY(U1:U5,U1:U5,N4)", "{5;4;3;2;1}"),
        ("CHOOSECOLS(U1:U5,{1})", "{3;1;2;5;4}"),
        ("CHOOSEROWS(U1:U5,{2})", "{1}"),
        ("SORT(U1:U5,,{-1})", "{5;4;3;2;1}"),
        ("FILTER(U1:U5,U1:U5>{2})", "{3;5;4}"),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval_option(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

fn eval_zu(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    // U1:U6 = 3, 1, (blank), 2, "x", 5; V1:V6 = 10, 20, ..., 60.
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

/// Probe 1205zu: INDEX with a MULTI-element array row/column (`INDEX(U1:U6,{1;2})`, `INDEX(U1:V6,{1;4},{1,2})`) is an
/// array of VALUES, not references: SUMIF/COUNTIF ranges give one #VALUE! per element. (A 1x1 array index keeps a
/// reference, rows above.) Every value use of the same expressions is already right and must stay so.
#[test]
fn index_with_a_multi_element_array_index_gives_values() {
    let rows: &[(&str, &str)] = &[
        ("SUM(INDEX(U1:U6,{1;2}))", "{4}"),
        ("SUM(INDEX(U1:V6,{1;4},{1,2}))", "{55}"),
        ("MAX(INDEX(U1:U6,{1;2}))", "{3}"),
        ("MAX(INDEX(U1:V6,{1;4},{1,2}))", "{40}"),
        ("AVERAGE(INDEX(U1:U6,{1;2}))", "{2}"),
        ("AVERAGE(INDEX(U1:V6,{1;4},{1,2}))", "{13.75}"),
        ("COUNT(INDEX(U1:U6,{1;2}))", "{2}"),
        ("COUNT(INDEX(U1:V6,{1;4},{1,2}))", "{4}"),
        ("COUNTA(INDEX(U1:U6,{1;2}))", "{2}"),
        ("COUNTA(INDEX(U1:V6,{1;4},{1,2}))", "{4}"),
        ("SUMPRODUCT(INDEX(U1:U6,{1;2}))", "{4}"),
        ("SUMPRODUCT(INDEX(U1:V6,{1;4},{1,2}))", "{55}"),
        ("CONCAT(INDEX(U1:U6,{1;2}))", "{\"31\"}"),
        ("CONCAT(INDEX(U1:V6,{1;4},{1,2}))", "{\"310240\"}"),
        ("TEXTJOIN(\",\",FALSE,INDEX(U1:U6,{1;2}))", "{\"3,1\"}"),
        ("TEXTJOIN(\",\",FALSE,INDEX(U1:V6,{1;4},{1,2}))", "{\"3,10,2,40\"}"),
        ("PRODUCT(INDEX(U1:U6,{1;2}))", "{3}"),
        ("PRODUCT(INDEX(U1:V6,{1;4},{1,2}))", "{2400}"),
        ("LARGE(INDEX(U1:U6,{1;2}),1)", "{3}"),
        ("LARGE(INDEX(U1:V6,{1;4},{1,2}),1)", "{40}"),
        ("ISNUMBER(INDEX(U1:U6,{1;2}))", "{TRUE;TRUE}"),
        ("ISNUMBER(INDEX(U1:V6,{1;4},{1,2}))", "{TRUE,TRUE;TRUE,TRUE}"),
        ("INDEX(U1:U6,{1;2})+0", "{3;1}"),
        ("INDEX(U1:V6,{1;4},{1,2})+0", "{3,10;2,40}"),
        ("ROWS(INDEX(U1:U6,{1;2}))", "{2}"),
        ("ROWS(INDEX(U1:V6,{1;4},{1,2}))", "{2}"),
        ("COLUMNS(INDEX(U1:U6,{1;2}))", "{1}"),
        ("COLUMNS(INDEX(U1:V6,{1;4},{1,2}))", "{2}"),
        ("IFERROR(INDEX(U1:U6,{1;2}),\"e\")", "{3;1}"),
        ("IFERROR(INDEX(U1:V6,{1;4},{1,2}),\"e\")", "{3,10;2,40}"),
        ("ISREF(INDEX(U1:U6,{1;2}))", "{FALSE}"),
        ("ISREF(INDEX(U1:V6,{1;4},{1,2}))", "{FALSE}"),
        ("SUMIF(INDEX(U1:U6,{1;2}),\">1\")", "{#VALUE!;#VALUE!}"),
        ("SUMIF(INDEX(U1:V6,{1;4},{1,2}),\">1\")", "{#VALUE!,#VALUE!;#VALUE!,#VALUE!}"),
        ("VLOOKUP(2,INDEX(U1:U6,{1;2}),1,FALSE)", "E7"),
        ("VLOOKUP(2,INDEX(U1:V6,{1;4},{1,2}),1,FALSE)", "{2}"),
        ("MATCH(2,INDEX(U1:U6,{1;2}),0)", "E7"),
        ("MATCH(2,INDEX(U1:V6,{1;4},{1,2}),0)", "E7"),
        ("ISBLANK(INDEX(U1:U6,{1;2}))", "{FALSE;FALSE}"),
        ("ISBLANK(INDEX(U1:V6,{1;4},{1,2}))", "{FALSE,FALSE;FALSE,FALSE}"),
        ("LEN(INDEX(U1:U6,{1;2}))", "{1;1}"),
        ("LEN(INDEX(U1:V6,{1;4},{1,2}))", "{1,2;1,2}"),
        ("TOCOL(INDEX(U1:U6,{1;2}))", "{3;1}"),
        ("TOCOL(INDEX(U1:V6,{1;4},{1,2}))", "{3;10;2;40}"),
        ("MEDIAN(INDEX(U1:U6,{1;2}))", "{2}"),
        ("MEDIAN(INDEX(U1:V6,{1;4},{1,2}))", "{6.5}"),
        ("COUNTIF(INDEX(U1:U6,{1;2}),\"x\")", "{#VALUE!;#VALUE!}"),
        ("COUNTIF(INDEX(U1:V6,{1;4},{1,2}),\"x\")", "{#VALUE!,#VALUE!;#VALUE!,#VALUE!}"),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval_zu(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
