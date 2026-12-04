//! Whole-number arguments past the 32-bit range, measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic
//! probe workbook: MID/MIDB positions, UNICHAR, EXPAND/WRAPROWS/WRAPCOLS/SEQUENCE sizes, VLOOKUP/HLOOKUP indexes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn t(s: &str) -> Value {
    Value::Text(s.into())
}

fn num(x: f64) -> Value {
    Value::Number(x)
}

/// Evaluates `formula` in B1 of a sheet holding E1:E10 = 1, 2, "3", TRUE, (blank), 4.5, -2, 0, "abc", 10
/// and G1:G10 = 2, 4, 4, 5, 7, 9, 10, 12, 15, 20.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    let e = [
        Some(num(1.0)),
        Some(num(2.0)),
        Some(t("3")),
        Some(Value::Bool(true)),
        None,
        Some(num(4.5)),
        Some(num(-2.0)),
        Some(num(0.0)),
        Some(t("abc")),
        Some(num(10.0)),
    ];
    let g = [2.0, 4.0, 4.0, 5.0, 7.0, 9.0, 10.0, 12.0, 15.0, 20.0];
    for (row, v) in e.into_iter().enumerate() {
        if let Some(v) = v {
            s.cells.set(CellRef::new(row as u32, 4), Cell::value(v));
        }
    }
    for (row, v) in g.into_iter().enumerate() {
        s.cells.set(CellRef::new(row as u32, 6), Cell::value(num(v)));
    }
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn same(got: &Value, want: &Value) -> bool {
    match (got, want) {
        (Value::Number(a), Value::Number(b)) => a == b || (a - b).abs() <= 1e-12 * b.abs().max(1e-300),
        _ => got == want,
    }
}

fn check(rows: &[(&str, Value)]) {
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if !same(&got, want) {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
#[rustfmt::skip]
fn whole_number_arguments_past_32_bits() {
    check(&[
        ("=MIDB(\"abcdef\",2^31-1,2)", t("")), // 1201zb B33
        ("=MIDB(\"abcdef\",2^31,2)", Value::Error(CellError::Value)), // 1201zb B35
        ("=MIDB(\"abcdef\",2^31+0.5,2)", Value::Error(CellError::Value)), // 1201zb B37
        ("=MIDB(\"abcdef\",2^32+1,2)", Value::Error(CellError::Value)), // 1201zb B39
        ("=MIDB(\"abcdef\",-2^31-1,2)", Value::Error(CellError::Value)), // 1201zb B41
        ("=MIDB(\"abcdef\",-2^32+2,2)", Value::Error(CellError::Value)), // 1201zb B43
        ("=MIDB(\"abcdef\",10000000000,2)", Value::Error(CellError::Value)), // 1201zb B45
        ("=MIDB(\"abcdef\",-10000000000,2)", Value::Error(CellError::Value)), // 1201zb B47
        ("=MIDB(\"abcdef\",2,2^31-1)", t("bcdef")), // 1201zb B49
        ("=MIDB(\"abcdef\",2,2^31)", Value::Error(CellError::Value)), // 1201zb B51
        ("=MIDB(\"abcdef\",2,2^31+0.5)", Value::Error(CellError::Value)), // 1201zb B53
        ("=MIDB(\"abcdef\",2,2^32+1)", Value::Error(CellError::Value)), // 1201zb B55
        ("=MIDB(\"abcdef\",2,-2^31-1)", Value::Error(CellError::Value)), // 1201zb B57
        ("=MIDB(\"abcdef\",2,-2^32+2)", Value::Error(CellError::Value)), // 1201zb B59
        ("=MIDB(\"abcdef\",2,10000000000)", Value::Error(CellError::Value)), // 1201zb B61
        ("=MIDB(\"abcdef\",2,-10000000000)", Value::Error(CellError::Value)), // 1201zb B63
        ("=UNICHAR(2^31-1)", Value::Error(CellError::NA)), // 1201zb B113
        ("=UNICHAR(2^31)", Value::Error(CellError::Value)), // 1201zb B115
        ("=UNICHAR(2^31+0.5)", Value::Error(CellError::Value)), // 1201zb B117
        ("=UNICHAR(2^32+1)", Value::Error(CellError::Value)), // 1201zb B119
        ("=ROWS(EXPAND({1},2^31-1))", Value::Error(CellError::Num)), // 1201zb B321
        ("=ROWS(EXPAND({1},2^31))", Value::Error(CellError::Value)), // 1201zb B323
        ("=ROWS(EXPAND({1},2^31+0.5))", Value::Error(CellError::Value)), // 1201zb B325
        ("=ROWS(EXPAND({1},2^32+1))", Value::Error(CellError::Value)), // 1201zb B327
        ("=ROWS(EXPAND({1},-2^31-1))", Value::Error(CellError::Value)), // 1201zb B329
        ("=ROWS(EXPAND({1},-2^32+2))", Value::Error(CellError::Value)), // 1201zb B331
        ("=ROWS(EXPAND({1},10000000000))", Value::Error(CellError::Value)), // 1201zb B333
        ("=ROWS(EXPAND({1},-10000000000))", Value::Error(CellError::Value)), // 1201zb B335
        ("=COLUMNS(WRAPROWS({1,2,3},2^31-1))", num(3.0)), // 1201zb B337
        ("=COLUMNS(WRAPROWS({1,2,3},2^31))", Value::Error(CellError::Num)), // 1201zb B339
        ("=COLUMNS(WRAPROWS({1,2,3},2^31+0.5))", Value::Error(CellError::Num)), // 1201zb B341
        ("=COLUMNS(WRAPROWS({1,2,3},2^32+1))", Value::Error(CellError::Num)), // 1201zb B343
        ("=COLUMNS(WRAPROWS({1,2,3},-2^31-1))", Value::Error(CellError::Num)), // 1201zb B345
        ("=COLUMNS(WRAPROWS({1,2,3},-2^32+2))", Value::Error(CellError::Num)), // 1201zb B347
        ("=COLUMNS(WRAPROWS({1,2,3},10000000000))", Value::Error(CellError::Num)), // 1201zb B349
        ("=COLUMNS(WRAPROWS({1,2,3},-10000000000))", Value::Error(CellError::Num)), // 1201zb B351
        ("=ROWS(WRAPCOLS({1,2,3},2^31-1))", num(3.0)), // 1201zb B353
        ("=ROWS(WRAPCOLS({1,2,3},2^31))", Value::Error(CellError::Num)), // 1201zb B355
        ("=ROWS(WRAPCOLS({1,2,3},2^31+0.5))", Value::Error(CellError::Num)), // 1201zb B357
        ("=ROWS(WRAPCOLS({1,2,3},2^32+1))", Value::Error(CellError::Num)), // 1201zb B359
        ("=ROWS(WRAPCOLS({1,2,3},-2^31-1))", Value::Error(CellError::Num)), // 1201zb B361
        ("=ROWS(WRAPCOLS({1,2,3},-2^32+2))", Value::Error(CellError::Num)), // 1201zb B363
        ("=ROWS(WRAPCOLS({1,2,3},10000000000))", Value::Error(CellError::Num)), // 1201zb B365
        ("=ROWS(WRAPCOLS({1,2,3},-10000000000))", Value::Error(CellError::Num)), // 1201zb B367
        ("=ROWS(SEQUENCE(2^31-1))", Value::Error(CellError::Value)), // 1201zb B369
        ("=ROWS(SEQUENCE(2^31))", Value::Error(CellError::Value)), // 1201zb B371
        ("=ROWS(SEQUENCE(2^31+0.5))", Value::Error(CellError::Value)), // 1201zb B373
        ("=ROWS(SEQUENCE(2^32+1))", Value::Error(CellError::Value)), // 1201zb B375
        ("=ROWS(SEQUENCE(-2^31-1))", Value::Error(CellError::Value)), // 1201zb B377
        ("=ROWS(SEQUENCE(-2^32+2))", Value::Error(CellError::Value)), // 1201zb B379
        ("=ROWS(SEQUENCE(10000000000))", Value::Error(CellError::Value)), // 1201zb B381
        ("=ROWS(SEQUENCE(-10000000000))", Value::Error(CellError::Value)), // 1201zb B383
        ("=SUM(SEQUENCE(1,2^31-1))", Value::Error(CellError::Value)), // 1201zb B385
        ("=SUM(SEQUENCE(1,2^31))", Value::Error(CellError::Value)), // 1201zb B387
        ("=SUM(SEQUENCE(1,2^31+0.5))", Value::Error(CellError::Value)), // 1201zb B389
        ("=SUM(SEQUENCE(1,2^32+1))", Value::Error(CellError::Value)), // 1201zb B391
        ("=SUM(SEQUENCE(1,-2^31-1))", Value::Error(CellError::Value)), // 1201zb B393
        ("=SUM(SEQUENCE(1,-2^32+2))", Value::Error(CellError::Value)), // 1201zb B395
        ("=SUM(SEQUENCE(1,10000000000))", Value::Error(CellError::Value)), // 1201zb B397
        ("=SUM(SEQUENCE(1,-10000000000))", Value::Error(CellError::Value)), // 1201zb B399
        ("=VLOOKUP(1,{1,2},2^31-1,FALSE)", Value::Error(CellError::Ref)), // 1201zb B417
        ("=VLOOKUP(1,{1,2},2^31,FALSE)", Value::Error(CellError::Ref)), // 1201zb B419
        ("=VLOOKUP(1,{1,2},2^31+0.5,FALSE)", Value::Error(CellError::Ref)), // 1201zb B421
        ("=VLOOKUP(1,{1,2},2^32+1,FALSE)", Value::Error(CellError::Ref)), // 1201zb B423
        ("=VLOOKUP(1,{1,2},-2^31-1,FALSE)", Value::Error(CellError::Ref)), // 1201zb B425
        ("=VLOOKUP(1,{1,2},-2^32+2,FALSE)", Value::Error(CellError::Ref)), // 1201zb B427
        ("=VLOOKUP(1,{1,2},10000000000,FALSE)", Value::Error(CellError::Ref)), // 1201zb B429
        ("=VLOOKUP(1,{1,2},-10000000000,FALSE)", Value::Error(CellError::Ref)), // 1201zb B431
        ("=HLOOKUP(1,{1;2},2^31-1,FALSE)", Value::Error(CellError::Ref)), // 1201zb B433
        ("=HLOOKUP(1,{1;2},2^31,FALSE)", Value::Error(CellError::Ref)), // 1201zb B435
        ("=HLOOKUP(1,{1;2},2^31+0.5,FALSE)", Value::Error(CellError::Ref)), // 1201zb B437
        ("=HLOOKUP(1,{1;2},2^32+1,FALSE)", Value::Error(CellError::Ref)), // 1201zb B439
        ("=HLOOKUP(1,{1;2},-2^31-1,FALSE)", Value::Error(CellError::Ref)), // 1201zb B441
        ("=HLOOKUP(1,{1;2},-2^32+2,FALSE)", Value::Error(CellError::Ref)), // 1201zb B443
        ("=HLOOKUP(1,{1;2},10000000000,FALSE)", Value::Error(CellError::Ref)), // 1201zb B445
        ("=HLOOKUP(1,{1;2},-10000000000,FALSE)", Value::Error(CellError::Ref)), // 1201zb B447
        ("=MID(\"abcdef\",2^32,2)", Value::Error(CellError::Value)), // 1201zb B927
        ("=MID(\"abcdef\",-2^32,2)", Value::Error(CellError::Value)), // 1201zb B929
        ("=MID(\"abcdef\",2^32-1,2)", Value::Error(CellError::Value)), // 1201zb B931
        ("=MID(\"abcdef\",-2^32+1,2)", Value::Error(CellError::Value)), // 1201zb B933
        ("=MID(\"abcdef\",-2^31+1,2)", Value::Error(CellError::Value)), // 1201zb B935
        ("=MID(\"abcdef\",2^31-2,2)", t("")), // 1201zb B937
        ("=MID(\"abcdef\",-2^31+0.5,2)", Value::Error(CellError::Value)), // 1201zb B939
        ("=MID(\"abcdef\",2^31-0.5,2)", t("")), // 1201zb B941
        ("=MID(\"abcdef\",400,2)", t("")), // 1201zb B943
        ("=MID(\"abcdef\",-400,2)", Value::Error(CellError::Value)), // 1201zb B945
        ("=MID(\"abcdef\",-1E+300,2)", Value::Error(CellError::Value)), // 1201zb B947
    ]);
}
