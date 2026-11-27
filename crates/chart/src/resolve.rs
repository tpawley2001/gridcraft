//! Pulls chart data (names, categories, values, formats, colours) out of a workbook.

use gridcraft_calc::{evaluate, evaluate_area};
use gridcraft_core::{CellRef, MAX_COLS, MAX_ROWS, RangeRef, Value, category_levels, number_to_text};
use gridcraft_model::{
    BarOutline, Chart, ChartKind, ChartLines, ChartUpDownBars, Color, ErrorAmount, InnerShadow, Series, Theme, Workbook, style::apply_tint,
};
use gridcraft_numfmt::{NumberFormat, format_value};

use crate::{BarLook, ChartData, ChartLineLook, ErrorBarData, PointStyle, Rgba, SeriesData, ShadowLook, TrendlineData, UpDownBarsData};

/// Cap on points per series (keeps whole-column references from exploding).
pub(crate) const MAX_POINTS: usize = 100_000;
/// Cap on series per chart.
pub(crate) const MAX_SERIES: usize = 255;
/// Cap on trendlines per chart (not per series: each one is a fit over a series' points).
pub(crate) const MAX_TRENDLINES: usize = 16;
/// Budget for series x points in one chart. When a chart would hold more, every series (and the
/// category list) keeps its first `MAX_TOTAL_POINTS / series` points; no series is dropped.
pub(crate) const MAX_TOTAL_POINTS: usize = 2_000_000;
/// Automatic error bar colour (a dark grey, like the axis text).
pub(crate) const ERROR_BAR_GREY: Rgba = [0x59, 0x59, 0x59, 0xFF];

/// Points kept per series (and categories) in a chart of `series` series: `MAX_POINTS`, or less
/// when `series x MAX_POINTS` would pass `MAX_TOTAL_POINTS`.
pub(crate) fn points_per_series(series: usize) -> usize {
    (MAX_TOTAL_POINTS / series.clamp(1, MAX_SERIES)).clamp(1, MAX_POINTS)
}
/// Cap on point overrides drawn per series.
pub(crate) const MAX_POINT_STYLES: usize = 4096;

/// Tints used for series beyond the six theme accents: lighter, darker, lighter still…
const CYCLE_TINTS: [f64; 6] = [0.0, 0.4, -0.25, 0.6, -0.5, 0.2];
/// `series_color` repeats after this many colours (six accents × the tints).
pub(crate) const PALETTE_CYCLE: usize = 6 * CYCLE_TINTS.len();

/// Colour of the `i`-th series: theme accents 1–6, then tinted variations of them.
pub fn series_color(theme: &Theme, i: usize) -> Rgba {
    let accent = i % 6;
    let cycle = (i / 6) % CYCLE_TINTS.len();
    let base = theme.colors.get(4 + accent).copied().unwrap_or(0x156082);
    let rgb = [(base >> 16) as u8, (base >> 8) as u8, base as u8];
    let tint = CYCLE_TINTS.get(cycle).copied().unwrap_or(0.0);
    let [r, g, b] = apply_tint(rgb, tint);
    [r, g, b, 0xFF]
}

/// Excel reference colours for explicit styles 1 and 9.
///
/// These palettes cover measured default-theme examples.
/// Other counts still use the existing theme-based fallback.
fn chart_style_series_color(theme: &Theme, style: u32, index: usize, count: usize) -> Rgba {
    if !matches!(style, 1 | 9) {
        return series_color(theme, index);
    }

    const SMALL: [u8; 4] = [0x61, 0xB3, 0x81, 0x50];
    const MEDIUM: [u8; 8] = [0x55, 0x9E, 0x72, 0x46, 0x83, 0xC1, 0x9A, 0xC8];
    const LARGE: [u8; 16] = [0x4F, 0x93, 0x6A, 0x40, 0x7A, 0xB4, 0x61, 0xB3, 0x81, 0x50, 0x95, 0xDA, 0xAF, 0xD2, 0xBA, 0xAA];

    let shades: &[u8] = match count {
        1..=4 => &SMALL,
        5..=8 => &MEDIUM,
        9..=16 => &LARGE,
        _ => return series_color(theme, index),
    };

    shades.get(index).map_or_else(|| series_color(theme, index), |shade| [*shade, *shade, *shade, 0xFF])
}
/// The first `n` series colours for `theme`.
pub fn default_palette(theme: &Theme, n: usize) -> Vec<Rgba> {
    (0..n.min(4096)).map(|i| series_color(theme, i)).collect()
}

/// Splits `Sheet!A1:B2` / `'My Sheet'!$A$1` / `A1:B2` into a sheet index and range.
fn parse_ref(wb: &Workbook, sheet: usize, formula: &str) -> Option<(usize, RangeRef)> {
    let f = formula.trim().trim_start_matches('=').trim();
    let (sh, addr) = match f.rfind('!') {
        Some(i) => {
            let name = f.get(..i)?.trim();
            let name = gridcraft_core::unquote_sheet(name);
            (wb.sheet_index(&name)?, f.get(i + 1..)?)
        }
        None => (sheet, f),
    };
    let r = RangeRef::parse(addr)?;
    Some((sh, r))
}

/// The sheet and block of cells a series formula reads: a plain reference, or what a defined
/// name (a name of a name, an `OFFSET` whose size is calculated…) refers to, evaluated.
fn source_range(wb: &Workbook, sheet: usize, formula: &str) -> Option<(usize, RangeRef)> {
    if let Some(r) = parse_ref(wb, sheet, formula) {
        return Some(r);
    }
    let f = formula.trim().trim_start_matches('=').trim();
    if f.is_empty() || f.starts_with('{') {
        return None;
    }
    evaluate_area(wb, sheet, CellRef::default(), f).map(|a| (a.sheet, a.range))
}

/// The parts of a union reference `(Sheet1!$A$1:$A$3,Sheet1!$A$5)`, or `None`.
fn union_parts(f: &str) -> Option<Vec<&str>> {
    let inner = f.strip_prefix('(')?.strip_suffix(')')?;
    let mut parts = Vec::new();
    let (mut depth, mut quoted, mut start) = (0i32, false, 0usize);
    for (i, c) in inner.char_indices() {
        match c {
            '\'' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => depth -= 1,
            ',' if !quoted && depth == 0 => {
                parts.push(inner.get(start..i)?);
                start = i + 1;
            }
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    parts.push(inner.get(start..)?);
    (parts.len() > 1).then_some(parts)
}

/// Evaluates a series formula to a flat list of values (row-major), capped. A union of
/// references (`(A1:A3,A5)`, as PivotCharts use) is read part by part.
fn eval_list(wb: &Workbook, sheet: usize, formula: &str) -> Vec<Value> {
    eval_list_in(wb, sheet, formula, MAX_POINTS, 0)
}

/// calc reads a reference of up to this many cells at its full size and trims a larger one to the
/// sheet's used range (`FULL_SIZE_CELLS` in `gridcraft_calc::eval`). A clipped reference must stay
/// above it, or the clip would turn a trimmed read into a full-size one with trailing blanks.
const CALC_FULL_SIZE_CELLS: u64 = 16_384;
/// Bounded references up to this many cells are read at their full size too
/// (`FULL_SIZE_BOUNDED_CELLS` in `gridcraft_calc::eval`).
const CALC_FULL_SIZE_BOUNDED_CELLS: u64 = 1_048_576;

/// `formula` as a plain reference (`Sheet!A1:A1000000`) cut after the rows that can still hold
/// one of the first `limit` points, so that calc never reads the rest; `None` when `formula` is
/// no reference or already small enough. Values are read row by row, and calc trims only the
/// bottom and right of a reference, so keeping `limit` rows keeps the first `limit` values.
fn clipped_reference(wb: &Workbook, sheet: usize, formula: &str, limit: usize) -> Option<String> {
    let (sh, mut r) = parse_ref(wb, sheet, formula)?;
    let cells = u64::from(r.height()).saturating_mul(u64::from(r.width()));
    // calc trims a block that runs to the sheet's edge, and any block over a column's worth, to
    // the used range. Do it here, or the clipped block below would be read at its full size.
    let to_edge = r.end.row == MAX_ROWS - 1 || r.end.col == MAX_COLS - 1;
    let trimmed = cells > CALC_FULL_SIZE_CELLS && (to_edge || cells > CALC_FULL_SIZE_BOUNDED_CELLS);
    let mut changed = false;
    if trimmed {
        let end = match wb.sheet(sh).and_then(|s| s.used_range()) {
            Some(u) => CellRef::new(r.end.row.min(u.end.row.max(r.start.row)), r.end.col.min(u.end.col.max(r.start.col))),
            None => r.start,
        };
        changed = end != r.end;
        r = RangeRef::new(r.start, end);
    }
    let prefix = formula.rfind('!').and_then(|i| formula.get(..=i)).unwrap_or("");
    let (h, w) = (u64::from(r.height()), u64::from(r.width()));
    if h.saturating_mul(w) > CALC_FULL_SIZE_CELLS {
        let keep = (limit as u64).max(CALC_FULL_SIZE_CELLS / w + 1);
        if h > keep {
            let end = CellRef::new(r.start.row.saturating_add(u32::try_from(keep).ok()?).saturating_sub(1), r.end.col);
            r = RangeRef::new(r.start, end);
            changed = true;
        }
    }
    changed.then(|| format!("{prefix}{r}"))
}

fn eval_list_in(wb: &Workbook, sheet: usize, formula: &str, limit: usize, depth: u32) -> Vec<Value> {
    eval_masked(wb, sheet, formula, limit, depth, false).0
}

/// Whether cell (`row`, `col`) of sheet `sh` shows: neither its row (hidden by hand or by a
/// filter) nor its column is hidden.
fn cell_visible(wb: &Workbook, sh: usize, row: u32, col: u32) -> bool {
    wb.sheet(sh).is_none_or(|s| !s.is_row_hidden(row) && !s.is_col_hidden(col))
}

/// [`eval_list_in`], and with `visible_only` which of the values sit in visible cells: one entry
/// per value, `None` when the formula reads no cells (a literal array, a calculation). A union is
/// evaluated whole, part by part, and its mask follows the values by position (a literal part
/// counts as visible).
fn eval_masked(wb: &Workbook, sheet: usize, formula: &str, limit: usize, depth: u32, visible_only: bool) -> (Vec<Value>, Option<Vec<bool>>) {
    let f = formula.trim();
    if f.is_empty() {
        return (vec![], None);
    }
    if depth < 4
        && let Some(parts) = union_parts(f)
    {
        let (mut out, mut mask, mut any) = (Vec::new(), Vec::new(), false);
        for p in parts {
            if out.len() >= limit {
                break;
            }
            let rest = limit - out.len();
            let (mut vals, m) = eval_masked(wb, sheet, p, rest, depth + 1, visible_only);
            vals.truncate(rest);
            match m {
                Some(mut m) => {
                    any = true;
                    m.resize(vals.len(), true);
                    mask.extend(m);
                }
                None => mask.extend(std::iter::repeat_n(true, vals.len())),
            }
            out.extend(vals);
        }
        return (out, any.then_some(mask));
    }
    let clipped = clipped_reference(wb, sheet, f, limit);
    let read = clipped.as_deref().unwrap_or(f);
    let (vals, cols): (Vec<Value>, usize) = match evaluate(wb, sheet, CellRef::default(), read) {
        Value::Array(a) => (a.iter().take(limit).cloned().collect(), a.cols.max(1)),
        v => (vec![v], 1),
    };
    let mask = visible_only.then(|| source_range(wb, sheet, read)).flatten().map(|(sh, r)| {
        (0..vals.len())
            .map(|i| {
                let row = u32::try_from(i / cols).ok().and_then(|d| r.start.row.checked_add(d));
                let col = u32::try_from(i % cols).ok().and_then(|d| r.start.col.checked_add(d));
                row.zip(col).is_none_or(|(row, col)| cell_visible(wb, sh, row, col))
            })
            .collect()
    });
    (vals, mask)
}

/// The entries of `items` whose position `mask` marks visible (positions past the mask stay).
fn keep_visible<T>(items: Vec<T>, mask: Option<&[bool]>) -> Vec<T> {
    match mask {
        Some(m) => items.into_iter().enumerate().filter(|(i, _)| m.get(*i).copied().unwrap_or(true)).map(|(_, v)| v).collect(),
        None => items,
    }
}

/// Whether every cell `formula` reads is in a hidden column (each part of a union too): a
/// by-column series there leaves the chart, legend entry included.
fn in_hidden_columns(wb: &Workbook, sheet: usize, formula: &str) -> bool {
    let f = formula.trim();
    let parts = union_parts(f).unwrap_or_else(|| vec![f]);
    parts.iter().all(|p| {
        source_range(wb, sheet, p)
            .is_some_and(|(sh, r)| wb.sheet(sh).is_some_and(|s| !r.is_full_rows() && (r.start.col..=r.end.col).all(|c| s.is_col_hidden(c))))
    })
}

/// Which categories of a category formula show, by category: for a multi-level range
/// (`category_levels`), by row (or column) of the block, else cell by cell.
fn category_mask(wb: &Workbook, sheet: usize, formula: &str, values: &str, limit: usize) -> Option<Vec<bool>> {
    let cells = source_range(wb, sheet, formula);
    let value_range = source_range(wb, sheet, values).map(|(_, r)| r);
    match cells.and_then(|(sh, r)| category_levels(&r, value_range.as_ref()).map(|lv| (sh, r, lv))) {
        Some((sh, r, lv)) => {
            let s = wb.sheet(sh)?;
            Some(if lv.by_columns {
                (r.start.row..=r.end.row).take(limit).map(|row| !s.is_row_hidden(row)).collect()
            } else {
                (r.start.col..=r.end.col).take(limit).map(|col| !s.is_col_hidden(col)).collect()
            })
        }
        None => eval_masked(wb, sheet, formula, limit, 0, true).1,
    }
}

/// Whether a series formula of `ch` (chart of `sheet`) calls a function whose result changes
/// between evaluations (`NOW`, `TODAY`, `RAND`, `RANDBETWEEN`, `RANDARRAY`), so a result resolved
/// earlier is stale. Defined names the formulas use (`=FreshClock`, `Sheet1!Rates`, a LAMBDA name)
/// are followed into their own formulas, the way the evaluator looks them up; each name once per
/// chart, so a cycle ends. Names nested deeper than [`MAX_NAME_DEPTH`], or more than
/// [`MAX_NAMES_FOLLOWED`] distinct names, count as volatile: a chart whose stability isn't
/// established is not cached.
pub fn has_volatile_series(wb: &Workbook, sheet: usize, ch: &Chart) -> bool {
    let mut seen = Seen::new();
    ch.series.iter().any(|s| {
        [s.name.as_deref(), s.categories.as_deref(), Some(s.values.as_str()), s.bubble_sizes.as_deref()]
            .into_iter()
            .flatten()
            .any(|f| formula_volatile(wb, sheet, f, 0, &mut seen))
    })
}

/// Names followed inside names before a formula counts as volatile.
const MAX_NAME_DEPTH: u32 = 8;
/// Distinct defined names followed per chart before the chart counts as volatile.
const MAX_NAMES_FOLLOWED: usize = 64;

/// Defined names already followed for one chart, each with the sheet its formula is read on.
type Seen<'a> = Vec<(&'a gridcraft_model::DefinedName, usize)>;

fn formula_volatile<'a>(wb: &'a Workbook, sheet: usize, f: &str, depth: u32, seen: &mut Seen<'a>) -> bool {
    if calls_volatile(f) {
        return true;
    }
    name_tokens(f).into_iter().any(|t| {
        let Some((n, at)) = defined_name(wb, sheet, t) else { return false };
        // Followed already, or being followed (a cycle): a volatile call in it is found there.
        if seen.iter().any(|&(m, s)| std::ptr::eq(m, n) && s == at) {
            return false;
        }
        if depth >= MAX_NAME_DEPTH || seen.len() >= MAX_NAMES_FOLLOWED {
            return true;
        }
        seen.push((n, at));
        formula_volatile(wb, at, &n.formula, depth + 1, seen)
    })
}

/// Whether formula text `f` calls one of the volatile functions by name.
fn calls_volatile(f: &str) -> bool {
    const VOLATILE: [&str; 5] = ["NOW", "TODAY", "RAND", "RANDBETWEEN", "RANDARRAY"];
    // Formulas read from a file may carry the `_xlfn.` prefix of newer functions.
    let up = f.to_ascii_uppercase().replace("_XLFN.", "");
    VOLATILE.iter().any(|name| {
        up.match_indices(name).any(|(i, _)| {
            let before = up[..i].chars().next_back();
            let after = up[i + name.len()..].trim_start();
            before.is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '.')) && after.starts_with('(')
        })
    })
}

fn is_ident_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '.' || c == '\\'
}

/// End of the identifier starting at byte `from` of `f`.
fn ident_end(f: &str, from: usize) -> usize {
    f[from..].char_indices().find(|&(_, c)| !is_ident_char(c)).map_or(f.len(), |(j, _)| from + j)
}

/// End (past the closing quote) of the `q`-quoted text opening at byte `from`; a doubled quote
/// is an escaped one. `None` when it is not closed.
fn quoted_end(f: &str, from: usize, q: char) -> Option<usize> {
    let mut i = from + q.len_utf8();
    loop {
        let j = i + f[i..].find(q)?;
        if f[j + q.len_utf8()..].starts_with(q) {
            i = j + 2 * q.len_utf8();
        } else {
            return Some(j + q.len_utf8());
        }
    }
}

/// The words of formula text `f` that may be defined names: `Name`, `Sheet1!Name`,
/// `'Bob''s'!Name`. String literals and numbers are skipped; function names, column letters and
/// the like come along too and simply aren't found as names.
fn name_tokens(f: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = f[i..].chars().next() {
        let start = i;
        let end = match c {
            '"' => {
                i = quoted_end(f, i, '"').unwrap_or(f.len());
                continue;
            }
            '\'' => quoted_end(f, i, '\'').unwrap_or(f.len()),
            c if is_ident_char(c) => ident_end(f, i),
            c => {
                i += c.len_utf8();
                continue;
            }
        };
        i = end;
        if f[end..].starts_with('!') {
            let e = ident_end(f, end + 1);
            if e > end + 1 {
                out.push(&f[start..e]);
            }
            i = e;
        } else if c != '\'' && !c.is_ascii_digit() {
            out.push(&f[start..end]);
        }
    }
    out
}

/// The defined name `t` (`Name` or `Sheet1!Name`) seen from `sheet`, and the sheet its own
/// formula is read on.
fn defined_name<'a>(wb: &'a Workbook, sheet: usize, t: &str) -> Option<(&'a gridcraft_model::DefinedName, usize)> {
    // `'Bob''s'!Name`: the sheet is unquoted as everywhere else (#2012).
    let (at, bare) = match gridcraft_core::split_sheet(t) {
        (Some(s), bare) => (wb.sheet_index(&s)?, bare),
        (None, bare) => (sheet, bare),
    };
    wb.name(bare, at).map(|n| (n, n.scope.unwrap_or(at)))
}

fn to_num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) if n.is_finite() => Some(*n),
        _ => None,
    }
}

fn nums(wb: &Workbook, sheet: usize, formula: &str, limit: usize) -> Vec<Option<f64>> {
    eval_list_in(wb, sheet, formula, limit, 0).iter().map(to_num).collect()
}

/// Number format code of the first cell a series formula reads, through defined names too
/// ("General" when it reads no cells).
fn ref_format(wb: &Workbook, sheet: usize, formula: &str) -> String {
    source_range(wb, sheet, formula)
        .and_then(|(sh, r)| wb.sheet(sh).map(|s| wb.styles.get(s.style_id(r.start)).num_fmt.0.to_string()))
        .unwrap_or_else(|| "General".into())
}

fn value_text(v: &Value) -> String {
    match v {
        Value::Empty => String::new(),
        Value::Number(n) => number_to_text(*n),
        Value::Text(t) => t.to_string(),
        Value::Bool(b) => if *b { "TRUE" } else { "FALSE" }.into(),
        Value::Error(e) => e.as_str().into(),
        Value::Array(a) => a.get(0, 0).map(value_text).unwrap_or_default(),
    }
}

/// Characters kept of one category label: an axis label never shows more (labels are fitted to
/// the axis), and copying more only costs memory.
const MAX_LABEL_CHARS: usize = 255;
/// Bytes of category label text kept per series. One long text broadcast by a short formula
/// (`IF(SEQUENCE(100000), long_text)`) is a single shared value, but turning every element into
/// its own label copied it 100,000 times (gigabytes). Labels past the budget are empty.
const MAX_CATEGORY_BYTES: usize = 8 << 20;

/// At most [`MAX_LABEL_CHARS`] characters and `room` bytes of `s`, cut at a character boundary.
fn clip_label(s: &str, room: usize) -> String {
    let mut end = 0;
    for (n, (i, c)) in s.char_indices().enumerate() {
        if n >= MAX_LABEL_CHARS || i + c.len_utf8() > room {
            break;
        }
        end = i + c.len_utf8();
    }
    s.get(..end).unwrap_or_default().to_string()
}

/// The label of category `i` (value `v`) in at most `room` bytes: formatted with its source
/// cell's number format when it is a number.
fn category_label(wb: &Workbook, src: Option<(&gridcraft_model::Sheet, RangeRef)>, i: usize, v: &Value, room: usize) -> String {
    if room == 0 {
        return String::new(); // nothing fits: skip the number formatting
    }
    if let (Some((s, r)), Value::Number(_)) = (src, v) {
        let w = r.width().max(1) as usize;
        let at = r.start.offset((i / w) as i64, (i % w) as i64);
        if let Some(c) = at {
            let code = &wb.styles.get(s.style_id(c)).num_fmt.0;
            if !code.eq_ignore_ascii_case("general") {
                return clip_label(&format_value(v, &NumberFormat::parse_cached(code), wb.date_system).text, room);
            }
        }
    }
    // Text is clipped before it is copied: the source may be one long shared string.
    let mut v = v;
    while let Value::Array(a) = v {
        v = a.get(0, 0).unwrap_or(&Value::Empty);
    }
    match v {
        Value::Text(t) => clip_label(t, room),
        _ => clip_label(&value_text(v), room),
    }
}

/// Category labels, formatted with each source cell's number format (dates, currency…), and
/// the outer levels of a multi-level axis: a category range wider than a column of values (or
/// taller than a row of values) groups its innermost labels, year beside month. Each outer level
/// has one entry per category, non-empty where a group starts, as the cells are.
fn category_table(
    wb: &Workbook,
    sheet: usize,
    formula: &str,
    values: &str,
    limit: usize,
    visible_only: bool,
    innermost: bool,
) -> (Vec<String>, Vec<Vec<String>>) {
    let cells: Option<(usize, RangeRef)> = source_range(wb, sheet, formula);
    let value_range = source_range(wb, sheet, values).map(|(_, r)| r);
    // Bound the category dimension by `limit` and read only the cells the levels use (the
    // innermost label line and up to three outer ones), so that every kept category keeps its
    // cells in every level. Counting raw cells would cut a two-level axis in the middle.
    let levels = cells.and_then(|(_, r)| category_levels(&r, value_range.as_ref()));
    let (cells, read) = match (cells, levels) {
        (Some((sh, r)), Some(lv)) => {
            let cut = u32::try_from(limit.saturating_sub(1)).unwrap_or(u32::MAX);
            let outer = lv.outer;
            let end = if lv.by_columns {
                CellRef::new(r.end.row.min(r.start.row.saturating_add(cut)), r.end.col)
            } else {
                CellRef::new(r.end.row, r.end.col.min(r.start.col.saturating_add(cut)))
            };
            let start = if lv.by_columns {
                CellRef::new(r.start.row, r.start.col.max(end.col.saturating_sub(outer)))
            } else {
                CellRef::new(r.start.row.max(end.row.saturating_sub(outer)), r.start.col)
            };
            let r = RangeRef::new(start, end);
            // Read on the sheet the cells are on: the formula may be a name.
            let prefix = wb.sheet(sh).map(|s| format!("{}!", gridcraft_core::quote_sheet(&s.name))).unwrap_or_default();
            let cap = (r.width() as usize).saturating_mul(r.height() as usize);
            (Some((sh, r)), Some((format!("{prefix}{r}"), cap)))
        }
        (c, _) => (c, None),
    };
    let vals = match &read {
        Some((f, cap)) => eval_list_in(wb, sheet, f, *cap, 0),
        None => eval_list_in(wb, sheet, formula, limit, 0),
    };
    let src = cells.and_then(|(sh, r)| wb.sheet(sh).map(|s| (s, r)));
    // The retained levels are known before any label is charged: a cell on a discarded level
    // gets no label and spends none of the budget. `None`: a flat list (every cell is a label).
    let layout = src.and_then(|(_, r)| {
        let levels = levels?;
        let (w, h) = (r.width().max(1) as usize, r.height().max(1) as usize);
        (vals.len() == w.saturating_mul(h)).then_some((levels, w, h)) // else truncated or not a plain block
    });
    let kept =
        |i: usize| layout.is_none_or(|(l, w, h)| if l.by_columns { i % w + 1 + l.outer as usize >= w } else { i / w + 1 + l.outer as usize >= h });
    let mut room = MAX_CATEGORY_BYTES;
    let texts: Vec<String> = vals
        .iter()
        .enumerate()
        .map(|(i, v)| {
            if !kept(i) {
                return String::new();
            }
            let label = category_label(wb, src, i, v, room);
            room = room.saturating_sub(label.len());
            label
        })
        .collect();
    let Some((levels, w, h)) = layout else { return (texts, vec![]) };
    let at = |row: usize, col: usize| texts.get(row * w + col).cloned().unwrap_or_default();
    let column = |c: usize| (0..h).map(|row| at(row, c)).collect::<Vec<String>>();
    let row = |rr: usize| (0..w).map(|c| at(rr, c)).collect::<Vec<String>>();
    let value_count = eval_list_in(wb, sheet, values, limit, 0).len();
    let by_columns = if value_count == h && w > 1 && h != w {
        true
    } else if value_count == w && h > 1 && h != w {
        false
    } else {
        levels.by_columns
    };
    let outer = if by_columns { w.saturating_sub(1).min(3) } else { h.saturating_sub(1).min(3) };
    // The label lines (columns of a by-column block, else rows) read, innermost last; with
    // `visible_only`, hidden ones are skipped, so the innermost level is the last visible line.
    let lines = if by_columns { w } else { h };
    let shown = |k: usize| {
        let Some((s, r)) = src.filter(|_| visible_only) else { return true };
        let Ok(k) = u32::try_from(k) else { return true };
        if by_columns {
            r.start.col.checked_add(k).is_none_or(|c| !s.is_col_hidden(c))
        } else {
            r.start.row.checked_add(k).is_none_or(|row| !s.is_row_hidden(row))
        }
    };
    let mut visible: Vec<usize> = (0..lines).filter(|&k| shown(k)).collect();
    if visible.is_empty() {
        visible = (0..lines).collect();
    }
    let line = |k: usize| if by_columns { column(k) } else { row(k) };
    let mut picked = visible.iter().rev().take(outer + 1).map(|&k| line(k));
    let inner = picked.next().unwrap_or_default();
    if innermost { (inner, vec![]) } else { (inner, picked.collect()) }
}

/// Whether `t` names a defined name seen from `sheet` (`Name`, or `Sheet1!Name` looked up on
/// that sheet), the way the evaluator looks names up.
fn is_defined_name(wb: &Workbook, sheet: usize, t: &str) -> bool {
    defined_name(wb, sheet, t).is_some()
}

/// A series name: a reference/formula or a defined name (`[0]!Title` in a file) is evaluated,
/// a quoted or other bare literal is used as is.
fn series_name(wb: &Workbook, sheet: usize, name: &str) -> String {
    let t = name.trim();
    if let Some(q) = t.strip_prefix('"').and_then(|q| q.strip_suffix('"')) {
        return q.replace("\"\"", "\"");
    }
    if series_name_is_reference(wb, sheet, t) {
        let vals = eval_list(wb, sheet, t);
        let parts: Vec<String> = vals.iter().map(value_text).filter(|s| !s.is_empty()).take(8).collect();
        return parts.join(" ");
    }
    t.to_string()
}

/// Whether a chart on `sheet` reads the series name `name` as a reference or a defined name
/// (showing what it evaluates to) rather than as a label shown as written. A quoted name
/// (`"Q1!Total"`) is always a label.
pub fn series_name_is_reference(wb: &Workbook, sheet: usize, name: &str) -> bool {
    let t = name.trim();
    if t.len() >= 2 && t.starts_with('"') && t.ends_with('"') {
        return false;
    }
    t.starts_with('=') || parse_ref(wb, sheet, t).is_some() && t.contains('!') || is_defined_name(wb, sheet, t)
}

/// The kind series `i` of `chart` is drawn as ([`Chart::series_kind`]).
pub fn series_plot_kind(chart: &Chart, i: usize) -> ChartKind {
    chart.series_kind(i)
}

/// Evaluates a chart's series formulas: names, values, categories (default "1", "2", …), X
/// values (scatter/bubble), bubble sizes, number formats and colours (explicit, else the
/// default palette derived from the workbook theme accents).
pub fn resolve(wb: &Workbook, sheet: usize, chart: &Chart) -> ChartData {
    let numeric_x = matches!(chart.kind, ChartKind::Scatter | ChartKind::ScatterLines | ChartKind::Bubble);
    let mut series = Vec::new();
    let mut categories: Option<Vec<String>> = None;
    let limit = points_per_series(chart.series.len());
    let mut trend_left = MAX_TRENDLINES;
    let mut category_levels = Vec::new();
    // Excel plots visible cells only unless "Show data in hidden rows and columns" is on.
    let visible_only = !chart.show_hidden_data;
    for (i, s) in chart.series.iter().take(MAX_SERIES).enumerate() {
        if visible_only && in_hidden_columns(wb, sheet, &s.values) {
            continue;
        }
        let (values, value_mask) = eval_masked(wb, sheet, &s.values, limit, 0, visible_only);
        // The points that show: the values' cells decide; literal values follow the categories'
        // cells (or the bubble sizes'), so values, labels, X and sizes stay aligned.
        let mask = if visible_only {
            value_mask
                .or_else(|| s.categories.as_deref().and_then(|f| category_mask(wb, sheet, f, &s.values, limit)))
                .or_else(|| s.bubble_sizes.as_deref().and_then(|f| eval_masked(wb, sheet, f, limit, 0, true).1))
        } else {
            None
        };
        let mask = mask.as_deref();
        let values = keep_visible(values.iter().map(to_num).collect(), mask);
        let name = s.name.as_deref().map(|n| series_name(wb, sheet, n)).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("Series{}", i + 1));
        let explicit = rgba(s.color.as_ref(), &wb.theme);
        let color = explicit.unwrap_or_else(|| chart_style_series_color(&wb.theme, chart.style, i, chart.series.len().min(MAX_SERIES)));
        let kind = chart.series_kind(i);
        let x = match (&s.categories, numeric_x || matches!(kind, ChartKind::Scatter | ChartKind::ScatterLines | ChartKind::Bubble)) {
            // X values with text in them (labels) are ignored: the points are numbered 1..n.
            (Some(f), true) => Some(eval_list_in(wb, sheet, f, limit, 0))
                .filter(|xs| !xs.iter().any(Value::is_text))
                .map(|xs| keep_visible(xs.iter().map(to_num).collect(), mask)),
            _ => None,
        };
        if categories.is_none()
            && let Some(f) = &s.categories
        {
            let (c, outer) = category_table(wb, sheet, f, &s.values, limit, visible_only, s.innermost_categories);
            let mut c = keep_visible(c, mask);
            let outer: Vec<Vec<String>> = outer.into_iter().map(|l| keep_visible(l, mask)).collect();
            c.truncate(limit);
            if !c.is_empty() {
                categories = Some(c);
                category_levels = outer;
            }
        }
        let sizes = s.bubble_sizes.as_deref().map(|f| keep_visible(nums(wb, sheet, f, limit), mask));
        let trendlines = s
            .trendlines
            .iter()
            .take(trend_left)
            .map(|t| TrendlineData {
                spec: t.clone(),
                color: t.color.as_ref().and_then(|c| c.resolve(&wb.theme)).map(|[r, g, b]| [r, g, b, 0xFF]).unwrap_or(color),
            })
            .collect::<Vec<_>>();
        trend_left = trend_left.saturating_sub(trendlines.len());
        let error_bars = s
            .error_bars
            .iter()
            .take(2)
            .map(|e| {
                let (plus, minus) = match &e.amount {
                    ErrorAmount::Custom { plus, minus } => {
                        // One custom amount per point follows the points that show.
                        let eval = |f: &Option<String>| {
                            let v = f.as_deref().map(|f| nums(wb, sheet, f, limit)).unwrap_or_default();
                            if mask.is_some_and(|m| m.len() == v.len()) { keep_visible(v, mask) } else { v }
                        };
                        (eval(plus), eval(minus))
                    }
                    _ => (Vec::new(), Vec::new()),
                };
                ErrorBarData {
                    spec: e.clone(),
                    color: e.color.as_ref().and_then(|c| c.resolve(&wb.theme)).map(|[r, g, b]| [r, g, b, 0xFF]).unwrap_or(ERROR_BAR_GREY),
                    plus,
                    minus,
                }
            })
            .collect();
        series.push(SeriesData {
            name,
            values,
            x,
            sizes,
            color,
            kind,
            secondary: s.secondary,
            smooth: s.smooth,
            trendlines,
            error_bars,
            points: point_styles(s, &wb.theme),
            invert_if_negative: s.invert_if_negative,
            // Excel reads the inverted colour only when the series has a fill of its own.
            invert_color: explicit.map(|_| rgba(s.invert_color.as_ref(), &wb.theme).unwrap_or([0xFF, 0xFF, 0xFF, 0xFF])),
            explicit_color: explicit.is_some(),
            line_width: s.line_width,
            number_format: match &s.number_format {
                Some(code) if s.values.trim_start().starts_with('{') => code.clone(),
                _ => ref_format(wb, sheet, &s.values),
            },
        });
    }
    let n = series.iter().map(|s| s.values.len()).max().unwrap_or(0);
    let categories = categories.unwrap_or_else(|| (1..=n).map(|i| i.to_string()).collect());
    let palette = if matches!(chart.style, 1 | 9) {
        (0..n.min(PALETTE_CYCLE)).map(|i| chart_style_series_color(&wb.theme, chart.style, i, n)).collect()
    } else {
        default_palette(&wb.theme, n.min(PALETTE_CYCLE))
    };
    // Excel varies colours by point for pie-like charts, and for a chart whose only series is
    // a bar, line, scatter or bubble series; it ignores the setting with several series and
    // for areas. The legend of such a single series lists its points, as it also does when
    // the points have formats of their own.
    let single = series.len() == 1 && varies_by_point(chart.kind);
    let vary_colors = match chart.kind {
        ChartKind::Pie | ChartKind::Doughnut | ChartKind::PieOfPie | ChartKind::BarOfPie => chart.vary_colors_on(),
        ChartKind::Treemap | ChartKind::Sunburst => true,
        _ => single && chart.vary_colors_on(),
    };
    let legend_by_point = single && (chart.vary_colors_on() || series.first().is_some_and(|s| !s.points.is_empty()));
    let up_down_bars = chart.up_down_bars.as_ref().map(|u| up_down_bars(u, &wb.theme));
    let drop_lines = chart.drop_lines.as_ref().map(|l| line_look(l, &wb.theme));
    let hi_low_lines = chart.hi_low_lines.as_ref().map(|l| line_look(l, &wb.theme));
    ChartData { categories, category_levels, series, palette, vary_colors, legend_by_point, up_down_bars, drop_lines, hi_low_lines }
}

/// Drop lines or high-low lines resolved against the theme: by default a thin line in the text
/// colour.
fn line_look(l: &ChartLines, theme: &Theme) -> ChartLineLook {
    ChartLineLook {
        color: rgba(l.color.as_ref(), theme).unwrap_or(crate::render::TEXT),
        width: l.width.filter(|w| w.is_finite()).map_or(0.75, |w| w.clamp(0.25, 20.0)),
        dash: l.dash.is_some_and(|d| d != gridcraft_model::LineDash::Solid),
    }
}

/// Default up-bar fill (near white), down-bar fill and bar outline (dark grey).
const UP_FILL: Rgba = [0xFF, 0xFF, 0xFF, 0xFF];
const DOWN_FILL: Rgba = [0x59, 0x59, 0x59, 0xFF];
const BAR_OUTLINE: (Rgba, f32) = ([0x59, 0x59, 0x59, 0xFF], 0.75);

/// A colour with an opacity in percent as its alpha.
fn with_opacity([r, g, b, _]: Rgba, opacity: u8) -> Rgba {
    [r, g, b, (f32::from(opacity.min(100)) * 2.55).round() as u8]
}

/// One kind of up/down bar resolved against the theme, `fill` the default fill.
fn bar_look(fill: Rgba, (color, opacity, outline, shadow): (Option<&Color>, Option<u8>, BarOutline, Option<InnerShadow>), theme: &Theme) -> BarLook {
    let fill = rgba(color, theme).map_or(fill, |c| with_opacity(c, opacity.unwrap_or(100)));
    let stroke = match outline {
        BarOutline::Auto => Some(BAR_OUTLINE),
        BarOutline::None => None,
        BarOutline::Solid { color, width } => Some((
            rgba(color.as_ref(), theme).unwrap_or(BAR_OUTLINE.0),
            width.filter(|w| w.is_finite()).map_or(BAR_OUTLINE.1, |w| w.clamp(0.0, 1584.0)),
        )),
    };
    let finite = |v: f32| if v.is_finite() { v.clamp(0.0, 1584.0) } else { 0.0 };
    let shadow = shadow.map(|s| ShadowLook {
        blur: finite(s.blur),
        distance: finite(s.distance),
        direction: if s.direction.is_finite() { s.direction.rem_euclid(360.0) } else { 0.0 },
        color: with_opacity(rgba(Some(&s.color), theme).unwrap_or([0, 0, 0, 0xFF]), s.opacity),
    });
    BarLook { fill, stroke, shadow }
}

/// A chart's up/down bars resolved against the theme.
fn up_down_bars(u: &ChartUpDownBars, theme: &Theme) -> UpDownBarsData {
    UpDownBarsData {
        gap_width: u.gap_width.min(500),
        up: bar_look(UP_FILL, (u.up.as_ref(), u.up_opacity, u.up_outline, u.up_shadow), theme),
        down: bar_look(DOWN_FILL, (u.down.as_ref(), u.down_opacity, u.down_outline, u.down_shadow), theme),
    }
}

/// Kinds whose single series Excel colours point by point when vary colors is on.
fn varies_by_point(k: ChartKind) -> bool {
    use ChartKind::*;
    matches!(
        k,
        ColumnClustered
            | ColumnStacked
            | ColumnStacked100
            | BarClustered
            | BarStacked
            | BarStacked100
            | Line
            | LineMarkers
            | LineStacked
            | Scatter
            | ScatterLines
            | Bubble
    )
}

fn rgba(c: Option<&Color>, theme: &Theme) -> Option<Rgba> {
    c.and_then(|c| c.resolve(theme)).map(|[r, g, b]| [r, g, b, 0xFF])
}

/// A series' point overrides resolved against the theme, sorted by index, capped.
fn point_styles(s: &Series, theme: &Theme) -> Vec<PointStyle> {
    let mut out: Vec<PointStyle> = s
        .points
        .iter()
        .filter(|p| (p.index as usize) < MAX_POINTS)
        .take(MAX_POINT_STYLES)
        .map(|p| {
            let m = p.marker.as_ref();
            PointStyle {
                index: p.index as usize,
                fill: rgba(p.fill.as_ref(), theme),
                line: rgba(p.line.as_ref(), theme),
                marker_symbol: m.map(|m| m.symbol).unwrap_or_default(),
                marker_size: m.and_then(|m| m.size).map(|v| f32::from(v.clamp(2, 72))),
                marker_fill: rgba(m.and_then(|m| m.fill.as_ref()), theme),
                marker_line: rgba(m.and_then(|m| m.line.as_ref()), theme),
                explosion: p.explosion.map(|e| e.min(400) as f32 / 100.0).unwrap_or(0.0),
                invert_if_negative: p.invert_if_negative,
            }
        })
        .collect();
    out.sort_by_key(|p| p.index);
    out.dedup_by_key(|p| p.index);
    out
}

#[cfg(test)]
mod explicit_style_palette_tests {
    use super::*;

    /// Verifies grayscale palette selection and fallback boundaries for explicit styles 1 and 9.
    #[test]
    fn explicit_style_palette_boundaries() {
        let theme = Workbook::default().theme;

        for style in [1, 9] {
            for count in [0, 17, 255] {
                for index in [0, 1, 4, 8, 16] {
                    assert_eq!(chart_style_series_color(&theme, style, index, count), series_color(&theme, index));
                }
            }

            for (count, expected_first) in [(1, 0x61), (4, 0x61), (5, 0x55), (8, 0x55), (9, 0x4F), (16, 0x4F)] {
                assert_eq!(
                    chart_style_series_color(&theme, style, 0, count),
                    [expected_first, expected_first, expected_first, 255],
                    "style {style}, count {count}",
                );

                assert_eq!(
                    chart_style_series_color(&theme, style, 16, count),
                    series_color(&theme, 16),
                    "out-of-range index for style {style}, count {count}",
                );
            }
        }

        for style in [0, 2, 10, 48] {
            assert_eq!(chart_style_series_color(&theme, style, 0, 4), series_color(&theme, 0));
        }
    }
}

#[cfg(test)]
mod label_budget_tests {
    use gridcraft_model::Workbook;

    /// Security: category labels are clipped before they are copied, with one byte budget per
    /// series. A formula broadcasting one long text to 100,000 categories used to copy it
    /// 100,000 times (3.3 GB).
    #[test]
    fn category_labels_share_one_byte_budget() {
        let wb = Workbook::new();
        let (texts, _) = super::category_table(&wb, 0, r#"=IF(SEQUENCE(100000),REPT("x",32767))"#, "", super::MAX_POINTS, true, false);
        assert_eq!(texts.len(), 100_000);
        assert_eq!(texts.first().map(String::len), Some(super::MAX_LABEL_CHARS));
        assert!(texts.iter().map(String::len).sum::<usize>() <= super::MAX_CATEGORY_BYTES);
        // Labels are cut at character boundaries.
        assert_eq!(super::clip_label("aé", 2), "a");
        assert_eq!(super::clip_label("aé", 3), "aé");
    }

    /// Cells on discarded outer levels (only the innermost labels and three outer levels are
    /// kept) spend none of the byte budget.
    #[test]
    fn discarded_levels_do_not_spend_the_label_budget() {
        let mut wb = Workbook::new();
        let rows = 8000u32;
        if let Some(sh) = wb.sheet_mut(0) {
            for r in 0..rows {
                for c in 0..5 {
                    sh.set_value(gridcraft_core::CellRef::new(r, c), gridcraft_core::Value::text("x".repeat(255)));
                }
            }
        }
        // Five columns: column A is a fourth outer level and is discarded.
        let (inner, outer) = super::category_table(&wb, 0, "=A1:E8000", "", super::MAX_POINTS, true, false);
        assert_eq!(outer.len(), 3);
        assert_eq!(inner.last().map(String::len), Some(super::MAX_LABEL_CHARS));
        assert_eq!(outer.first().and_then(|l| l.last()).map(String::len), Some(super::MAX_LABEL_CHARS));
    }
}

#[cfg(test)]
mod tests {
    use gridcraft_model::Workbook;

    use super::*;

    fn book(rows: u32, cols: u32) -> Workbook {
        let mut wb = Workbook::new();
        if let Some(s) = wb.sheet_mut(0) {
            s.name = "My Sheet".into();
            for r in 0..rows {
                for c in 0..cols {
                    s.set_value(CellRef::new(r, c), Value::Number(f64::from(r * 10 + c)));
                }
            }
        }
        wb
    }

    #[test]
    fn a_long_reference_is_clipped_before_it_is_evaluated() {
        let wb = book(120_000, 3);
        let rows = |f: &str, limit| {
            let g = clipped_reference(&wb, 0, f, limit)?;
            let (_, r) = parse_ref(&wb, 0, &g)?;
            Some((g, u64::from(r.height())))
        };
        // 1,000,000 rows: at most `MAX_POINTS` of them are asked for.
        assert_eq!(rows("'My Sheet'!$A$1:$A$1000000", MAX_POINTS), Some(("'My Sheet'!A1:A100000".to_string(), 100_000)));
        assert_eq!(rows("A5:A1048576", MAX_POINTS).map(|r| r.1), Some(100_000));
        assert_eq!(rows("A:A", 50_000).map(|r| r.1), Some(50_000));
        // Never below what keeps calc trimming the clipped reference like the whole one.
        assert_eq!(rows("A1:A1000000", 100).map(|r| r.1), Some(16_385));
        // Wide references keep whole rows.
        assert_eq!(rows("A1:C1000000", MAX_POINTS).map(|r| r.1), Some(100_000));
        // Small references, single cells and anything that isn't a plain reference are left alone.
        assert_eq!(rows("A1:A9000", MAX_POINTS), None);
        assert_eq!(rows("A1:A20000", MAX_POINTS), None);
        assert_eq!(rows("B2", MAX_POINTS), None);
        assert_eq!(rows("SUM(A1:A1000000)", MAX_POINTS), None);
        assert_eq!(rows("{1,2,3}", MAX_POINTS), None);
    }

    #[test]
    fn clipping_does_not_change_the_points() {
        for (rows, cols) in [(10, 1), (30_000, 1), (30_000, 2), (3, 4)] {
            let wb = book(rows, cols);
            for f in ["'My Sheet'!A1:A1000000", "'My Sheet'!$A$3:$B$1048576", "A:A", "A1:C1000000", "(A1:A1000000,B1:B1000000)", "A2:A20000"] {
                for limit in [100, 7_843, 25_000, MAX_POINTS] {
                    let clipped = eval_list_in(&wb, 0, f, limit, 0);
                    let whole: Vec<Value> = match evaluate(&wb, 0, CellRef::default(), f) {
                        Value::Array(a) => a.iter().take(limit).cloned().collect(),
                        v => vec![v],
                    };
                    if f.starts_with('(') {
                        // A union is read part by part; each part keeps its own order.
                        assert!(clipped.len() <= limit);
                        continue;
                    }
                    assert_eq!(clipped, whole, "{f} limit {limit} on {rows}x{cols}");
                }
            }
        }
    }
}
