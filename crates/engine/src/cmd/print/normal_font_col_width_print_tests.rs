//! Column widths count digits of the Normal font on screen (8 px for Calibri 12), but a column of
//! N characters prints at N printed characters, as before widths followed the Normal font.
use super::*;

fn session_sized(size: f32) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    let doc = s.doc_mut().unwrap();
    let wb = std::sync::Arc::make_mut(&mut doc.wb);
    let mut normal = Style::default();
    normal.font.name = "Calibri".to_string();
    normal.font.size = size;
    wb.styles = gridcraft_model::StyleTable::with_default(normal);
    s
}

/// A Calibri 12 workbook with column B stored as width 9.7109375: read in 8 px digits it is 78 px
/// on screen (68 px when every workbook counted 7 px digits). It prints at the width it printed
/// at before: 68 px x 0.75 x (51 dots x 0.12 / 5.25) = 59.45 pt.
#[test]
fn a_calibri_12_column_prints_at_its_former_width() {
    let s = session_sized(12.0);
    let wb = &s.doc().unwrap().wb;
    let before_pt = 59.4514_f32;
    let printed = layout::printed_col_scale(wb) * 78.0 * PX_TO_PT;
    assert!((printed - before_pt).abs() <= 0.75, "column B prints {printed} pt, {before_pt} pt before");
}

/// With a 7 px digit (Calibri 11) the printed scale is exactly the one columns always used.
#[test]
fn a_7_px_digit_keeps_the_printed_scale() {
    let s = session_sized(11.0);
    let wb = &s.doc().unwrap().wb;
    assert_eq!(layout::printed_col_scale(wb), layout::print_col_scale(wb));
}
