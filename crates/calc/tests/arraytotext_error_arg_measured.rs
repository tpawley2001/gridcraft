//! ARRAYTOTEXT of an error result returns the error (Excel 365, measured)
//! Expected values measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

#[allow(dead_code)]
enum Want {
    Num(f64),
    Text(&'static str),
    Bool(bool),
    Err(&'static str),
}

fn set(wb: &mut Workbook, a1: &str, c: Cell) {
    wb.sheet_mut(0).unwrap().cells.set(CellRef::parse(a1).unwrap(), c);
}

fn book() -> Workbook {
    #[allow(unused_mut)]
    let mut wb = Workbook::new();
    set(&mut wb, "H1", Cell::value(Value::Number(3.0)));
    set(&mut wb, "I1", Cell::value(Value::Number(2.0)));
    set(&mut wb, "J1", Cell::value(Value::Text(r#"b"#.into())));
    set(&mut wb, "L1", Cell::formula(Formula::new(r#"=1+1"#)));
    set(&mut wb, "H2", Cell::value(Value::Number(1.0)));
    set(&mut wb, "I2", Cell::value(Value::Text(r#"t"#.into())));
    set(&mut wb, "J2", Cell::value(Value::Text(r#"A"#.into())));
    set(&mut wb, "L2", Cell::formula(Formula::new(r#"="x"&1"#)));
    set(&mut wb, "H3", Cell::value(Value::Number(4.0)));
    set(&mut wb, "I3", Cell::value(Value::Bool(true)));
    set(&mut wb, "J3", Cell::value(Value::Text(r#"a"#.into())));
    set(&mut wb, "H4", Cell::value(Value::Number(1.0)));
    set(&mut wb, "J4", Cell::value(Value::Text(r#"B"#.into())));
    set(&mut wb, "H5", Cell::value(Value::Number(5.0)));
    set(&mut wb, "I5", Cell::value(Value::Number(7.0)));
    set(&mut wb, "J5", Cell::value(Value::Text(r#"c"#.into())));
    set(&mut wb, "H6", Cell::value(Value::Number(9.0)));
    set(&mut wb, "I6", Cell::value(Value::Text(r#"8"#.into())));
    wb
}

#[test]
fn arraytotext_error_arg_measured() {
    let rows: &[(&str, &str, Want)] = &[
        ("B2", r#"=ARRAYTOTEXT(TEXTSPLIT("a,b,,c",","),1)"#, Want::Text(r#"{"a","b","","c"}"#)),
        ("B4", r#"=ARRAYTOTEXT(TEXTSPLIT("a,b,,c",",",,TRUE),1)"#, Want::Text(r#"{"a","b","c"}"#)),
        ("B6", r#"=ARRAYTOTEXT(TEXTSPLIT("a-b_c",{"-","_"}),1)"#, Want::Text(r#"{"a","b","c"}"#)),
        ("B8", r#"=ARRAYTOTEXT(TEXTSPLIT("aXbxc","x",,,1),1)"#, Want::Text(r#"{"a","b","c"}"#)),
        ("B10", r#"=ARRAYTOTEXT(TEXTSPLIT("aXbxc","x"),1)"#, Want::Text(r#"{"aXb","c"}"#)),
        ("B12", r#"=ARRAYTOTEXT(TEXTSPLIT("a,b;c,d,e",",",";"),1)"#, Want::Text(r#"{"a","b",#N/A;"c","d","e"}"#)),
        ("B14", r#"=ARRAYTOTEXT(TEXTSPLIT("a,b;c",",",";",,,"-"),1)"#, Want::Text(r#"{"a","b";"c","-"}"#)),
        ("B16", r#"=ARRAYTOTEXT(TEXTSPLIT("",","),1)"#, Want::Err(r#"#VALUE!"#)),
        ("B20", r#"=ARRAYTOTEXT(TEXTSPLIT(123.5,"."),1)"#, Want::Text(r#"{"123","5"}"#)),
        ("B22", r#"=ARRAYTOTEXT(TEXTSPLIT(",a,",","),1)"#, Want::Text(r#"{"","a",""}"#)),
        ("B24", r#"=ARRAYTOTEXT(TEXTSPLIT("a;;b",,";",TRUE),1)"#, Want::Text(r#"{"a";"b"}"#)),
        ("B26", r#"=ARRAYTOTEXT(UNIQUE(J1:J5),1)"#, Want::Text(r#"{"b";"A";"c"}"#)),
        ("B28", r#"=ARRAYTOTEXT(UNIQUE(H1:H6,,TRUE),1)"#, Want::Text(r#"{3;4;5;9}"#)),
        ("B30", r#"=ARRAYTOTEXT(UNIQUE(H1:H6,TRUE),1)"#, Want::Text(r#"{3;1;4;1;5;9}"#)),
        ("B32", r#"=ARRAYTOTEXT(UNIQUE({1,1,2},TRUE),1)"#, Want::Text(r#"{1,2}"#)),
        ("B34", r#"=ARRAYTOTEXT(UNIQUE(I1:I6),1)"#, Want::Text(r#"{2;"t";TRUE;;7;"8"}"#)),
        ("B36", r#"=ARRAYTOTEXT(UNIQUE({1,"1",TRUE,1},TRUE),1)"#, Want::Text(r#"{1,"1",TRUE}"#)),
        ("B38", r#"=ARRAYTOTEXT(UNIQUE({"a";"A";"á"}),1)"#, Want::Text(r#"{"a";"á"}"#)),
        ("B40", r#"=ARRAYTOTEXT(UNIQUE(H1:I3),1)"#, Want::Text(r#"{3,2;1,"t";4,TRUE}"#)),
        ("B42", r#"=ARRAYTOTEXT(WRAPCOLS(H1:H6,4),1)"#, Want::Text(r#"{3,5;1,9;4,#N/A;1,#N/A}"#)),
        ("B44", r#"=ARRAYTOTEXT(WRAPCOLS(H1:H6,4,0),1)"#, Want::Text(r#"{3,5;1,9;4,0;1,0}"#)),
        ("B46", r#"=ARRAYTOTEXT(WRAPCOLS(H1:H6,1.9),1)"#, Want::Text(r#"{3,1,4,1,5,9}"#)),
        ("B48", r#"=ARRAYTOTEXT(WRAPCOLS(H1:H6,10),1)"#, Want::Text(r#"{3;1;4;1;5;9}"#)),
        ("B50", r#"=ARRAYTOTEXT(WRAPROWS(H1:H6,4),1)"#, Want::Text(r#"{3,1,4,1;5,9,#N/A,#N/A}"#)),
        ("B52", r#"=ARRAYTOTEXT(WRAPROWS("a",2),1)"#, Want::Text(r#"{"a"}"#)),
        ("B54", r#"=ARRAYTOTEXT(SEQUENCE(2,,1.5,0.5),1)"#, Want::Text(r#"{1.5;2}"#)),
        ("B56", r#"=ARRAYTOTEXT(SEQUENCE(2.9),1)"#, Want::Text(r#"{1;2}"#)),
        ("B58", r#"=ARRAYTOTEXT(SEQUENCE("3"),1)"#, Want::Text(r#"{1;2;3}"#)),
        ("B60", r#"=ARRAYTOTEXT(SEQUENCE(TRUE),1)"#, Want::Text(r#"{1}"#)),
        ("B62", r#"=ARRAYTOTEXT(SEQUENCE(2,2,,),1)"#, Want::Text(r#"{1,2;3,4}"#)),
        ("B64", r#"=ARRAYTOTEXT(SEQUENCE(1,3,5,-2),1)"#, Want::Text(r#"{5,3,1}"#)),
        ("B66", r#"=ARRAYTOTEXT(FILTER(H1:H6,H1:H6>3),1)"#, Want::Text(r#"{4;5;9}"#)),
        ("B68", r#"=ARRAYTOTEXT(FILTER(H1:H6,{1;0;1;0;1;0}),1)"#, Want::Text(r#"{3;4;5}"#)),
        ("B70", r#"=ARRAYTOTEXT(FILTER(H1:I6,{1,0}),1)"#, Want::Text(r#"{3;1;4;1;5;9}"#)),
        ("B72", r#"=ARRAYTOTEXT(FILTER(H1:H6,I1:I6),1)"#, Want::Err(r#"#VALUE!"#)),
        ("B74", r#"=ARRAYTOTEXT(FILTER(H1:H6,H1:H6>3,""),1)"#, Want::Text(r#"{4;5;9}"#)),
        ("B76", r#"=ARRAYTOTEXT(HSTACK(1,{2;3}),1)"#, Want::Text(r#"{1,2;#N/A,3}"#)),
        ("B78", r#"=ARRAYTOTEXT(VSTACK(1,"a",TRUE),1)"#, Want::Text(r#"{1;"a";TRUE}"#)),
        ("B80", r#"=ARRAYTOTEXT(HSTACK(H1:H2,#N/A),1)"#, Want::Err(r#"#N/A"#)),
        ("B82", r#"=ARRAYTOTEXT(VSTACK(H1:H2,J1:J3),1)"#, Want::Text(r#"{3;1;"b";"A";"a"}"#)),
        ("B84", r#"=ARRAYTOTEXT(VSTACK({1,2},3),1)"#, Want::Text(r#"{1,2;3,#N/A}"#)),
        ("B86", r#"=ARRAYTOTEXT(SORT(I1:I6),1)"#, Want::Text(r#"{2;7;"8";"t";TRUE;}"#)),
        ("B88", r#"=ARRAYTOTEXT(SORT({"b";"B";"a";"A"}),1)"#, Want::Text(r#"{"a";"A";"b";"B"}"#)),
        ("B90", r#"=ARRAYTOTEXT(SORT(H1:H6,,-1),1)"#, Want::Text(r#"{9;5;4;3;1;1}"#)),
        ("B92", r#"=ARRAYTOTEXT(SORT(H1:I3,2),1)"#, Want::Text(r#"{3,2;1,"t";4,TRUE}"#)),
        ("B94", r#"=ARRAYTOTEXT(SORT({3,1,2},,,TRUE),1)"#, Want::Text(r#"{1,2,3}"#)),
        ("B96", r#"=ARRAYTOTEXT(SORTBY(J1:J5,J1:J5),1)"#, Want::Text(r#"{"A";"a";"b";"B";"c"}"#)),
        ("B98", r#"=ARRAYTOTEXT(SORTBY(H1:H6,H1:H6,-1),1)"#, Want::Text(r#"{9;5;4;3;1;1}"#)),
        ("B100", r#"=ARRAYTOTEXT(SORTBY(H1:H6,I1:I6),1)"#, Want::Text(r#"{3;5;9;1;4;1}"#)),
        ("B102", r#"=ARRAYTOTEXT(SORTBY(H1:H5,J1:J5,1,H1:H5,-1),1)"#, Want::Text(r#"{4;1;3;1;5}"#)),
        ("B104", r#"=ARRAYTOTEXT(TOCOL(I1:I6,1),1)"#, Want::Text(r#"{2;"t";TRUE;7;"8"}"#)),
        ("B106", r#"=ARRAYTOTEXT(TOCOL(H1:I2,0,TRUE),1)"#, Want::Text(r#"{3;1;2;"t"}"#)),
        ("B108", r#"=ARRAYTOTEXT(TOROW({1,#N/A;3,4},2),1)"#, Want::Text(r#"{1,3,4}"#)),
        ("B110", r#"=ARRAYTOTEXT(TOROW({1,#N/A;3,4},3),1)"#, Want::Text(r#"{1,3,4}"#)),
        ("B112", r#"=ARRAYTOTEXT(TOCOL(H1:I2),1)"#, Want::Text(r#"{3;2;1;"t"}"#)),
        ("B114", r#"=ARRAYTOTEXT(TAKE(H1:H6,-2),1)"#, Want::Text(r#"{5;9}"#)),
        ("B116", r#"=ARRAYTOTEXT(TAKE(H1:H6,10),1)"#, Want::Text(r#"{3;1;4;1;5;9}"#)),
        ("B118", r#"=ARRAYTOTEXT(TAKE(H1:H6,2.9),1)"#, Want::Text(r#"{3;1}"#)),
        ("B120", r#"=ARRAYTOTEXT(DROP(H1:H6,-5),1)"#, Want::Text(r#"{3}"#)),
        ("B122", r#"=ARRAYTOTEXT(TAKE(H1:I2,,-1),1)"#, Want::Text(r#"{2;"t"}"#)),
        ("B124", r#"=ARRAYTOTEXT(DROP(H1:I2,1,1),1)"#, Want::Text(r#"{"t"}"#)),
        ("B126", r#"=ARRAYTOTEXT(EXPAND(1,2,2),1)"#, Want::Text(r#"{1,#N/A;#N/A,#N/A}"#)),
        ("B128", r#"=ARRAYTOTEXT(EXPAND(1,2,2,0),1)"#, Want::Text(r#"{1,0;0,0}"#)),
        ("B130", r#"=ARRAYTOTEXT(EXPAND(1,,3),1)"#, Want::Text(r#"{1,#N/A,#N/A}"#)),
        ("B132", r#"=ARRAYTOTEXT(EXPAND({1,2},1),1)"#, Want::Text(r#"{1,2}"#)),
        ("B134", r#"=ARRAYTOTEXT(EXPAND(1,2.9,1),1)"#, Want::Text(r#"{1;#N/A}"#)),
        ("B136", r#"=ARRAYTOTEXT(CHOOSECOLS(H1:I2,-1),1)"#, Want::Text(r#"{2;"t"}"#)),
        ("B138", r#"=ARRAYTOTEXT(CHOOSEROWS(H1:H6,{1,1,-1}),1)"#, Want::Text(r#"{3;3;9}"#)),
        ("B140", r#"=ARRAYTOTEXT(CHOOSEROWS(H1:H6,1.9),1)"#, Want::Text(r#"{3}"#)),
        ("B142", r#"=ARRAYTOTEXT(CHOOSECOLS(H1:I2,{2;1}),1)"#, Want::Text(r#"{2,3;"t",1}"#)),
        ("B144", r#"=ARRAYTOTEXT(VALUETOTEXT(H1:H2),1)"#, Want::Text(r#"{"3";"1"}"#)),
        ("B146", r#"=ARRAYTOTEXT(VALUETOTEXT({"a",TRUE,#N/A},1),1)"#, Want::Text(r##"{"""a""","TRUE","#N/A"}"##)),
        ("B148", r#"=ARRAYTOTEXT(TEXTBEFORE({"a.b";"c"},"."),1)"#, Want::Text(r#"{"a";#N/A}"#)),
        ("B150", r#"=ARRAYTOTEXT(TEXTAFTER("a.b.c",{".";"b"}),1)"#, Want::Text(r#"{"b.c"}"#)),
        ("B284", r#"=VALUETOTEXT(1.5)"#, Want::Text(r#"1.5"#)),
        ("B285", r#"=VALUETOTEXT("a",1)"#, Want::Text(r#""a""#)),
        ("B286", r#"=VALUETOTEXT(#N/A,1)"#, Want::Text(r#"#N/A"#)),
        ("B287", r#"=VALUETOTEXT(TRUE,1)"#, Want::Text(r#"TRUE"#)),
        ("B288", r#"=VALUETOTEXT("a",2)"#, Want::Err(r#"#VALUE!"#)),
        ("B289", r#"=VALUETOTEXT(0.0000001)"#, Want::Text(r#"0.0000001"#)),
    ];
    let mut wb = book();
    for (cell, f, _) in rows {
        set(&mut wb, cell, Cell::formula(Formula::new(f)));
    }
    Calc::new().recalc_all(&mut wb);
    let mut bad = Vec::new();
    for (cell, f, want) in rows {
        let got = wb.sheet(0).unwrap().value(CellRef::parse(cell).unwrap());
        let ok = match (want, &got) {
            (Want::Num(w), Value::Number(g)) => (w - g).abs() <= 1e-9 * w.abs().max(1e-300) || w == g,
            (Want::Text(w), Value::Text(g)) => &**g == *w,
            (Want::Bool(w), Value::Bool(g)) => w == g,
            (Want::Err(w), Value::Error(e)) => CellError::parse(w) == Some(*e),
            _ => false,
        };
        if !ok {
            bad.push(format!("{cell} {f}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
