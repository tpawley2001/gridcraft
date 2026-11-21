//! Opening an .xlsx re-fits rows without customHeight (ECMA-376 Part 1, 18.3.1.73 `row`). Excel counts
//! wrapped text in hidden columns in that re-fit, laid out at the column's stored width as if it were
//! shown. Measured on Microsoft 365 Excel (its re-save after a full recalculation): a row whose only
//! text is a 12-word sentence in a hidden 18.28-character column comes back at 75 pt (5 lines); a
//! hidden cell holding two short lines makes its row 30 pt. Interactive AutoFit is a different path
//! and keeps ignoring hidden columns (see auto_row_height_on_open.rs).

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::io;
use gridcraft_engine::model::{Cell, LineInfo, Style, Workbook};

const PX_PER_PT: f32 = 96.0 / 72.0;

fn at(s: &str) -> CellRef {
    CellRef::parse(s).unwrap()
}

/// Calibri 11 (default) sheet. Columns A:E visible, F (12.71 ch) and G (18.28 ch) hidden, H visible.
/// Every listed row stores ht 33.75 pt with no customHeight unless `custom` says otherwise.
fn workbook() -> Workbook {
    let mut wb = Workbook::new();
    let mut wrap = Style::default();
    wrap.align.wrap = true;
    let wrap = wb.styles.intern(wrap);
    let sh = wb.sheet_mut(0).unwrap();
    for (col, chars, hidden) in [
        (0u32, 12.14, false),
        (1, 36.14, false),
        (2, 35.71, false),
        (3, 30.71, false),
        (4, 10.71, false),
        (5, 12.71, true),
        (6, 18.28, true),
        (7, 9.0, false),
    ] {
        let px = (chars * 7.0 + 5.0) as f32;
        sh.cols.insert(col, LineInfo { size: Some(px), hidden, custom: true, ..LineInfo::default() });
    }
    let long = "e-mail address of the corresponding author for all further correspondence on this paper please";
    let cells: [(&str, &str); 10] = [
        // Row 2: visible headings fit on one line; hidden G2 fits on one line at its width too.
        ("A2", "First Author"),
        ("B2", "Title"),
        ("C2", "Authors"),
        ("D2", "Affiliation"),
        ("E2", "Country"),
        ("G2", "e-mail address"),
        // Row 6: the only text is in hidden column G and needs 5 lines at 18.28 characters.
        ("G6", long),
        // Row 8: one short visible word, and hidden F8 holds two short lines.
        ("A8", "Field"),
        ("F8", "first part\nsecond"),
        // Row 10: same as row 6, but with customHeight: never re-fitted.
        ("G10", long),
    ];
    for (cell, text) in cells {
        let mut c = Cell::value(Value::text(text));
        c.style = wrap;
        sh.cells.set(at(cell), c);
    }
    for row in [1u32, 5, 7] {
        sh.rows.insert(row, LineInfo { size: Some(33.75 * PX_PER_PT), ..LineInfo::default() });
    }
    sh.rows.insert(9, LineInfo { size: Some(33.75 * PX_PER_PT), custom: true, ..LineInfo::default() });
    wb
}

fn reopened_heights_pt() -> Vec<(u32, f32)> {
    let bytes = io::save_bytes(&workbook(), "hidden.xlsx").expect("save");
    let (wb, _) = io::open_bytes("hidden.xlsx", &bytes).expect("open");
    let sh = wb.sheet(0).unwrap();
    [1u32, 5, 7, 9].iter().map(|&r| (r, sh.row_height(r) / PX_PER_PT)).collect()
}

fn height(row: u32) -> f32 {
    reopened_heights_pt().into_iter().find(|(r, _)| *r == row).unwrap().1
}

#[test]
fn hidden_column_text_drives_the_refit_on_open() {
    // Excel: 75 pt (5 x 15). Ignoring the hidden column gives the 15 pt default.
    let h = height(5);
    assert!((h - 75.0).abs() < 0.5, "row 6 (only hidden G6, 5 lines at 18.28 ch): {h} pt, Excel 75");
}

#[test]
fn hidden_column_line_breaks_count_on_open() {
    // Two short lines in hidden F8: 30 pt, as Excel re-fits a row whose hidden cell holds one line break.
    let h = height(7);
    assert!((h - 30.0).abs() < 0.5, "row 8 (hidden F8 two lines): {h} pt, Excel 30");
}

#[test]
fn one_line_hidden_text_keeps_the_default_row() {
    // Excel re-fits this row (ht 33.75, no customHeight) to 15 pt: G2 'e-mail address' fits its column.
    let h = height(1);
    assert!((h - 15.0).abs() < 0.5, "row 2: {h} pt, Excel 15");
}

#[test]
fn custom_height_rows_are_never_refitted() {
    let h = height(9);
    assert!((h - 33.75).abs() < 0.5, "row 10 (customHeight): {h} pt, Excel keeps 33.75");
}
