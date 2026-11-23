//! Vertical (stacked) text, `alignment@textRotation="255"`: one upright grapheme per line,
//! reading top to bottom, at the pitch of wrapped lines. The vertical alignment places the
//! whole block (Bottom by default; Justify and Distributed as Top); each glyph is centred
//! unless the cell is Left or Right aligned. The text is clipped to its cell and never
//! overflows into neighbours.

use super::cell_paint::{painted_halign, wrapped_cell_text_y};
use gridcraft_engine::model::Alignment;

use super::{Color32, FontId, HAlign, Painter, Pos2, Rect, VAlign, pos2};

/// At most this many graphemes are laid out; more never fit any row.
const MAX_GLYPHS: usize = 500;

/// Top-left corners of `widths.len()` glyph boxes, each `pitch` tall, stacked in `rect`.
/// `indent` and the 2.5 px side padding are in zoomed pixels (`z`).
pub(super) fn stacked_glyph_positions(rect: Rect, widths: &[f32], pitch: f32, (h, v): (HAlign, VAlign), indent: f32, z: f32) -> Vec<Pos2> {
    let pad = 2.5 * z;
    let v = match v {
        VAlign::Justify | VAlign::Distributed => VAlign::Top,
        other => other,
    };
    let top = wrapped_cell_text_y(v, rect, widths.len() as f32 * pitch, z);
    widths
        .iter()
        .enumerate()
        .map(|(i, &w)| {
            let x = match h {
                HAlign::Left => rect.left() + pad + indent,
                HAlign::Right => rect.right() - pad - indent - w,
                _ => rect.center().x - w / 2.0,
            };
            pos2(x, top + i as f32 * pitch)
        })
        .collect()
}

/// Paint `text` stacked in `rect`, clipped to it, with the cell's (horizontal, vertical)
/// alignment and indent level. Line breaks are dropped, joining the lines into one column as
/// print does.
pub(super) fn paint_stacked_text(p: &Painter, rect: Rect, text: &str, (font, color): (&FontId, Color32), align: &Alignment, z: f32, rtl: bool) {
    let galleys: Vec<_> = gridcraft_engine::display::stacked_graphemes(text, MAX_GLYPHS)
        .into_iter()
        .map(|g| p.layout_no_wrap(g.to_string(), font.clone(), color))
        .collect();
    if galleys.is_empty() {
        return;
    }
    // The wrapped-line pitch of this font at this zoom.
    let pitch = p.ctx().fonts_mut(|f| f.row_height(font)).max(1.0);
    let widths: Vec<f32> = galleys.iter().map(|g| g.size().x).collect();
    let indent = f32::from(align.indent) * 9.0 * z;
    let positions = stacked_glyph_positions(rect, &widths, pitch, (painted_halign(align.h, rtl), align.v), indent, z);
    let cp = p.with_clip_rect(rect.intersect(p.clip_rect()));
    for (galley, pos) in galleys.into_iter().zip(positions) {
        if pos.y > rect.bottom() || pos.y + pitch < rect.top() {
            continue;
        }
        cp.galley(pos, galley, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RECT: Rect = Rect { min: Pos2 { x: 10.0, y: 20.0 }, max: Pos2 { x: 74.0, y: 134.0 } };

    fn place(h: HAlign, v: VAlign) -> Vec<Pos2> {
        stacked_glyph_positions(RECT, &[8.0, 6.0, 5.0, 4.0], 18.0, (h, v), 0.0, 1.0)
    }

    #[test]
    fn stacked_glyphs_step_down_one_pitch_each() {
        let p = place(HAlign::General, VAlign::Bottom);
        for w in p.windows(2) {
            assert!((w[1].y - w[0].y - 18.0).abs() < 1e-3, "{p:?}");
        }
    }

    #[test]
    fn vertical_alignment_places_the_whole_block() {
        let (top, center, bottom) =
            (place(HAlign::General, VAlign::Top), place(HAlign::General, VAlign::Center), place(HAlign::General, VAlign::Bottom));
        let end = |p: &[Pos2]| p.last().map_or(0.0, |q| q.y + 18.0);
        assert!(top[0].y < center[0].y && center[0].y < bottom[0].y);
        assert!(top[0].y >= RECT.top() && top[0].y - RECT.top() < 3.0, "top block starts at the top: {top:?}");
        assert!(end(&bottom) <= RECT.bottom() && RECT.bottom() - end(&bottom) < 3.0, "bottom block ends at the bottom: {bottom:?}");
        let (above, below) = (center[0].y - RECT.top(), RECT.bottom() - end(&center));
        assert!((above - below).abs() < 2.0, "centred block: {above} above, {below} below");
        // Justify and Distributed stack from the top.
        assert_eq!(place(HAlign::General, VAlign::Justify), top);
    }

    #[test]
    fn general_glyphs_are_centred_and_left_right_are_padded() {
        let widths = [8.0, 6.0, 5.0, 4.0];
        for (p, w) in place(HAlign::General, VAlign::Bottom).iter().zip(widths) {
            assert!((p.x + w / 2.0 - RECT.center().x).abs() < 1e-3);
        }
        for p in place(HAlign::Left, VAlign::Bottom) {
            assert!(p.x > RECT.left() && p.x - RECT.left() < 4.0);
        }
        for (p, w) in place(HAlign::Right, VAlign::Bottom).iter().zip(widths) {
            let right = p.x + w;
            assert!(right < RECT.right() && RECT.right() - right < 4.0);
        }
    }
}
