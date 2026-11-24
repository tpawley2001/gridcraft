//! Sorting a selected column (part of one or the whole column) expands to the adjacent data, as
//! Excel's "Expand the selection" (port of storytold/gridcraft#1844 by MarekSpodBiedry).

use serde_json::json;

use super::{s, v};
use gridcraft_core::Value;

/// Sorting a selected column (or the whole column) keeps the neighbouring columns' rows together,
/// from Sort Z to A and from the Custom Sort dialog alike. The key is the column the user picked
/// (B), named by letter or by a numeric offset from the picked range, never from the expanded one.
/// Sorted by Name (A) the rows would come out c, b, a; sorted by Score (B) they come out b, a, c.
#[test]
fn sorting_a_selected_column_expands_to_the_adjacent_data() {
    let by_letter = json!({"header": true, "keys": [{"column": "B", "order": "desc"}]});
    let by_offset = json!({"header": true, "keys": [{"column": 0, "order": "desc"}]});
    let quick = "data.sortDescending";
    let cases = [(quick, json!({})), (quick, json!({"column": 0})), ("data.sort", by_letter), ("data.sort", by_offset)];
    for (cmd, params) in cases {
        for sel in ["B2:B4", "B3:B4", "B:B"] {
            let mut s = s();
            s.execute("range.setValues", json!({"range": "A1", "values": [["Name", "Score"], ["b", 3], ["c", 1], ["a", 2]]})).unwrap();
            s.execute("selection.set", json!({"range": sel})).unwrap();
            s.execute(cmd, params.clone()).unwrap();
            for (cell, want) in [("A2", Value::from("b")), ("A3", Value::from("a")), ("A4", Value::from("c"))] {
                assert_eq!(v(&s, cell), want, "{cmd} {params} {sel} {cell}");
            }
            for (cell, want) in [("B2", 3.0), ("B3", 2.0), ("B4", 1.0)] {
                assert_eq!(v(&s, cell), Value::Number(want), "{cmd} {params} {sel} {cell}");
            }
        }
    }
}

/// A gap in the data, or something further down that stretches the used range, does not make the
/// sort fall back to one column: the region around the selection's first cell is sorted as a block.
#[test]
fn sorting_a_column_expands_even_when_the_region_does_not_hold_the_whole_selection() {
    let rows = json!([["Name", "Score"], ["b", 3], ["c", 1], ["a", 2]]);
    // B1:B7 over a data block that ends at row 4 (row 5 empty), with more data further down.
    let mut gap = s();
    gap.execute("range.setValues", json!({"range": "A1", "values": rows.clone()})).unwrap();
    gap.execute("range.setValues", json!({"range": "A7", "values": [["z", 9]]})).unwrap();
    gap.execute("selection.set", json!({"range": "B1:B7"})).unwrap();
    gap.execute("data.sortDescending", json!({})).unwrap();
    for (cell, want) in [("A2", "b"), ("A3", "a"), ("A4", "c"), ("A7", "z")] {
        assert_eq!(v(&gap, cell), Value::from(want), "gap {cell}");
    }
    assert_eq!(v(&gap, "B7"), Value::Number(9.0));
    // B1:B30 with something at E20 that only extends the used range.
    let mut tall = s();
    tall.execute("range.setValues", json!({"range": "A1", "values": rows.clone()})).unwrap();
    tall.execute("cell.set", json!({"cell": "E20", "input": "x"})).unwrap();
    tall.execute("selection.set", json!({"range": "B1:B30"})).unwrap();
    tall.execute("data.sortDescending", json!({})).unwrap();
    for (cell, want) in [("A2", "b"), ("A3", "a"), ("A4", "c")] {
        assert_eq!(v(&tall, cell), Value::from(want), "used range {cell}");
    }
    assert_eq!(v(&tall, "E20"), Value::from("x"));
}

/// A selection that starts above the data (a whole column, or B1:B10 over data that starts at row 3)
/// expands from its first filled cell, with or without unrelated content that widens the used range.
#[test]
fn sorting_a_column_that_starts_blank_expands_from_the_first_filled_cell() {
    for unrelated in [false, true] {
        let mut s = s();
        s.execute("range.setValues", json!({"range": "A3", "values": [["Name", "Score"], ["b", 3], ["c", 1], ["a", 2]]})).unwrap();
        if unrelated {
            s.execute("cell.set", json!({"cell": "Z1", "input": "unrelated"})).unwrap();
        }
        s.execute("selection.set", json!({"range": "B1:B10"})).unwrap();
        s.execute("data.sortDescending", json!({})).unwrap();
        for (cell, want) in [("A4", "b"), ("A5", "a"), ("A6", "c")] {
            assert_eq!(v(&s, cell), Value::from(want), "unrelated {unrelated} {cell}");
        }
        for (cell, want) in [("B4", 3.0), ("B5", 2.0), ("B6", 1.0)] {
            assert_eq!(v(&s, cell), Value::Number(want), "unrelated {unrelated} {cell}");
        }
    }
}

/// The expansion has limits: an explicit `range` is sorted as given, a sort by columns is not
/// widened, and a region that takes in a table the selection is not in is left alone.
#[test]
fn sort_expansion_leaves_explicit_ranges_column_sorts_and_tables_alone() {
    let rows = json!([["Name", "Score"], ["b", 3], ["c", 1], ["a", 2]]);
    let mut explicit = s();
    explicit.execute("range.setValues", json!({"range": "A1", "values": rows.clone()})).unwrap();
    explicit.execute("selection.set", json!({"range": "B2:B4"})).unwrap();
    explicit.execute("data.sortDescending", json!({"range": "B2:B4"})).unwrap();
    assert_eq!(v(&explicit, "A2"), Value::from("b"), "explicit range keeps column A where it was");
    assert_eq!(v(&explicit, "A3"), Value::from("c"));
    assert_eq!(v(&explicit, "B3"), Value::Number(2.0));

    let mut by_cols = s();
    by_cols.execute("range.setValues", json!({"range": "A1", "values": rows.clone()})).unwrap();
    by_cols.execute("selection.set", json!({"range": "B2:B4"})).unwrap();
    by_cols.execute("data.sort", json!({"orientation": "columns", "header": false, "keys": [{"row": 2, "order": "asc"}]})).unwrap();
    assert_eq!(v(&by_cols, "A1"), Value::from("Name"), "a sort by columns does not take in column A");
    assert_eq!(v(&by_cols, "B2"), Value::Number(3.0));

    let mut table = s();
    table.execute("range.setValues", json!({"range": "A1", "values": [["Name", "Score", "Rank"], ["b", 3, 1], ["a", 2, 2]]})).unwrap();
    table.execute("insert.table", json!({"range": "A1:B3", "header": true})).unwrap();
    table.execute("selection.set", json!({"range": "C1:C3"})).unwrap();
    table.execute("data.sortDescending", json!({})).unwrap();
    assert_eq!(v(&table, "C2"), Value::Number(2.0), "the plain column is sorted");
    assert_eq!(v(&table, "A2"), Value::from("b"), "the table next to it keeps its rows");
    assert_eq!(v(&table, "B2"), Value::Number(3.0));
}
