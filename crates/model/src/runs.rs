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
}
