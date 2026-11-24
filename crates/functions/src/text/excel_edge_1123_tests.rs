//! FIND/SEARCH start bounds, TEXTSPLIT empty delimiters and NUMBERVALUE separator-only text, measured in Excel.
//! From storytold/gridcraft#4034 by Hamza0101, #4109 and #4110 by jayzed80.
use crate::util::testutil::*;
use gridcraft_core::{CellError, Value};

#[test]
fn find_and_search_start_bounds() {
    close(ev("FIND", vec![t(""), t("abc"), n(4.0)]), 4.0);
    is_err(ev("FIND", vec![t(""), t("abc"), n(5.0)]), CellError::Value);
    is_err(ev("SEARCH", vec![t(""), t("abc"), n(4.0)]), CellError::Value);
    close(ev("SEARCH", vec![t(""), t("abc"), n(3.0)]), 3.0);
    close(ev("FIND", vec![t("a"), t("a"), n(1.5)]), 1.0);
    close(ev("SEARCH", vec![t("a"), t("a"), n(1.5)]), 1.0);
    close(ev("FIND", vec![t("b"), t("abcb"), n(3.9)]), 4.0);
    close(ev("SEARCH", vec![t("b"), t("abcb"), n(3.9)]), 4.0);
    is_err(ev("FIND", vec![t("a"), t("a"), n(2.0)]), CellError::Value);
    is_err(ev("FIND", vec![t("a"), t("a"), n(0.9)]), CellError::Value);
    close(ev("FIND", vec![t(""), t("")]), 1.0);
    is_err(ev("SEARCH", vec![t(""), t("")]), CellError::Value);
}

#[test]
fn textsplit_empty_delimiter_in_array_is_value_error() {
    is_err(ev("TEXTSPLIT", vec![t("abc"), av(arr(vec![vec![tv(""), tv("b")]]))]), CellError::Value);
    is_err(ev("TEXTSPLIT", vec![t("a;b"), empty(), av(arr(vec![vec![tv(""), tv(";")]]))]), CellError::Value);
    let ok = ev("TEXTSPLIT", vec![t("abc"), av(arr(vec![vec![tv("c"), tv("b")]]))]);
    assert!(!matches!(ok, Value::Error(_)), "TEXTSPLIT with non-empty delimiters must not error: {ok:?}");
}

#[test]
fn numbervalue_separator_only_text_is_zero() {
    close(ev("NUMBERVALUE", vec![t("%"), t("."), t(",")]), 0.0);
    close(ev("NUMBERVALUE", vec![t(","), t("."), t(",")]), 0.0);
    close(ev("NUMBERVALUE", vec![t(",")]), 0.0);
    close(ev("NUMBERVALUE", vec![t("1%"), t("."), t(",")]), 0.01);
    close(ev("NUMBERVALUE", vec![t("$123"), t("."), t(",")]), 123.0);
    close(ev("NUMBERVALUE", vec![t("123"), t("."), t(",")]), 123.0);
}
