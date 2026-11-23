//! SORT, SORTBY and Data > Sort order numbers by their exact value, while `=` and COUNTIF compare at 15
//! significant digits. Expected values are Excel 365's answers (storytold/gridcraft#2503, and a SORTBY over
//! cell keys 1.0000000000000002 / 1 measured in a synthetic probe workbook). `=0.1+0.2` is 0.30000000000000004.

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn v(s: &Session, a: &str) -> Value {
    s.doc().unwrap().wb.sheet(0).unwrap().value(CellRef::parse(a).unwrap())
}

fn set(s: &mut Session, cells: &[(&str, &str)]) {
    for (cell, input) in cells {
        s.execute("cell.set", json!({"cell": cell, "input": input})).unwrap();
    }
}

#[test]
fn sort_and_sortby_order_numbers_exactly() {
    let mut s = Session::new();
    s.new_workbook();
    set(
        &mut s,
        &[
            // The noisy value first, then the exact one first.
            ("A1", "=0.1+0.2"),
            ("B1", "e"),
            ("A2", "0.3"),
            ("B2", "t"),
            ("D1", "0.3"),
            ("E1", "t"),
            ("D2", "=0.1+0.2"),
            ("E2", "e"),
            ("G1", "=100+1E-14"),
            ("H1", "e"),
            ("G2", "100"),
            ("H2", "t"),
            // Keys one unit in the last place apart (a formula: typed numbers keep 15 digits).
            ("J1", "=1+2^-52"),
            ("K1", "a"),
            ("J2", "1"),
            ("K2", "b"),
        ],
    );
    let e = 0.1 + 0.2;
    let n = Value::Number;
    let t = |x: &str| Value::from(x);
    let cases: Vec<(&str, Value)> = vec![
        // `=` and COUNTIF keep their 15-digit comparison.
        ("=A1=A2", Value::Bool(true)),
        ("=COUNTIF(A1:A2,0.3)", n(2.0)),
        ("=INDEX(SORT(A1:B2),1,2)", t("t")),
        ("=INDEX(SORT(D1:E2),1,2)", t("t")),
        ("=INDEX(SORT(A1:B2,1,-1),1,2)", t("e")),
        ("=INDEX(SORT(D1:E2,1,-1),1,2)", t("e")),
        ("=INDEX(SORT(G1:H2),1,2)", t("t")),
        ("=INDEX(SORT(G1:H2,1,-1),1,2)", t("e")),
        ("=INDEX(SORTBY(B1:B2,A1:A2),1,1)", t("t")),
        ("=INDEX(SORTBY(E1:E2,D1:D2),1,1)", t("t")),
        ("=INDEX(SORTBY(B1:B2,A1:A2,-1),1,1)", t("e")),
        ("=INDEX(SORTBY(E1:E2,D1:D2,-1),1,1)", t("e")),
        ("=INDEX(SORTBY(K1:K2,J1:J2),1)", t("b")),
        ("=INDEX(SORTBY(K1:K2,J1:J2,-1),1)", t("a")),
        // Already exact in Excel: UNIQUE, RANK, LARGE/SMALL, MODE.
        ("=ROWS(UNIQUE(A1:A2))", n(2.0)),
        ("=RANK.EQ(0.3,A1:A2)", n(2.0)),
        ("=RANK.EQ(0.3,A1:A2,1)", n(1.0)),
        ("=RANK.AVG(0.3,A1:A2)", n(2.0)),
        ("=RANK.EQ(0.3,A1)", Value::Error(CellError::NA)),
        ("=LARGE(A1:A2,1)", n(e)),
        ("=SMALL(A1:A2,1)", n(0.3)),
        ("=MODE.SNGL(A1:A2,5)", Value::Error(CellError::NA)),
    ];
    for (i, (f, _)) in cases.iter().enumerate() {
        s.execute("cell.set", json!({"cell": format!("Z{}", i + 1), "input": f})).unwrap();
    }
    let mut wrong = Vec::new();
    for (i, (f, want)) in cases.iter().enumerate() {
        let got = v(&s, &format!("Z{}", i + 1));
        if &got != want {
            wrong.push(format!("{f}: Excel {want:?}, got {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{} of {} differ from Excel:\n{}", wrong.len(), cases.len(), wrong.join("\n"));
}

#[test]
fn data_sort_orders_numbers_exactly() {
    for noisy_first in [true, false] {
        let mut s = Session::new();
        s.new_workbook();
        let (a1, a2, b1, b2) = if noisy_first { ("=0.1+0.2", "0.3", "e", "t") } else { ("0.3", "=0.1+0.2", "t", "e") };
        set(&mut s, &[("A1", a1), ("A2", a2), ("B1", b1), ("B2", b2)]);
        let labels = |s: &Session| [v(s, "B1"), v(s, "B2")];
        s.execute("data.sort", json!({"range": "A1:B2", "header": false, "keys": [{"column": "A"}]})).unwrap();
        assert_eq!(labels(&s), ["t", "e"].map(Value::from), "Data > Sort ascending, noisy first: {noisy_first}");
        s.execute("data.sort", json!({"range": "A1:B2", "header": false, "keys": [{"column": "A", "order": "desc"}]})).unwrap();
        assert_eq!(labels(&s), ["e", "t"].map(Value::from), "Data > Sort descending, noisy first: {noisy_first}");
        s.execute("data.sortAscending", json!({"range": "A1:B2", "column": "A"})).unwrap();
        assert_eq!(labels(&s), ["t", "e"].map(Value::from), "Sort A to Z, noisy first: {noisy_first}");
        s.execute("data.sortDescending", json!({"range": "A1:B2", "column": "A"})).unwrap();
        assert_eq!(labels(&s), ["e", "t"].map(Value::from), "Sort Z to A, noisy first: {noisy_first}");
    }
}
