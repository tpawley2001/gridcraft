use super::gdi_baseline_y;
use gridcraft_engine::model::VAlign;

// Calibri 11 at 100 %: 14.667 px em; OS/2 usWinAscent 1950 / usWinDescent 550 of 2048 units.
const EM: f32 = 11.0 * 4.0 / 3.0;
const ASC: f32 = 1950.0 / 2048.0 * EM;
const DESC: f32 = 550.0 / 2048.0 * EM;
const PITCH: f32 = 17.90;

fn y(v: VAlign, bottom: f32, lines: usize) -> f32 {
    gdi_baseline_y(v, 0.0, bottom, lines, PITCH, ASC, DESC)
}

fn near(got: f32, want: f32) {
    assert!((got - want).abs() <= 0.05, "baseline {got} want {want}");
}

#[test]
fn bottom_aligned_text_sits_on_the_bottom_gridline() {
    // Excel: 3.9 px from baseline to the bottom of a 20 px row (Calibri 11, 100 %).
    near(y(VAlign::Bottom, 20.0, 1), 16.061);
    near(y(VAlign::Bottom, 60.0, 1), 56.061);
}

#[test]
fn middle_aligned_text_centres_the_win_box() {
    // Excel: 5.0 px from baseline to the bottom of a 20 px row.
    near(y(VAlign::Center, 20.0, 1), 15.013);
}

#[test]
fn top_aligned_text_starts_at_the_cell_top_whatever_the_row_height() {
    let short = y(VAlign::Top, 20.0, 1);
    assert!((ASC..=ASC + 1.0).contains(&short), "top baseline {short} (about 1.0 em below the top in Excel)");
    near(y(VAlign::Top, 60.0, 1), short);
}

#[test]
fn wrapped_lines_place_as_one_block() {
    near(y(VAlign::Center, 60.0, 3), 17.113);
    near(y(VAlign::Bottom, 60.0, 3), 56.061 - 2.0 * PITCH);
}
