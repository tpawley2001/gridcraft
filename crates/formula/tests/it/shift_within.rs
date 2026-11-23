//! `shift_relative_within` (sort): only references into the named sheet move.

use gridcraft_formula::adjust::shift_relative_within;
use gridcraft_formula::{parse, print};

fn shifted(src: &str) -> String {
    let e = parse(src).unwrap();
    print(&shift_relative_within(e, "My Data", 1, 0))
}

#[test]
fn own_sheet_moves_in_any_case_and_quoting() {
    assert_ne!(shifted("A1"), "A1");
    assert_ne!(shifted("'My Data'!A1"), "'My Data'!A1");
    assert_ne!(shifted("'MY DATA'!A1:B2"), "'MY DATA'!A1:B2");
}

#[test]
fn other_sheets_books_and_spans_stay() {
    for f in ["Rates!A1", "'Other Data'!A1:B2", "[1]Rates!A1", "'[1]My Data'!A1", "Sheet1:Sheet3!A1", "SUM(Rates!A:A)"] {
        assert_eq!(shifted(f), f);
    }
}
