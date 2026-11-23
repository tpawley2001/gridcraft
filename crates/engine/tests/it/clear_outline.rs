//! Data › Outline › Ungroup › Clear Outline (`data.clearOutline`): one cell clears the sheet's whole outline, a range
//! clears every level of its rows and of its columns; hidden detail is shown again with its size back, collapsed marks
//! go, no outline is no error and no undo step. Measured in Excel for Microsoft 365 (`Range.ClearOutline`).

use gridcraft_engine::Session;
use serde_json::json;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn levels(s: &Session, rows: bool, n: u32) -> Vec<u8> {
    let sh = s.doc().unwrap().wb.active().unwrap();
    let map = if rows { &sh.rows } else { &sh.cols };
    (0..n).map(|i| map.get(&i).map_or(0, |l| l.outline)).collect()
}

fn hidden(s: &Session, rows: bool, n: u32) -> Vec<bool> {
    let sh = s.doc().unwrap().wb.active().unwrap();
    let map = if rows { &sh.rows } else { &sh.cols };
    (0..n).map(|i| map.get(&i).is_some_and(|l| l.hidden)).collect()
}

fn any_collapsed(s: &Session) -> bool {
    let sh = s.doc().unwrap().wb.active().unwrap();
    sh.rows.values().chain(sh.cols.values()).any(|l| l.collapsed)
}

/// Rows 2:4 and 6:8 grouped inside rows 2:9 (two levels), columns B:D grouped; A1 selected.
fn outlined() -> Session {
    let mut s = session();
    for (cell, v) in [("A1", "x"), ("B2", "1"), ("E2", "=SUM(B2:D2)"), ("B10", "9")] {
        s.execute("cell.set", json!({"cell": cell, "input": v})).unwrap();
    }
    s.execute("data.group", json!({"rows": "2:9"})).unwrap();
    s.execute("data.group", json!({"rows": "2:4"})).unwrap();
    s.execute("data.group", json!({"rows": "6:8"})).unwrap();
    s.execute("data.group", json!({"cols": "B:D"})).unwrap();
    s.execute("selection.set", json!({"range": "A1"})).unwrap();
    s
}

#[test]
fn one_cell_selected_clears_every_level_of_the_sheet() {
    let mut s = outlined();
    assert_eq!(levels(&s, true, 10), [0, 2, 2, 2, 1, 2, 2, 2, 1, 0]);
    s.execute("data.clearOutline", json!({})).unwrap();
    assert_eq!(levels(&s, true, 12), [0; 12]);
    assert_eq!(levels(&s, false, 6), [0; 6]);
}

#[test]
fn a_collapsed_outline_is_shown_again_with_its_sizes_back() {
    let mut s = outlined();
    s.execute("data.showLevels", json!({"rows": 1, "cols": 1})).unwrap();
    assert!(hidden(&s, true, 10)[1] && hidden(&s, false, 5)[1], "rows 2:9 and columns B:D are collapsed first");
    s.execute("data.clearOutline", json!({})).unwrap();
    assert_eq!(hidden(&s, true, 12), [false; 12]);
    assert_eq!(hidden(&s, false, 6), [false; 6]);
    assert!(!any_collapsed(&s), "no collapsed marks remain");
    let sh = s.doc().unwrap().wb.active().unwrap();
    for c in 1..=3u32 {
        assert!(sh.col_width(c) > 0.0, "column {c} has a visible width again");
    }
    for r in 1..=8u32 {
        assert!(sh.row_height(r) > 0.0, "row {r} has a visible height again");
    }
}

#[test]
fn a_range_clears_its_rows_and_its_columns_only() {
    let mut s = outlined();
    s.execute("data.clearOutline", json!({"range": "A3:E3"})).unwrap();
    // Row 3 loses all its levels; rows 2 and 4 keep theirs. Columns A:E (covering B:D) lose theirs.
    assert_eq!(levels(&s, true, 10), [0, 2, 0, 2, 1, 2, 2, 2, 1, 0]);
    assert_eq!(levels(&s, false, 6), [0; 6]);
}

#[test]
fn whole_rows_clear_those_rows_and_every_column() {
    let mut s = outlined();
    s.execute("data.clearOutline", json!({"range": "6:8"})).unwrap();
    assert_eq!(levels(&s, true, 10), [0, 2, 2, 2, 1, 0, 0, 0, 1, 0]);
    assert_eq!(levels(&s, false, 6), [0; 6]);
}

#[test]
fn a_single_column_range_clears_its_rows_and_that_column() {
    let mut s = outlined();
    s.execute("data.clearOutline", json!({"range": "A2:A9"})).unwrap();
    assert_eq!(levels(&s, true, 10), [0; 10]);
    assert_eq!(levels(&s, false, 6), [0, 1, 1, 1, 0, 0], "columns B:D are outside A2:A9 and keep their group");
}

#[test]
fn a_selection_of_several_cells_is_the_range() {
    let mut s = outlined();
    s.execute("selection.set", json!({"range": "A3:E3"})).unwrap();
    s.execute("data.clearOutline", json!({})).unwrap();
    assert_eq!(levels(&s, true, 10), [0, 2, 0, 2, 1, 2, 2, 2, 1, 0]);
}

#[test]
fn no_outline_is_no_error_and_no_undo_step() {
    let mut s = session();
    s.execute("cell.set", json!({"cell": "A1", "input": "kept"})).unwrap();
    s.execute("data.clearOutline", json!({})).unwrap();
    // Undo takes back the last real edit (the cell), not an empty Clear Outline step.
    s.execute("edit.undo", json!({})).unwrap();
    let sh = s.doc().unwrap().wb.active().unwrap();
    assert!(sh.cell(gridcraft_engine::core::CellRef::parse("A1").unwrap()).is_none(), "the cell entry was undone");
}

#[test]
fn clear_outline_is_one_undo_step() {
    let mut s = outlined();
    s.execute("data.showLevels", json!({"rows": 1, "cols": 1})).unwrap();
    let (rows, cols, rh) = (levels(&s, true, 10), levels(&s, false, 6), hidden(&s, true, 10));
    s.execute("data.clearOutline", json!({})).unwrap();
    s.execute("edit.undo", json!({})).unwrap();
    assert_eq!(levels(&s, true, 10), rows);
    assert_eq!(levels(&s, false, 6), cols);
    assert_eq!(hidden(&s, true, 10), rh);
}

#[test]
fn a_line_hidden_on_its_own_stays_hidden() {
    let mut s = outlined();
    s.execute("home.hideRows", json!({"rows": "12:12"})).unwrap();
    s.execute("selection.set", json!({"range": "A1"})).unwrap();
    s.execute("data.clearOutline", json!({})).unwrap();
    assert!(hidden(&s, true, 12)[11], "row 12 was hidden outside any group");
}

#[test]
fn a_protected_sheet_refuses_it() {
    let mut s = outlined();
    s.execute("review.protectSheet", json!({})).unwrap();
    assert!(s.execute("data.clearOutline", json!({})).is_err());
    assert_eq!(levels(&s, true, 10), [0, 2, 2, 2, 1, 2, 2, 2, 1, 0], "nothing changed");
}
