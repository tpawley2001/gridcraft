//! Approximate MATCH (1 / -1) and LOOKUP over unsorted array constants that mix numbers, text and logicals, as
//! measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook. When the binary search's
//! midpoint holds a different type than the needle, Excel steps forward to the next entry of the needle's type.
//! Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[allow(dead_code)]
enum Want {
    Num(f64),
    Text(&'static str),
    Bool(bool),
    Err(CellError),
}

#[test]
fn approximate_match_and_lookup_over_mixed_types_match_excel() {
    use Want::*;
    let rows: &[(&str, Want)] = &[
        ("=MATCH(\"b\",{10,\"apple\",30,\"Banana\",TRUE,10,50,\"a*c\",\"abc\",70},1)", Num(9.0)),
        ("=MATCH(\"ab\",{10,\"apple\",30,\"Banana\",TRUE,10,50,\"a*c\",\"abc\",70},1)", Num(8.0)),
        ("=MATCH(\"az\",{10,\"apple\",30,\"Banana\",TRUE,10,50,\"a*c\",\"abc\",70},1)", Num(9.0)),
        ("=MATCH(5,{10,\"apple\",30,\"Banana\",TRUE,10,50,\"a*c\",\"abc\",70},1)", Err(CellError::NA)),
        ("=MATCH(60,{10,\"apple\",30,\"Banana\",TRUE,10,50,\"a*c\",\"abc\",70},1)", Num(7.0)),
        ("=MATCH(100,{10,\"apple\",30,\"Banana\",TRUE,10,50,\"a*c\",\"abc\",70},1)", Num(10.0)),
        ("=MATCH(0,{1,2,\"x\",4,5,6,7},1)", Err(CellError::NA)),
        ("=MATCH(1.5,{1,2,\"x\",4,5,6,7},1)", Num(1.0)),
        ("=MATCH(3.5,{1,2,\"x\",4,5,6,7},1)", Num(2.0)),
        ("=MATCH(4.5,{1,2,\"x\",4,5,6,7},1)", Num(4.0)),
        ("=MATCH(6.5,{1,2,\"x\",4,5,6,7},1)", Num(6.0)),
        ("=MATCH(100,{1,2,\"x\",4,5,6,7},1)", Num(7.0)),
        ("=MATCH(0,{1,2,3,\"x\",5,6,7},1)", Err(CellError::NA)),
        ("=MATCH(1.5,{1,2,3,\"x\",5,6,7},1)", Num(1.0)),
        ("=MATCH(3.5,{1,2,3,\"x\",5,6,7},1)", Num(3.0)),
        ("=MATCH(4.5,{1,2,3,\"x\",5,6,7},1)", Num(3.0)),
        ("=MATCH(6.5,{1,2,3,\"x\",5,6,7},1)", Num(6.0)),
        ("=MATCH(100,{1,2,3,\"x\",5,6,7},1)", Num(7.0)),
        ("=MATCH(0,{1,\"x\",\"y\",\"z\",5,6,7},1)", Err(CellError::NA)),
        ("=MATCH(1.5,{1,\"x\",\"y\",\"z\",5,6,7},1)", Num(1.0)),
        ("=MATCH(3.5,{1,\"x\",\"y\",\"z\",5,6,7},1)", Num(1.0)),
        ("=MATCH(4.5,{1,\"x\",\"y\",\"z\",5,6,7},1)", Num(1.0)),
        ("=MATCH(6.5,{1,\"x\",\"y\",\"z\",5,6,7},1)", Num(6.0)),
        ("=MATCH(100,{1,\"x\",\"y\",\"z\",5,6,7},1)", Num(7.0)),
        ("=MATCH(0,{1,2,3,\"x\",\"y\",\"z\",7},1)", Err(CellError::NA)),
        ("=MATCH(1.5,{1,2,3,\"x\",\"y\",\"z\",7},1)", Num(1.0)),
        ("=MATCH(3.5,{1,2,3,\"x\",\"y\",\"z\",7},1)", Num(3.0)),
        ("=MATCH(4.5,{1,2,3,\"x\",\"y\",\"z\",7},1)", Num(3.0)),
        ("=MATCH(6.5,{1,2,3,\"x\",\"y\",\"z\",7},1)", Num(3.0)),
        ("=MATCH(100,{1,2,3,\"x\",\"y\",\"z\",7},1)", Num(7.0)),
        ("=MATCH(0,{\"x\",2,3,TRUE,5,6,\"y\"},1)", Err(CellError::NA)),
        ("=MATCH(1.5,{\"x\",2,3,TRUE,5,6,\"y\"},1)", Err(CellError::NA)),
        ("=MATCH(3.5,{\"x\",2,3,TRUE,5,6,\"y\"},1)", Num(3.0)),
        ("=MATCH(4.5,{\"x\",2,3,TRUE,5,6,\"y\"},1)", Num(3.0)),
        ("=MATCH(6.5,{\"x\",2,3,TRUE,5,6,\"y\"},1)", Num(6.0)),
        ("=MATCH(100,{\"x\",2,3,TRUE,5,6,\"y\"},1)", Num(6.0)),
        ("=MATCH(0,{5,\"a\",\"b\",\"c\",\"d\",\"e\",\"f\",1},1)", Err(CellError::NA)),
        ("=MATCH(1.5,{5,\"a\",\"b\",\"c\",\"d\",\"e\",\"f\",1},1)", Num(8.0)),
        ("=MATCH(3.5,{5,\"a\",\"b\",\"c\",\"d\",\"e\",\"f\",1},1)", Num(8.0)),
        ("=MATCH(4.5,{5,\"a\",\"b\",\"c\",\"d\",\"e\",\"f\",1},1)", Num(8.0)),
        ("=MATCH(6.5,{5,\"a\",\"b\",\"c\",\"d\",\"e\",\"f\",1},1)", Num(8.0)),
        ("=MATCH(100,{5,\"a\",\"b\",\"c\",\"d\",\"e\",\"f\",1},1)", Num(8.0)),
        ("=MATCH(\"0\",{\"a\",\"b\",3,\"d\",\"e\",\"f\",\"g\"},1)", Err(CellError::NA)),
        ("=MATCH(\"b\",{\"a\",\"b\",3,\"d\",\"e\",\"f\",\"g\"},1)", Num(2.0)),
        ("=MATCH(\"cc\",{\"a\",\"b\",3,\"d\",\"e\",\"f\",\"g\"},1)", Num(2.0)),
        ("=MATCH(\"e\",{\"a\",\"b\",3,\"d\",\"e\",\"f\",\"g\"},1)", Num(5.0)),
        ("=MATCH(\"zz\",{\"a\",\"b\",3,\"d\",\"e\",\"f\",\"g\"},1)", Num(7.0)),
        ("=MATCH(\"0\",{\"a\",\"b\",\"c\",4,\"e\",\"f\",\"g\"},1)", Err(CellError::NA)),
        ("=MATCH(\"b\",{\"a\",\"b\",\"c\",4,\"e\",\"f\",\"g\"},1)", Num(2.0)),
        ("=MATCH(\"cc\",{\"a\",\"b\",\"c\",4,\"e\",\"f\",\"g\"},1)", Num(3.0)),
        ("=MATCH(\"e\",{\"a\",\"b\",\"c\",4,\"e\",\"f\",\"g\"},1)", Num(5.0)),
        ("=MATCH(\"zz\",{\"a\",\"b\",\"c\",4,\"e\",\"f\",\"g\"},1)", Num(7.0)),
        ("=MATCH(\"0\",{\"a\",2,3,4,\"e\",\"f\",\"g\"},1)", Err(CellError::NA)),
        ("=MATCH(\"b\",{\"a\",2,3,4,\"e\",\"f\",\"g\"},1)", Num(1.0)),
        ("=MATCH(\"cc\",{\"a\",2,3,4,\"e\",\"f\",\"g\"},1)", Num(1.0)),
        ("=MATCH(\"e\",{\"a\",2,3,4,\"e\",\"f\",\"g\"},1)", Num(5.0)),
        ("=MATCH(\"zz\",{\"a\",2,3,4,\"e\",\"f\",\"g\"},1)", Num(7.0)),
        ("=MATCH(\"0\",{\"a\",\"b\",\"c\",4,5,6,\"g\"},1)", Err(CellError::NA)),
        ("=MATCH(\"b\",{\"a\",\"b\",\"c\",4,5,6,\"g\"},1)", Num(2.0)),
        ("=MATCH(\"cc\",{\"a\",\"b\",\"c\",4,5,6,\"g\"},1)", Num(3.0)),
        ("=MATCH(\"e\",{\"a\",\"b\",\"c\",4,5,6,\"g\"},1)", Num(3.0)),
        ("=MATCH(\"zz\",{\"a\",\"b\",\"c\",4,5,6,\"g\"},1)", Num(7.0)),
        ("=MATCH(\"0\",{1,\"b\",3,4,5,\"f\",7},1)", Err(CellError::NA)),
        ("=MATCH(\"b\",{1,\"b\",3,4,5,\"f\",7},1)", Num(2.0)),
        ("=MATCH(\"cc\",{1,\"b\",3,4,5,\"f\",7},1)", Num(2.0)),
        ("=MATCH(\"e\",{1,\"b\",3,4,5,\"f\",7},1)", Num(2.0)),
        ("=MATCH(\"zz\",{1,\"b\",3,4,5,\"f\",7},1)", Num(6.0)),
        ("=LOOKUP(1.5,{1,2,\"x\",4,5,6,7})", Num(1.0)),
        ("=LOOKUP(3.5,{1,2,\"x\",4,5,6,7})", Num(2.0)),
        ("=LOOKUP(4.5,{1,2,\"x\",4,5,6,7})", Num(4.0)),
        ("=LOOKUP(1.5,{1,\"x\",\"y\",\"z\",5,6,7})", Num(1.0)),
        ("=LOOKUP(3.5,{1,\"x\",\"y\",\"z\",5,6,7})", Num(1.0)),
        ("=LOOKUP(4.5,{1,\"x\",\"y\",\"z\",5,6,7})", Num(1.0)),
        ("=LOOKUP(1.5,{5,\"a\",\"b\",\"c\",\"d\",\"e\",\"f\",1})", Num(1.0)),
        ("=LOOKUP(3.5,{5,\"a\",\"b\",\"c\",\"d\",\"e\",\"f\",1})", Num(1.0)),
        ("=LOOKUP(4.5,{5,\"a\",\"b\",\"c\",\"d\",\"e\",\"f\",1})", Num(1.0)),
        ("=LOOKUP(\"b\",{\"a\",\"b\",3,\"d\",\"e\",\"f\",\"g\"})", Text("b")),
        ("=LOOKUP(\"cc\",{\"a\",\"b\",3,\"d\",\"e\",\"f\",\"g\"})", Text("b")),
        ("=LOOKUP(\"e\",{\"a\",\"b\",3,\"d\",\"e\",\"f\",\"g\"})", Text("e")),
        ("=LOOKUP(\"b\",{\"a\",2,3,4,\"e\",\"f\",\"g\"})", Text("a")),
        ("=LOOKUP(\"cc\",{\"a\",2,3,4,\"e\",\"f\",\"g\"})", Text("a")),
        ("=LOOKUP(\"e\",{\"a\",2,3,4,\"e\",\"f\",\"g\"})", Text("e")),
        ("=LOOKUP(\"ab\",{10,\"apple\",30,\"Banana\",TRUE,10,50,\"a*c\",\"abc\",70})", Text("a*c")),
        ("=LOOKUP(\"az\",{10,\"apple\",30,\"Banana\",TRUE,10,50,\"a*c\",\"abc\",70})", Text("abc")),
        ("=LOOKUP(5,{10,\"apple\",30,\"Banana\",TRUE,10,50,\"a*c\",\"abc\",70})", Err(CellError::NA)),
        ("=MATCH(2.5,{7,6,\"x\",4,3,2,1},-1)", Num(5.0)),
        ("=MATCH(4.5,{7,6,\"x\",4,3,2,1},-1)", Num(2.0)),
        ("=MATCH(5.5,{7,6,\"x\",4,3,2,1},-1)", Num(2.0)),
        ("=MATCH(8,{7,6,\"x\",4,3,2,1},-1)", Err(CellError::NA)),
        ("=MATCH(0,{7,6,\"x\",4,3,2,1},-1)", Num(7.0)),
        ("=MATCH(2.5,{7,6,5,\"x\",3,2,1},-1)", Num(5.0)),
        ("=MATCH(4.5,{7,6,5,\"x\",3,2,1},-1)", Num(3.0)),
        ("=MATCH(5.5,{7,6,5,\"x\",3,2,1},-1)", Num(2.0)),
        ("=MATCH(8,{7,6,5,\"x\",3,2,1},-1)", Err(CellError::NA)),
        ("=MATCH(0,{7,6,5,\"x\",3,2,1},-1)", Num(7.0)),
        ("=MATCH(\"v\",{\"z\",\"y\",TRUE,\"w\",\"v\",\"u\",\"t\"},-1)", Num(5.0)),
        ("=MATCH(\"x\",{\"z\",\"y\",TRUE,\"w\",\"v\",\"u\",\"t\"},-1)", Num(2.0)),
        ("=MATCH(\"a\",{\"z\",\"y\",TRUE,\"w\",\"v\",\"u\",\"t\"},-1)", Num(7.0)),
        ("=MATCH(\"zz\",{\"z\",\"y\",TRUE,\"w\",\"v\",\"u\",\"t\"},-1)", Err(CellError::NA)),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        let ok = match (want, &got) {
            (Num(n), Value::Number(g)) => n == g,
            (Bool(b), Value::Bool(g)) => b == g,
            (Err(e), Value::Error(g)) => e == g,
            (Text(t), _) => got == Value::text(*t),
            _ => false,
        };
        if !ok {
            bad.push(format!("{f}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
