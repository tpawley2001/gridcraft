//! A spill reference (`A1#`) can be the left operand of the space (intersection) operator, as in
//! Excel: `=ROWS(A1# A2)`. Files store it as `_xlfn.ANCHORARRAY(A1) A2`, which prints as `A1# A2`;
//! that text must parse back, or editing the cell fails.

use super::*;

fn rt(src: &str) -> String {
    match parse(src) {
        Ok(e) => print(&e),
        Err(e) => format!("{src}: {e}"),
    }
}

fn is_intersection(src: &str) -> bool {
    fn strip(e: &Expr) -> &Expr {
        match e {
            Expr::Paren(x) => strip(x),
            other => other,
        }
    }
    matches!(parse(src).as_ref().map(strip), Ok(Expr::Binary(BinOp::Intersect, _, _)))
}

#[test]
fn spill_ref_before_space_round_trips() {
    for src in ["A1# A2", "Sheet1!A1# A2", "ROWS(A1# A2)", "(A1# C1)", "SUM(A1# A2:A9)", "A1# (A2:A3)", "A1# #REF!", "A1# 2:3", "A1# B:B"] {
        assert_eq!(rt(src), src, "{src}");
    }
}

#[test]
fn spill_ref_before_space_is_an_intersection() {
    for src in ["A1# A2", "Sheet1!A1# A2", "(A1# C1)", "A1# 2:3"] {
        assert!(is_intersection(src), "{src}: {:?}", parse(src));
    }
}

#[test]
fn anchorarray_intersection_from_a_file_reparses_after_printing() {
    for src in ["_xlfn.ANCHORARRAY(A1) A2", "SUM(_xlfn.ANCHORARRAY(A1) A2:A9)"] {
        let first = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let text = print(&first);
        let again = parse(&text).unwrap_or_else(|e| panic!("{src} printed as {text:?} doesn't parse: {e}"));
        assert_eq!(print(&again), text, "{src}");
    }
}

#[test]
fn spill_ref_on_the_right_of_a_range_prints_in_parentheses() {
    // A file's `B1:_xlfn.ANCHORARRAY(A1)` prints as `B1:(A1#)`, which parses back; typed `B1:A1#` is the
    // same range (`#` binds tighter than `:`, as Excel).
    for (src, want) in [("B1:_xlfn.ANCHORARRAY(A1)", "B1:(A1#)"), ("SUM(B1:_xlfn.ANCHORARRAY(A1))", "SUM(B1:(A1#))")] {
        let e = parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        let text = print(&e);
        assert_eq!(text, want, "{src}");
        assert!(parse(&text).is_ok(), "{text} doesn't parse");
    }
    assert_eq!(parse("A1:B2#").map(|e| print(&e)).ok().as_deref(), Some("A1:(B2#)"));
}

#[test]
fn forms_that_must_stay_errors() {
    for src in ["1# A2", "A1:A2## A2"] {
        assert!(parse(src).is_err(), "{src} should not parse: {:?}", parse(src));
    }
}
