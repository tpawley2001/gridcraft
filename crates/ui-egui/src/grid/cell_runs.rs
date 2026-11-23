//! Rich text runs in the grid: a cell whose runs cover its shown text exactly is laid out as one
//! section per run, each in the cell's font with the run's own properties put over it.

use egui::text::{LayoutJob, TextFormat};
use gridcraft_engine::model::{Color, Font, Run, Underline, Workbook, split_runs};

use super::{Color32, FontId, Stroke, theme};

/// The workbook's indexed colour palette: its own when it has one, else the built-in one.
pub(crate) fn palette(wb: &Workbook) -> &[u32] {
    wb.indexed_colors.as_deref().unwrap_or(&gridcraft_engine::core::color::INDEXED)
}

/// The layout job for `text` drawn by `runs`, or `None` when the runs don't cover it exactly
/// (the cell then draws flat). A run that sets no colour takes `base_color`; one that sets the
/// automatic colour is black. `one_line` drops line breaks (Wrap Text off draws one line).
pub(super) fn job(text: &str, runs: &[Run], base: &Font, base_color: Color32, wb: &Workbook, z: f32, one_line: bool) -> Option<LayoutJob> {
    job_in(text, runs, base, base_color, (palette(wb), &wb.theme), z, one_line)
}

/// [`job`] with the workbook's palette and theme given apart (the editor lays its text out
/// without the workbook at hand).
pub(crate) fn job_in(
    text: &str,
    runs: &[Run],
    base: &Font,
    base_color: Color32,
    (palette, wb_theme): (&[u32], &gridcraft_engine::model::Theme),
    z: f32,
    one_line: bool,
) -> Option<LayoutJob> {
    let parts = split_runs(text, runs)?;
    let mut job = LayoutJob::default();
    for (piece, rf) in parts {
        let f = rf.over(base, palette);
        let color = match rf.color.as_ref().and_then(|c| c.resolve(palette)) {
            None => base_color,
            Some(Color::Auto) => Color32::BLACK,
            Some(c) => c.resolve(wb_theme).map(theme::color32).unwrap_or(Color32::BLACK),
        };
        let font = FontId::new(f.size * 96.0 / 72.0 * z, theme::cell_family(&f.name, f.bold, f.italic));
        let mut format = TextFormat::simple(font, color);
        if f.underline != Underline::None {
            format.underline = Stroke::new(z.max(1.0), color);
        }
        if f.strike {
            format.strikethrough = Stroke::new(z.max(1.0), color);
        }
        if one_line {
            let flat: String = piece.chars().filter(|&ch| ch != '\n' && ch != '\r').collect();
            job.append(&flat, 0.0, format);
        } else {
            job.append(piece, 0.0, format);
        }
    }
    Some(job)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gridcraft_engine::model::{RunColor, RunFont};

    #[test]
    fn each_run_gets_its_own_section_and_bad_runs_draw_flat() {
        let wb = Workbook::default();
        let red = RunFont { bold: Some(true), color: Some(RunColor { rgb: Some("FFFF0000".into()), ..RunColor::default() }), ..RunFont::default() };
        let runs = [Run { len: 6, font: RunFont::default() }, Run { len: 3, font: red }];
        let base = Color32::from_rgb(1, 2, 3);
        let j = job("plain\nred", &runs, &Font::default(), base, &wb, 1.0, true).expect("runs cover the text");
        assert_eq!(j.text, "plainred", "one line drops the break");
        assert_eq!(j.sections.len(), 2);
        assert_eq!(j.sections[0].format.color, base);
        assert_ne!(j.sections[1].format.color, base);
        assert_ne!(j.sections[0].format.font_id.family, j.sections[1].format.font_id.family, "the bold run draws bold");
        assert!(job("plain\nred!", &runs, &Font::default(), base, &wb, 1.0, true).is_none());
    }
}
