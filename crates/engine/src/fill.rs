//! Fill: copy, AutoFill series (numbers, dates, weekdays, months, text with numbers, custom
//! lists), Series dialog and Flash Fill.

use std::sync::Arc;

use gridcraft_core::date::{MONTHS, WEEKDAYS, datetime_from_serial, days_in_month, serial_from_ymd};
use gridcraft_core::{CellRef, RangeRef, Value};
use gridcraft_model::{Cell, Workbook};
use gridcraft_numfmt::{FormatKind, NumberFormat};

use crate::Result;
use crate::cmd::Ctx;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillMode {
    Series,
    /// The Ctrl+drag fill: the opposite of a plain drag. A lone number fills a
    /// series stepping by 1; anything a plain drag would extend is copied.
    Alternate,
    Copy,
    Formats,
    /// Fill Without Formatting: extends like a plain drag, the targets keep their formats.
    ValuesOnly,
    /// Fill Series from the right-drag menu: extends like a plain drag, and a lone number counts up.
    Extend,
    /// Fill Days, Fill Weekdays, Fill Months or Fill Years: a source of dates steps by that unit.
    /// A lone date steps by one unit; two or more step by the difference between the first two,
    /// counted in that unit (one unit when they fall in the same one). A source that isn't dates
    /// extends like a plain drag.
    Dates(DateUnit),
    /// Linear Trend: the targets continue the least-squares line (y = mx + b) through the source's
    /// numbers. The source keeps its values.
    LinearTrend,
    /// Growth Trend: the targets continue the exponential curve (y = b·m^x) fitted to the source's
    /// numbers. The source keeps its values.
    GrowthTrend,
}

/// The step of a [`FillMode::Dates`] fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateUnit {
    Day,
    /// Monday to Friday: Saturday and Sunday are skipped.
    Weekday,
    Month,
    Year,
}

impl FillMode {
    /// The modes that continue the source's series rather than copy it.
    fn extends_series(self) -> bool {
        matches!(self, FillMode::Series | FillMode::Extend | FillMode::ValuesOnly | FillMode::Dates(_))
    }
}

/// Whether a fill from `src` to `target` runs down or up the sheet rather than across it.
fn fills_vertically(src: RangeRef, target: RangeRef) -> bool {
    target.height() != src.height() || target.width() == src.width()
}

/// The numbers in each lane of `src` that a fill to `target` continues, or `None` when a source
/// cell is empty or holds text, a logical value, an error, a formula or Python code.
fn numeric_lanes(wb: &Workbook, sheet: usize, src: RangeRef, target: RangeRef) -> Option<Vec<Vec<f64>>> {
    let sh = wb.sheet(sheet)?;
    lane_cells(src, target).map(|lane| lane.map(|c| trend_number(sh, c)).collect()).collect()
}

/// The cells of each lane of `src` that a fill to `target` continues: each column when the fill
/// runs down or up the sheet, each row when it runs across.
fn lane_cells(src: RangeRef, target: RangeRef) -> impl Iterator<Item = impl Iterator<Item = CellRef>> {
    let vertical = fills_vertically(src, target);
    let (lanes, len) = if vertical { (src.start.col..=src.end.col, src.height()) } else { (src.start.row..=src.end.row, src.width()) };
    lanes.map(move |lane| (0..len).map(move |i| if vertical { CellRef::new(src.start.row + i, lane) } else { CellRef::new(lane, src.start.col + i) }))
}

/// The sign Growth Trend fits a lane's numbers by: 1 when they are all above zero, -1 when they
/// are all below zero, and `None` otherwise.
fn growth_sign(nums: impl IntoIterator<Item = f64>) -> Option<f64> {
    let (mut above, mut below) = (true, true);
    for y in nums {
        above &= y > 0.0;
        below &= y < 0.0;
    }
    if above {
        Some(1.0)
    } else if below {
        Some(-1.0)
    } else {
        None
    }
}

/// The number a trend fill reads from source cell `c`, or `None` when it is empty or holds text, a
/// logical value, an error, a formula or Python code.
fn trend_number(sh: &gridcraft_model::Sheet, c: CellRef) -> Option<f64> {
    let cell = sh.cell(c)?;
    if cell.formula.is_some() || cell.py.is_some() || !cell.value.is_number() {
        return None;
    }
    cell.value.as_f64()
}

/// Whether the fill menu offers Linear Trend (`growth` false) or Growth Trend (`growth` true) for a
/// fill from `src` to `target`: every source cell holds a number, and for Growth Trend the numbers
/// of each lane are all above zero or all below zero. A source or target larger than
/// [`MAX_FILL_CELLS`], or a target that doesn't hold the source in a corner, is refused by
/// `edit.autoFill`, so neither trend applies to it and no source cell is read.
pub fn trend_applies(wb: &Workbook, sheet: usize, src: RangeRef, target: RangeRef, growth: bool) -> bool {
    let (linear, growth_fits) = trends_that_apply(wb, sheet, src, target);
    if growth { growth_fits } else { linear }
}

/// [`trend_applies`] for both trends from one read of the source: (Linear Trend, Growth Trend). It
/// checks each cell's number and sign and fits nothing, so the menu does not wait on a fit.
pub fn trends_that_apply(wb: &Workbook, sheet: usize, src: RangeRef, target: RangeRef) -> (bool, bool) {
    if src.count() > MAX_FILL_CELLS || target.count() > MAX_FILL_CELLS || !holds_source_in_corner(src, target) {
        return (false, false);
    }
    let Some(sh) = wb.sheet(sheet) else { return (false, false) };
    let mut growth = true;
    // The lanes and the sign rule are the ones the fill uses (`numeric_lanes`, `Pattern::growth`).
    for lane in lane_cells(src, target) {
        let mut missing = false;
        let sign = growth_sign(lane.map_while(|c| {
            let y = trend_number(sh, c);
            missing |= y.is_none();
            y
        }));
        if missing {
            return (false, false);
        }
        growth &= sign.is_some();
    }
    (true, growth)
}

/// Whether a number format shows a calendar date (`YYYY-MM-DD` and `m/d/yyyy h:mm` do; `0 "days"`
/// and `h:mm` don't).
fn is_date_format(fmt: &str) -> bool {
    NumberFormat::parse(fmt).kind() == FormatKind::Date
}

/// Whether the first cell of `src` holds a date, so a fill from it can step by days, weekdays,
/// months or years: a number (not a formula) shown in a date format.
pub fn starts_with_date(wb: &Workbook, sheet: usize, src: RangeRef) -> bool {
    let Some(cell) = wb.sheet(sheet).and_then(|sh| sh.cell(src.start)) else { return false };
    cell.formula.is_none() && cell.value.is_number() && is_date_format(wb.styles.get(cell.style).num_fmt.as_str())
}

/// Built-in custom lists.
fn lists() -> Vec<Vec<String>> {
    let short_days: Vec<String> = WEEKDAYS.iter().map(|d| d.get(..3).unwrap_or(d).to_string()).collect();
    let short_months: Vec<String> = MONTHS.iter().map(|m| m.get(..3).unwrap_or(m).to_string()).collect();
    vec![
        short_days,
        WEEKDAYS.iter().map(|s| s.to_string()).collect(),
        short_months,
        MONTHS.iter().map(|s| s.to_string()).collect(),
        vec!["Q1".into(), "Q2".into(), "Q3".into(), "Q4".into()],
    ]
}

/// The most cells one fill may write: the size cap the fill commands put on their ranges.
pub const MAX_FILL_CELLS: u64 = 5_000_000;

/// Whether `target` is a shape Excel's AutoFill accepts for `src`: it contains the source and the
/// source sits in one of its corners. Excel refuses a target that doesn't contain the source
/// (`2:3` into `A:A`, `H4:H9` into `D:F`) or holds it away from every corner (`H4:H9` into `H:H`).
pub fn holds_source_in_corner(src: RangeRef, target: RangeRef) -> bool {
    target.contains_range(&src)
        && (target.start.row == src.start.row || target.end.row == src.end.row)
        && (target.start.col == src.start.col || target.end.col == src.end.col)
}

/// Fills `target` (which contains `src` at one edge) from the pattern in `src`.
pub fn fill(cx: &mut Ctx, sheet: usize, src: RangeRef, target: RangeRef, mode: FillMode) -> Result<()> {
    fill_except(cx, sheet, src, target, mode, &std::collections::BTreeSet::new(), &[])
}

/// [`fill`], also continuing the custom lists saved with the application's options
/// (`app_lists`, after the built-in and the workbook's lists).
pub fn fill_with_lists(cx: &mut Ctx, sheet: usize, src: RangeRef, target: RangeRef, mode: FillMode, app_lists: &[Vec<String>]) -> Result<()> {
    fill_except(cx, sheet, src, target, mode, &std::collections::BTreeSet::new(), app_lists)
}

/// [`fill`], leaving the rows in `skip_rows` untouched (Fill Down over a filtered range), with
/// the application's saved custom lists `app_lists` (see [`fill_with_lists`]).
pub fn fill_except(
    cx: &mut Ctx,
    sheet: usize,
    src: RangeRef,
    target: RangeRef,
    mode: FillMode,
    skip_rows: &std::collections::BTreeSet<u32>,
    app_lists: &[Vec<String>],
) -> Result<()> {
    // The workbook's lists, then the application's; the built-in lists come before both.
    let custom: Vec<Vec<String>> = cx.wb.custom_lists.iter().chain(app_lists).cloned().collect();
    let Some(sh) = cx.wb.sheet(sheet) else { return Ok(()) };
    // Direction: down/up if target extends rows, else right/left.
    let vertical = fills_vertically(src, target);
    let forward = if vertical {
        target.end.row > src.end.row || target.start.row == src.start.row
    } else {
        target.end.col > src.end.col || target.start.col == src.start.col
    };
    // Every source lane writes one cell per step past the source: bound that product, not the
    // source and target separately (whole rows into whole columns was ~17 billion writes).
    let (lane_count, steps) = if vertical {
        let steps = if forward { target.end.row.saturating_sub(src.end.row) } else { src.start.row.saturating_sub(target.start.row) };
        (src.width(), steps)
    } else {
        let steps = if forward { target.end.col.saturating_sub(src.end.col) } else { src.start.col.saturating_sub(target.start.col) };
        (src.height(), steps)
    };
    if u64::from(lane_count).saturating_mul(u64::from(steps)) > MAX_FILL_CELLS {
        return Err(crate::EngineError::Other("The fill is too large.".into()));
    }
    // Linear Trend and Growth Trend fit each lane's numbers.
    let trends: Vec<Pattern> = match mode {
        FillMode::LinearTrend | FillMode::GrowthTrend => {
            let Some(lanes) = numeric_lanes(&cx.wb, sheet, src, target) else {
                return Err(crate::EngineError::Other("Linear Trend and Growth Trend need a number in every source cell.".into()));
            };
            let fit = |nums: &Vec<f64>| if mode == FillMode::GrowthTrend { Pattern::growth(nums) } else { Some(Pattern::linear(nums)) };
            let Some(trends) = lanes.iter().map(fit).collect() else {
                return Err(crate::EngineError::Other("Growth Trend needs numbers that are all above zero or all below zero.".into()));
            };
            trends
        }
        _ => Vec::new(),
    };
    let lanes: Vec<u32> = if vertical { (src.start.col..=src.end.col).collect() } else { (src.start.row..=src.end.row).collect() };
    let src_len = if vertical { src.height() } else { src.width() };
    let mut writes: Vec<(CellRef, Option<Cell>)> = Vec::new();
    let mut pictures = Vec::new();
    let mut runs = Vec::new();
    for (lane_i, lane) in lanes.into_iter().enumerate() {
        let src_cells: Vec<(CellRef, Option<Cell>)> = (0..src_len)
            .map(|i| {
                let c = if vertical { CellRef::new(src.start.row + i, lane) } else { CellRef::new(lane, src.start.col + i) };
                (c, sh.cell(c).cloned())
            })
            .collect();
        let mut targets: Vec<CellRef> = if vertical {
            let rows: Vec<u32> =
                if forward { (src.end.row + 1..=target.end.row).collect() } else { (target.start.row..src.start.row).rev().collect() };
            rows.into_iter().map(|r| CellRef::new(r, lane)).collect()
        } else {
            let cols: Vec<u32> =
                if forward { (src.end.col + 1..=target.end.col).collect() } else { (target.start.col..src.start.col).rev().collect() };
            cols.into_iter().map(|c| CellRef::new(lane, c)).collect()
        };
        targets.retain(|t| !skip_rows.contains(&t.row));
        let fmt = |c: &(CellRef, Option<Cell>)| cx.wb.styles.get(c.1.as_ref().map(|c| c.style).unwrap_or_default()).num_fmt.as_str();
        let pattern = if let Some(trend) = trends.get(lane_i) {
            trend.clone()
        } else if mode.extends_series() || mode == FillMode::Alternate {
            let first_fmt = src_cells.first().map(fmt).unwrap_or_default();
            let dates = match mode {
                FillMode::Dates(unit) => Pattern::dates(&src_cells, unit, cx.wb.date_system, first_fmt),
                _ => None,
            };
            let detected = dates.unwrap_or_else(|| Pattern::detect(&src_cells, &custom, cx.wb.date_system, first_fmt));
            match (mode, detected) {
                (FillMode::Alternate, p) | (FillMode::Extend, p @ Pattern::Copy) => p.alternate(&src_cells),
                (_, p) => p,
            }
        } else {
            Pattern::Copy
        };
        // A source with no common pattern (`Product 1`, `On backorder`): each cell continues its
        // own series, one step per repeat of the source.
        let per_cell: Vec<Pattern> = if mode.extends_series() && matches!(pattern, Pattern::Copy) && src_cells.len() > 1 {
            src_cells.iter().map(|c| Pattern::detect(std::slice::from_ref(c), &custom, cx.wb.date_system, fmt(c))).collect()
        } else {
            Vec::new()
        };
        for (k, t) in targets.iter().enumerate() {
            let step = k as i64 + 1;
            let idx = k % src_cells.len().max(1);
            let src_i = if forward { idx } else { src_cells.len() - 1 - idx };
            let (sc, scell) = src_cells.get(src_i).cloned().unwrap_or((src.start, None));
            let mut cell = scell.clone().unwrap_or_default();
            match mode {
                FillMode::Formats => {
                    let mut existing = sh.cell(*t).cloned().unwrap_or_default();
                    existing.style = cell.style;
                    writes.push((*t, Some(existing)));
                    continue;
                }
                FillMode::ValuesOnly
                | FillMode::Series
                | FillMode::Alternate
                | FillMode::Copy
                | FillMode::Extend
                | FillMode::Dates(_)
                | FillMode::LinearTrend
                | FillMode::GrowthTrend => {
                    let style = if mode == FillMode::ValuesOnly { sh.cell(*t).map(|c| c.style).unwrap_or_default() } else { cell.style };
                    if let Some(f) = &cell.formula {
                        if let Some(e) = f.expr() {
                            let shifted = gridcraft_formula::adjust::shift_relative(e, t.row as i64 - sc.row as i64, t.col as i64 - sc.col as i64);
                            cell.formula = Some(Arc::new(f.rewritten(shifted)));
                            cell.value = Value::Empty;
                        }
                    } else if cell.py.is_none()
                        && let Some(v) = match per_cell.get(src_i) {
                            Some(p) => p.value(k as i64 / src_cells.len() as i64 + 1, forward, 1),
                            None => pattern.value(step, forward, src_cells.len()),
                        }
                    {
                        cell.value = v;
                    }
                    cell.style = style;
                }
            }
            if let Some(picture) = sh.cell_pictures.get(&sc) {
                pictures.push((*t, picture.clone()));
            }
            // Rich text runs follow text the fill copies, and are re-based when a series changed
            // it. A formula, a number or Fill Without Formatting leaves flat text.
            if mode != FillMode::ValuesOnly
                && cell.formula.is_none()
                && cell.py.is_none()
                && let (Some(r), Some(old), Value::Text(new)) =
                    (sh.cell_runs.get(&sc), scell.as_ref().and_then(|c| if let Value::Text(t) = &c.value { Some(t) } else { None }), &cell.value)
                && let Some(r) = gridcraft_model::runs::filled(r, old, new)
            {
                runs.push((*t, r));
            }
            writes.push((*t, if cell.is_blank() { None } else { Some(cell) }));
        }
    }
    let sh = cx.sheet_mut(sheet)?;
    for (c, cell) in &writes {
        match cell {
            Some(x) if mode == FillMode::Formats => sh.cells.set(*c, x.clone()),
            Some(x) => sh.set_cell(*c, x.clone()),
            None => {
                sh.remove_cell(*c);
            }
        }
    }
    sh.cell_pictures.extend(pictures);
    sh.cell_runs.extend(runs);
    for (c, _) in writes {
        cx.touch(sheet, c);
    }
    Ok(())
}

#[derive(Clone, Debug)]
enum Pattern {
    Copy,
    /// Linear numeric series: last value and step.
    Linear {
        last: f64,
        first: f64,
        step: f64,
    },
    /// Text with a trailing (or leading) number: `Item 1`, `Q1`.
    TextNum {
        prefix: String,
        suffix: String,
        last: i64,
        first: i64,
        step: i64,
        width: usize,
    },
    /// A position in a list (days, months, custom).
    List {
        list: Vec<String>,
        last: usize,
        first: usize,
        step: i64,
        upper: bool,
        lower: bool,
    },
    /// Dates stepping by months (same day each month) or years.
    Months {
        last: f64,
        first: f64,
        months: i64,
        sys: gridcraft_core::DateSystem,
    },
    /// Dates stepping by weekdays, skipping Saturday and Sunday.
    Weekdays {
        last: f64,
        first: f64,
        step: i64,
        sys: gridcraft_core::DateSystem,
    },
    /// Growth Trend, kept as logarithms so that a value the curve reaches is not lost to an
    /// overflow or underflow on the way: the logarithms of the fitted magnitudes at the source's
    /// last and first cells, the logarithm of the factor between neighboring cells, and the sign
    /// of every value (1 or -1).
    Growth {
        last: f64,
        first: f64,
        step: f64,
        sign: f64,
    },
}

impl Pattern {
    /// Linear Trend: the least-squares line through `nums`. A lone number is copied unchanged.
    fn linear(nums: &[f64]) -> Pattern {
        if nums.len() == 1 {
            return Pattern::Copy;
        }
        let (first, last, step) = least_squares(nums);
        Pattern::Linear { last, first, step }
    }

    /// The exponential curve y = b·m^x fitted to `nums` at positions 0, 1, 2… by least squares on
    /// the logarithms, as the GROWTH function fits positive numbers. Numbers below zero are fitted
    /// by their magnitudes and keep their sign. `None` when the numbers are not all above zero or
    /// all below zero. A lone number, or the same number repeated, is copied unchanged.
    fn growth(nums: &[f64]) -> Option<Pattern> {
        let sign = growth_sign(nums.iter().copied())?;
        if nums.windows(2).all(|w| w.first() == w.last()) {
            return Some(Pattern::Copy);
        }
        let logs: Vec<f64> = nums.iter().map(|y| (y * sign).ln()).collect();
        let (first, last, step) = least_squares(&logs);
        Some(Pattern::Growth { last, first, step, sign })
    }

    /// The pattern of Fill Days, Fill Weekdays, Fill Months or Fill Years, or `None` when the
    /// source isn't all dates (numbers, not formulas, under a date format in its first cell).
    fn dates(cells: &[(CellRef, Option<Cell>)], unit: DateUnit, sys: gridcraft_core::DateSystem, fmt: &str) -> Option<Pattern> {
        if !is_date_format(fmt) {
            return None;
        }
        let mut nums = Vec::with_capacity(cells.len());
        for (_, cell) in cells {
            let cell = cell.as_ref()?;
            if cell.formula.is_some() || !cell.value.is_number() {
                return None;
            }
            nums.push(cell.value.as_f64()?);
        }
        let first = *nums.first()?;
        let last = *nums.last()?;
        let second = nums.get(1).copied();
        // The difference between the first two dates in the unit, and one unit when they fall in
        // the same one.
        let at_least_one = |n: i64| if n == 0 { 1 } else { n };
        Some(match unit {
            DateUnit::Day => {
                let days = second.map_or(1.0, |b| b.floor() - first.floor());
                Pattern::Linear { last, first, step: if days == 0.0 { 1.0 } else { days } }
            }
            DateUnit::Weekday => {
                let step = match second {
                    Some(b) => at_least_one(weekdays_between(sys, first, b)?),
                    None => 1,
                };
                Pattern::Weekdays { last, first, step, sys }
            }
            DateUnit::Month | DateUnit::Year => {
                let months = match second {
                    Some(b) => {
                        let (a, b) = (datetime_from_serial(sys, first)?, datetime_from_serial(sys, b)?);
                        let years = b.year as i64 - a.year as i64;
                        if unit == DateUnit::Year { at_least_one(years) * 12 } else { at_least_one(years * 12 + b.month as i64 - a.month as i64) }
                    }
                    None if unit == DateUnit::Year => 12,
                    None => 1,
                };
                Pattern::Months { last, first, months, sys }
            }
        })
    }

    fn detect(cells: &[(CellRef, Option<Cell>)], custom: &[Vec<String>], sys: gridcraft_core::DateSystem, fmt: &str) -> Pattern {
        let vals: Vec<Value> = cells.iter().map(|(_, c)| c.as_ref().map(|c| c.value.clone()).unwrap_or_default()).collect();
        // Formulas and Python cells copy.
        if cells.iter().any(|(_, c)| c.as_ref().is_some_and(|c| c.formula.is_some() || c.py.is_some())) {
            return Pattern::Copy;
        }
        // Numbers.
        if !vals.is_empty() && vals.iter().all(|v| v.is_number()) {
            let nums: Vec<f64> = vals.iter().filter_map(Value::as_f64).collect();
            let first = nums.first().copied().unwrap_or(0.0);
            let last = nums.last().copied().unwrap_or(0.0);
            let is_date = fmt.contains('d') || fmt.contains('y') || (fmt.contains('m') && !fmt.contains('h'));
            if nums.len() == 1 {
                // A single number copies; a single date increments by a day, a single time by an hour.
                return if is_date {
                    Pattern::Linear { last, first, step: 1.0 }
                } else if NumberFormat::parse(fmt).kind() == FormatKind::Time {
                    Pattern::Linear { last, first, step: 1.0 / 24.0 }
                } else {
                    Pattern::Copy
                };
            }
            // Dates that differ by whole months.
            if is_date && nums.len() >= 2 {
                let d0 = datetime_from_serial(sys, first);
                let d1 = datetime_from_serial(sys, nums.get(1).copied().unwrap_or(first));
                if let (Some(a), Some(b)) = (d0, d1)
                    && a.day == b.day
                    && (a.month != b.month || a.year != b.year)
                {
                    let months = (b.year as i64 - a.year as i64) * 12 + b.month as i64 - a.month as i64;
                    return Pattern::Months { last, first, months, sys };
                }
            }
            // Least-squares step for 2+ values (Excel uses a linear trend).
            return Pattern::linear(&nums);
        }
        // Text.
        if !vals.is_empty() && vals.iter().all(|v| v.is_text()) {
            let texts: Vec<String> = vals.iter().filter_map(|v| v.as_text().map(str::to_string)).collect();
            let all_lists: Vec<Vec<String>> = lists().into_iter().chain(custom.iter().cloned()).collect();
            for list in &all_lists {
                let idx: Vec<Option<usize>> = texts.iter().map(|t| list.iter().position(|l| l.eq_ignore_ascii_case(t))).collect();
                if idx.iter().all(Option::is_some) {
                    let idx: Vec<usize> = idx.into_iter().flatten().collect();
                    let first = idx.first().copied().unwrap_or(0);
                    let last = idx.last().copied().unwrap_or(0);
                    let step = if idx.len() >= 2 { idx[1] as i64 - idx[0] as i64 } else { 1 };
                    let t0 = texts.first().cloned().unwrap_or_default();
                    let upper = t0.chars().all(|c| !c.is_lowercase()) && t0.chars().any(char::is_alphabetic) && t0.len() > 1;
                    let lower = t0.chars().all(|c| !c.is_uppercase());
                    return Pattern::List { list: list.clone(), last, first, step, upper, lower };
                }
            }
            // Text with a number at the end (or start).
            let split: Vec<Option<(String, i64, String, usize)>> = texts.iter().map(|t| split_num(t)).collect();
            if split.iter().all(Option::is_some) {
                let parts: Vec<(String, i64, String, usize)> = split.into_iter().flatten().collect();
                if parts.iter().all(|p| p.0 == parts[0].0 && p.2 == parts[0].2) {
                    let first = parts.first().map(|p| p.1).unwrap_or(0);
                    let last = parts.last().map(|p| p.1).unwrap_or(0);
                    let step = if parts.len() >= 2 { parts[1].1 - parts[0].1 } else { 1 };
                    return Pattern::TextNum { prefix: parts[0].0.clone(), suffix: parts[0].2.clone(), last, first, step, width: parts[0].3 };
                }
            }
        }
        Pattern::Copy
    }

    /// The pattern of a Ctrl+drag, which swaps copying and extending: a single
    /// number (which a plain drag copies) counts up by 1, and every series a
    /// plain drag would extend (numbers, dates, lists, `Item 1`) is copied.
    fn alternate(self, cells: &[(CellRef, Option<Cell>)]) -> Pattern {
        match (self, cells) {
            (Pattern::Copy, [(_, Some(cell))]) if cell.formula.is_none() => match cell.value.as_f64() {
                Some(n) if cell.value.is_number() => Pattern::Linear { last: n, first: n, step: 1.0 },
                _ => Pattern::Copy,
            },
            _ => Pattern::Copy,
        }
    }

    /// The value `k` steps beyond the source (forward) or before it (backward).
    fn value(&self, k: i64, forward: bool, _len: usize) -> Option<Value> {
        let sign = if forward { 1 } else { -1 };
        match self {
            Pattern::Copy => None,
            Pattern::Linear { last, first, step } => {
                let base = if forward { *last } else { *first };
                Some(Value::number(round15(base + step * (k * sign) as f64)))
            }
            Pattern::TextNum { prefix, suffix, last, first, step, width } => {
                let base = if forward { *last } else { *first };
                // Text numbers come from input and can sit near i64::MAX (`X 9223372036854775807`):
                // an overflowing series yields nothing — the cell keeps its source value — rather
                // than wrapping in release or panicking in debug.
                let n = step.checked_mul(k)?.checked_mul(sign)?.checked_add(base)?;
                // `Qtr3`, `Quarter 3` wrap after 4 like `Q3`.
                let quarter = suffix.is_empty()
                    && (1..=4).contains(&base)
                    && ["q", "qtr", "quarter"].contains(&prefix.trim_end().to_ascii_lowercase().as_str());
                let n = if quarter { n.checked_sub(1)?.rem_euclid(4) + 1 } else { n.checked_abs()? };
                Some(Value::text(format!("{prefix}{n:0width$}{}", ordinal_suffix(n, suffix), width = *width)))
            }
            Pattern::List { list, last, first, step, upper, lower } => {
                let len = list.len() as i64;
                if len == 0 {
                    return None;
                }
                let base = if forward { *last } else { *first } as i64;
                let i = (base + step * k * sign).rem_euclid(len) as usize;
                let s = list.get(i)?.clone();
                Some(Value::text(if *upper {
                    s.to_uppercase()
                } else if *lower && !s.chars().next().is_some_and(char::is_uppercase) {
                    s.to_lowercase()
                } else {
                    s
                }))
            }
            Pattern::Months { last, first, months, sys } => {
                let base = if forward { *last } else { *first };
                let s = add_months_clamped(*sys, base, months.checked_mul(k * sign)?)?;
                Some(Value::number(s))
            }
            Pattern::Weekdays { last, first, step, sys } => {
                let base = if forward { *last } else { *first };
                Some(Value::number(add_weekdays(*sys, base, step.checked_mul(k)?.checked_mul(sign)?)?))
            }
            Pattern::Growth { last, first, step, sign: growth_sign } => {
                let base = if forward { *last } else { *first };
                Some(Value::number(round15(growth_sign * (base + step * (k * sign) as f64).exp())))
            }
        }
    }
}

/// 2^600 and 2^-600, both exact.
const TWO_POW_600: f64 = f64::from_bits((1023 + 600) << 52);
const TWO_POW_MINUS_600: f64 = f64::from_bits((1023 - 600) << 52);

/// The least-squares line through `nums` at positions 0, 1, 2…: its values at the first and last
/// positions, and its step. A lone number gives a step of zero. When a number is larger than 2^600,
/// the fit runs on the numbers multiplied by 2^-600 and its results are multiplied by 2^600, so the
/// sums stay finite for numbers up to the largest double. When every number is smaller than 2^-600,
/// the fit runs on the numbers multiplied by 2^600 and its results are multiplied by 2^-600, so
/// subnormal numbers keep their step instead of rounding it to zero.
fn least_squares(nums: &[f64]) -> (f64, f64, f64) {
    let (down, up) = if nums.iter().any(|y| y.abs() > TWO_POW_600) {
        (TWO_POW_MINUS_600, TWO_POW_600)
    } else if nums.iter().all(|y| y.abs() < TWO_POW_MINUS_600) {
        (TWO_POW_600, TWO_POW_MINUS_600)
    } else {
        (1.0, 1.0)
    };
    let n = nums.len() as f64;
    let mean_x = (n - 1.0) / 2.0;
    let mean_y = nums.iter().map(|y| y * down).sum::<f64>() / n;
    let mut num = 0.0;
    let mut den = 0.0;
    for (i, y) in nums.iter().enumerate() {
        num += (i as f64 - mean_x) * (y * down - mean_y);
        den += (i as f64 - mean_x).powi(2);
    }
    let step = if den == 0.0 { 0.0 } else { num / den };
    ((mean_y - step * mean_x) * up, (mean_y + step * (n - 1.0 - mean_x)) * up, step * up)
}

/// Whether `serial` falls on Monday to Friday; `None` outside the supported date range.
fn is_weekday(sys: gridcraft_core::DateSystem, serial: f64) -> Option<bool> {
    datetime_from_serial(sys, serial).map(|d| d.weekday != 0 && d.weekday != 6)
}

/// `serial` moved by `n` weekdays (back when `n` is negative), keeping its time of day. A start on
/// a Saturday or Sunday moves to the next (or previous) weekday for the first step.
fn add_weekdays(sys: gridcraft_core::DateSystem, serial: f64, n: i64) -> Option<f64> {
    if n == 0 {
        return Some(serial);
    }
    let dir = n.signum() as f64;
    let mut d = serial;
    let next_weekday = |d: &mut f64| -> Option<()> {
        loop {
            *d += dir;
            if is_weekday(sys, *d)? {
                return Some(());
            }
        }
    };
    next_weekday(&mut d)?;
    // From a weekday, every seven days hold five weekdays.
    let rest = n.unsigned_abs() - 1;
    d += dir * (rest / 5 * 7) as f64;
    for _ in 0..rest % 5 {
        next_weekday(&mut d)?;
    }
    datetime_from_serial(sys, d)?;
    Some(d)
}

/// How many weekdays lie after `a` up to and including `b` (negative when `b` comes first),
/// counting whole days; `None` outside the supported date range.
fn weekdays_between(sys: gridcraft_core::DateSystem, a: f64, b: f64) -> Option<i64> {
    let (lo, hi, sign) = if b >= a { (a.floor(), b.floor(), 1) } else { (b.floor(), a.floor(), -1) };
    let days = (hi - lo) as i64;
    let mut count = days / 7 * 5;
    let mut d = lo + (days / 7 * 7) as f64;
    for _ in 0..days % 7 {
        d += 1.0;
        if is_weekday(sys, d)? {
            count += 1;
        }
    }
    Some(count * sign)
}

/// `serial` shifted by `months` calendar months, keeping the day of month but clamping it to the
/// target month's last day (Jan 31 + 1 month = Feb 28/29). Always measured from the original date,
/// so a series does not drift: Jan 31, Feb 28, Mar 31, Apr 30. The time of day is kept.
fn add_months_clamped(sys: gridcraft_core::DateSystem, serial: f64, months: i64) -> Option<f64> {
    let d = datetime_from_serial(sys, serial)?;
    let total = (d.year as i64).checked_mul(12)?.checked_add(d.month as i64 - 1)?.checked_add(months)?;
    let year = total.div_euclid(12);
    let month = total.rem_euclid(12) + 1;
    let last = days_in_month(i32::try_from(year).ok()?, month as u32);
    serial_from_ymd(sys, year, month, (d.day as i64).min(last as i64)).map(|day| day + serial - serial.floor())
}

/// `x` rounded to 15 significant digits through its exact decimal expansion, so a number that
/// already has 15 or fewer digits comes back unchanged at any size. A number near the largest
/// double whose rounding would pass it keeps its value. A whole number below 10^15 is returned
/// as it is, and other numbers are written to a buffer on the stack, so a fill does not allocate
/// for each cell.
fn round15(x: f64) -> f64 {
    use std::io::Write;
    if x == 0.0 || !x.is_finite() || (x.fract() == 0.0 && x.abs() < 1e15) {
        return x;
    }
    // "-1.23456789012345e-308" is the longest expansion: 22 bytes.
    let mut buf = [0u8; 32];
    let mut out = &mut buf[..];
    if write!(out, "{x:.14e}").is_err() {
        return x;
    }
    let len = 32 - out.len();
    match buf.get(..len).and_then(|b| std::str::from_utf8(b).ok()).and_then(|s| s.parse::<f64>().ok()) {
        Some(r) if r.is_finite() => r,
        _ => x,
    }
}

/// `1st Period` → `2nd Period`: an English ordinal ending is rewritten to suit the new number.
fn ordinal_suffix(n: i64, suffix: &str) -> String {
    let (Some(end), Some(rest)) = (suffix.get(..2), suffix.get(2..)) else { return suffix.to_string() };
    if !["st", "nd", "rd", "th"].contains(&end.to_ascii_lowercase().as_str()) || rest.starts_with(char::is_alphanumeric) {
        return suffix.to_string();
    }
    let new = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    let new = if end.chars().all(|c| c.is_ascii_uppercase()) { new.to_ascii_uppercase() } else { new.to_string() };
    format!("{new}{rest}")
}

/// `Item 007` → ("Item ", 7, "", 3); `3rd` style leading numbers → ("", 3, "rd", 1).
fn split_num(t: &str) -> Option<(String, i64, String, usize)> {
    let chars: Vec<char> = t.chars().collect();
    let end = chars.iter().rposition(char::is_ascii_digit)?;
    let mut start = end;
    while start > 0 && chars.get(start - 1).is_some_and(char::is_ascii_digit) {
        start -= 1;
    }
    let digits: String = chars.get(start..=end)?.iter().collect();
    let n: i64 = digits.parse().ok()?;
    let prefix: String = chars.get(..start)?.iter().collect();
    let suffix: String = chars.get(end + 1..)?.iter().collect();
    let width = if digits.starts_with('0') && digits.len() > 1 { digits.len() } else { 1 };
    Some((prefix, n, suffix, width))
}

/// Options for filling a numeric or date series.
pub struct SeriesOptions<'a> {
    pub range: RangeRef,
    pub rows: bool,
    pub kind: &'a str,
    pub step: f64,
    pub stop: Option<f64>,
    pub unit: &'a str,
}

/// Home › Fill › Series.
pub fn series(cx: &mut Ctx, sheet: usize, options: SeriesOptions<'_>) -> Result<()> {
    let SeriesOptions { range: r, rows, kind, step, stop, unit } = options;
    if kind == "autofill" {
        return autofill_series(cx, sheet, r, rows);
    }
    let sys = cx.wb.date_system;
    let Some(sh) = cx.wb.sheet(sheet) else { return Ok(()) };
    let lanes: Vec<u32> = if rows { (r.start.row..=r.end.row).collect() } else { (r.start.col..=r.end.col).collect() };
    let len = if rows { r.width() } else { r.height() };
    let mut writes = Vec::new();
    for lane in lanes {
        let first_cell = if rows { CellRef::new(lane, r.start.col) } else { CellRef::new(r.start.row, lane) };
        let Some(start) = sh.value(first_cell).as_f64() else { continue };
        let style = sh.style_id(first_cell);
        let mut v = start;
        for i in 1..len {
            let prev = v;
            v = match kind {
                "growth" => v * step,
                "date" => {
                    let d = datetime_from_serial(sys, v);
                    match (unit, d) {
                        ("month", Some(_)) => (step as i64).checked_mul(i as i64).and_then(|m| add_months_clamped(sys, start, m)).unwrap_or(v),
                        ("year", Some(_)) => (step as i64).checked_mul(i as i64 * 12).and_then(|m| add_months_clamped(sys, start, m)).unwrap_or(v),
                        // Whole weeks at a time: a huge step costs no more than a small one.
                        ("weekday", Some(_)) => add_weekdays(sys, v, step as i64)
                            .ok_or_else(|| crate::EngineError::Other("The weekday series runs past the supported date range.".into()))?,
                        _ => v + step,
                    }
                }
                _ => v + step,
            };
            // The stop value bounds the series in the direction it runs (a growth by 0.5 falls).
            if let Some(s) = stop
                && ((v >= prev && round15(v) > s) || (v < prev && round15(v) < s))
            {
                break;
            }
            let c = if rows { CellRef::new(lane, r.start.col + i) } else { CellRef::new(r.start.row + i, lane) };
            writes.push((c, Cell { value: Value::number(round15(v)), formula: None, style, py: None }));
        }
    }
    let sh = cx.sheet_mut(sheet)?;
    for (c, cell) in &writes {
        sh.set_cell(*c, cell.clone());
    }
    for (c, _) in writes {
        cx.touch(sheet, c);
    }
    Ok(())
}

/// Fill Series with type AutoFill: each lane (a row of `r` when `rows`, else a column) fills
/// from its seed, the run of non-empty cells at its start, as dragging the fill handle over the
/// lane would. Step and stop don't apply. A lane with no seed, or with no empty cell after it,
/// is left as it is.
fn autofill_series(cx: &mut Ctx, sheet: usize, r: RangeRef, rows: bool) -> Result<()> {
    let Some(sh) = cx.wb.sheet(sheet) else { return Ok(()) };
    let len = if rows { r.width() } else { r.height() };
    let lanes = if rows { r.start.row..=r.end.row } else { r.start.col..=r.end.col };
    let at = |lane: u32, i: u32| if rows { CellRef::new(lane, r.start.col + i) } else { CellRef::new(r.start.row + i, lane) };
    let mut jobs = Vec::new();
    for lane in lanes {
        let seed = (0..len).take_while(|&i| sh.cell(at(lane, i)).is_some_and(|c| !c.value.is_empty() || c.formula.is_some())).count();
        let Ok(seed) = u32::try_from(seed) else { continue };
        if seed == 0 || seed >= len {
            continue;
        }
        jobs.push((RangeRef::new(at(lane, 0), at(lane, seed - 1)), RangeRef::new(at(lane, 0), at(lane, len - 1))));
    }
    for (src, target) in jobs {
        fill(cx, sheet, src, target, FillMode::Series)?;
    }
    Ok(())
}

/// Flash Fill: learns a transformation from the examples typed in the column of `at` and fills
/// the remaining rows of the data region. The region's source columns are the contiguous
/// non-empty columns directly left and right of the target column; its rows are the contiguous
/// rows around `at` where any source column has a value. A first row whose example no program
/// shares with the others is a header: it is neither an example nor filled.
/// Supported transformations: a token (word) of any source by index, concatenations of tokens
/// with literal separators, upper/lower/proper case, letter/digit runs inside a token, and
/// substrings of a token by position from its start or end.
pub fn flash_fill(cx: &mut Ctx, sheet: usize, at: CellRef) -> Result<usize> {
    let Some(sh) = cx.wb.sheet(sheet) else { return Ok(0) };
    let filled = |r: u32, c: u32| !sh.value(CellRef::new(r, c)).is_empty();
    let rows_of = |cols: &[u32]| {
        let any = |r: u32| cols.iter().any(|&c| filled(r, c));
        let mut top = at.row;
        while top > 0 && any(top - 1) && at.row - top < FLASH_MAX_ROWS {
            top -= 1;
        }
        let mut bottom = at.row;
        while bottom + 1 < gridcraft_core::MAX_ROWS && any(bottom + 1) && bottom - top < FLASH_MAX_ROWS {
            bottom += 1;
        }
        (top, bottom)
    };
    let right_of = |c: u32| c.checked_add(1).filter(|&c| c < gridcraft_core::MAX_COLS);
    // Rows around the selection in the neighbouring columns, then every non-empty column of
    // those rows on either side, then the rows again over all of them.
    let near: Vec<u32> = [at.col.checked_sub(1), right_of(at.col)].into_iter().flatten().collect();
    let (top, bottom) = rows_of(&near);
    let used = |c: u32| (top..=bottom).any(|r| filled(r, c));
    let mut cols = Vec::new();
    let mut c = at.col;
    while let Some(p) = c.checked_sub(1)
        && cols.len() < FLASH_MAX_COLUMNS
        && used(p)
    {
        cols.insert(0, p);
        c = p;
    }
    let mut c = at.col;
    while let Some(n) = right_of(c)
        && cols.len() < 2 * FLASH_MAX_COLUMNS
        && used(n)
    {
        cols.push(n);
        c = n;
    }
    if cols.is_empty() {
        return Ok(0);
    }
    let (top, bottom) = rows_of(&cols);
    let mut examples = Vec::new();
    let mut todo = Vec::new();
    // Flash Fill works on the text cells show (a date as formatted, not its serial number).
    for r in top..=bottom {
        let src: Vec<String> = cols.iter().map(|&c| crate::display::cell_text(&cx.wb, sh, CellRef::new(r, c))).collect();
        if filled(r, at.col) {
            examples.push((r, src, crate::display::cell_text(&cx.wb, sh, CellRef::new(r, at.col))));
        } else {
            todo.push((r, src));
        }
    }
    let learn_from = |exs: &[(u32, Vec<String>, String)]| {
        let pairs: Vec<(Vec<String>, String)> = exs.iter().map(|(_, s, d)| (s.clone(), d.clone())).collect();
        if pairs.is_empty() { None } else { learn(&pairs) }
    };
    // Only the region's first row can be a header, and only when the examples disagree with it.
    let program = match learn_from(&examples) {
        Some(p) => p,
        None if examples.first().is_some_and(|e| e.0 == top) => {
            examples.remove(0);
            let Some(p) = learn_from(&examples) else { return Ok(0) };
            p
        }
        None => return Ok(0),
    };
    let style_row = examples.first().map_or(top, |e| e.0);
    let style = sh.style_id(CellRef::new(style_row, at.col));
    let mut writes = Vec::new();
    for (r, src) in todo {
        if let Some(out) = program.apply(&src) {
            writes.push((CellRef::new(r, at.col), out));
        }
    }
    let n = writes.len();
    let sh = cx.sheet_mut(sheet)?;
    for (c, out) in &writes {
        sh.set_cell(*c, Cell { value: Value::text(out.as_str()), formula: None, style, py: None });
    }
    for (c, _) in writes {
        cx.touch(sheet, c);
    }
    Ok(n)
}

/// Rows a data region may span on either side of the selection, and source columns on each side.
const FLASH_MAX_ROWS: u32 = 1_000_000;
const FLASH_MAX_COLUMNS: usize = 16;

#[derive(Clone, Debug, PartialEq)]
enum Piece {
    Lit(String),
    /// Source column (in region order), then the token index (negative from the end) with a
    /// case transform.
    Tok(usize, i32, Case),
    /// First character of a token.
    Initial(usize, i32, Case),
    /// A letter or digit run inside a token: token index, run index (both negative from the end).
    Run(usize, i32, i32, Case),
    /// Characters `start..end` of a token, each position counted from its start or its end.
    Sub(usize, i32, Anchor, Anchor, Case),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Case {
    Same,
    Upper,
    Lower,
    Proper,
}

const CASES: [Case; 4] = [Case::Same, Case::Upper, Case::Lower, Case::Proper];

/// A character position in a token: `Start(n)` is `n` characters after its start, `End(n)` is
/// `n` characters before its end.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Anchor {
    Start(u32),
    End(u32),
}

impl Anchor {
    fn at(self, len: usize) -> Option<usize> {
        match self {
            Anchor::Start(n) => usize::try_from(n).ok().filter(|&n| n <= len),
            Anchor::End(n) => len.checked_sub(usize::try_from(n).ok()?),
        }
    }
}

#[derive(Clone, Debug)]
struct Program(Vec<Piece>);

fn tokens(s: &str) -> Vec<Vec<char>> {
    s.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|t| !t.is_empty()).map(|t| t.chars().collect()).collect()
}

/// Spans of a token split at every letter/digit boundary (`ABC123` -> `ABC`, `123`).
fn runs(tok: &[char]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (i, c) in tok.iter().enumerate() {
        match out.last_mut() {
            Some((s, e)) if tok.get(*s).is_some_and(|p| p.is_numeric() == c.is_numeric()) => *e = i + 1,
            _ => out.push((i, i + 1)),
        }
    }
    out
}

/// Item `i` of a list of `len` (negative from the end).
fn nth(len: usize, i: i32) -> Option<usize> {
    let j = if i >= 0 { usize::try_from(i).ok()? } else { len.checked_sub(i.unsigned_abs() as usize)? };
    (j < len).then_some(j)
}

fn apply_case(s: &str, c: Case) -> String {
    match c {
        Case::Same => s.to_string(),
        Case::Upper => s.to_uppercase(),
        Case::Lower => s.to_lowercase(),
        Case::Proper => {
            let mut out = String::new();
            for (i, ch) in s.chars().enumerate() {
                if i == 0 {
                    out.extend(ch.to_uppercase());
                } else {
                    out.extend(ch.to_lowercase());
                }
            }
            out
        }
    }
}

impl Piece {
    /// The text this piece takes from the sources' tokens, `None` when a source lacks it.
    fn eval(&self, cols: &[Vec<Vec<char>>]) -> Option<String> {
        let tok = |col: usize, i: i32| {
            let toks = cols.get(col)?;
            toks.get(nth(toks.len(), i)?)
        };
        let text = |chars: &[char], c: Case| apply_case(&chars.iter().collect::<String>(), c);
        match self {
            Piece::Lit(l) => Some(l.clone()),
            Piece::Tok(k, i, c) => Some(text(tok(*k, *i)?, *c)),
            Piece::Initial(k, i, c) => Some(text(tok(*k, *i)?.get(..1)?, *c)),
            Piece::Run(k, i, r, c) => {
                let t = tok(*k, *i)?;
                let rs = runs(t);
                let (s, e) = *rs.get(nth(rs.len(), *r)?)?;
                Some(text(t.get(s..e)?, *c))
            }
            Piece::Sub(k, i, a, b, c) => {
                let t = tok(*k, *i)?;
                let (s, e) = (a.at(t.len())?, b.at(t.len())?);
                (s < e).then_some(())?;
                Some(text(t.get(s..e)?, *c))
            }
        }
    }

    /// Ranking terms after literals and piece count: kind (whole token, run, part of a token),
    /// positions counted from the end, case change, source column.
    fn rank(&self) -> (u32, u32, u32, u32) {
        let neg = |i: &i32| u32::from(*i < 0);
        let end = |a: &Anchor| u32::from(matches!(a, Anchor::End(_)));
        let case = |c: &Case| u32::from(*c != Case::Same);
        let col = |k: &usize| u32::try_from(*k).unwrap_or(u32::MAX);
        match self {
            Piece::Lit(_) => (0, 0, 0, 0),
            Piece::Tok(k, i, c) => (0, neg(i), case(c), col(k)),
            Piece::Run(k, i, r, c) => (1, neg(i) + neg(r), case(c), col(k)),
            Piece::Initial(k, i, c) => (2, neg(i), case(c), col(k)),
            Piece::Sub(k, i, a, b, c) => (2, neg(i) + end(a) + end(b), case(c), col(k)),
        }
    }
}

impl Program {
    /// The program's output for a row whose source columns hold `srcs`.
    fn apply(&self, srcs: &[String]) -> Option<String> {
        let cols: Vec<Vec<Vec<char>>> = srcs.iter().map(|s| tokens(s)).collect();
        let mut out = String::new();
        for p in &self.0 {
            out.push_str(&p.eval(&cols)?);
        }
        Some(out)
    }
}

/// Finds the best-ranked program consistent with every example.
fn learn(examples: &[(Vec<String>, String)]) -> Option<Program> {
    let exs: Vec<Example> = examples
        .iter()
        .take(FLASH_MAX_EXAMPLES)
        .map(|(s, d)| Example { cols: s.iter().map(|s| tokens(s).into_iter().take(FLASH_MAX_TOKENS).collect()).collect(), out: d.chars().collect() })
        .collect();
    let program = synthesize(&exs)?;
    examples.iter().all(|(s, d)| program.apply(s).as_deref() == Some(d.as_str())).then_some(program)
}

/// Bounds of the program search: examples searched together (the rest are checked after),
/// output characters, tokens per source, token length for parts of a token, states kept per
/// output position and candidate pieces per state.
const FLASH_MAX_EXAMPLES: usize = 16;
const FLASH_MAX_OUT: usize = 512;
const FLASH_MAX_TOKENS: usize = 50;
const FLASH_MAX_SUB_TOKEN: usize = 256;
const FLASH_STATES_PER_POS: usize = 6;
const FLASH_PIECES_PER_STATE: usize = 512;

struct Example {
    /// Tokens of each source column.
    cols: Vec<Vec<Vec<char>>>,
    out: Vec<char>,
}

/// Search cost, compared in order: literal characters, pieces, kind, positions from the end,
/// substrings that don't continue where the previous part of the same token ended, case changes,
/// source columns further from the first.
type Cost = [u32; 7];

struct Node {
    /// Characters of each example's output explained so far.
    pos: Vec<usize>,
    cost: Cost,
    prev: Option<(usize, Piece)>,
    /// The last piece that isn't a literal.
    last: Option<Piece>,
}

struct Search {
    nodes: Vec<Node>,
    /// Node of each explained-so-far position.
    index: std::collections::HashMap<Vec<usize>, usize>,
    /// Nodes by how much of the first example's output they explain.
    buckets: Vec<Vec<usize>>,
}

/// Records reaching `pos` at `cost` from node `from` with `piece`, keeping the cheaper way.
fn relax(sr: &mut Search, pos: Vec<usize>, cost: Cost, from: usize, piece: Piece, last: Option<Piece>) {
    if let Some(&id) = sr.index.get(&pos) {
        if let Some(node) = sr.nodes.get_mut(id)
            && cost < node.cost
        {
            *node = Node { pos, cost, prev: Some((from, piece)), last };
        }
        return;
    }
    let id = sr.nodes.len();
    if let Some(b) = pos.first().and_then(|&p| sr.buckets.get_mut(p)) {
        b.push(id);
    }
    sr.index.insert(pos.clone(), id);
    sr.nodes.push(Node { pos, cost, prev: Some((from, piece)), last });
}

/// Number of characters `s` covers at the start of `rest`, if `rest` starts with it.
fn prefix_len(s: &str, rest: &[char]) -> Option<usize> {
    let mut n = 0;
    for ch in s.chars() {
        (rest.get(n) == Some(&ch)).then_some(())?;
        n += 1;
    }
    (n > 0).then_some(n)
}

/// Pieces whose text on `ex` starts its output at `p`, best kinds first.
fn candidates(ex: &Example, p: usize) -> Vec<Piece> {
    let mut out = Vec::new();
    for (k, toks) in ex.cols.iter().enumerate() {
        if source_candidates(&mut out, k, toks, ex.out.get(p..).unwrap_or(&[])) {
            break;
        }
    }
    out.truncate(FLASH_PIECES_PER_STATE);
    out
}

/// Adds the pieces of source column `k` (tokens `toks`) whose text starts `rest`; true once the
/// candidate limit is reached.
fn source_candidates(out: &mut Vec<Piece>, k: usize, toks: &[Vec<char>], rest: &[char]) -> bool {
    let n = i32::try_from(toks.len()).unwrap_or(0);
    let both = |i: usize| {
        let i = i32::try_from(i).unwrap_or(0);
        [i, i - n]
    };
    let text = |chars: &[char], c: Case| apply_case(&chars.iter().collect::<String>(), c);
    for (i, t) in toks.iter().enumerate() {
        for c in CASES {
            if prefix_len(&text(t, c), rest).is_some() {
                out.extend(both(i).map(|i| Piece::Tok(k, i, c)));
            }
        }
    }
    for (i, t) in toks.iter().enumerate() {
        let rs = runs(t);
        let rn = i32::try_from(rs.len()).unwrap_or(0);
        for (r, &(s, e)) in rs.iter().enumerate() {
            let r = i32::try_from(r).unwrap_or(0);
            for c in CASES {
                if prefix_len(&text(t.get(s..e).unwrap_or(&[]), c), rest).is_some() {
                    for ti in both(i) {
                        out.extend([r, r - rn].map(|r| Piece::Run(k, ti, r, c)));
                    }
                }
            }
        }
    }
    for (i, t) in toks.iter().enumerate() {
        for c in CASES {
            if prefix_len(&text(t.get(..1).unwrap_or(&[]), c), rest).is_some() {
                out.extend(both(i).map(|i| Piece::Initial(k, i, c)));
            }
        }
    }
    for (i, t) in toks.iter().enumerate() {
        let len = t.len();
        if len > FLASH_MAX_SUB_TOKEN {
            continue;
        }
        for s in 0..len {
            for c in CASES {
                // Extend the substring one character at a time while the output agrees.
                let mut q = 0;
                for e in s + 1..=len {
                    let Some(&ch) = t.get(e - 1) else { break };
                    let first = e - 1 == s;
                    let piece: String = match c {
                        Case::Same => ch.to_string(),
                        Case::Upper => ch.to_uppercase().collect(),
                        Case::Lower => ch.to_lowercase().collect(),
                        Case::Proper if first => ch.to_uppercase().collect(),
                        Case::Proper => ch.to_lowercase().collect(),
                    };
                    let Some(m) = prefix_len(&piece, rest.get(q..).unwrap_or(&[])) else { break };
                    q += m;
                    // Case changes of text without letters add nothing.
                    let cased = t.get(s..e).unwrap_or(&[]).iter().any(|ch| ch.is_alphabetic());
                    if c != Case::Same && !cased {
                        continue;
                    }
                    // A single character inside a word is as well explained by literal text
                    // (the `o` of `.com` is not the second letter of `North`).
                    if first && s > 0 && e < len {
                        continue;
                    }
                    let (Ok(s32), Ok(e32), Ok(sb), Ok(eb)) = (u32::try_from(s), u32::try_from(e), u32::try_from(len - s), u32::try_from(len - e))
                    else {
                        continue;
                    };
                    for ti in both(i) {
                        for a in [Anchor::Start(s32), Anchor::End(sb)] {
                            for b in [Anchor::Start(e32), Anchor::End(eb)] {
                                if a == Anchor::Start(0) && b == Anchor::Start(1) {
                                    continue; // an initial
                                }
                                out.push(Piece::Sub(k, ti, a, b, c));
                            }
                        }
                    }
                    if out.len() >= FLASH_PIECES_PER_STATE {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Searches for the cheapest program explaining every example at once: a shortest-path search
/// over how much of each output is explained, each step adding a piece or one literal character.
fn synthesize(exs: &[Example]) -> Option<Program> {
    let first = exs.first()?;
    let len0 = first.out.len();
    if len0 > FLASH_MAX_OUT {
        return None;
    }
    let target: Vec<usize> = exs.iter().map(|e| e.out.len()).collect();
    let mut search = Search {
        nodes: vec![Node { pos: vec![0; exs.len()], cost: [0; 7], prev: None, last: None }],
        index: std::collections::HashMap::from([(vec![0; exs.len()], 0usize)]),
        buckets: vec![Vec::new(); len0 + 1],
    };
    if let Some(b) = search.buckets.get_mut(0) {
        b.push(0);
    }
    for p in 0..len0 {
        let mut ids = std::mem::take(search.buckets.get_mut(p)?);
        ids.sort_by_key(|&id| search.nodes.get(id).map(|n| n.cost));
        ids.truncate(FLASH_STATES_PER_POS);
        let pieces = candidates(first, p);
        for id in ids {
            let Some(node) = search.nodes.get(id) else { continue };
            let (pos, cost, last) = (node.pos.clone(), node.cost, node.last.clone());
            let after_lit = matches!(node.prev, Some((_, Piece::Lit(_))));
            // One literal character, the same in every example.
            if let Some(&ch) = first.out.get(p)
                && exs.iter().zip(&pos).all(|(e, &q)| e.out.get(q) == Some(&ch))
            {
                let mut c = cost;
                c[0] += 1;
                c[1] += u32::from(!after_lit);
                let np = pos.iter().map(|q| q + 1).collect();
                relax(&mut search, np, c, id, Piece::Lit(ch.to_string()), last.clone());
            }
            'piece: for piece in &pieces {
                let mut np = Vec::with_capacity(exs.len());
                for (e, &q) in exs.iter().zip(&pos) {
                    let Some(text) = piece.eval(&e.cols) else { continue 'piece };
                    let Some(k) = prefix_len(&text, e.out.get(q..).unwrap_or(&[])) else { continue 'piece };
                    np.push(q + k);
                }
                let (kind, neg, case, col) = piece.rank();
                let gap = match (piece, &last) {
                    (Piece::Sub(k, i, Anchor::Start(s), ..), Some(Piece::Sub(l, j, _, Anchor::Start(e), _))) => u32::from(k == l && i == j && s != e),
                    _ => 0,
                };
                let c = [cost[0], cost[1] + 1, cost[2] + kind, cost[3] + neg, cost[4] + gap, cost[5] + case, cost[6] + col];
                relax(&mut search, np, c, id, piece.clone(), Some(piece.clone()));
            }
        }
    }
    // Walk back from the node that explains every output.
    let mut id = *search.index.get(&target)?;
    let mut rev = Vec::new();
    while let Some((from, piece)) = search.nodes.get(id).and_then(|n| n.prev.clone()) {
        rev.push(piece);
        id = from;
    }
    let mut pieces: Vec<Piece> = Vec::new();
    for piece in rev.into_iter().rev() {
        match (pieces.last_mut(), piece) {
            (Some(Piece::Lit(l)), Piece::Lit(ch)) => l.push_str(&ch),
            (_, piece) => pieces.push(piece),
        }
    }
    Some(Program(pieces))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flash_fill_reads_shown_text() {
        let mut s = crate::Session::new();
        s.new_workbook();
        let values = serde_json::json!([["2024-01-15", "15/01/2024"], ["2023-12-03", null]]);
        s.execute("range.setValues", serde_json::json!({"range": "A1", "values": values})).unwrap();
        s.execute("selection.set", serde_json::json!({"cell": "B2"})).unwrap();
        s.execute("data.flashFill", serde_json::json!({})).unwrap();
        let sh = s.doc().unwrap().wb.active().unwrap();
        assert_eq!(sh.value(CellRef::new(1, 1)), Value::from("03/12/2023"));
    }

    #[test]
    fn round15_matches_the_decimal_expansion_without_allocating() {
        let by_string = |x: f64| match format!("{x:.14e}").parse::<f64>() {
            Ok(r) if r.is_finite() => r,
            _ => x,
        };
        let tiny = f64::from_bits(1);
        let whole = [1.0, -7.0, 999_999_999_999_999.0, 1e15, 1e15 + 1.0, 123_456_789_012_345_680.0];
        let other = [0.1 + 0.2, -1.0 / 3.0, tiny, -tiny, 1e-308, f64::MAX, -f64::MAX, 1.7976931348623e308];
        for x in whole.into_iter().chain(other) {
            assert_eq!(round15(x).to_bits(), by_string(x).to_bits(), "{x:e}");
        }
        assert_eq!(round15(-0.0).to_bits(), (-0.0f64).to_bits());
    }

    #[test]
    fn series_keeps_value_equal_to_stop_after_float_drift() {
        let mut s = crate::Session::new();
        s.new_workbook();
        s.execute("cell.set", serde_json::json!({"cell": "A1", "input": "1"})).unwrap();
        s.execute("edit.fillSeries", serde_json::json!({"range": "A1:A6", "type": "linear", "step": 0.1, "stop": 1.3})).unwrap();
        s.execute("cell.set", serde_json::json!({"cell": "B1", "input": "0.1"})).unwrap();
        s.execute("edit.fillSeries", serde_json::json!({"range": "B1:B4", "type": "growth", "step": 3, "stop": 0.3})).unwrap();
        let sh = s.doc().unwrap().wb.active().unwrap();
        let col = |c: u32, n: u32| (0..n).map(|r| sh.value(CellRef::new(r, c))).collect::<Vec<_>>();
        let n = Value::number;
        assert_eq!(col(0, 6), vec![n(1.0), n(1.1), n(1.2), n(1.3), Value::Empty, Value::Empty]);
        assert_eq!(col(1, 4), vec![n(0.1), n(0.3), Value::Empty, Value::Empty]);
    }

    #[test]
    fn flash_programs() {
        let p = learn(&[(vec!["John Smith".into()], "Smith, John".into())]).unwrap();
        assert_eq!(p.apply(&["Ada Lovelace".into()]).as_deref(), Some("Lovelace, Ada"));
        let p = learn(&[(vec!["jane doe".into()], "JD".into())]).unwrap();
        assert_eq!(p.apply(&["alan turing".into()]).as_deref(), Some("AT"));
        let p = learn(&[(vec!["alice@example.com".into()], "alice".into())]).unwrap();
        assert_eq!(p.apply(&["bob@example.com".into()]).as_deref(), Some("bob"));
    }

    #[test]
    fn flash_search_stays_bounded_on_long_text() {
        // A long word and a long output of repeated digits: many ways to explain each character.
        let src = "1".repeat(300);
        let dst = format!("<{}>", "1".repeat(500));
        let p = learn(&[(vec![src], dst.clone())]);
        if let Some(p) = p {
            assert_eq!(p.apply(&["1".repeat(300)]).as_deref(), Some(dst.as_str()));
        }
        let many = (0..200).map(|i| format!("w{i}")).collect::<Vec<_>>().join(" ");
        assert!(learn(&[(vec![many], "x".repeat(2000))]).is_none());
    }

    #[test]
    fn split_numbers() {
        assert_eq!(split_num("Item 7"), Some(("Item ".into(), 7, "".into(), 1)));
        assert_eq!(split_num("Q003x"), Some(("Q".into(), 3, "x".into(), 3)));
        assert_eq!(split_num("abc"), None);
    }

    #[test]
    fn times_quarters_ordinals_and_mixed_sources() {
        let mut s = crate::Session::new();
        s.new_workbook();
        let mut fill = |values: serde_json::Value, source: &str, target: &str| {
            s.execute("range.setValues", serde_json::json!({"range": source.get(..2).unwrap(), "values": values})).unwrap();
            s.execute("edit.autoFill", serde_json::json!({"source": source, "target": target})).unwrap();
            let sh = s.doc().unwrap().wb.active().unwrap();
            let r = RangeRef::parse(target).unwrap();
            r.iter().map(|c| crate::display::cell_text(&s.doc().unwrap().wb, sh, c)).collect::<Vec<_>>()
        };
        assert_eq!(fill(serde_json::json!([["9:00"]]), "A1", "A1:A3"), ["9:00", "10:00", "11:00"]);
        assert_eq!(fill(serde_json::json!([["Qtr3"]]), "B1", "B1:B3"), ["Qtr3", "Qtr4", "Qtr1"]);
        assert_eq!(fill(serde_json::json!([["Quarter 4"]]), "C1", "C1:C2"), ["Quarter 4", "Quarter 1"]);
        assert_eq!(fill(serde_json::json!([["1st Period"]]), "D1", "D1:D4"), ["1st Period", "2nd Period", "3rd Period", "4th Period"]);
        assert_eq!(
            fill(serde_json::json!([["Product 1"], ["On backorder"]]), "E1:E2", "E1:E6"),
            ["Product 1", "On backorder", "Product 2", "On backorder", "Product 3", "On backorder"]
        );
    }

    #[test]
    fn falling_growth_series_stops_at_its_stop_value() {
        let mut s = crate::Session::new();
        s.new_workbook();
        s.execute("cell.set", serde_json::json!({"cell": "A1", "input": "5"})).unwrap();
        s.execute("edit.fillSeries", serde_json::json!({"range": "A1:A6", "type": "growth", "step": 0.5, "stop": 1})).unwrap();
        let d = s.doc().unwrap();
        let sh = d.wb.active().unwrap();
        let growth: Vec<String> = (1..6).map(|r| crate::display::cell_text(&d.wb, sh, CellRef::new(r, 0))).collect();
        assert_eq!(growth, ["2.5", "1.25", "", "", ""]);
    }

    #[test]
    fn text_series_near_i64_max_neither_wraps_nor_panics() {
        let mut s = crate::Session::new();
        s.new_workbook();
        s.execute("cell.set", serde_json::json!({"cell": "A1", "input": "X 0"})).unwrap();
        s.execute("cell.set", serde_json::json!({"cell": "A2", "input": "X 9223372036854775807"})).unwrap();
        // The detected step is i64::MAX, so the next value overflows i64. The cell keeps its
        // source value instead of panicking in debug or wrapping in release.
        s.execute("edit.autoFill", serde_json::json!({"source": "A1:A2", "target": "A1:A3"})).unwrap();
        let d = s.doc().unwrap();
        let sh = d.wb.active().unwrap();
        assert_eq!(crate::display::cell_text(&d.wb, sh, CellRef::new(2, 0)), "X 0");
    }

    #[test]
    fn autofill_refuses_targets_that_do_not_extend_the_source() {
        // Whole rows into whole columns once filled every source column down the whole sheet
        // (~17 billion writes) and aborted the process on a 24-51 GB allocation (fuzz seeds 1064,
        // 1114, 1775). Excel refuses every one of these shapes.
        let mut s = crate::Session::new();
        s.new_workbook();
        s.execute("range.setValues", serde_json::json!({"range": "A2", "values": [[1, "Item 1"], [2, "Item 2"]]})).unwrap();
        s.execute("range.setValues", serde_json::json!({"range": "H4", "values": [[10], [20]]})).unwrap();
        let before = s.doc().unwrap().wb.active().unwrap().cells.len();
        for (mode, source, target) in [
            ("series", "2:3", "A:A"),
            ("alternate", "2:3", "A:A"),
            ("series", "8:10", "C:E"),
            ("copy", "24:24", "B:D"),
            ("values", "H4:H9", "D:F"),
            ("series", "H4:H9", "H:H"),
            ("series", "A2:A3", "A1:A5"),
            ("series", "A2:A6", "A2:A4"),
            ("series", "B2:B3", "A2:A3"),
        ] {
            let r = s.execute("edit.autoFill", serde_json::json!({"mode": mode, "source": source, "target": target}));
            assert!(r.is_err(), "{source} -> {target} should be refused");
        }
        assert_eq!(s.doc().unwrap().wb.active().unwrap().cells.len(), before, "a refused fill writes nothing");
        // Targets holding the source in a corner still fill, whole rows and diagonal drags included.
        s.execute("edit.autoFill", serde_json::json!({"source": "2:3", "target": "2:6"})).unwrap();
        s.execute("edit.autoFill", serde_json::json!({"source": "A2:A3", "target": "A1:A3"})).unwrap();
        let sh = s.doc().unwrap().wb.active().unwrap();
        let text = |a: &str| crate::display::cell_text(&s.doc().unwrap().wb, sh, CellRef::parse(a).unwrap());
        assert_eq!([text("A1"), text("A6"), text("B6")], ["0", "5", "Item 5"]);
        assert!(holds_source_in_corner(RangeRef::parse("B5").unwrap(), RangeRef::parse("B3:B5").unwrap()));
        assert!(holds_source_in_corner(RangeRef::parse("A:A").unwrap(), RangeRef::parse("A:C").unwrap()));
        assert!(holds_source_in_corner(RangeRef::parse("B5:C9").unwrap(), RangeRef::parse("B5:D13").unwrap()));
        assert!(holds_source_in_corner(RangeRef::parse("B1:B2").unwrap(), RangeRef::parse("A1:B4").unwrap()));
        assert!(!holds_source_in_corner(RangeRef::parse("A:A").unwrap(), RangeRef::parse("1:1").unwrap()));
    }
}
