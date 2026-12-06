//! MAP with a plain scalar as a later array argument, and BYROW/BYCOL whose function returns a
//! computed array of more than one element, as Excel does (measured in Microsoft 365 Excel, probe
//! 1205zzm). P2:P8 = 10, 20, ..., 70, Q2:Q8 = "a".."g". Each formula is read through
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
    let at = CellRef::new(39, 0);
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
fn map_scalar_arrays_and_byrow_array_results_like_excel() {
    check(&[
        (r#"MAP(P2:P3,5,LAMBDA(a,b,a+b))"#, r#"E3"#),
        (r#"MAP(P2:P3,"x",LAMBDA(a,b,a&b))"#, r#"E3"#),
        (r#"MAP(P2:P3,TRUE,LAMBDA(a,b,a))"#, r#"E3"#),
        (r#"MAP(P2:P3,1/0,LAMBDA(a,b,a))"#, r#"E3"#),
        (r#"MAP(P2:P3,SUM(P2:P3),LAMBDA(a,b,a+b))"#, r#"E3"#),
        (r#"BYROW({1,2;3,4},LAMBDA(r,SUM(r)*{1,1}))"#, r#"E14"#),
        (r#"BYROW({1,2;3,4},LAMBDA(r,SUM(r)*{1;1}))"#, r#"E14"#),
        (r#"BYCOL({1,2;3,4},LAMBDA(c,SUM(c)*{1;1}))"#, r#"E14"#),
        (r#"BYCOL({1,2;3,4},LAMBDA(c,c*1))"#, r#"E14"#),
        (r#"BYROW({1;2},LAMBDA(r,r*{1,1}))"#, r#"E14"#),
    ]);
}

/// Rows that already agree with Excel: keep them.
#[test]
fn helper_shapes_that_already_agree() {
    check(&[
        (r#"MAP(5,LAMBDA(a,a+1))"#, r#"{6}"#),
        (r#"MAP(5,P2:P3,LAMBDA(a,b,a+b))"#, r#"{15;#N/A}"#),
        (r#"MAP(P2:P3,{5},LAMBDA(a,b,a+b))"#, r#"{15;#N/A}"#),
        (r#"MAP({5},LAMBDA(a,a+1))"#, r#"{6}"#),
        (r#"MAP(P2:P3,P5,LAMBDA(a,b,a+b))"#, r#"{50;#N/A}"#),
        (r#"MAP(P5,LAMBDA(a,a+1))"#, r#"{41}"#),
        (r#"MAP(P2:P3,P2:Q2,LAMBDA(a,b,a+b))"#, r#"{20,#N/A;#N/A,#N/A}"#),
        (r#"MAP(P2:P3,{1,2},LAMBDA(a,b,a+b))"#, r#"{11,#N/A;#N/A,#N/A}"#),
        (r#"MAP(P2:P3,SEQUENCE(1),LAMBDA(a,b,a+b))"#, r#"{11;#N/A}"#),
        (r#"MAP(P2:Q3,LAMBDA(a,{1,2}))"#, r#"E14"#),
        (r#"MAP(P2,LAMBDA(a,{1,2}))"#, r#"E14"#),
        (r#"BYROW({1,2;3,4},LAMBDA(r,{1,2}))"#, r#"E14"#),
        (r#"BYROW({1,2;3,4},LAMBDA(r,{7}))"#, r#"{7;7}"#),
        (r#"BYROW({1,2;3,4},LAMBDA(r,INDEX(r,1,2)))"#, r#"{2;4}"#),
        (r#"BYROW({1,2;3,4},LAMBDA(r,IF(SUM(r)>5,r,0)))"#, r#"E14"#),
        (r#"BYROW(P2:Q3,LAMBDA(r,r))"#, r#"E14"#),
        (r#"BYROW(P2:P3,LAMBDA(r,r))"#, r#"{10;20}"#),
        (r#"BYCOL(P2:P3,LAMBDA(c,c))"#, r#"E14"#),
        (r#"BYROW({1,2;3,4},LAMBDA(r,TAKE(r,,1)))"#, r#"{1;3}"#),
        (r#"BYROW(P2:Q3,LAMBDA(r,P5:Q5))"#, r#"E14"#),
        (r#"SCAN(0,{1,2},LAMBDA(a,x,a+x*{1,1}))"#, r#"E14"#),
        (r#"REDUCE(0,{1,2},LAMBDA(a,x,a+x*{1,1}))"#, r#"{3,3}"#),
        (r#"MAKEARRAY(2,1,LAMBDA(r,c,r*{1,1}))"#, r#"E14"#),
    ]);
}
