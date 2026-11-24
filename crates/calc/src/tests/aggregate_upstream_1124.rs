//! AGGREGATE options outside 0..7, AGGREGATE k errors read through a reference, SUBTOTAL COUNT/COUNTA over
//! error cells, and nested-call detection that ignores quoted text, as Excel. Rows measured in Excel by the
//! upstream authors: storytold/gridcraft#4347, #4344, #4348, #4349.

use gridcraft_core::{CellError, Value};

use super::T;

fn rows(t: &mut T, col: &str, rows: Vec<(&str, Value)>) {
    for (i, (f, want)) in rows.into_iter().enumerate() {
        let at = format!("{col}{}", i + 1);
        t.set(&at, f);
        assert_eq!(t.get(&at), want, "{f}");
    }
}

#[test]
fn aggregate_refuses_options_outside_0_to_7() {
    let mut t = T::new();
    for (at, v) in [("A1", "10"), ("A2", "20"), ("C1", "-1"), ("C2", "8"), ("C3", "7")] {
        t.set(at, v);
    }
    let value = Value::Error(CellError::Value);
    let n = Value::Number;
    rows(
        &mut t,
        "E",
        vec![
            ("=AGGREGATE(9,8,A1:A2)", value.clone()),
            ("=AGGREGATE(9,9,A1:A2)", value.clone()),
            ("=AGGREGATE(9,-1,A1:A2)", value.clone()),
            ("=AGGREGATE(9,-0.5,A1:A2)", value.clone()),
            ("=AGGREGATE(9,\"8\",A1:A2)", value.clone()),
            ("=AGGREGATE(9,C1,A1:A2)", value.clone()),
            ("=AGGREGATE(9,C2,A1:A2)", value.clone()),
            ("=AGGREGATE(14,8,A1:A2,1)", value.clone()),
            ("=AGGREGATE(14,-1,A1:A2,1)", value.clone()),
            ("=AGGREGATE(9,7,A1:A2)", n(30.0)),
            ("=AGGREGATE(9,7.9,A1:A2)", n(30.0)),
            ("=AGGREGATE(9,0.5,A1:A2)", n(30.0)),
            ("=AGGREGATE(9,6.9,A1:A2)", n(30.0)),
            ("=AGGREGATE(9,0,A1:A2)", n(30.0)),
            ("=AGGREGATE(9,C3,A1:A2)", n(30.0)),
            ("=AGGREGATE(14,7,A1:A2,1)", n(20.0)),
        ],
    );
}

#[test]
fn aggregate_k_error_through_a_reference_is_value() {
    let mut t = T::new();
    for (at, v) in
        [("A1", "10"), ("A2", "20"), ("A3", "30"), ("A4", "40"), ("E1", "=NA()"), ("E3", "=1/0"), ("E4", "2"), ("C1", "10"), ("C2", "=1/0")]
    {
        t.set(at, v);
    }
    t.wb.names.push(gridcraft_model::DefinedName {
        name: "ErrorCell".into(),
        scope: None,
        formula: "Sheet1!$E$1".into(),
        comment: String::new(),
        hidden: false,
    });
    let value = Value::Error(CellError::Value);
    rows(
        &mut t,
        "G",
        vec![
            ("=AGGREGATE(14,6,A1:A4,E1)", value.clone()),
            ("=AGGREGATE(15,6,A1:A4,E3)", value.clone()),
            ("=AGGREGATE(19,6,A1:A4,E1)", value.clone()),
            ("=AGGREGATE(14,6,A1:A4,ErrorCell)", value.clone()),
            ("=AGGREGATE(14,6,A1:A4,INDEX(E1:E2,1))", value.clone()),
            ("=AGGREGATE(14,6,A1:A4,INDIRECT(\"E1\"))", value.clone()),
            ("=AGGREGATE(14,4,C1:C2,E1)", value.clone()),
            ("=AGGREGATE(14,6,A1:A4,E1+0)", Value::Error(CellError::NA)),
            ("=AGGREGATE(14,6,A1:A4,NA())", Value::Error(CellError::NA)),
            ("=AGGREGATE(15,6,A1:A4,INDEX(E3:E4,1)+0)", Value::Error(CellError::Div0)),
            ("=AGGREGATE(14,6,A1:A4,E4)", Value::Number(30.0)),
            ("=AGGREGATE(14,6,A1:A4,2)", Value::Number(30.0)),
        ],
    );
}

#[test]
fn subtotal_count_passes_over_errors_and_counta_counts_them() {
    let mut t = T::new();
    for (at, v) in [("A1", "10"), ("A2", "=NA()"), ("B1", "10"), ("B2", "=1/0")] {
        t.set(at, v);
    }
    let n = Value::Number;
    rows(
        &mut t,
        "D",
        vec![
            ("=SUBTOTAL(2,A1:A2)", n(1.0)),
            ("=SUBTOTAL(3,A1:A2)", n(2.0)),
            ("=SUBTOTAL(102,B1:B2)", n(1.0)),
            ("=SUBTOTAL(103,B1:B2)", n(2.0)),
            ("=AGGREGATE(2,4,A1:A2)", n(1.0)),
            ("=AGGREGATE(3,4,B1:B2)", n(2.0)),
            ("=SUBTOTAL(9,A1:A2)", Value::Error(CellError::NA)),
            ("=SUBTOTAL(1,B1:B2)", Value::Error(CellError::Div0)),
            ("=SUBTOTAL(4,A1:A2)", Value::Error(CellError::NA)),
        ],
    );
}

#[test]
fn subtotal_skips_real_nested_calls_not_quoted_text() {
    let mut t = T::new();
    for (at, v) in [
        ("A1", "10"),
        ("A2", "=IF(\"SUBTOTAL(\"=\"\",0,20)"),
        ("B1", "10"),
        ("B2", "=IF(\"aGgReGaTe(\"=\"\",0,20)"),
        ("C1", "10"),
        ("C2", "=SUBTOTAL(9,C1)*2"),
        ("D1", "10"),
        ("D2", "=IF(\"say \"\"SUBTOTAL(\"\"\"=\"\",0,20)"),
        ("F1", "10"),
        ("F2", "=LEN(\"x\")+AGGREGATE(9,0,F1)"),
    ] {
        t.set(at, v);
    }
    let n = Value::Number;
    rows(
        &mut t,
        "H",
        vec![
            ("=SUBTOTAL(9,A1:A2)", n(30.0)),
            ("=SUBTOTAL(109,A1:A2)", n(30.0)),
            ("=AGGREGATE(9,0,A1:A2)", n(30.0)),
            ("=AGGREGATE(9,4,A1:A2)", n(30.0)),
            ("=SUBTOTAL(9,B1:B2)", n(30.0)),
            ("=SUBTOTAL(9,D1:D2)", n(30.0)),
            ("=SUBTOTAL(9,C1:C2)", n(10.0)),
            ("=AGGREGATE(9,0,C1:C2)", n(10.0)),
            ("=AGGREGATE(9,4,C1:C2)", n(30.0)),
            ("=SUBTOTAL(9,F1:F2)", n(10.0)),
        ],
    );
}
