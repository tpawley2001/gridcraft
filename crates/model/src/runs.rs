//! Rich text runs of a cell (ECMA-376 Part 1, 18.4.4 `r`, 18.4.7 `rPr`): pieces of a cell's
//! text, each drawn with the cell's font overridden by the properties the run sets. The cell's
//! `Value::Text` stays the plain concatenated text; the runs live beside it in
//! [`crate::Sheet::cell_runs`] and only say how to draw (and save) pieces of it.

use serde::{Deserialize, Serialize};

use crate::style::{Color, Font, Underline, VertAlign};

/// The most runs one cell keeps; a string with more is kept as flat text.
pub const MAX_RUNS_PER_CELL: usize = 8_192;
/// The most runs one workbook keeps across all its cells; past it, cells are flat text.
pub const MAX_RUNS_PER_WORKBOOK: usize = 1 << 20;

/// A run colour as the file wrote it (ECMA-376 Part 1, 18.3.1.15 `color` attributes): every
/// attribute the element had, so a save writes back the same element.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RunColor {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub indexed: Option<u32>,
    /// `ARGB` hex as written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rgb: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tint: Option<f64>,
}

impl RunColor {
    /// The colour to draw: `auto`, then `rgb`, then `theme` (+ `tint`), then `indexed` looked up
    /// in `palette` (`RRGGBB` or `AARRGGBB`); `None` when nothing usable is set (the cell's colour
    /// shows).
    pub fn resolve(&self, palette: &[u32]) -> Option<Color> {
        if self.auto == Some(true) {
            return Some(Color::Auto);
        }
        if let Some(c) = self.rgb.as_deref().and_then(Color::from_hex) {
            return Some(c);
        }
        if let Some(t) = self.theme.and_then(|t| u8::try_from(t).ok()).filter(|t| *t <= 11) {
            let tint = self.tint.filter(|v| v.is_finite()).map(|v| (v * 1000.0).round().clamp(-1000.0, 1000.0) as i16).unwrap_or(0);
            return Some(Color::Theme(t, tint));
        }
        self.indexed.and_then(|i| palette.get(i as usize)).map(|&c| Color::Rgb(c & 0x00FF_FFFF))
    }
}

/// The properties one run sets (`rPr`); `None` is "not stated", and the cell's font shows.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RunFont {
    /// `rFont`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub charset: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<i32>,
    /// `b`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bold: Option<bool>,
    /// `i`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub italic: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strike: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outline: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condense: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extend: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<RunColor>,
    /// `sz` in points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    /// `u`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub underline: Option<Underline>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vert_align: Option<VertAlign>,
    /// `scheme`: `none`, `major` or `minor`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheme: Option<String>,
}

impl RunFont {
    /// Whether the run sets anything (a run that sets nothing is written without `rPr`).
    pub fn is_empty(&self) -> bool {
        self == &RunFont::default()
    }

    /// `base` with the properties this run sets put over it. A size that is not a positive
    /// finite number counts as unset.
    pub fn over(&self, base: &Font, palette: &[u32]) -> Font {
        let mut f = base.clone();
        if let Some(n) = self.name.as_deref().map(str::trim).filter(|n| !n.is_empty()) {
            f.name = n.to_string();
        }
        if let Some(sz) = self.size.filter(|v| v.is_finite() && *v > 0.0) {
            f.size = sz.clamp(1.0, 409.0) as f32;
        }
        if let Some(b) = self.bold {
            f.bold = b;
        }
        if let Some(i) = self.italic {
            f.italic = i;
        }
        if let Some(s) = self.strike {
            f.strike = s;
        }
        if let Some(u) = self.underline {
            f.underline = u;
        }
        if let Some(v) = self.vert_align {
            f.vert = v;
        }
        if let Some(c) = self.color.as_ref().and_then(|c| c.resolve(palette)) {
            f.color = c;
        }
        f
    }
}

/// One run: the next `len` bytes of the cell's text, drawn with `font` over the cell's font.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub len: u32,
    #[serde(default, skip_serializing_if = "RunFont::is_empty")]
    pub font: RunFont,
}

/// The runs of `old` re-based onto `new` (a fill that changed the text): unchanged leading and
/// trailing text keeps its runs, the changed middle takes the font of the first run it replaces
/// (or, when it only inserts, of the run just before the insertion point). Adjacent runs with
/// equal fonts merge. `None` when `runs` don't cover `old` exactly, or the result can't cover `new`.
pub fn filled(runs: &[Run], old: &str, new: &str) -> Option<Vec<Run>> {
    split_runs(old, runs)?;
    if old == new {
        return Some(runs.to_vec());
    }
    let prefix: usize = old.chars().zip(new.chars()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
    let room = old.len().min(new.len()) - prefix;
    let suffix: usize = old
        .chars()
        .rev()
        .zip(new.chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .scan(0usize, |acc, n| {
            *acc += n;
            (*acc <= room).then_some(n)
        })
        .sum();
    let old_mid_end = old.len() - suffix;
    // Byte spans of each run in `old`.
    let mut spans = Vec::with_capacity(runs.len());
    let mut at = 0usize;
    for r in runs {
        let end = at + r.len as usize;
        spans.push((at, end, &r.font));
        at = end;
    }
    let covering = |b: usize| spans.iter().find(|(s, e, _)| *s <= b && b < *e).map(|(_, _, f)| *f);
    let mid_font = if old_mid_end > prefix { covering(prefix) } else { prefix.checked_sub(1).and_then(covering) }
        .or_else(|| spans.iter().find(|(s, e, _)| s < e).map(|(_, _, f)| *f))
        .or_else(|| runs.first().map(|r| &r.font))?;
    let mut pieces: Vec<(usize, &RunFont)> = Vec::new();
    for &(s, e, f) in &spans {
        pieces.push((e.min(prefix).saturating_sub(s), f));
    }
    pieces.push((new.len() - prefix - suffix, mid_font));
    for &(s, e, f) in &spans {
        pieces.push((e.saturating_sub(s.max(old_mid_end)), f));
    }
    let mut out: Vec<Run> = Vec::new();
    for (len, font) in pieces.into_iter().filter(|(len, _)| *len > 0) {
        let len = u32::try_from(len).ok()?;
        match out.last_mut() {
            Some(last) if last.font == *font => last.len = last.len.checked_add(len)?,
            _ => out.push(Run { len, font: font.clone() }),
        }
    }
    split_runs(new, &out)?;
    Some(out)
}

/// The pieces of `text` the runs cover, in order, when they cover it exactly (every split on a
/// character boundary, nothing left over, at least one run); `None` otherwise, and the cell draws
/// and saves as flat text.
pub fn split_runs<'a, 'r>(text: &'a str, runs: &'r [Run]) -> Option<Vec<(&'a str, &'r RunFont)>> {
    if runs.is_empty() || runs.len() > MAX_RUNS_PER_CELL {
        return None;
    }
    let mut out = Vec::with_capacity(runs.len());
    let mut at = 0usize;
    for r in runs {
        let end = at.checked_add(r.len as usize)?;
        out.push((text.get(at..end)?, &r.font));
        at = end;
    }
    (at == text.len()).then_some(out)
}

/// Why [`format_bytes`] refused to format a piece of a cell's text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunsError {
    /// The byte range is empty, past the text, or splits a character.
    Range,
    /// The result would need more than [`MAX_RUNS_PER_CELL`] runs.
    Cap,
}

impl RunColor {
    /// The run colour stating `c` (an `rgb` as `FFRRGGBB`, a `theme` with its `tint`, or `auto`).
    pub fn from_color(c: Color) -> RunColor {
        match c {
            Color::Auto => RunColor { auto: Some(true), ..RunColor::default() },
            Color::Rgb(v) => RunColor { rgb: Some(format!("FF{:06X}", v & 0x00FF_FFFF)), ..RunColor::default() },
            Color::Theme(t, tint) => {
                RunColor { theme: Some(u32::from(t)), tint: (tint != 0).then(|| f64::from(tint) / 1000.0), ..RunColor::default() }
            }
        }
    }
}

impl RunFont {
    /// `self` with every property `delta` states put over it (what `delta` leaves unset stays).
    pub fn overlay(&self, delta: &RunFont) -> RunFont {
        RunFont {
            name: delta.name.clone().or_else(|| self.name.clone()),
            charset: delta.charset.or(self.charset),
            family: delta.family.or(self.family),
            bold: delta.bold.or(self.bold),
            italic: delta.italic.or(self.italic),
            strike: delta.strike.or(self.strike),
            outline: delta.outline.or(self.outline),
            shadow: delta.shadow.or(self.shadow),
            condense: delta.condense.or(self.condense),
            extend: delta.extend.or(self.extend),
            color: delta.color.clone().or_else(|| self.color.clone()),
            size: delta.size.or(self.size),
            underline: delta.underline.or(self.underline),
            vert_align: delta.vert_align.or(self.vert_align),
            scheme: delta.scheme.clone().or_else(|| self.scheme.clone()),
        }
    }

    /// Whether the run draws exactly like `base`: it states nothing, or only properties `base`
    /// already has (so a cell made of such runs is plain text in the cell's font).
    pub fn draws_as(&self, base: &Font) -> bool {
        let color_same = self.color.as_ref().is_none_or(|c| c.resolve(&[]) == Some(base.color));
        let drawn = RunFont {
            name: self.name.clone(),
            bold: self.bold,
            italic: self.italic,
            strike: self.strike,
            size: self.size,
            underline: self.underline,
            vert_align: self.vert_align,
            ..RunFont::default()
        };
        // Only the drawn properties (and a colour equal to the cell's) may be stated.
        color_same && *self == RunFont { color: self.color.clone(), ..drawn.clone() } && drawn.over(base, &[]) == *base
    }
}

/// The runs a cell's text is drawn with: `runs` when they cover `text` exactly, otherwise one
/// run over the whole text in the cell's font.
fn runs_or_plain(runs: Option<&[Run]>, text: &str) -> Option<Vec<Run>> {
    match runs {
        Some(r) if split_runs(text, r).is_some() => Some(r.to_vec()),
        _ => Some(vec![Run { len: u32::try_from(text.len()).ok()?, font: RunFont::default() }]),
    }
}

/// Reformats bytes `range` of `text`: the runs are split at the range's edges and every run
/// inside it gets the font `f` returns for its current one (the runs outside keep theirs);
/// neighbours left with equal fonts merge. `runs` that don't cover `text` count as no runs (the
/// text in the cell's font). `Ok(None)` when every run of the result draws as `base` (the cell's
/// font): the cell is plain text again and keeps no runs.
pub fn format_bytes(
    runs: Option<&[Run]>,
    text: &str,
    range: std::ops::Range<usize>,
    base: &Font,
    f: impl Fn(&RunFont) -> RunFont,
) -> Result<Option<Vec<Run>>, RunsError> {
    if range.start >= range.end || range.end > text.len() || !text.is_char_boundary(range.start) || !text.is_char_boundary(range.end) {
        return Err(RunsError::Range);
    }
    let current = runs_or_plain(runs, text).ok_or(RunsError::Range)?;
    let mut pieces: Vec<(usize, RunFont)> = Vec::with_capacity(current.len() + 2);
    let mut at = 0usize;
    for r in &current {
        let (s, e) = (at, at + r.len as usize);
        at = e;
        let (inner_s, inner_e) = (s.max(range.start).min(e), e.min(range.end).max(s));
        if inner_s >= inner_e {
            pieces.push((e - s, r.font.clone()));
            continue;
        }
        pieces.push((inner_s - s, r.font.clone()));
        pieces.push((inner_e - inner_s, f(&r.font)));
        pieces.push((e - inner_e, r.font.clone()));
    }
    let mut out: Vec<Run> = Vec::with_capacity(pieces.len());
    for (len, font) in pieces.into_iter().filter(|(len, _)| *len > 0) {
        let len = u32::try_from(len).map_err(|_| RunsError::Range)?;
        match out.last_mut() {
            Some(last) if last.font == font => last.len = last.len.checked_add(len).ok_or(RunsError::Range)?,
            _ => out.push(Run { len, font }),
        }
    }
    if out.iter().all(|r| r.font.draws_as(base)) {
        return Ok(None);
    }
    if out.len() > MAX_RUNS_PER_CELL {
        return Err(RunsError::Cap);
    }
    Ok(Some(out))
}

/// Excel's all-covered rule for a character-format toggle: whether every character of bytes
/// `range` of `text` already has the property `has` reads off its drawn font (the run's font
/// over `base`, the cell's). A toggle turns the property off only then, and on otherwise.
pub fn all_covered(runs: Option<&[Run]>, text: &str, range: std::ops::Range<usize>, base: &Font, has: impl Fn(&Font) -> bool) -> bool {
    let Some(current) = runs_or_plain(runs, text) else { return has(base) };
    let mut at = 0usize;
    let mut any = false;
    for r in &current {
        let (s, e) = (at, at + r.len as usize);
        at = e;
        if e <= range.start || s >= range.end {
            continue;
        }
        any = true;
        if !has(&r.font.over(base, &[])) {
            return false;
        }
    }
    any || has(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(len: u32) -> Run {
        Run { len, font: RunFont::default() }
    }

    #[test]
    fn runs_split_only_text_they_cover_exactly() {
        let runs = [run(5), run(4)];
        let parts = split_runs("black red", &runs).map(|v| v.into_iter().map(|(t, _)| t).collect::<Vec<_>>());
        assert_eq!(parts, Some(vec!["black", " red"]));
        assert!(split_runs("black red!", &runs).is_none(), "text left over");
        assert!(split_runs("black", &runs).is_none(), "runs past the end");
        assert!(split_runs("é", &[run(1), run(1)]).is_none(), "a split inside a character");
        assert!(split_runs("", &[]).is_none());
    }

    #[test]
    fn a_run_overrides_only_what_it_sets() {
        let base = Font { name: "Georgia".into(), size: 14.0, italic: true, ..Font::default() };
        let rf = RunFont { bold: Some(true), color: Some(RunColor { rgb: Some("FFFF0000".into()), ..RunColor::default() }), ..RunFont::default() };
        let f = rf.over(&base, &[]);
        assert!(f.bold && f.italic);
        assert_eq!(f.color, Color::rgb(255, 0, 0));
        assert_eq!((f.name.as_str(), f.size), ("Georgia", 14.0));
        assert_eq!(RunFont::default().over(&base, &[]), base);
    }

    fn bold() -> RunFont {
        RunFont { bold: Some(true), ..RunFont::default() }
    }

    fn set_bold(_: &RunFont) -> RunFont {
        bold()
    }

    #[test]
    fn formatting_a_range_splits_at_its_edges_and_merges_equal_neighbours() {
        let base = Font::default();
        let out = format_bytes(None, "abcdef", 2..4, &base, |f| f.overlay(&bold())).unwrap().unwrap();
        assert_eq!(out, vec![run(2), Run { len: 2, font: bold() }, run(2)]);
        // Bolding the rest joins everything into one bold run.
        let out = format_bytes(Some(&out), "abcdef", 0..6, &base, set_bold).unwrap().unwrap();
        assert_eq!(out, vec![Run { len: 6, font: bold() }]);
        // Only the stated field changes: italic on part of a bold run keeps it bold.
        let it = RunFont { italic: Some(true), ..RunFont::default() };
        let out = format_bytes(Some(&out), "abcdef", 0..1, &base, |f| f.overlay(&it)).unwrap().unwrap();
        assert_eq!(out[0].font, RunFont { italic: Some(true), bold: Some(true), ..RunFont::default() });
        assert_eq!(out.iter().map(|r| r.len).sum::<u32>(), 6);
    }

    #[test]
    fn a_format_that_leaves_the_cell_font_everywhere_drops_the_runs() {
        let base = Font::default();
        let runs = vec![run(2), Run { len: 2, font: bold() }];
        let off = RunFont { bold: Some(false), ..RunFont::default() };
        assert_eq!(format_bytes(Some(&runs), "abcd", 2..4, &base, |f| f.overlay(&off)).unwrap(), None);
        // A run stating the cell's own bold is not plain on a regular cell.
        assert!(!bold().draws_as(&base));
        assert!(bold().draws_as(&Font { bold: true, ..Font::default() }));
    }

    #[test]
    fn formatting_refuses_bad_ranges_and_the_run_cap() {
        let base = Font::default();
        assert_eq!(format_bytes(None, "é", 0..1, &base, set_bold), Err(RunsError::Range), "inside a character");
        assert_eq!(format_bytes(None, "ab", 1..3, &base, set_bold), Err(RunsError::Range), "past the text");
        assert_eq!(format_bytes(None, "ab", 1..1, &base, set_bold), Err(RunsError::Range), "empty");
        let text = "a".repeat(MAX_RUNS_PER_CELL + 2);
        let mut runs: Vec<Run> =
            (0..MAX_RUNS_PER_CELL - 1).map(|i| Run { len: 1, font: if i % 2 == 0 { bold() } else { RunFont::default() } }).collect();
        runs.push(run(3));
        assert!(split_runs(&text, &runs).is_some());
        let at = MAX_RUNS_PER_CELL;
        assert_eq!(format_bytes(Some(&runs), &text, at..at + 1, &base, set_bold), Err(RunsError::Cap));
    }

    #[test]
    fn the_all_covered_rule_reads_the_drawn_font() {
        let base = Font::default();
        let runs = vec![run(2), Run { len: 2, font: bold() }];
        assert!(all_covered(Some(&runs), "abcd", 2..4, &base, |f| f.bold));
        assert!(!all_covered(Some(&runs), "abcd", 1..4, &base, |f| f.bold), "one regular character");
        assert!(!all_covered(None, "abcd", 0..4, &base, |f| f.bold));
        assert!(all_covered(None, "abcd", 0..4, &Font { bold: true, ..Font::default() }, |f| f.bold), "a bold cell");
    }

    #[test]
    fn text_typed_into_runs_takes_the_font_before_the_caret() {
        let runs = vec![run(6), Run { len: 4, font: bold() }];
        // Typed at the end of the bold run: bold.
        assert_eq!(filled(&runs, "plain BOLD", "plain BOLDER"), Some(vec![run(6), Run { len: 6, font: bold() }]));
        // Typed at the end of the regular run: regular.
        assert_eq!(filled(&runs, "plain BOLD", "plain xBOLD"), Some(vec![run(7), Run { len: 4, font: bold() }]));
    }

    #[test]
    fn colours_convert_to_run_colours() {
        for c in [Color::Auto, Color::rgb(1, 2, 3), Color::Theme(4, -250)] {
            assert_eq!(RunColor::from_color(c).resolve(&[]), Some(c));
        }
    }
}
