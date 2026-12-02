use super::draw::{Block, Look, rgb_of};
use super::{
    Baseline, CellRef, Color, Font, HAlign, MAX_COLS, Page, Point, RangeRef, ReadingOrder, Sheet, Style, StyleTable, TextDirection, Underline,
    VAlign, Value,
};
use unicode_segmentation::UnicodeSegmentation;

pub(super) const PAD_PX: f32 = 2.0;

/// Most lines [`wrap_lines`] returns (it may return one more, the rest of a paragraph).
const MAX_WRAP_LINES: usize = 2000;

pub(super) struct TextLine {
    pub(super) text: String,
    pub(super) direction: TextDirection,
}

/// Word-wraps `text` to `width` points, keeping each paragraph's base direction on every
/// continuation line.
///
/// Widths are kept as running sums of glyph widths (the sum `text_width` makes), so each
/// character is measured once: re-measuring the line for every word, or the rest of an
/// over-long word for every piece cut from it, made a long paragraph or word quadratic.
/// A paragraph whose width is not that sum is measured as drawn by [`wrap_measured_paragraph`].
pub(super) fn wrap_lines(text: &str, font: Font, size: f32, width: f32, direction: TextDirection) -> Vec<TextLine> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        let direction = direction.resolve(para);
        if gridcraft_pdf::width_is_char_sum(font, para, direction) {
            wrap_summed_paragraph(para, font, size, width, direction, &mut out);
        } else {
            let fits = |s: &str| gridcraft_pdf::text_width_with_direction(font, size, s, direction) <= width;
            wrap_measured_paragraph(para, &fits, direction, &mut out);
        }
        if out.len() > MAX_WRAP_LINES {
            return out;
        }
    }
    out
}

fn wrap_summed_paragraph(para: &str, font: Font, size: f32, width: f32, direction: TextDirection, out: &mut Vec<TextLine>) {
    let units_of = |s: &str| -> u64 { s.chars().map(|c| u64::from(font.char_width(c))).sum() };
    let fits = |units: u64| units as f32 * size / 1000.0 <= width;
    let space = units_of(" ");
    let mut line = String::new();
    let mut line_units: u64 = 0;
    for word in para.split(' ') {
        let word_units = units_of(word);
        if line.is_empty() {
            line.push_str(word);
            line_units = word_units;
        } else if fits(line_units + space + word_units) {
            line.push(' ');
            line.push_str(word);
            line_units += space + word_units;
        } else {
            out.push(TextLine { text: std::mem::take(&mut line), direction });
            line.push_str(word);
            line_units = word_units;
        }
        if !fits(line_units) && line.graphemes(true).nth(1).is_some() {
            let mut piece = String::new();
            let mut units: u64 = 0;
            for g in line.graphemes(true) {
                let w = units_of(g);
                if !piece.is_empty() && !fits(units + w) {
                    out.push(TextLine { text: std::mem::take(&mut piece), direction });
                    units = 0;
                    if out.len() > MAX_WRAP_LINES {
                        return;
                    }
                }
                piece.push_str(g);
                units += w;
            }
            line = piece;
            line_units = units;
        }
        if out.len() > MAX_WRAP_LINES {
            return;
        }
    }
    out.push(TextLine { text: line, direction });
}

/// One paragraph of [`wrap_lines`] whose width is not a sum of character widths (shaped Arabic,
/// right-to-left reordering or bidi controls), measuring each candidate line as drawn.
fn wrap_measured_paragraph(para: &str, fits: &impl Fn(&str) -> bool, direction: TextDirection, out: &mut Vec<TextLine>) {
    let mut line = String::new();
    for word in para.split(' ') {
        if !line.is_empty() {
            let candidate = format!("{line} {word}");
            if fits(&candidate) {
                line = candidate;
                continue;
            }
            out.push(TextLine { text: std::mem::take(&mut line), direction });
        }
        line = if fits(word) { word.to_string() } else { break_measured_word(word, fits, direction, out) };
        if out.len() > MAX_WRAP_LINES {
            return;
        }
    }
    out.push(TextLine { text: line, direction });
}

/// Cuts `word` into the longest grapheme prefixes that fit (at least one grapheme each), pushes
/// all but the last to `out` and returns the last. Each cut gallops from one grapheme, so it
/// measures prefixes about as long as the piece rather than the rest of the word.
fn break_measured_word(word: &str, fits: &impl Fn(&str) -> bool, direction: TextDirection, out: &mut Vec<TextLine>) -> String {
    let ends: Vec<usize> = word.grapheme_indices(true).map(|(i, g)| i + g.len()).collect();
    let (mut start, mut first) = (0, 0);
    loop {
        let len = ends.len().saturating_sub(first);
        let end = |count: usize| ends.get(first + count.saturating_sub(1)).copied().unwrap_or(word.len());
        let fits_prefix = |count: usize| fits(word.get(start..end(count)).unwrap_or_default());
        let (mut fit, mut over, mut probe) = (1, len + 1, 2);
        while fit < len {
            let count = probe.min(len);
            if fits_prefix(count) {
                fit = count;
                probe = count.saturating_mul(2);
            } else {
                over = count;
                break;
            }
        }
        if fit >= len {
            return word.get(start..).unwrap_or_default().to_string();
        }
        while over - fit > 1 {
            let mid = fit + (over - fit) / 2;
            if fits_prefix(mid) {
                fit = mid;
            } else {
                over = mid;
            }
        }
        let cut = end(fit);
        out.push(TextLine { text: word.get(start..cut).unwrap_or_default().to_string(), direction });
        start = cut;
        first += fit;
        if out.len() > MAX_WRAP_LINES {
            return word.get(start..).unwrap_or_default().to_string();
        }
    }
}

/// Advance widths (1/2048 em) of Calibri regular's printable ASCII characters (U+0020..=U+007E):
/// published font metrics, measured facts with no font file involved. Excel wraps Calibri text at
/// these widths, which are narrower than the printed stand-in's, capitals and digits most of all.
const CALIBRI_ASCII: [u16; 95] = [
    463, 548, 821, 1038, 1038, 1464, 1397, 452, 621, 621, 1038, 1038, 511, 627, 517, 792, // ' '../
    1038, 1038, 1038, 1038, 1038, 1038, 1038, 1038, 1038, 1038, 548, 548, 1038, 1038, 1038, 949, // 0..?
    1757, 1185, 1114, 1092, 1260, 1000, 941, 1292, 1276, 516, 653, 1064, 861, 1751, 1322, 1356, // @..O
    1058, 1378, 1112, 941, 998, 1314, 1162, 1822, 1063, 998, 959, 627, 792, 627, 1038, 1038, // P.._
    585, 981, 1076, 866, 1076, 1019, 625, 964, 1076, 470, 490, 931, 470, 1636, 1076, 1080, // `..o
    1076, 1076, 714, 801, 686, 1076, 925, 1464, 887, 927, 809, 638, 948, 638, 1038, // p..~
];

/// Whole-pixel advances (at 100 %, 96 dpi) of regular Calibri 11 (a 15 px em) for printable ASCII
/// (U+0020..=U+007E): the screen-hinted widths Excel wraps this text at, measured from Excel's
/// wrapped line counts (the hyphen's 5 px is fitted from counts of hyphenated text).
const CALIBRI_11_PX: [u8; 95] = [
    3, 5, 6, 7, 7, 11, 10, 3, 5, 5, 7, 7, 4, 5, 4, 6, // ' '../
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 4, 4, 7, 7, 7, 7, // 0..?
    13, 9, 8, 8, 9, 7, 7, 9, 9, 4, 5, 8, 6, 12, 10, 10, // @..O
    8, 10, 8, 7, 7, 9, 9, 13, 8, 7, 7, 5, 6, 5, 7, 7, // P.._
    4, 7, 8, 6, 8, 8, 5, 7, 8, 4, 4, 7, 4, 12, 8, 8, // `..o
    8, 8, 5, 6, 5, 8, 7, 11, 7, 7, 6, 5, 7, 5, 7, // p..~
];

/// [`CALIBRI_11_PX`] for bold Calibri 11, measured the same way (wider than regular in `"`, `'`, `` ` ``,
/// G, M, U, W and Y, among others); space and the hyphen were not measured and keep the regular widths.
const CALIBRI_11_BOLD_PX: [u8; 95] = [
    3, 5, 7, 7, 7, 11, 11, 4, 5, 5, 7, 7, 4, 5, 4, 6, // ' '../
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 4, 4, 7, 7, 7, 7, // 0..?
    13, 9, 8, 8, 9, 7, 7, 10, 9, 4, 5, 8, 6, 13, 10, 10, // @..O
    8, 10, 8, 7, 7, 10, 9, 14, 8, 8, 7, 5, 6, 5, 7, 7, // P.._
    5, 7, 8, 6, 8, 8, 5, 7, 8, 4, 4, 7, 4, 12, 8, 8, // `..o
    8, 8, 5, 6, 5, 8, 7, 11, 7, 7, 6, 5, 7, 5, 7, // p..~
];

/// Whole-pixel advances (at 100 %, 96 dpi) of italic Calibri 11 (a 15 px em) for printable ASCII
/// (U+0020..=U+007E), measured from Excel's wrapped line counts; space and the hyphen were not
/// measured (space as regular, the hyphen its linear width rounded).
const CALIBRI_11_ITALIC_PX: [u8; 95] = [
    3, 5, 6, 8, 8, 12, 10, 3, 5, 5, 8, 8, 4, 5, 4, 6, // ' '../
    8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 4, 4, 8, 8, 8, 8, // 0..?
    13, 9, 8, 8, 9, 8, 8, 9, 9, 4, 5, 8, 6, 13, 10, 10, // @..O
    8, 10, 8, 8, 8, 10, 9, 13, 8, 8, 8, 5, 6, 5, 8, 8, // P.._
    4, 8, 8, 6, 8, 8, 5, 8, 8, 3, 4, 8, 3, 12, 8, 8, // `..o
    8, 8, 5, 6, 5, 8, 8, 12, 8, 8, 6, 5, 8, 5, 8, // p..~
];

/// Whole-pixel advances (at 100 %, 96 dpi) of regular Calibri 10 (a 13 px em) for printable ASCII
/// (U+0020..=U+007E), measured from Excel's wrapped line counts; space and the hyphen were not
/// measured (their linear widths rounded).
const CALIBRI_10_PX: [u8; 95] = [
    3, 4, 5, 6, 7, 9, 9, 3, 4, 4, 6, 6, 3, 4, 3, 5, // ' '../
    7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 3, 3, 6, 6, 6, 6, // 0..?
    12, 7, 7, 7, 8, 6, 6, 8, 8, 4, 4, 7, 5, 11, 8, 9, // @..O
    7, 9, 7, 6, 6, 8, 7, 12, 7, 6, 6, 4, 5, 4, 6, 6, // P.._
    4, 7, 7, 6, 7, 6, 4, 6, 7, 4, 4, 6, 4, 10, 7, 7, // `..o
    7, 7, 5, 6, 4, 7, 6, 9, 6, 6, 5, 4, 6, 4, 6, // p..~
];

/// Whole-pixel advances (at 100 %, 96 dpi) of regular Calibri 12 (a 16 px em) for printable ASCII
/// (U+0020..=U+007E), measured from Excel's wrapped line counts; space and the hyphen were not
/// measured (their linear widths rounded).
const CALIBRI_12_PX: [u8; 95] = [
    4, 5, 6, 8, 8, 11, 11, 4, 5, 5, 8, 8, 4, 5, 4, 6, // ' '../
    8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 4, 4, 8, 8, 8, 7, // 0..?
    14, 9, 9, 9, 10, 8, 7, 10, 10, 4, 5, 8, 7, 13, 10, 11, // @..O
    8, 11, 9, 7, 8, 10, 9, 14, 8, 8, 8, 5, 6, 5, 8, 8, // P.._
    5, 8, 8, 7, 8, 8, 5, 8, 8, 4, 4, 7, 4, 13, 8, 8, // `..o
    8, 8, 5, 7, 5, 8, 7, 11, 7, 7, 6, 5, 7, 5, 8, // p..~
];

/// Pixels (at 100 %) of a cell's width that wrapped text with the linear Calibri table does not use:
/// fitted to Excel's wrapped line counts of Calibri text in columns of 49 to 208 px.
const MEASURED_WRAP_MARGIN_PX: f32 = 7.25;

/// The cell font's own measured advances.
#[derive(Clone, Copy)]
enum Metrics {
    /// Linear advances (1/2048 em) and the em in printed points.
    Linear(&'static [u16; 95], f32),
    /// Whole-pixel advances at 100 %, the table's em in pixels and printed points per pixel.
    Pixel(&'static [u8; 95], f32, f32),
}

/// How a cell's folded text is measured for wrapping: the printed stand-in's advance widths, or a
/// measured table of the cell font's own widths at the size a 96 dpi screen renders it.
#[derive(Clone, Copy)]
pub(super) struct CellWrap {
    font: Font,
    /// Printed size in points.
    size: f32,
    /// The cell font's own ASCII advances.
    table: Option<Metrics>,
}

impl CellWrap {
    /// The measure for text in style `st` printed at `scale`.
    pub(super) fn new(st: &Style, scale: f32) -> Self {
        let size = st.font.size.clamp(1.0, 409.0);
        let calibri = st.font.name.trim().eq_ignore_ascii_case("calibri");
        let em_px = (size * 4.0 / 3.0).round().max(1.0);
        let pixel: Option<&'static [u8; 95]> = match (em_px as u32, st.font.bold, st.font.italic) {
            (13, false, false) => Some(&CALIBRI_10_PX),
            (15, false, false) => Some(&CALIBRI_11_PX),
            (15, true, false) => Some(&CALIBRI_11_BOLD_PX),
            (15, false, true) => Some(&CALIBRI_11_ITALIC_PX),
            (16, false, false) => Some(&CALIBRI_12_PX),
            _ => None,
        };
        let table = match (calibri, pixel) {
            (true, Some(t)) => Some(Metrics::Pixel(t, em_px, super::PX_TO_PT * scale)),
            (true, None) if !st.font.bold && !st.font.italic => Some(Metrics::Linear(&CALIBRI_ASCII, em_px * 0.75 * scale)),
            _ => None,
        };
        Self { font: font_for(st), size: size * scale, table }
    }

    /// Width of `c` in printed points.
    fn width(&self, c: char) -> f32 {
        let i = (c as usize).wrapping_sub(0x20);
        match self.table {
            Some(Metrics::Linear(table, em)) => match table.get(i) {
                Some(&u) => f32::from(u) * em / 2048.0,
                None => f32::from(self.font.char_width(c)) * em / 1000.0,
            },
            Some(Metrics::Pixel(table, em_px, pt_per_px)) => match table.get(i) {
                Some(&u) => f32::from(u) * pt_per_px,
                // Characters outside the table: the stand-in's widths at the table's em.
                None => f32::from(self.font.char_width(c)) * em_px * pt_per_px / 1000.0,
            },
            None => f32::from(self.font.char_width(c)) * self.size / 1000.0,
        }
    }

    /// Printed points the text may use in a column `col_pt` printed points wide, `k` points a pixel.
    pub(super) fn usable_pt(&self, col_pt: f32, k: f32) -> f32 {
        let col_px = if k > 0.0 { col_pt / k } else { 0.0 };
        self.usable_px(col_px) * k
    }

    /// Unscaled pixels the text may use in a column `col_px` wide (at 100 %, before indent).
    pub(super) fn usable_px(&self, col_px: f32) -> f32 {
        match self.table {
            // A fit, not a documented rule: floor(0.97 * W - 4.7) reproduces Excel's measured wrapped
            // line counts in columns of 49 to 210 px (any constant in 4.6..4.8 fits as well).
            // `col_px` is rounded to 1/1000 px first so a width recovered from scaled points floors
            // the same way.
            Some(Metrics::Pixel(..)) => {
                let w = (f64::from(col_px) * 1000.0).round() / 1000.0;
                (((97.0 * w - 470.0) / 100.0 + 1e-9).floor().max(0.0)) as f32
            }
            Some(Metrics::Linear(..)) => col_px - MEASURED_WRAP_MARGIN_PX,
            None => col_px - 2.0 * PAD_PX,
        }
    }
}

/// Wraps a cell's folded text to `width` points the way Excel breaks cell text: a line breaks
/// after a run of spaces (which hang past the edge and are not printed at its end) or after a
/// hyphen; a word longer than the line breaks between characters (each piece at least one
/// character); a line feed always breaks. Each character is measured once.
pub(super) fn wrap_cell_lines(text: &str, m: &CellWrap, width: f32) -> Vec<String> {
    let width = f64::from(width);
    let mut out = Vec::new();
    for para in text.split('\n') {
        let chars: Vec<char> = para.chars().collect();
        // prefix[i] = width of chars[..i].
        let mut prefix = Vec::with_capacity(chars.len() + 1);
        let mut sum = 0.0f64;
        prefix.push(sum);
        for &c in &chars {
            sum += f64::from(m.width(c));
            prefix.push(sum);
        }
        let span = |a: usize, b: usize| prefix.get(b).copied().unwrap_or(sum) - prefix.get(a).copied().unwrap_or(sum);
        let piece = |a: usize, b: usize, trim: bool| -> String {
            let s: String = chars.get(a..b).unwrap_or_default().iter().collect();
            if trim { s.trim_end_matches(' ').to_string() } else { s }
        };
        let mut start = 0usize;
        // The last break opportunity on the line: the next line starts after it.
        let mut brk: Option<usize> = None;
        for (i, &c) in chars.iter().enumerate() {
            if c == ' ' {
                brk = Some(i + 1);
                continue;
            }
            // A '-' that crosses the edge hangs on the line, like a trailing space (Excel); only
            // the first character past the edge may hang.
            let hangs = c == '-' && span(start, i) <= width;
            if i > start && !hangs && span(start, i + 1) > width {
                if let Some(b) = brk.filter(|&b| b > start) {
                    out.push(piece(start, b, true));
                    start = b;
                }
                if i > start && span(start, i + 1) > width {
                    out.push(piece(start, i, true));
                    start = i;
                }
                brk = None;
                if out.len() > MAX_WRAP_LINES {
                    return out;
                }
            }
            if c == '-' {
                brk = Some(i + 1);
            }
        }
        out.push(piece(start, chars.len(), false));
        if out.len() > MAX_WRAP_LINES {
            return out;
        }
    }
    out
}

/// Lines the folded (wrapped, justified or distributed) text of cell `c` with style `st` takes
/// when printed at 100 % in its own column: its displayed text wrapped by [`wrap_cell_lines`] to
/// the width [`draw_text`] gives it (explicit line breaks always break). `Some(0)` when the cell
/// prints no value; `None` for rotated or stacked text, whose height the row fit does not model.
pub(crate) fn folded_line_count(wb: &gridcraft_model::Workbook, sh: &Sheet, c: CellRef, st: &Style) -> Option<usize> {
    folded_line_count_at(wb, sh, c, st, sh.col_width(c.col))
}

/// [`folded_line_count`] laid out in a column `width_px` wide instead of the column's shown width
/// (the .xlsx open re-fit measures a hidden column at its stored width).
pub(crate) fn folded_line_count_at(wb: &gridcraft_model::Workbook, sh: &Sheet, c: CellRef, st: &Style, width_px: f32) -> Option<usize> {
    let v = crate::display::displayed_value(sh.value(c));
    if v.is_empty() || (!sh.show_zeros && v.as_f64() == Some(0.0)) {
        return Some(0);
    }
    if st.align.rotation != 0 {
        return None;
    }
    // A number in a format prints on one line (General shortens it to fit, others show #).
    if matches!(v, Value::Number(_)) && !sh.show_formulas {
        return Some(1);
    }
    let mut text = if sh.show_formulas { crate::display::cell_text(wb, sh, c) } else { crate::display::value_text_as(wb, &v, st.num_fmt.as_str()) };
    crate::display::truncate_displayed(&mut text);
    if text.is_empty() {
        return Some(0);
    }
    let k = super::PX_TO_PT;
    let m = CellWrap::new(st, 1.0);
    let size = st.font.size.clamp(1.0, 409.0);
    let indent = f32::from(st.align.indent) * indent_level_pt(wb);
    let avail = (m.usable_px(width_px) * k - indent).max(0.0);
    Some(wrap_cell_lines(&text, &m, avail.max(size)).len())
}

pub(super) fn font_for(style: &Style) -> Font {
    Font::styled(Font::family_for(&style.font.name), style.font.bold, style.font.italic)
}

/// Space advance (em) of common Normal style fonts whose printed stand-in has a different space.
const SPACE_EM: [(&str, f32); 3] = [("calibri", 0.2261), ("arial", 0.2778), ("times new roman", 0.25)];

/// Width in points of one indent level: 3 spaces of the workbook's Normal style font at its size
/// (ECMA-376 Part 1, 18.8.1 `alignment/@indent`).
fn indent_level_pt(wb: &gridcraft_model::Workbook) -> f32 {
    let normal = wb.styles.get(gridcraft_model::StyleId::DEFAULT);
    let size = normal.font.size.clamp(1.0, 409.0);
    let name = normal.font.name.trim();
    let em = SPACE_EM
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|&(_, em)| em)
        .unwrap_or_else(|| gridcraft_pdf::text_width(font_for(normal), size, " ") / size);
    3.0 * em * size
}

fn text_direction(order: ReadingOrder) -> TextDirection {
    match order {
        ReadingOrder::Context => TextDirection::Context,
        ReadingOrder::LeftToRight => TextDirection::LeftToRight,
        ReadingOrder::RightToLeft => TextDirection::RightToLeft,
    }
}

/// The alignment a cell is laid out with before a right-to-left sheet is mirrored. Explicit Left
/// and Right are swapped there, as in the grid, so they print on the side the user chose.
pub(super) fn text_align(align: HAlign, value: &Value, direction: TextDirection, right_to_left_sheet: bool) -> HAlign {
    match align {
        HAlign::General => match value {
            Value::Number(_) => HAlign::Right,
            Value::Bool(_) | Value::Error(_) => HAlign::Center,
            _ if direction == TextDirection::RightToLeft && !right_to_left_sheet => HAlign::Right,
            _ => HAlign::Left,
        },
        HAlign::Left if right_to_left_sheet => HAlign::Right,
        HAlign::Right if right_to_left_sheet => HAlign::Left,
        HAlign::CenterAcross | HAlign::Distributed => HAlign::Center,
        HAlign::Justify | HAlign::Fill => HAlign::Left,
        other => other,
    }
}

/// Is a cell free for text to overflow into?
pub(super) fn empty_for_overflow(sh: &Sheet, c: CellRef, merges: &[RangeRef]) -> bool {
    sh.value_ref(c).is_none_or(|v| v.is_empty()) && !merges.iter().any(|m| m.contains(c))
}

fn extend_text_bounds(sh: &Sheet, c: CellRef, merges: &[RangeRef], k: f32, need: f32, align: HAlign, bounds: (f32, f32)) -> (f32, f32) {
    let (mut clip_l, mut clip_r) = bounds;
    let grow = |dir: i64, mut remaining: f32| -> f32 {
        let mut ext = 0.0;
        let mut col = c.col as i64 + dir;
        while remaining > 0.0 && col >= 0 && col < MAX_COLS as i64 {
            let nc = CellRef::new(c.row, col as u32);
            if !empty_for_overflow(sh, nc, merges) {
                break;
            }
            let width = sh.col_width(nc.col) * k;
            ext += width;
            remaining -= width;
            col += dir;
            if ext > 20_000.0 {
                break;
            }
        }
        ext
    };
    match align {
        HAlign::Right => clip_l -= grow(-1, need),
        HAlign::Center => {
            clip_l -= grow(-1, need / 2.0);
            clip_r += grow(1, need / 2.0);
        }
        _ => clip_r += grow(1, need),
    }
    (clip_l, clip_r)
}

/// The last column the text of `c` runs into to its right when printed at page scale `scale`
/// (`k` points per sheet pixel), by the same rule [`draw_text`] clips it with: single-line text
/// (not a number) wider than its cell spills over the empty cells to its right, up to the first
/// non-empty one. Wrapped, justified, distributed, shrunk-to-fit, filled, right-aligned, upright
/// and merged cells, and Center Across Selection runs, stay in place (`None`), and so does centred
/// text whose left neighbour (same row) is not empty: Excel's printed range gains no column for it.
/// The text is measured only when the right neighbour is empty, so a sheet of short or packed text
/// costs one lookup per cell.
/// non-empty one. Wrapped, shrunk-to-fit, filled, right-aligned, upright and merged cells, and
/// Center Across Selection runs, stay in place (`None`), and so does centred text whose left
/// neighbour (same row) is not empty: Excel's printed range gains no column for it. The text is
/// measured only when the right neighbour is empty, so a sheet of short or packed text costs one lookup per cell.
/// Greek and Cyrillic use the Latin-width approximation in [`spilling_text`] for pagination.
/// `fonts` remembers the printed font of the style last measured (cells in a run share styles).
pub(super) fn right_overflow_end(
    wb: &gridcraft_model::Workbook,
    sh: &Sheet,
    (c, cell): (CellRef, &gridcraft_model::Cell),
    merges: &[RangeRef],
    (k, scale): (f32, f32),
    fonts: &mut Option<(gridcraft_model::StyleId, Font)>,
) -> Option<u32> {
    let right = spill_candidate(sh, (c, cell))?;
    let (need, h_align) = spilling_text(wb, sh, (c, cell), merges, (k, scale), fonts)?;
    if h_align == HAlign::Center && c.col > 0 && !empty_for_overflow(sh, CellRef::new(c.row, c.col - 1), merges) {
        return None;
    }
    // Columns print wider than they draw on screen (Excel's printed column width, see
    // `layout::print_col_scale`) while text prints at its font size, so the reach is measured
    // against the printed column widths.
    let cs = super::layout::printed_col_scale(wb);
    let w = sh.col_width(c.col) * k * cs;
    let over = need - w;
    if over <= 0.0 || merges.iter().any(|m| m.contains(c) || m.contains(right)) {
        return None;
    }
    let mut remaining = if h_align == HAlign::Center { over / 2.0 } else { over };
    // Text running past the cell edge by only a few points does not widen the printed range.
    const MIN_PRINTED_SPILL_PT: f32 = 6.0;
    if remaining < MIN_PRINTED_SPILL_PT {
        return None;
    }
    let (mut col, mut ext, mut last) = (c.col + 1, 0.0f32, None);
    while remaining > 0.0 && col < MAX_COLS && ext <= 20_000.0 {
        let nc = CellRef::new(c.row, col);
        if !empty_for_overflow(sh, nc, merges) {
            break;
        }
        let width = sh.col_width(col) * k * cs;
        ext += width;
        remaining -= width;
        last = Some(col);
        col += 1;
    }
    last
}

/// How far (points from the cell's left edge, at page scale `k`) the text of `c` reaches when
/// its column is printed cut to `cut` points (a column wider than the page): left-aligned,
/// single-line, unrotated text wider than the cut runs on over the empty cells to its right, up
/// to the first non-empty one. Centred text is laid out centred on the cut (not on the whole
/// column), so it reaches `cut / 2 + need / 2`, limited the same way. `None` when the text stays
/// within the cut or cannot run on.
pub(super) fn cut_text_reach(
    wb: &gridcraft_model::Workbook,
    sh: &Sheet,
    (c, cell): (CellRef, &gridcraft_model::Cell),
    merges: &[RangeRef],
    (k, scale): (f32, f32),
    cut: f32,
    fonts: &mut Option<(gridcraft_model::StyleId, Font)>,
) -> Option<f32> {
    let right = spill_candidate(sh, (c, cell))?;
    if wb.styles.get(cell.style).align.rotation != 0 || merges.iter().any(|m| m.contains(c) || m.contains(right)) {
        return None;
    }
    let (need, h_align) = spilling_text(wb, sh, (c, cell), merges, (k, scale), fonts)?;
    let need = match h_align {
        HAlign::Left => need,
        HAlign::Center => cut / 2.0 + need / 2.0,
        _ => return None,
    };
    if need.is_nan() || need <= cut + 0.01 {
        return None;
    }
    let (mut reach, mut col) = (cut, c.col + 1);
    while reach < need && col < MAX_COLS && reach - cut <= 20_000.0 {
        if !empty_for_overflow(sh, CellRef::new(c.row, col), merges) {
            break;
        }
        reach += sh.col_width(col) * k;
        col += 1;
    }
    Some(need.min(reach)).filter(|r| *r > cut + 0.01)
}

/// The cell right of `c` when `c` holds non-numeric text that could run over it: that cell is
/// empty and inside the grid.
fn spill_candidate(sh: &Sheet, (c, cell): (CellRef, &gridcraft_model::Cell)) -> Option<CellRef> {
    let value = &cell.value;
    if value.is_empty() || matches!(value, Value::Number(_)) || c.col + 1 >= MAX_COLS {
        return None;
    }
    let right = CellRef::new(c.row, c.col + 1);
    if sh.value_ref(right).is_some_and(|v| !v.is_empty()) {
        return None;
    }
    Some(right)
}

/// The printed width (points at page scale `k`, padding and indent included) and alignment of
/// the single-line text of `c`, when that text may spill past its cell: not folded (wrapped,
/// justified or distributed, [`gridcraft_model::Alignment::folds`]), shrunk, filled, upright,
/// right-aligned or a Center Across Selection run.
/// the single-line text of `c`, when that text may spill past its cell: not wrapped, shrunk,
/// filled, upright, right-aligned or a Center Across Selection run.
/// For pagination, Greek (U+0370–U+03FF) and Cyrillic (U+0400–U+052F) use the stand-in's
/// lowercase `o` advance, scaled like ASCII by [`latin_width_ratio`]. Other characters keep
/// their existing advances, including full-width CJK; drawing metrics are unchanged.
fn spilling_text(
    wb: &gridcraft_model::Workbook,
    sh: &Sheet,
    (c, cell): (CellRef, &gridcraft_model::Cell),
    merges: &[RangeRef],
    (k, scale): (f32, f32),
    fonts: &mut Option<(gridcraft_model::StyleId, Font)>,
) -> Option<(f32, HAlign)> {
    let value = &cell.value;
    let sid = cell.style;
    let st = wb.styles.get(sid);
    let a = &st.align;
    if a.folds() || a.shrink || a.h == HAlign::Fill || a.rotation.abs() == 90 {
        return None;
    }
    let h_align = text_align(a.h, value, TextDirection::Auto, false);
    if h_align == HAlign::Right {
        return None;
    }
    if a.h == HAlign::CenterAcross && center_across_width(&wb.styles, sh, c, merges) > 0.0 {
        return None;
    }
    // Plain text in a General cell is measured where it lies; anything else is formatted first.
    let code = st.num_fmt.as_str();
    let formatted;
    let text: &str = match value {
        Value::Text(t) if !sh.show_formulas && (code == "General" || code == "@") => crate::display::displayed_prefix(t),
        _ => {
            let v = crate::display::displayed_value(value.clone());
            let mut t = if sh.show_formulas { crate::display::cell_text(wb, sh, c) } else { crate::display::value_text_as(wb, &v, code) };
            crate::display::truncate_displayed(&mut t);
            formatted = t;
            &formatted
        }
    };
    if text.is_empty() {
        return None;
    }
    let size = st.font.size.clamp(1.0, 409.0) * scale;
    let font = match *fonts {
        Some((id, f)) if id == sid => f,
        _ => {
            let f = font_for(st);
            *fonts = Some((sid, f));
            f
        }
    };
    // Line breaks print as spaces (as in `draw_text`).
    let width_of = |ch: char| u64::from(font.char_width(if ch == '\n' || ch == '\r' { ' ' } else { ch }));
    let (latin, other) = text.chars().fold((0u64, 0u64), |(latin, other), ch| {
        if matches!(ch, '\u{0370}'..='\u{03ff}' | '\u{0400}'..='\u{052f}') {
            (latin + u64::from(font.char_width('o')), other)
        } else if ch.is_ascii() {
            (latin + width_of(ch), other)
        } else {
            (latin, other + width_of(ch))
        }
    });
    let tw = (latin as f32 * latin_width_ratio(&st.font.name, font) + other as f32) * size / 1000.0;
    let indent = if a.indent == 0 { 0.0 } else { f32::from(a.indent) * indent_level_pt(wb) };
    Some((tw + 2.0 * PAD_PX * k + indent, h_align))
}

/// Width of `text` at `size` with its ASCII characters scaled by `ratio` ([`latin_width_ratio`]).
fn scaled_width(font: Font, size: f32, text: &str, ratio: f32) -> f32 {
    let (latin, other) = text.chars().fold((0u64, 0u64), |(latin, other), ch| {
        let cw = u64::from(font.char_width(ch));
        if ch.is_ascii() { (latin + cw, other) } else { (latin, other + cw) }
    });
    (latin as f32 * ratio + other as f32) * size / 1000.0
}

/// How much wider (or narrower) the named font's Latin text prints than its stand-in's metrics
/// give: the ratio of their digit advances. Excel prints Calibri text at Calibri's own widths,
/// about 9% narrower than the sans-serif stand-in's, and the cells it runs over are sized by
/// those widths too. 1 for a font whose digit advance is not known.
fn latin_width_ratio(name: &str, font: Font) -> f32 {
    let stand_in = f32::from(font.char_width('0')) / 1000.0;
    match super::layout::digit_em(name) {
        Some(em) if stand_in > 0.0 => (em / stand_in).clamp(0.5, 2.0),
        _ => 1.0,
    }
}

/// Unscaled width of the empty Center Across Selection cells right of `c`, which its text is centred over too.
pub(super) fn center_across_width(styles: &StyleTable, sh: &Sheet, c: CellRef, merges: &[RangeRef]) -> f32 {
    let mut ext = 0.0;
    let mut col = c.col + 1;
    while col < MAX_COLS && ext < 20_000.0 {
        let nc = CellRef::new(c.row, col);
        if !empty_for_overflow(sh, nc, merges) || styles.get(sh.style_id(nc)).align.h != HAlign::CenterAcross {
            break;
        }
        ext += sh.col_width(col);
        col += 1;
    }
    ext
}

pub(super) struct TextPlacement<'a> {
    pub cell: CellRef,
    pub look: &'a Look,
    pub rect: (f32, f32, f32, f32),
    pub merged: bool,
    pub merges: &'a [RangeRef],
    pub limits: (f32, f32),
}

/// Size and left edge of a number `tw` wide at `size` inside `room` starting at `x0`: centred
/// when it fits, else drawn smaller to fill the room.
fn fit_number(tw: f32, size: f32, room: f32, x0: f32) -> (f32, f32) {
    if tw > room { ((size * room / tw).max(0.1), x0) } else { (size, x0 + (room - tw) / 2.0) }
}

/// Baseline of the first of `n` lines of height `line_h` in a cell `(y, h)` tall, placed by
/// its vertical alignment. `extents` is the lines' measured (ascent, descent), when known.
fn first_baseline(v: VAlign, extents: Option<(f32, f32)>, (y, h): (f32, f32), pad: f32, size: f32, n: f32, line_h: f32) -> f32 {
    if let Some((ascent, descent)) = extents {
        match v {
            VAlign::Top => y + pad + ascent,
            VAlign::Center | VAlign::Justify | VAlign::Distributed => y + (h - (n - 1.0) * line_h - ascent - descent) / 2.0 + ascent,
            VAlign::Bottom => y + h - pad - descent - (n - 1.0) * line_h,
        }
    } else {
        match v {
            VAlign::Top => y + pad + size * 0.8,
            VAlign::Center | VAlign::Justify | VAlign::Distributed => y + (h - n * line_h) / 2.0 + line_h * 0.5 + size * 0.33,
            VAlign::Bottom => y + h - pad - size * 0.22 - (n - 1.0) * line_h,
        }
    }
}

/// Stacked text places its block as ordinary text does, with Justify and Distributed at the top.
fn stacked_v_align(v: VAlign) -> VAlign {
    match v {
        VAlign::Justify | VAlign::Distributed => VAlign::Top,
        other => other,
    }
}

/// How a cell's text is set: its font, size and colour, padding and indent, line pitch and
/// measured (ascent, descent).
struct StackedMetrics {
    font: Font,
    size: f32,
    pad: f32,
    indent: f32,
    line_h: f32,
    extents: Option<(f32, f32)>,
    color: [u8; 3],
    direction: TextDirection,
}

/// Vertical stacked text: one upright grapheme per line at the wrapped-line pitch, the block
/// placed by the vertical alignment and each glyph centred unless Left / Right.
fn draw_stacked(pg: &mut Page, b: &Block, st: &Style, lines: &[TextLine], (x, y, w, h): (f32, f32, f32, f32), m: &StackedMetrics) {
    let StackedMetrics { font, size, pad, indent, line_h, extents, color, direction } = *m;
    let stacked: String = lines.iter().map(|line| line.text.as_str()).collect();
    let chars = crate::display::stacked_graphemes(&stacked, 500);
    let n = chars.len().max(1) as f32;
    let top = first_baseline(stacked_v_align(st.align.v), extents, (y, h), pad, size, n, line_h);
    for (i, ch) in chars.into_iter().enumerate() {
        let yy = top + i as f32 * line_h;
        if yy - size > y + h || yy < y - line_h {
            continue;
        }
        let cw = gridcraft_pdf::text_width(font, size, ch);
        let cx = match st.align.h {
            HAlign::Left => x + pad + indent,
            HAlign::Right => x + w - pad - cw - indent,
            _ => x + (w - cw) / 2.0,
        };
        pg.text_with_direction(Point::new(b.text_x(cx, cw), yy), size, font, color, ch, direction);
    }
}

pub(super) fn draw_text(pg: &mut Page, b: &Block, placement: TextPlacement<'_>) {
    let TextPlacement { cell: c, look: l, rect, merged, merges, limits } = placement;
    let (x, y, w, h) = rect;
    let sh = b.sh;
    let wb = b.wb;
    // Only the characters the cell displays are laid out and printed.
    let v = crate::display::displayed_value(sh.value(c));
    if v.is_empty() || l.cf.as_ref().is_some_and(|cf| cf.hide_value) {
        return;
    }
    if !sh.show_zeros && v.as_f64() == Some(0.0) {
        return;
    }
    let st = &l.style;
    let mut size = st.font.size.clamp(1.0, 409.0) * b.scale;
    let font = font_for(st);
    let pad = PAD_PX * b.k;
    // Indent is measured in the Normal style font and is not shrunk by page scaling.
    let indent = f32::from(st.align.indent) * indent_level_pt(wb);
    let avail = (w - 2.0 * pad - indent).max(0.0);
    let code = st.num_fmt.as_str();
    let formatted = crate::display::format(&v, code, wb);
    let mut color = formatted.color.and_then(gridcraft_numfmt::FormatColor::rgb).or_else(|| rgb_of(st.font.color, wb)).unwrap_or([0, 0, 0]);
    if l.cf.as_ref().and_then(|x| x.style.as_ref()).is_some_and(|s| s.font.color != Color::Auto) {
        color = rgb_of(st.font.color, wb).unwrap_or(color);
    }
    let is_num = matches!(v, Value::Number(_));
    // Numbers are measured at the cell font's own Latin widths, as the print extent is, and may
    // use half the cell padding: Excel prints a number in full whenever its digits fit the column.
    let ratio = latin_width_ratio(&st.font.name, font);
    let num_room = (w - indent - pad).max(0.0);
    // Justified and distributed text folds as wrapped text does.
    let wrap = st.align.folds();
    let mut text = if sh.show_formulas {
        crate::display::cell_text(wb, sh, c)
    } else if code == "General"
        && let Value::Number(n) = v
    {
        // Digits counted at the cell font's own width, within the room a number may use.
        let digit = (gridcraft_pdf::text_width(font, size, "0") * ratio).max(0.1);
        let max_chars = (num_room / digit).floor().max(1.0) as usize;
        gridcraft_numfmt::format_general_fit(n, max_chars.min(11)).unwrap_or_else(|| "#".repeat(max_chars.min(255)))
    } else {
        // The look's code, which a conditional format can override (#1163).
        crate::display::value_text_as(wb, &v, code)
    };
    crate::display::truncate_displayed(&mut text);
    // Rich text runs apply where the cell shows its text as typed (a line break prints as one
    // space, the same length, so the runs still split it).
    let runs = sh.cell_runs.get(&c).filter(|_| !sh.show_formulas && matches!(&v, Value::Text(t) if **t == *text));
    if !wrap {
        text = text.replace(['\n', '\r'], " ");
    }
    if text.is_empty() {
        return;
    }
    let direction = text_direction(st.align.reading_order.unwrap_or_default()).resolve(&text);
    let mut tw = gridcraft_pdf::text_width_with_direction(font, size, &text, direction);
    if st.align.shrink && !wrap && tw > avail && tw > 0.0 {
        size = (size * avail / tw).max(1.0);
        tw = gridcraft_pdf::text_width_with_direction(font, size, &text, direction);
    }
    if is_num && !wrap && tw > avail + 0.01 && !sh.show_formulas && scaled_width(font, size, &text, ratio) > num_room + 0.01 {
        let hash = gridcraft_pdf::text_width(font, size, "#").max(0.1);
        text = "#".repeat(((avail / hash).floor().max(1.0) as usize).min(255));
        tw = gridcraft_pdf::text_width_with_direction(font, size, &text, direction);
    }
    // A number that fits at its font's widths but whose stand-in glyphs are wider than the
    // padded room stays inside its cell: centred over the padding, else drawn smaller.
    let mut fit_x = None;
    if is_num && !wrap && tw > avail + 0.01 && tw > 0.0 {
        let (fit_size, x0) = fit_number(tw, size, (w - indent).max(0.0), x + indent);
        size = fit_size;
        fit_x = Some(x0);
    }
    let h_align = text_align(st.align.h, &v, direction, sh.right_to_left);
    let rot = st.align.rotation;
    let rotated = rot != 0 && rot != 255;
    // Text whose printed width is not a sum of character widths (shaped Arabic, right-to-left
    // reordering) wraps measured as drawn; other text wraps by the cell's character metrics.
    let measured = |text: &str| !gridcraft_pdf::width_is_char_sum(font, text, direction);
    let cell_lines = |lines: Vec<String>| -> Vec<TextLine> { lines.into_iter().map(|text| TextLine { text, direction }).collect() };
    // Rotated text wraps along its own direction: upright (±90°) text to the row height.
    let lines: Vec<TextLine> = match (wrap, rotated) {
        (true, false) => {
            let m = CellWrap::new(st, b.scale);
            let wrap_avail = (m.usable_pt(w, b.k) - indent).max(0.0);
            if measured(&text) {
                wrap_lines(&text, font, size, wrap_avail.max(size), direction)
            } else {
                cell_lines(wrap_cell_lines(&text, &m, wrap_avail.max(size)))
            }
        }
        (true, true) if rot.abs() == 90 && measured(&text) => wrap_lines(&text, font, size, (h - 2.0 * pad).max(size), direction),
        (true, true) if rot.abs() == 90 => cell_lines(wrap_cell_lines(&text, &CellWrap::new(st, b.scale), (h - 2.0 * pad).max(size))),
        (true, true) => vec![TextLine { text: text.lines().next().unwrap_or_default().to_string(), direction }],
        (false, _) => vec![TextLine { text, direction }],
    };
    let extents = lines
        .iter()
        .filter_map(|line| pg.text_vertical_extents_with_direction(font, size, &line.text, line.direction))
        .reduce(|a, b| (a.0.max(b.0), a.1.max(b.1)))
        .map(|(ascent, descent)| (ascent.max(size * 0.8), descent.max(size * 0.22)));
    let line_h = extents.map_or(size * 1.2, |(ascent, descent)| (ascent + descent + size * 0.2).max(size * 1.2));
    let n = lines.len().max(1) as f32;
    let first_baseline = first_baseline(st.align.v, extents, (y, h), pad, size, n, line_h);
    // Overflow into empty neighbours (single-line text, not merged).
    // Center Across Selection spans the empty Center Across cells to its right; the text stays within that run.
    let spans = st.align.h == HAlign::CenterAcross && !wrap && !merged && rot == 0;
    let across = if spans { center_across_width(&wb.styles, sh, c, merges) * b.k } else { 0.0 };
    let (mut clip_l, mut clip_r) = (x, x + w + across);
    if !wrap && !merged && !is_num && rot.abs() != 90 && rot != 255 && across <= 0.0 && tw + 2.0 * pad + indent > w {
        let need = tw + 2.0 * pad + indent - w;
        (clip_l, clip_r) = extend_text_bounds(sh, c, merges, b.k, need, h_align, (clip_l, clip_r));
    }
    let clip_l = clip_l.max(limits.0);
    let clip_r = clip_r.min(limits.1);
    pg.save();
    pg.clip_rect(b.text_x(clip_l, clip_r - clip_l), y, (clip_r - clip_l).max(0.0), h);
    if rotated {
        // Rotated text: anchored at the bottom-left (upward) or top-left (downward) of the cell.
        // Wrapped lines stack rightward for upward text and leftward for downward text, so
        // downward text starts its first line far enough in for the last to end at the left pad.
        let deg = (rot as f32).clamp(-90.0, 90.0);
        let angle = -deg.to_radians();
        let last = lines.len().saturating_sub(1) as f32;
        for (i, t) in lines.iter().enumerate() {
            let i = i as f32;
            let (ox, oy) = if deg > 0.0 {
                (x + pad + extents.map_or(size * 0.8, |e| e.0) * deg.to_radians().sin() + i * line_h, y + h - pad)
            } else {
                (x + pad + (last - i) * line_h, y + pad + extents.map_or(size * 0.8, |e| e.0))
            };
            let tw = gridcraft_pdf::text_width_with_direction(font, size, &t.text, t.direction);
            let (sn, cs) = angle.sin_cos();
            let (ascent, descent) = extents.unwrap_or((size * 0.8, size * 0.22));
            let ox = if sh.right_to_left { b.mirror_axis - ox - tw * cs - (ascent - descent) * sn } else { ox };
            pg.text_rotated_with_direction(Baseline { origin: Point::new(ox, oy), angle }, size, font, color, &t.text, t.direction);
        }
        pg.restore();
        return;
    }
    if rot == 255 {
        let metrics = StackedMetrics { font, size, pad, indent, line_h, extents, color, direction };
        draw_stacked(pg, b, st, &lines, rect, &metrics);
        pg.restore();
        return;
    }
    // One line drawn run by run, each in the cell's font with the run's properties over it.
    let unscaled = size == st.font.size.clamp(1.0, 409.0) * b.scale;
    if !wrap
        && fit_x.is_none()
        && unscaled
        && direction != TextDirection::RightToLeft
        && let [line] = lines.as_slice()
        && let Some(parts) = runs.and_then(|r| gridcraft_model::split_runs(&line.text, r))
    {
        draw_runs(pg, b, &parts, (st, color, b.scale), (x, w, across, pad, indent, h_align), first_baseline);
        pg.restore();
        return;
    }
    for (i, line) in lines.iter().enumerate() {
        let lw = gridcraft_pdf::text_width_with_direction(font, size, &line.text, line.direction);
        let lx = match (fit_x, h_align) {
            (Some(fx), _) => fx,
            (None, HAlign::Right) => x + w - pad - lw - indent,
            (None, HAlign::Center) => x + (w + across - lw) / 2.0,
            (None, _) => x + pad + indent,
        };
        let ly = first_baseline + i as f32 * line_h;
        if ly - size > y + h || ly < y - line_h {
            continue;
        }
        let lx = b.text_x(lx, lw);
        pg.text_with_direction(Point::new(lx, ly), size, font, color, &line.text, line.direction);
        if st.font.underline != Underline::None {
            let uw = (size * 0.06).max(0.2);
            pg.stroke_line(lx, ly + size * 0.12, lx + lw, ly + size * 0.12, uw, color);
            if matches!(st.font.underline, Underline::Double | Underline::DoubleAccounting) {
                pg.stroke_line(lx, ly + size * 0.24, lx + lw, ly + size * 0.24, uw, color);
            }
        }
        if st.font.strike {
            pg.stroke_line(lx, ly - size * 0.3, lx + lw, ly - size * 0.3, (size * 0.06).max(0.2), color);
        }
    }
    pg.restore();
}

/// A run's text with its printed font, size, colour, underline and strikethrough.
type RunPiece<'a> = (&'a str, Font, f32, [u8; 3], Underline, bool);

/// One line of rich text runs at baseline `ly`: each piece in the cell's font with its run's
/// properties put over it (`look` is the cell style, its text colour and the print scale;
/// `place` the cell's left, width, Center Across extra width, padding, indent and alignment).
fn draw_runs(
    pg: &mut Page,
    b: &Block,
    parts: &[(&str, &gridcraft_model::RunFont)],
    look: (&Style, [u8; 3], f32),
    place: (f32, f32, f32, f32, f32, HAlign),
    ly: f32,
) {
    let (st, base_color, scale) = look;
    let (x, w, across, pad, indent, h_align) = place;
    let palette = b.wb.indexed_colors.as_deref().unwrap_or(&gridcraft_core::color::INDEXED);
    let pieces: Vec<RunPiece<'_>> = parts
        .iter()
        .map(|(piece, rf)| {
            let f = rf.over(&st.font, palette);
            let font = Font::styled(Font::family_for(&f.name), f.bold, f.italic);
            let size = f.size.clamp(1.0, 409.0) * scale;
            let color = match rf.color.as_ref().and_then(|c| c.resolve(palette)) {
                None => base_color,
                Some(c) => rgb_of(c, b.wb).unwrap_or([0, 0, 0]),
            };
            (*piece, font, size, color, f.underline, f.strike)
        })
        .collect();
    let lw: f32 = pieces.iter().map(|(t, font, size, ..)| gridcraft_pdf::text_width(*font, *size, t)).sum();
    let mut lx = match h_align {
        HAlign::Right => x + w - pad - lw - indent,
        HAlign::Center => x + (w + across - lw) / 2.0,
        _ => x + pad + indent,
    };
    for (t, font, size, color, underline, strike) in pieces {
        let pw = gridcraft_pdf::text_width(font, size, t);
        let px = b.text_x(lx, pw);
        pg.text_with_direction(Point::new(px, ly), size, font, color, t, TextDirection::LeftToRight);
        let uw = (size * 0.06).max(0.2);
        if underline != Underline::None {
            pg.stroke_line(px, ly + size * 0.12, px + pw, ly + size * 0.12, uw, color);
            if matches!(underline, Underline::Double | Underline::DoubleAccounting) {
                pg.stroke_line(px, ly + size * 0.24, px + pw, ly + size * 0.24, uw, color);
            }
        }
        if strike {
            pg.stroke_line(px, ly - size * 0.3, px + pw, ly - size * 0.3, uw, color);
        }
        lx += pw;
    }
}
