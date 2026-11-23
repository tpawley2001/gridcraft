//! Where Excel puts a cell's text baseline: GDI lays a line out by the font's OS/2 win ascent and
//! descent, so Bottom-aligned text sits on the bottom gridline, Middle centres the win box and
//! Top starts at the cell top. Port of storytold/gridcraft#3303 and #1370.
//!
//! egui's line box is the `hhea` ascent + descent + line gap, with the gap under the descender.
//! Placed by that box, cell text sat about 3 px high in a 20 px row (Calibri 11 at 100 %).

use std::cell::RefCell;
use std::collections::HashMap;

use egui::epaint::text::FallbackAlign;
use egui::{FontDefinitions, FontFamily, FontId, Galley, Rect};
use gridcraft_engine::model::VAlign;

/// The screen y of the first line's baseline for `lines` lines of text in a cell spanning
/// `top..bottom`. `ascent_px` / `descent_px` are the font's win ascent and descent at the current
/// zoom; `line_px` is the pitch between wrapped lines.
pub(crate) fn gdi_baseline_y(valign: VAlign, top: f32, bottom: f32, lines: usize, line_px: f32, ascent_px: f32, descent_px: f32) -> f32 {
    let between = lines.saturating_sub(1) as f32 * line_px;
    let block = ascent_px + descent_px + between;
    // Not clamped to the top: text taller than the row overflows upward (Bottom) or both ways
    // (Center), and the cell's clip trims it.
    let block_top = match valign {
        VAlign::Top => top,
        VAlign::Center | VAlign::Justify | VAlign::Distributed => (top + bottom - block) / 2.0,
        VAlign::Bottom => bottom - block,
    };
    block_top + ascent_px
}

/// A font's win ascent and descent as fractions of its size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct WinPerEm {
    pub ascent: f32,
    pub descent: f32,
}

/// The win metrics of the first face of `family`, cached by that face's key (`None` when the
/// family is unknown or its face has no usable OS/2 table).
fn win_metrics(ctx: &egui::Context, family: &FontFamily) -> Option<WinPerEm> {
    thread_local! {
        static CACHE: RefCell<HashMap<String, Option<WinPerEm>>> = RefCell::new(HashMap::new());
    }
    ctx.fonts(|f| {
        let defs = f.definitions();
        let key = defs.families.get(family)?.first()?;
        CACHE.with(|c| {
            if let Some(hit) = c.borrow().get(key) {
                return *hit;
            }
            let v = win_per_em(defs, family);
            c.borrow_mut().insert(key.clone(), v);
            v
        })
    })
}

/// Reads the OS/2 `usWinAscent` / `usWinDescent` of the family's first face.
pub(super) fn win_per_em(defs: &FontDefinitions, family: &FontFamily) -> Option<WinPerEm> {
    use skrifa::raw::TableProvider;
    let fd = defs.families.get(family).and_then(|keys| keys.first()).and_then(|k| defs.font_data.get(k))?;
    let font = skrifa::FontRef::from_index((*fd.font).as_ref(), fd.index).ok()?;
    let upem = f32::from(font.head().ok()?.units_per_em());
    let os2 = font.os2().ok()?;
    if upem <= 0.0 || os2.us_win_ascent() == 0 {
        return None;
    }
    let k = fd.tweak.scale / upem;
    Some(WinPerEm { ascent: f32::from(os2.us_win_ascent()) * k, descent: f32::from(os2.us_win_descent()) * k })
}

/// How far below the galley's top its first line's baseline sits, on the primary font's baseline
/// (a centered fallback glyph, such as an emoji or a script the font lacks, is not on it). A
/// leading blank line takes the baseline of the first line with text, moved up by the rows between.
pub(super) fn first_baseline(galley: &Galley) -> Option<f32> {
    let first_top = galley.rows.first()?.pos.y;
    galley.rows.iter().find_map(|row| {
        let g =
            row.row.glyphs.iter().find(|g| {
                g.font_face_align == FallbackAlign::Baseline || (g.font_face_ascent == g.font_ascent && g.font_face_height == g.font_height)
            })?;
        Some(first_top + g.pos.y)
    })
}

/// The top of the block top-aligned text starts from: Excel puts the first baseline about one em
/// below the cell top (Calibri and Aptos Narrow, 11 and 20 pt), so a face whose win ascent is
/// shorter than its em (Calibri: 0.952 em) starts that much lower, never higher than the cell top.
pub(super) fn top_inset(top: f32, em_px: f32, ascent_px: f32) -> f32 {
    top + (em_px - ascent_px).max(0.0)
}

/// The drawn pitch between the galley's lines (0 for one line).
fn line_pitch(galley: &Galley) -> f32 {
    match (galley.rows.first(), galley.rows.last()) {
        (Some(first), Some(last)) if galley.rows.len() > 1 => (last.pos.y - first.pos.y) / (galley.rows.len() - 1) as f32,
        _ => 0.0,
    }
}

/// The top of `galley` (cell text in `font`) placed so its first baseline is at
/// [`gdi_baseline_y`], and how far below each row's top that row's text ends (baseline plus win
/// descent). `None` when the font has no win metrics or the galley no glyph on the font's
/// baseline: the caller keeps its own placement.
pub(super) fn gdi_text_y(ctx: &egui::Context, font: &FontId, galley: &Galley, valign: VAlign, rect: Rect) -> Option<(f32, f32)> {
    let win = win_metrics(ctx, &font.family)?;
    let ascent = first_baseline(galley)?;
    let (asc_px, desc_px) = (win.ascent * font.size, win.descent * font.size);
    let lines = galley.rows.len().max(1);
    let top = if valign == VAlign::Top { top_inset(rect.top(), font.size, asc_px) } else { rect.top() };
    let baseline = gdi_baseline_y(valign, top, rect.bottom(), lines, line_pitch(galley), asc_px, desc_px);
    let row_top = galley.rows.first().map_or(0.0, |r| r.pos.y);
    Some((baseline - ascent, ascent - row_top + desc_px))
}

#[cfg(test)]
mod tests;
