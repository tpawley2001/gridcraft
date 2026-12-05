//! MAP/REDUCE/SCAN/BYROW/BYCOL/MAKEARRAY/LAMBDA edges as measured in Microsoft 365 Excel (en-US,
//! CalculateFull) on a synthetic probe workbook (probe 1205o). Each row is the probe's wrapper
//! IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f)) and Excel's text result. H1:H6 hold
//! 1, (empty), "x", 4, =NA(), TRUE. Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 7), Cell::value(Value::Number(1.0)));
    sheet.cells.set(CellRef::new(2, 7), Cell::value(Value::Text("x".into())));
    sheet.cells.set(CellRef::new(3, 7), Cell::value(Value::Number(4.0)));
    sheet.cells.set(CellRef::new(4, 7), Cell::formula(Formula::new("=NA()")));
    sheet.cells.set(CellRef::new(5, 7), Cell::value(Value::Bool(true)));
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn lambda_family_edges_match_excel() {
    let rows: &[(&str, &str)] = &[
        (
            "=IFERROR(ARRAYTOTEXT(SCAN(0,$H$1:$H$6,LAMBDA(a,b,a+b)),1)&\"\",\"E\"&ERROR.TYPE(SCAN(0,$H$1:$H$6,LAMBDA(a,b,a+b))))",
            "{1;1;#VALUE!;#VALUE!;#VALUE!;#VALUE!}",
        ),
        (
            "=IFERROR(ARRAYTOTEXT(SCAN(0,$H$1:$H$6,LAMBDA(a,b,IFERROR(a+b,a))),1)&\"\",\"E\"&ERROR.TYPE(SCAN(0,$H$1:$H$6,LAMBDA(a,b,IFERROR(a+b,a)))))",
            "{1;1;1;5;5;6}",
        ),
        (
            "=IFERROR(ARRAYTOTEXT(SCAN(\"\",$H$1:$H$6,LAMBDA(a,b,a&b)),1)&\"\",\"E\"&ERROR.TYPE(SCAN(\"\",$H$1:$H$6,LAMBDA(a,b,a&b))))",
            "{\"1\";\"1\";\"1x\";\"1x4\";#N/A;#N/A}",
        ),
        ("=IFERROR(ARRAYTOTEXT(REDUCE(0,$H$1:$H$6,LAMBDA(a,b,a+N(b))),1)&\"\",\"E\"&ERROR.TYPE(REDUCE(0,$H$1:$H$6,LAMBDA(a,b,a+N(b)))))", "E7"),
        ("=IFERROR(ARRAYTOTEXT(REDUCE(,$H$1:$H$6,LAMBDA(a,b,a)),1)&\"\",\"E\"&ERROR.TYPE(REDUCE(,$H$1:$H$6,LAMBDA(a,b,a))))", "{1}"),
        ("=IFERROR(ARRAYTOTEXT(REDUCE(0,$H$1:$H$6,LAMBDA(a,b,b)),1)&\"\",\"E\"&ERROR.TYPE(REDUCE(0,$H$1:$H$6,LAMBDA(a,b,b))))", "{TRUE}"),
        ("=IFERROR(ARRAYTOTEXT(REDUCE(0,{1,2},LAMBDA(a,b,{1,2})),1)&\"\",\"E\"&ERROR.TYPE(REDUCE(0,{1,2},LAMBDA(a,b,{1,2}))))", "{1,2}"),
        ("=IFERROR(ARRAYTOTEXT(REDUCE(0,{1,2},LAMBDA(a,b,a+{1,2})),1)&\"\",\"E\"&ERROR.TYPE(REDUCE(0,{1,2},LAMBDA(a,b,a+{1,2}))))", "{2,4}"),
        ("=IFERROR(ARRAYTOTEXT(SCAN(0,{1,2},LAMBDA(a,b,{1,2})),1)&\"\",\"E\"&ERROR.TYPE(SCAN(0,{1,2},LAMBDA(a,b,{1,2}))))", "E14"),
        ("=IFERROR(ARRAYTOTEXT(SCAN(0,{1,2;3,4},LAMBDA(a,b,a+b)),1)&\"\",\"E\"&ERROR.TYPE(SCAN(0,{1,2;3,4},LAMBDA(a,b,a+b))))", "{1,3;6,10}"),
        ("=IFERROR(ARRAYTOTEXT(BYROW($H$1:$H$6,LAMBDA(r,r)),1)&\"\",\"E\"&ERROR.TYPE(BYROW($H$1:$H$6,LAMBDA(r,r))))", "{1;;\"x\";4;#N/A;TRUE}"),
        (
            "=IFERROR(ARRAYTOTEXT(BYROW($H$1:$H$6,LAMBDA(r,ISBLANK(r))),1)&\"\",\"E\"&ERROR.TYPE(BYROW($H$1:$H$6,LAMBDA(r,ISBLANK(r)))))",
            "{FALSE;TRUE;FALSE;FALSE;FALSE;FALSE}",
        ),
        ("=IFERROR(ARRAYTOTEXT(BYROW($H$1:$H$6,LAMBDA(r,ROWS(r))),1)&\"\",\"E\"&ERROR.TYPE(BYROW($H$1:$H$6,LAMBDA(r,ROWS(r)))))", "{1;1;1;1;1;1}"),
        ("=IFERROR(ARRAYTOTEXT(BYROW({1,2;3,4},LAMBDA(r,r)),1)&\"\",\"E\"&ERROR.TYPE(BYROW({1,2;3,4},LAMBDA(r,r))))", "E14"),
        ("=IFERROR(ARRAYTOTEXT(BYCOL({1,2;3,4},LAMBDA(c,SUM(c))),1)&\"\",\"E\"&ERROR.TYPE(BYCOL({1,2;3,4},LAMBDA(c,SUM(c)))))", "{4,6}"),
        ("=IFERROR(ARRAYTOTEXT(BYCOL({1,2;3,4},LAMBDA(c,c)),1)&\"\",\"E\"&ERROR.TYPE(BYCOL({1,2;3,4},LAMBDA(c,c))))", "E14"),
        ("=IFERROR(ARRAYTOTEXT(BYROW({1,2;3,4}),1)&\"\",\"E\"&ERROR.TYPE(BYROW({1,2;3,4})))", "E14"),
        ("=IFERROR(ARRAYTOTEXT(MAKEARRAY(2,2,LAMBDA(r,c,r*c)),1)&\"\",\"E\"&ERROR.TYPE(MAKEARRAY(2,2,LAMBDA(r,c,r*c))))", "{1,2;2,4}"),
        ("=IFERROR(ARRAYTOTEXT(MAKEARRAY(0,2,LAMBDA(r,c,1)),1)&\"\",\"E\"&ERROR.TYPE(MAKEARRAY(0,2,LAMBDA(r,c,1))))", "E3"),
        ("=IFERROR(ARRAYTOTEXT(MAKEARRAY(2.9,1.5,LAMBDA(r,c,r)),1)&\"\",\"E\"&ERROR.TYPE(MAKEARRAY(2.9,1.5,LAMBDA(r,c,r))))", "E3"),
        ("=IFERROR(ARRAYTOTEXT(MAKEARRAY(2,2,LAMBDA(r,c,{1,2})),1)&\"\",\"E\"&ERROR.TYPE(MAKEARRAY(2,2,LAMBDA(r,c,{1,2}))))", "E14"),
        ("=IFERROR(ARRAYTOTEXT(MAKEARRAY(1,1,LAMBDA(r,c,NA())),1)&\"\",\"E\"&ERROR.TYPE(MAKEARRAY(1,1,LAMBDA(r,c,NA()))))", "{#N/A}"),
        ("=IFERROR(ARRAYTOTEXT(MAKEARRAY(-1,1,LAMBDA(r,c,1)),1)&\"\",\"E\"&ERROR.TYPE(MAKEARRAY(-1,1,LAMBDA(r,c,1))))", "E3"),
        ("=IFERROR(ARRAYTOTEXT(MAKEARRAY(2,2,LAMBDA(r,r)),1)&\"\",\"E\"&ERROR.TYPE(MAKEARRAY(2,2,LAMBDA(r,r))))", "E3"),
        ("=IFERROR(ARRAYTOTEXT(MAP($H$1:$H$6,LAMBDA(x,x)),1)&\"\",\"E\"&ERROR.TYPE(MAP($H$1:$H$6,LAMBDA(x,x))))", "{1;;\"x\";4;#N/A;TRUE}"),
        (
            "=IFERROR(ARRAYTOTEXT(MAP($H$1:$H$6,LAMBDA(x,ISBLANK(x))),1)&\"\",\"E\"&ERROR.TYPE(MAP($H$1:$H$6,LAMBDA(x,ISBLANK(x)))))",
            "{FALSE;TRUE;FALSE;FALSE;FALSE;FALSE}",
        ),
        (
            "=IFERROR(ARRAYTOTEXT(MAP($H$1:$H$6,LAMBDA(x,ISREF(x))),1)&\"\",\"E\"&ERROR.TYPE(MAP($H$1:$H$6,LAMBDA(x,ISREF(x)))))",
            "{TRUE;TRUE;TRUE;TRUE;TRUE;TRUE}",
        ),
        (
            "=IFERROR(ARRAYTOTEXT(MAP($H$1:$H$6,$H$1:$H$6,LAMBDA(x,y,x&y)),1)&\"\",\"E\"&ERROR.TYPE(MAP($H$1:$H$6,$H$1:$H$6,LAMBDA(x,y,x&y))))",
            "{\"11\";\"\";\"xx\";\"44\";#N/A;\"TRUETRUE\"}",
        ),
        ("=IFERROR(ARRAYTOTEXT(MAP({1,2},{1;2},LAMBDA(x,y,x+y)),1)&\"\",\"E\"&ERROR.TYPE(MAP({1,2},{1;2},LAMBDA(x,y,x+y))))", "{2,#N/A;#N/A,#N/A}"),
        ("=IFERROR(ARRAYTOTEXT(MAP({1,2},{1,2,3},LAMBDA(x,y,x+y)),1)&\"\",\"E\"&ERROR.TYPE(MAP({1,2},{1,2,3},LAMBDA(x,y,x+y))))", "{2,4,#N/A}"),
        ("=IFERROR(ARRAYTOTEXT(MAP({1,2},LAMBDA(x,{1,2})),1)&\"\",\"E\"&ERROR.TYPE(MAP({1,2},LAMBDA(x,{1,2}))))", "E14"),
        ("=IFERROR(ARRAYTOTEXT(MAP(1,LAMBDA(x,x+1)),1)&\"\",\"E\"&ERROR.TYPE(MAP(1,LAMBDA(x,x+1))))", "{2}"),
        ("=IFERROR(ARRAYTOTEXT(LAMBDA(x,x)(1,2),1)&\"\",\"E\"&ERROR.TYPE(LAMBDA(x,x)(1,2)))", "E3"),
        ("=IFERROR(ARRAYTOTEXT(LAMBDA(x,y,x)(1),1)&\"\",\"E\"&ERROR.TYPE(LAMBDA(x,y,x)(1)))", "E3"),
        ("=IFERROR(ARRAYTOTEXT(LAMBDA(x,x)(),1)&\"\",\"E\"&ERROR.TYPE(LAMBDA(x,x)()))", "E3"),
        ("=IFERROR(ARRAYTOTEXT(LAMBDA(x,x)({1,2}),1)&\"\",\"E\"&ERROR.TYPE(LAMBDA(x,x)({1,2})))", "{1,2}"),
        ("=IFERROR(ARRAYTOTEXT(LET(f,LAMBDA(x,x*2),f({1,2})),1)&\"\",\"E\"&ERROR.TYPE(LET(f,LAMBDA(x,x*2),f({1,2}))))", "{2,4}"),
        ("=IFERROR(ARRAYTOTEXT(LET(f,LAMBDA(x,x*2),MAP({1,2},f)),1)&\"\",\"E\"&ERROR.TYPE(LET(f,LAMBDA(x,x*2),MAP({1,2},f))))", "{2,4}"),
        ("=IFERROR(ARRAYTOTEXT(ISOMITTED(1),1)&\"\",\"E\"&ERROR.TYPE(ISOMITTED(1)))", "{FALSE}"),
        ("=IFERROR(ARRAYTOTEXT(SCAN(0,{1,2},LAMBDA(a,b,NA())),1)&\"\",\"E\"&ERROR.TYPE(SCAN(0,{1,2},LAMBDA(a,b,NA()))))", "{#N/A,#N/A}"),
        ("=IFERROR(ARRAYTOTEXT(REDUCE(0,{1,2},LAMBDA(a,b,NA())),1)&\"\",\"E\"&ERROR.TYPE(REDUCE(0,{1,2},LAMBDA(a,b,NA()))))", "E7"),
        ("=IFERROR(ARRAYTOTEXT(SCAN(,{1,2},LAMBDA(a,b,a)),1)&\"\",\"E\"&ERROR.TYPE(SCAN(,{1,2},LAMBDA(a,b,a))))", "{1,1}"),
        ("=IFERROR(ARRAYTOTEXT(REDUCE({1,2},{1,2},LAMBDA(a,b,a+b)),1)&\"\",\"E\"&ERROR.TYPE(REDUCE({1,2},{1,2},LAMBDA(a,b,a+b))))", "{4,5}"),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
