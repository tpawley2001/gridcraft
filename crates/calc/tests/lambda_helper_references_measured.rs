//! REDUCE/SCAN, LET and LAMBDA keep references as Excel does (measured in Microsoft 365 Excel,
//! probe 1205zzh). P2:P8 = 10, 20, ..., 70, Q2:Q8 = "a".."g". Each formula is read through
//! `IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f))`, so an error result reads `E<n>` (3 = #VALUE!,
//! 14 = #CALC!) and an array or value its ARRAYTOTEXT strict form.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (i, v) in [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0].into_iter().enumerate() {
        sheet.cells.set(CellRef::new(1 + i as u32, 15), Cell::value(Value::Number(v)));
    }
    for (i, t) in ["a", "b", "c", "d", "e", "f", "g"].into_iter().enumerate() {
        sheet.cells.set(CellRef::new(1 + i as u32, 16), Cell::value(Value::Text(t.into())));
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

/// Rows where Excel's answer differs from ours before the fix.
#[test]
fn lambda_helpers_keep_references_like_excel() {
    check(&[
        ("REDUCE(0,P2:P4,LAMBDA(a,x,a+ROW(x)))", "{9}"),
        ("REDUCE(0,P2:P4,LAMBDA(a,x,a+ISREF(x)))", "{3}"),
        ("SCAN(0,P2:P4,LAMBDA(a,x,a+ROW(x)))", "{2;5;9}"),
        ("SCAN(0,P2:P4,LAMBDA(a,x,ISREF(x)))", "{TRUE;TRUE;TRUE}"),
        ("REDUCE(P2,{1,2},LAMBDA(a,x,OFFSET(a,1,0)))", "{30}"),
        ("ISREF(REDUCE(P2,{1,2},LAMBDA(a,x,OFFSET(a,1,0))))", "{TRUE}"),
        ("REDUCE(P2,{1},LAMBDA(a,x,a:P4))", "{10;20;30}"),
        ("SUM(REDUCE(P2,{1},LAMBDA(a,x,a:P4)))", "{60}"),
        ("SCAN(P2,{1,2},LAMBDA(a,x,OFFSET(a,1,0)))", "{20,#VALUE!}"),
        ("SCAN(0,(P2,P5),LAMBDA(a,x,a+x))", "E3"),
        ("LET(r,OFFSET(P2,{0,1},0),SUM(r))", "{30}"),
        ("LET(r,OFFSET(P2,{0,1},0),ROW(r))", "{2,3}"),
        ("LAMBDA(x,AREAS(x))(OFFSET(P2,{0,1},0))", "{1,1}"),
        ("MAKEARRAY(1,1,LAMBDA(r,c,(P2,P5)))", "E14"),
        // Probe 1205zzi: a LET name bound to a range is still a range for REDUCE.
        ("LET(a,P2:P4,REDUCE(0,a,LAMBDA(s,c,s+ISREF(c))))", "{3}"),
    ]);
}

/// Rows that already agree with Excel and must keep agreeing.
#[test]
fn lambda_helper_rows_that_already_agree_with_excel() {
    check(&[
        ("MAP(P2:P4,LAMBDA(c,ROW(c)))", "{2;3;4}"),
        ("MAP(P2:P4,LAMBDA(c,ISREF(c)))", "{TRUE;TRUE;TRUE}"),
        ("MAP(P2:P4,LAMBDA(c,CELL(\"address\",c)))", "{\"$P$2\";\"$P$3\";\"$P$4\"}"),
        ("MAP(P2:P4,LAMBDA(c,OFFSET(c,1,0)))", "{20;30;40}"),
        ("MAP(SEQUENCE(2),LAMBDA(x,ISREF(x)))", "{FALSE;FALSE}"),
        ("BYROW(SEQUENCE(2,2),LAMBDA(r,ISREF(r)))", "{FALSE;FALSE}"),
        ("MAKEARRAY(2,2,LAMBDA(r,c,INDEX(P2:Q3,r,c)))", "{10,\"a\";20,\"b\"}"),
        ("MAKEARRAY(1,1,LAMBDA(r,c,ISREF(r)))", "{FALSE}"),
        ("MAKEARRAY(2,1,LAMBDA(r,c,OFFSET(P2,r,0)))", "{20;30}"),
        ("ROWS(REDUCE(P2:P3,{1},LAMBDA(a,x,a)))", "{2}"),
        ("LAMBDA(x,ROWS(x))(OFFSET(P2,0,0,{1,2}))", "{1}"),
        ("LET(f,LAMBDA(x,OFFSET(x,1,0)),ROW(f(P2)))", "{3}"),
        ("LET(f,LAMBDA(x,OFFSET(x,1,0)),ISREF(f(P2)))", "{TRUE}"),
        ("ISREF(LAMBDA(x,x)(P2))", "{TRUE}"),
        ("ROW(LAMBDA(x,x)(P5))", "{5}"),
        ("REDUCE(0,(P2,P5),LAMBDA(a,x,a+x))", "E3"),
        ("MAP(P2:P3,LAMBDA(c,SUM(c:P5)))", "{100;90}"),
        ("MAP(P2:P4,LAMBDA(c,COUNTIF(c,\">15\")))", "{0;1;1}"),
        ("MAP(P2:P3,LAMBDA(c,c:P5))", "E14"),
        ("REDUCE(0,P2:P4,LAMBDA(a,x,a+COUNTIF(x,\">15\")))", "{2}"),
        ("SCAN(0,P2:P3,LAMBDA(a,x,a+SUMIF(x,\">0\")))", "{10;30}"),
    ]);
}
