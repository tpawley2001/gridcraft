//! CLEAN also removes U+0081/U+008D/U+008F/U+0090/U+009D (but keeps U+007F); DECIMAL is not capped at 2^53;
//! BITLSHIFT by exactly 53 is 0; MUNIT of an array takes one size; BYCOL without a LAMBDA is #CALC!.
//! Expected values measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe workbooks.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// Evaluates `formula` in B1 of a sheet holding A1 = "a\u{7}b\u{1f}c\u{7f}\u{81}d" and numbers in J1:K5.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    s.cells.set(CellRef::new(0, 0), Cell::value(Value::Text("a\u{7}b\u{1f}c\u{7f}\u{81}d".into())));
    let data = [(0, 9, 1.0), (4, 9, 4.0), (5, 9, 2.0), (0, 10, 1.0), (1, 10, 2.0), (3, 10, 4.0)];
    for (row, col, v) in data {
        s.cells.set(CellRef::new(row, col), Cell::value(Value::Number(v)));
    }
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn rows() -> Vec<(&'static str, Value)> {
    let num = Value::Number;
    let err = Value::Error;
    vec![
        // Measured mismatches.
        ("=LEN(CLEAN(CHAR(127)&CHAR(129)&CHAR(141)&CHAR(143)&CHAR(144)&CHAR(157)))", num(1.0)),
        (r#"=LEN(CLEAN(UNICHAR(129)&"a"&UNICHAR(160)))"#, num(2.0)),
        (r#"=CODE(CLEAN(A1))&"|"&LEN(CLEAN(A1))"#, Value::Text("97|5".into())),
        (r#"=DECIMAL("FFFFFFFFFFFFFFF",16)"#, num(1.152921504606847e18)),
        ("=BITLSHIFT(1,53)", num(0.0)),
        ("=ROWS(MUNIT({2,3}))", num(2.0)),
        ("=BYCOL(J1:K5)", err(CellError::Calc)),
        // Already matching: keep.
        (r#"=CLEAN(CHAR(7)&"a"&CHAR(127)&"b")"#, Value::Text("a\u{7f}b".into())),
        ("=LEN(CLEAN(CHAR(13)&CHAR(10)))", num(0.0)),
        (r#"=DECIMAL("FF",16)"#, num(255.0)),
        (r#"=DECIMAL("zz",36)"#, num(1295.0)),
        (r#"=DECIMAL("",2)"#, num(0.0)),
        (r#"=DECIMAL("1.5",10)"#, err(CellError::Num)),
        (r#"=DECIMAL("2",2)"#, err(CellError::Num)),
        (r#"=DECIMAL("11",1)"#, err(CellError::Num)),
        ("=BITLSHIFT(1,47)", num(140_737_488_355_328.0)),
        ("=BITLSHIFT(1,48)", err(CellError::Num)),
        ("=BITLSHIFT(1,54)", err(CellError::Num)),
        ("=BITLSHIFT(2^47,1)", err(CellError::Num)),
        ("=BITLSHIFT(8,-54)", err(CellError::Num)),
        ("=BITRSHIFT(8,-54)", err(CellError::Num)),
        ("=BITRSHIFT(1,53)", num(0.0)),
        ("=BITLSHIFT(1,-1)", num(0.0)),
        ("=BITRSHIFT(1,-1)", num(2.0)),
        ("=BITLSHIFT(1.5,1)", err(CellError::Num)),
        ("=MUNIT(0)", err(CellError::Value)),
        ("=MUNIT(1.9)", num(1.0)),
        ("=SUM(MUNIT(3))", num(3.0)),
        ("=BYCOL(5,LAMBDA(c,c*2))", num(10.0)),
        ("=BYCOL(J1:K5,LAMBDA(c,c))", err(CellError::Calc)),
        ("=BYCOL(J1:K5,LAMBDA(c,{1,2}))", err(CellError::Calc)),
        ("=BYCOL(J1:K5,LAMBDA(a,b,a))", err(CellError::Value)),
    ]
}

#[test]
fn clean_decimal_bitshift_munit_bycol_match_excel() {
    let mut bad = Vec::new();
    for (f, want) in rows() {
        let got = eval(f);
        if got != want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows().len(), bad.join("\n"));
}
