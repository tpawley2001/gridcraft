//! Where Excel puts a cell's text baseline: GDI lays a line out by the font's OS/2 win ascent and
//! descent, so Bottom-aligned text sits on the bottom gridline, Middle centres the win box and
//! Top starts at the cell top. Port of storytold/gridcraft#3303 and #1370.

use gridcraft_engine::model::VAlign;

/// The screen y of the first line's baseline for `lines` lines of text in a cell spanning
/// `top..bottom`. `ascent_px` / `descent_px` are the font's win ascent and descent at the current
/// zoom; `line_px` is the pitch between wrapped lines.
#[allow(dead_code)] // used by cell_text_y once implemented
pub(crate) fn gdi_baseline_y(valign: VAlign, top: f32, bottom: f32, lines: usize, line_px: f32, ascent_px: f32, descent_px: f32) -> f32 {
    let _ = (valign, top, bottom, lines, line_px, ascent_px, descent_px);
    todo!("storytold/gridcraft#3303: GDI baseline placement")
}

#[cfg(test)]
mod tests;
