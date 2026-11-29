//! A whole-row range whose last row is relative (`1:3`, `12:12`) can be the left operand of the
//! space (intersection) operator, as in Excel: `=ROWS(1:3 2:4)`, `=(12:12 H10)`.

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
fn relative_row_range_before_space_round_trips() {
    for src in [
        "1:3 2:4",
        "12:12 H10",
        "(12:12 H10)",
        "SUM(12:12 H:H)",
        "ROWS(1:3 2:4)",
        "COLUMNS(1:1 B:C)",
        "1:3 (A1:B9)",
        "1:3 #REF!",
        "1:3 OFFSET(A1,0,0,5)",
        "Sheet1!1:3 2:4",
        "$1:3 B:B",
        "1:1048576 2:3",
    ] {
        assert_eq!(rt(src), src, "{src}");
    }
}

#[test]
fn relative_row_range_before_space_is_an_intersection() {
    for src in ["1:3 2:4", "12:12 H10", "(12:12 H10)", "1:3 (A1:B9)", "Sheet1!1:3 2:4", "$1:3 B:B"] {
        assert!(is_intersection(src), "{src}: {:?}", parse(src));
    }
}

#[test]
fn forms_that_already_parsed_still_do() {
    for src in ["$1:$3 2:4", "A:A 10:10", "B2:C9 3:4", "A1:B2 #REF!", "(A:A) 10:10"] {
        assert_eq!(rt(src), src, "{src}");
        assert!(is_intersection(src), "{src}");
    }
}

#[test]
fn a_bare_number_before_a_space_is_still_an_error() {
    for src in ["1 A1", "SUM(1 2)", "2 (A1)", "1.5 B:B"] {
        assert!(parse(src).is_err(), "{src} should not parse: {:?}", parse(src));
    }
}
