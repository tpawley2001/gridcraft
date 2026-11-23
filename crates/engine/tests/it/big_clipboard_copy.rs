//! A copy over the old 2,000,000-cell guard reaches the clipboard text in full, never cut short
//! to 2,000 rows x 1,000 columns. Port of storytold/gridcraft#3159.

use gridcraft_core::{CellRef, RangeRef, Value};
use gridcraft_engine::display::range_text;
use gridcraft_model::Workbook;

fn filled(rows: u32, cols: u32) -> Workbook {
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    for r in 0..rows {
        for c in 0..cols {
            sh.set_value(CellRef::new(r, c), Value::Number(1.0));
        }
    }
    wb
}

#[test]
fn three_million_cells_copy_in_full() {
    let wb = filled(200_000, 15);
    let r = RangeRef::new(CellRef::new(0, 0), CellRef::new(199_999, 14));
    let text = range_text(&wb, 0, r).unwrap();
    assert_eq!(text.lines().count(), 200_000);
    assert_eq!(text.len(), 200_000 * (15 + 14 + 1));
}

#[test]
fn two_whole_columns_copy_past_row_2000() {
    let mut wb = Workbook::new();
    let sh = wb.sheet_mut(0).unwrap();
    sh.set_value(CellRef::new(0, 0), Value::text("top"));
    sh.set_value(CellRef::new(2999, 0), Value::text("row3000"));
    sh.set_value(CellRef::new(2999, 1), Value::Number(7.0));
    let r = RangeRef::new(CellRef::new(0, 0), CellRef::new(1_048_575, 1));
    let text = range_text(&wb, 0, r).unwrap();
    let lines: Vec<&str> = text.lines().take(3000).collect();
    assert_eq!(lines[0], "top\t");
    assert_eq!(lines.get(2999).copied(), Some("row3000\t7"), "row 3000 of A:B is on the clipboard");
}
