//! `T[@[a]:[b]]` is Excel's this-row shorthand over a column range: the same reference as
//! `T[[#This Row],[a]:[b]]`, displayed with `@`, written to files with `[#This Row]`.

use gridcraft_formula::{parse, print};

#[test]
fn at_column_range_parses_like_this_row_form() {
    for (at, long) in [
        ("SUM(T[@[a]:[b]])", "SUM(T[[#This Row],[a]:[b]])"),
        ("SUM(T[@[Unit Price]:[Qty]])", "SUM(T[[#This Row],[Unit Price]:[Qty]])"),
        ("SUM(T[ @[a] : [b] ])", "SUM(T[[#This Row],[a]:[b]])"),
        ("SUM(T[@[a'#]:[b]])", "SUM(T[[#This Row],[a'#]:[b]])"),
    ] {
        let a = parse(at).unwrap_or_else(|e| panic!("{at} must parse: {e:?}"));
        let b = parse(long).unwrap_or_else(|e| panic!("{long} must parse: {e:?}"));
        assert_eq!(a, b, "{at} must be the same reference as {long}");
    }
}

#[test]
fn at_column_range_displays_with_at() {
    for (src, shown) in [
        ("SUM(T[@[a]:[b]])", "SUM(T[@[a]:[b]])"),
        ("SUM(T[[#This Row],[a]:[b]])", "SUM(T[@[a]:[b]])"),
        ("SUM(T[@[Unit Price]:[Qty]])", "SUM(T[@[Unit Price]:[Qty]])"),
    ] {
        assert_eq!(print(&parse(src).unwrap()), shown, "{src}");
    }
}

#[test]
fn malformed_at_forms_are_refused() {
    for bad in ["SUM(T[@[a]:[b]:[c]])", "SUM(T[@[a],[b]])", "SUM(T[@[a]x[b]])"] {
        assert!(parse(bad).is_err(), "{bad} must be refused");
    }
}

/// Guards: forms that work today keep working.
#[test]
fn existing_at_forms_unchanged() {
    for (src, shown) in [("T[@a]", "T[@a]"), ("T[@[a b]]", "T[@[a b]]"), ("T[@]", "T[@]"), ("T[[#This Row],[a]]", "T[@a]")] {
        assert_eq!(print(&parse(src).unwrap()), shown, "{src}");
    }
}
