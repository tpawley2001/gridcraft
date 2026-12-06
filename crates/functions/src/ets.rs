//! The FORECAST.ETS family: additive-error, additive-trend, additive-seasonality (AAA)
//! exponential smoothing over an evenly spaced timeline.
//!
//! Model (Hyndman, Koehler, Ord & Snyder, "Forecasting with Exponential Smoothing: The State
//! Space Approach", 2008, ETS(A,A,A), error-correction form, with the trend and season gains
//! as Excel reports them):
//!
//! ```text
//! ŷ_t = l_{t-1} + b_{t-1} + s_{t-m}        e_t = y_t − ŷ_t
//! l_t = l_{t-1} + b_{t-1} + α·e_t
//! b_t = b_{t-1} + β·e_t
//! s_t = s_{t-m} + γ·e_t
//! ```
//!
//! What was matched against Excel's measured values (forecasts, FORECAST.ETS.STAT):
//! - the filter runs from the first point; the initial trend is the least-squares slope of the
//!   whole (seasonally adjusted) series and the initial level fits the first point exactly;
//! - the seasonal indices follow [`initial_season`] (identified from impulse series);
//! - the error statistics are the one-step errors over a hold-out of the last points (see
//!   [`holdout`]), MASE scaled by the naive (previous-value) error over the points before it;
//! - a target inside the timeline continues the final level, trend and season backwards;
//! - α, β, γ: see [`optimise`]. Excel's seasonal parameter search is not identified, so noisy
//!   seasonal fits can differ from Excel's; exact data (straight lines, exactly repeating
//!   seasons) and non-seasonal series match.
//!
//! Seasonality detection: see [`detect_season`].
//!
//! Prediction intervals use the model's h-step forecast variance (the book's Table 6.1, class 1):
//! `σ²·(1 + Σ_{j=1}^{h−1} (α + β·j + γ·[j mod m = 0])²)`, σ² = SSE / n, with the normal quantile.

use gridcraft_core::date::{datetime_from_serial, days_in_month_in, serial_from_ymd};
use gridcraft_core::{CellError, DateSystem, Value};

use crate::special::norm_inv;
use crate::util::{R, arg, as_array, has, num, num_val};
use crate::{Arg, Ctx, FnSpec};

type C<'a> = &'a mut dyn Ctx;

/// Longest timeline (after completing missing points) the functions accept.
pub(crate) const MAX_POINTS: usize = 200_000;
/// Longest seasonality Excel supports (hours in a year).
pub(crate) const MAX_SEASON: usize = 8_760;
/// Share of the timeline's points that may be missing.
const MAX_MISSING: f64 = 0.3;

// ---------------------------------------------------------------------------------------------
// Options
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Season {
    Detect,
    None,
    Fixed(usize),
}

/// Duplicate time stamps are combined with this function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Aggregate {
    Average,
    Count,
    CountA,
    Max,
    Median,
    Min,
    Sum,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Options {
    pub seasonality: Season,
    /// `true`: missing points are interpolated from their neighbours; `false`: they are zero.
    pub interpolate: bool,
    pub aggregate: Aggregate,
}

impl Default for Options {
    fn default() -> Self {
        Options { seasonality: Season::Detect, interpolate: true, aggregate: Aggregate::Average }
    }
}

fn whole(a: &[Arg], i: usize) -> R<Option<f64>> {
    if !has(a, i) {
        return Ok(None);
    }
    let v = num(a, i)?;
    if !v.is_finite() {
        return Err(CellError::Num);
    }
    Ok(Some(v.trunc()))
}

/// `[seasonality]`: 1 (default) detects, 0 means none, 2 or more is the season length. A
/// fractional value is `#NUM!`; a season longer than half the points (or than Excel's 8,760
/// limit) fits no seasonality, as Excel answers for 8 and 8,761 with 12 points.
pub(crate) fn season_arg(a: &[Arg], i: usize) -> R<Season> {
    match exact(a, i)? {
        None | Some(1.0) => Ok(Season::Detect),
        Some(0.0) => Ok(Season::None),
        Some(v) if v > MAX_SEASON as f64 => Ok(Season::None),
        Some(v) if v >= 2.0 => Ok(Season::Fixed(v as usize)),
        Some(_) => Err(CellError::Num),
    }
}

/// A whole-number argument: a fractional value is `#NUM!`.
fn exact(a: &[Arg], i: usize) -> R<Option<f64>> {
    match whole(a, i)? {
        Some(v) if num(a, i)? != v => Err(CellError::Num),
        v => Ok(v),
    }
}

/// `[data_completion]`: 1 (default) interpolates, 0 fills zeros.
fn completion_arg(a: &[Arg], i: usize) -> R<bool> {
    match whole(a, i)? {
        None => Ok(true),
        Some(1.0) => Ok(true),
        Some(0.0) => Ok(false),
        Some(_) => Err(CellError::Num),
    }
}

/// `[aggregation]`: 1 AVERAGE (default), 2 COUNT, 3 COUNTA, 4 MAX, 5 MEDIAN, 6 MIN, 7 SUM; 0 and
/// fractional values are `#NUM!`.
fn aggregate_arg(a: &[Arg], i: usize) -> R<Aggregate> {
    Ok(match exact(a, i)? {
        None => Aggregate::Average,
        Some(v) => match v as i64 {
            1 => Aggregate::Average,
            2 => Aggregate::Count,
            3 => Aggregate::CountA,
            4 => Aggregate::Max,
            5 => Aggregate::Median,
            6 => Aggregate::Min,
            7 => Aggregate::Sum,
            _ => return Err(CellError::Num),
        },
    })
}

// ---------------------------------------------------------------------------------------------
// Timeline
// ---------------------------------------------------------------------------------------------

/// How timeline values map to point positions (0 = first point).
#[derive(Clone, Copy, Debug)]
enum Axis {
    /// A constant numeric step.
    Linear { t0: f64, step: f64 },
    /// Whole-day dates a constant number of calendar months apart, all on the same day of the
    /// month (`day = Some(d)`) or all on the last day of their month (`day = None`).
    Months { sys: DateSystem, month0: i64, step: i64, day: Option<u32> },
}

fn month_parts(sys: DateSystem, t: f64) -> Option<(i64, f64)> {
    let d = datetime_from_serial(sys, t.floor())?;
    if d.day == 0 {
        return None;
    }
    Some((i64::from(d.year) * 12 + i64::from(d.month) - 1, f64::from(d.day)))
}

impl Axis {
    fn position(&self, t: f64) -> Option<f64> {
        match *self {
            Axis::Linear { t0, step } => Some((t - t0) / step),
            Axis::Months { sys, month0, step, day } => {
                let d = datetime_from_serial(sys, t.floor())?;
                if d.day == 0 {
                    return None;
                }
                let month = i64::from(d.year) * 12 + i64::from(d.month) - 1;
                let dim = f64::from(days_in_month_in(sys, d.year, d.month));
                if dim <= 0.0 {
                    return None;
                }
                let anchor = day.map_or(dim, |a| f64::from(a).min(dim));
                let offset = (f64::from(d.day) - anchor + (t - t.floor())) / dim;
                Some(((month - month0) as f64 + offset) / step as f64)
            }
        }
    }
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a.abs()
}

/// The axis of sorted, distinct time stamps: a constant step (missing points allowed) or, for
/// dates, a constant number of calendar months.
fn detect_axis(times: &[f64], sys: DateSystem) -> R<Axis> {
    let (Some(&t0), Some(&t1)) = (times.first(), times.get(1)) else { return Err(CellError::Num) };
    let step = times.windows(2).map(|w| w.get(1).copied().unwrap_or(t1) - w.first().copied().unwrap_or(t0)).fold(f64::INFINITY, f64::min);
    if step.is_finite() && step > 0.0 {
        let even = times.windows(2).all(|w| match (w.first(), w.get(1)) {
            (Some(a), Some(b)) => {
                let r = (b - a) / step;
                (r - r.round()).abs() <= 1e-6
            }
            _ => true,
        });
        if even {
            return Ok(Axis::Linear { t0, step });
        }
    }
    // Calendar months: whole days on one day of the month (or all month ends).
    let mut months = Vec::with_capacity(times.len());
    let mut same_day: Option<u32> = None;
    let mut all_same = true;
    let mut all_end = true;
    for &t in times {
        if t.fract() != 0.0 {
            return Err(CellError::Num);
        }
        let d = datetime_from_serial(sys, t).ok_or(CellError::Num)?;
        if d.day == 0 {
            return Err(CellError::Num);
        }
        months.push(i64::from(d.year) * 12 + i64::from(d.month) - 1);
        match same_day {
            None => same_day = Some(d.day),
            Some(x) if x != d.day => all_same = false,
            _ => {}
        }
        if d.day != days_in_month_in(sys, d.year, d.month) {
            all_end = false;
        }
    }
    let day = if all_same {
        same_day
    } else if all_end {
        None
    } else {
        return Err(CellError::Num);
    };
    let mut g = 0i64;
    for w in months.windows(2) {
        if let (Some(a), Some(b)) = (w.first(), w.get(1)) {
            let d = b - a;
            if d <= 0 {
                return Err(CellError::Num);
            }
            g = gcd(g, d);
        }
    }
    let month0 = month_parts(sys, t0).ok_or(CellError::Num)?.0;
    if g <= 0 {
        return Err(CellError::Num);
    }
    Ok(Axis::Months { sys, month0, step: g, day })
}

/// An evenly spaced series built from a values/timeline pair.
#[derive(Clone, Debug)]
pub(crate) struct Series {
    pub y: Vec<f64>,
    axis: Axis,
    /// The timeline's step in timeline units (the average step for calendar months).
    pub step: f64,
}

impl Series {
    /// Position of a time stamp relative to the last point (0 = last point, 1 = next step).
    ///
    /// Targets at or after the last point are forecasts; targets from the first point up to the
    /// last are accepted too (negative horizons), as in Excel. A target before the first point
    /// is `#NUM!`.
    pub fn horizon(&self, t: f64) -> R<f64> {
        let p = self.axis.position(t).ok_or(CellError::Num)?;
        let last = self.y.len() as f64 - 1.0;
        let h = p - last;
        if !h.is_finite() || p < -1e-9 {
            return Err(CellError::Num);
        }
        Ok(if h.abs() <= 1e-9 { 0.0 } else { p.max(0.0) - last })
    }
}

fn aggregate(kind: Aggregate, xs: &mut [f64]) -> Option<f64> {
    let n = xs.len() as f64;
    match kind {
        Aggregate::Count | Aggregate::CountA => Some(n),
        _ if xs.is_empty() => None,
        Aggregate::Average => Some(xs.iter().sum::<f64>() / n),
        Aggregate::Sum => Some(xs.iter().sum()),
        Aggregate::Max => xs.iter().copied().reduce(f64::max),
        Aggregate::Min => xs.iter().copied().reduce(f64::min),
        Aggregate::Median => {
            xs.sort_by(f64::total_cmp);
            let k = xs.len() / 2;
            let hi = xs.get(k).copied()?;
            if xs.len() % 2 == 1 { Some(hi) } else { Some((xs.get(k.checked_sub(1)?).copied()? + hi) / 2.0) }
        }
    }
}

/// Builds the series: pairs values with time stamps, sorts, aggregates duplicates, checks the
/// step and completes missing points.
pub(crate) fn series(values: &Value, timeline: &Value, opts: &Options, sys: DateSystem) -> R<Series> {
    let va = as_array(values);
    let ta = as_array(timeline);
    if va.data.len() != ta.data.len() {
        return Err(CellError::NA);
    }
    if va.data.len() > MAX_POINTS {
        return Err(CellError::Num);
    }
    let mut points: Vec<(f64, Option<f64>)> = Vec::with_capacity(va.data.len());
    for (t, v) in ta.data.iter().zip(va.data.iter()) {
        if let Value::Error(e) = t {
            return Err(*e);
        }
        if let Value::Error(e) = v {
            return Err(*e);
        }
        let value = match v {
            Value::Number(x) => Some(*x),
            Value::Empty => None,
            _ => return Err(CellError::Value),
        };
        let time = match t {
            Value::Number(x) if x.is_finite() => *x,
            // A blank row (no time stamp, no value) is ignored.
            Value::Empty if value.is_none() => continue,
            // A text time stamp drops its point, which then counts as missing (Excel still fits).
            Value::Text(_) => continue,
            _ => return Err(CellError::Value),
        };
        points.push((time, value));
    }
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut times: Vec<f64> = points.iter().map(|p| p.0).collect();
    times.dedup();
    if times.len() < 2 {
        return Err(CellError::Num);
    }
    let axis = detect_axis(&times, sys)?;
    let (Some(&first), Some(&last)) = (times.first(), times.last()) else { return Err(CellError::Num) };
    let span = axis.position(last).ok_or(CellError::Num)?.round();
    if !(span >= 1.0 && span < MAX_POINTS as f64) {
        return Err(CellError::Num);
    }
    let len = span as usize + 1;
    // Group the (sorted) points by position.
    let mut slots: Vec<Option<f64>> = vec![None; len];
    let mut group: Vec<f64> = Vec::new();
    let mut group_at: Option<usize> = None;
    let flush = |at: Option<usize>, group: &mut Vec<f64>, slots: &mut Vec<Option<f64>>| {
        if let Some(i) = at
            && let Some(s) = slots.get_mut(i)
        {
            *s = aggregate(opts.aggregate, group);
        }
        group.clear();
    };
    for &(t, v) in &points {
        let p = axis.position(t).ok_or(CellError::Num)?.round();
        if !(p >= 0.0 && p < len as f64) {
            return Err(CellError::Num);
        }
        let p = p as usize;
        if group_at != Some(p) {
            flush(group_at, &mut group, &mut slots);
            group_at = Some(p);
        }
        if let Some(x) = v {
            group.push(x);
        }
    }
    flush(group_at, &mut group, &mut slots);
    let known = slots.iter().filter(|s| s.is_some()).count();
    if known == 0 || (len - known) as f64 > MAX_MISSING * len as f64 {
        return Err(CellError::Num);
    }
    let y = if opts.interpolate { interpolate(&slots) } else { slots.iter().map(|s| s.unwrap_or(0.0)).collect() };
    let step = match axis {
        Axis::Linear { step, .. } => step,
        Axis::Months { .. } => (last - first) / span,
    };
    Ok(Series { y, axis, step })
}

/// Missing points become the straight line between their known neighbours (the nearest known
/// value at either end).
fn interpolate(slots: &[Option<f64>]) -> Vec<f64> {
    let mut out = Vec::with_capacity(slots.len());
    // Keep the next known point until it is reached, scanning each slot only once for lookahead.
    let mut known = slots.iter().enumerate().filter_map(|(j, s)| {
        #[cfg(test)]
        tests::INTERPOLATION_VISITS.with(|visits| visits.set(visits.get() + 1));
        s.map(|v| (j, v))
    });
    let mut next = known.next();
    let mut prev: Option<(usize, f64)> = None;
    for (i, s) in slots.iter().enumerate() {
        if let Some(v) = s {
            out.push(*v);
            prev = Some((i, *v));
            next = known.next();
            continue;
        }
        out.push(match (prev, next) {
            (Some((a, va)), Some((b, vb))) => va + (vb - va) * (i - a) as f64 / (b - a) as f64,
            (Some((_, v)), None) | (None, Some((_, v))) => v,
            (None, None) => 0.0,
        });
    }
    out
}

/// A timeline's step, for continuing it past its last point (the Forecast Sheet's future rows).
#[derive(Clone, Copy, Debug)]
pub struct Timeline {
    axis: Axis,
    /// Position of the last time stamp.
    last: i64,
}

impl Timeline {
    /// The step of a set of time stamps (any order, duplicates allowed): a constant numeric step
    /// (missing points allowed) or, for whole-day dates on one day of the month, calendar months.
    /// `None` without at least two distinct, finite time stamps or without a constant step.
    pub fn detect(times: &[f64], sys: DateSystem) -> Option<Timeline> {
        if times.iter().any(|t| !t.is_finite()) {
            return None;
        }
        let mut sorted = times.to_vec();
        sorted.sort_by(f64::total_cmp);
        sorted.dedup();
        let axis = detect_axis(&sorted, sys).ok()?;
        let last = axis.position(*sorted.last()?)?.round();
        // Like the functions, at most 30% of the points may be missing.
        if !(0.0..MAX_POINTS as f64).contains(&last) || (last + 1.0 - sorted.len() as f64) > MAX_MISSING * (last + 1.0) {
            return None;
        }
        Some(Timeline { axis, last: last as i64 })
    }

    /// Steps from the last time stamp to `t` (fractional between steps, negative before it).
    pub fn steps_after_last(&self, t: f64) -> Option<f64> {
        let p = self.axis.position(t)? - self.last as f64;
        p.is_finite().then_some(p)
    }

    /// The time stamp `k` steps after the last one.
    pub fn after_last(&self, k: u32) -> Option<f64> {
        let pos = self.last.checked_add(i64::from(k))?;
        match self.axis {
            Axis::Linear { t0, step } => {
                let t = t0 + pos as f64 * step;
                t.is_finite().then_some(t)
            }
            Axis::Months { sys, month0, step, day } => {
                let month = month0.checked_add(pos.checked_mul(step)?)?;
                let (y, m) = (month.div_euclid(12), month.rem_euclid(12) + 1);
                let dim = i64::from(days_in_month_in(sys, i32::try_from(y).ok()?, u32::try_from(m).ok()?));
                let d = day.map_or(dim, |d| i64::from(d).min(dim));
                if y < 1900 {
                    return None;
                }
                serial_from_ymd(sys, y, m, d)
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Seasonality detection
// ---------------------------------------------------------------------------------------------

/// Residuals of the least-squares line through `y` (x = 0, 1, 2…).
fn detrend(y: &[f64]) -> Vec<f64> {
    let (a, b) = line(y.iter().enumerate().map(|(i, v)| (i as f64, *v)));
    y.iter().enumerate().map(|(i, v)| v - (a + b * i as f64)).collect()
}

/// (intercept, slope) of the least-squares line through the points (slope 0 for one point).
fn line(points: impl Iterator<Item = (f64, f64)> + Clone) -> (f64, f64) {
    let (mut n, mut sx, mut sy) = (0.0, 0.0, 0.0);
    for (x, y) in points.clone() {
        n += 1.0;
        sx += x;
        sy += y;
    }
    if n == 0.0 {
        return (0.0, 0.0);
    }
    let (mx, my) = (sx / n, sy / n);
    let (mut sxy, mut sxx) = (0.0, 0.0);
    for (x, y) in points {
        sxy += (x - mx) * (y - my);
        sxx += (x - mx) * (x - mx);
    }
    let b = if sxx > 0.0 { sxy / sxx } else { 0.0 };
    (my - b * mx, b)
}

/// Longest candidate season for `n` points: two full cycles plus `min(m, 3)` more points
/// (`2m + min(m, 3) <= n`). Excel finds a season in an exact pattern of period 6 seen 2.5 times
/// (n = 15) and of period 2 seen three times (n = 6), but not period 4 seen 2.5 times (n = 10).
fn max_season_lag(n: usize) -> usize {
    (n.saturating_sub(3) / 2).max((n / 3).min(3)).min(MAX_SEASON)
}

/// The detected season length, 0 when the series shows none.
///
/// The autocorrelation of the linearly detrended series, scaled by `n / (n − k)` so long lags
/// are not penalised for their fewer pairs; the highest local peak above 1/√n wins. (Excel finds
/// a season of 2 in 12 alternating points whose pattern is broken at the start, a lag-2 peak of
/// 0.35, under the 95% white-noise bound 2/√n.)
pub(crate) fn detect_season(y: &[f64]) -> usize {
    let n = y.len();
    if n < 4 {
        return 0;
    }
    let r = detrend(y);
    let var: f64 = r.iter().map(|v| v * v).sum();
    let scale: f64 = y.iter().map(|v| v * v).sum::<f64>();
    if !(var.is_finite() && var > 1e-20 * scale.max(f64::MIN_POSITIVE)) {
        return 0;
    }
    let max_lag = max_season_lag(n);
    let acf: Vec<f64> = (0..=max_lag.saturating_add(1).min(n.saturating_sub(1)))
        .map(|k| r.iter().skip(k).zip(r.iter()).map(|(a, b)| a * b).sum::<f64>() / var * n as f64 / (n - k) as f64)
        .collect();
    let bound = 1.0 / (n as f64).sqrt();
    let mut best = 0usize;
    let mut best_r = bound;
    for k in 2..=max_lag {
        let (Some(&prev), Some(&here)) = (acf.get(k - 1), acf.get(k)) else { break };
        let next = acf.get(k + 1).copied().unwrap_or(f64::NEG_INFINITY);
        if here > prev && here >= next && here > best_r {
            best = k;
            best_r = here;
        }
    }
    best
}

// ---------------------------------------------------------------------------------------------
// Model
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct Init {
    level: f64,
    trend: f64,
    /// Seasonal state for positions 0..m (empty without seasonality).
    season: Vec<f64>,
}

/// Mean of the points of `y[from..to]` at season position `pos` (`None` when there are none).
fn position_mean(y: &[f64], m: usize, pos: usize, from: usize, to: usize) -> Option<f64> {
    let (mut sum, mut count) = (0.0, 0usize);
    for (t, v) in y.iter().enumerate().take(to).skip(from) {
        if t % m == pos {
            sum += v;
            count += 1;
        }
    }
    (count > 0).then(|| sum / count as f64)
}

/// Initial seasonal indices (zero mean), as Excel's in-sample errors and forecasts show on
/// impulse series (one point bumped at every position) and noisy series of 2 to 8 seasons:
///
/// - each position's index starts from its mean over the first `c` whole seasons, starting at
///   point `a = m/2 − 1` (0 for m ≤ 3), where `c` is the number of whole seasons less two,
///   between 1 and 3;
/// - the trend inside a season is removed with one slope per position: the change of that
///   position's mean from the first `w` seasons (`w` = 2, or 1 with only two seasons) to the `w`
///   seasons `c` later, divided by `c·m`. Walking the positions from `a`, each index is lowered
///   by the slopes of the positions passed so far.
///
/// Measured on 2, 3, 4 and 6 point seasons with 4 to 12 seasons of data. With fewer than four
/// seasons Excel's indices differ (unidentified); exact patterns are still recovered exactly.
/// Under two seasons, the mean of each position's residual from the least-squares line.
fn initial_season(y: &[f64], m: usize) -> Vec<f64> {
    let n = y.len();
    if m < 2 {
        return Vec::new();
    }
    let seasons = n / m;
    let mut season = vec![0.0; m];
    if seasons >= 2 {
        let a = (m / 2).saturating_sub(1);
        let c = seasons.saturating_sub(2).clamp(1, 3);
        let w = (seasons - c).min(2);
        let (span, block) = (c * m, w * m);
        let mut acc = 0.0;
        for k in 0..m {
            let i = (a + k) % m;
            let base = position_mean(y, m, i, a, a + span).unwrap_or(0.0);
            if let Some(s) = season.get_mut(i) {
                *s = base - acc;
            }
            // The slope taken after position i is that of position i − a.
            let j = (i + m - a % m) % m;
            let early = position_mean(y, m, j, 0, block).unwrap_or(0.0);
            let late = position_mean(y, m, j, span, span + block).unwrap_or(early);
            acc += (late - early) / span as f64;
        }
    } else {
        let r = detrend(y);
        let mut counts = vec![0usize; m];
        for (t, v) in r.iter().enumerate() {
            if let (Some(s), Some(c)) = (season.get_mut(t % m), counts.get_mut(t % m)) {
                *s += v;
                *c += 1;
            }
        }
        for (s, c) in season.iter_mut().zip(&counts) {
            if *c > 0 {
                *s /= *c as f64;
            }
        }
    }
    let mean = season.iter().sum::<f64>() / m as f64;
    for s in &mut season {
        *s -= mean;
    }
    season
}

/// Initial states. The trend is the least-squares slope of the whole (seasonally adjusted)
/// series, and the level is set so the first point is fitted exactly, as Excel's in-sample
/// errors and forecasts show.
fn initial_states(y: &[f64], m: usize) -> Init {
    let season = initial_season(y, m);
    let s_at = |t: usize| if season.is_empty() { 0.0 } else { season.get(t % season.len()).copied().unwrap_or(0.0) };
    let (_, trend) = line(y.iter().enumerate().map(|(t, v)| (t as f64, v - s_at(t))));
    let level = y.first().copied().unwrap_or(0.0) - s_at(0) - trend;
    Init { level, trend, season }
}

/// Smoothing parameters (α, β, γ).
type Params = [f64; 3];

#[derive(Clone, Debug)]
struct State {
    level: f64,
    trend: f64,
    season: Vec<f64>,
    sse: f64,
}

impl State {
    /// Forecast `k` steps after time index `last` (fractional steps are not interpolated here).
    fn at(&self, last: usize, k: f64) -> f64 {
        let m = self.season.len();
        let s = if m > 0 {
            let idx = (last as f64 + k).rem_euclid(m as f64);
            self.season.get(idx as usize).copied().unwrap_or(0.0)
        } else {
            0.0
        };
        self.level + k * self.trend + s
    }
}

/// Runs the filter over the data; `errors` collects the one-step errors when given.
fn filter(y: &[f64], init: &Init, p: Params, mut errors: Option<&mut Vec<f64>>) -> State {
    let [alpha, beta, gamma] = p;
    let m = init.season.len();
    let (mut l, mut b) = (init.level, init.trend);
    let mut season = init.season.clone();
    let mut sse = 0.0;
    for (t, v) in y.iter().enumerate() {
        let slot = if m > 0 { season.get_mut(t % m) } else { None };
        let s = slot.as_ref().map_or(0.0, |s| **s);
        let e = v - (l + b + s);
        if let Some(slot) = slot {
            *slot = s + gamma * e;
        }
        l = l + b + alpha * e;
        b += beta * e;
        sse += e * e;
        if let Some(errs) = errors.as_deref_mut() {
            errs.push(e);
        }
    }
    State { level: l, trend: b, season, sse }
}

/// Points before the hold-out the error statistics are measured on (`None`: no hold-out, the
/// statistics cover every point).
///
/// Inferred from the MASE scale and error statistics Excel reports for 8 to 36 points: the last
/// 40% of the points (rounded down) are held out, at most `max(10, m + 2)` of them, and nothing
/// is held out when that leaves fewer than four.
fn holdout(n: usize, m: usize) -> Option<usize> {
    let held = (2 * n / 5).min(10.max(m + 2));
    (held >= 4).then(|| n - held)
}

/// Points the non-seasonal parameter search trains on before scoring its forecasts of the rest:
/// all but the last `3 + ⌈n/4⌉` points (`None` when fewer than two remain). Identified from
/// Excel's α on 12, 13 and 24 point series: 24 points train on 15, 12 points on 6.
fn selection_split(n: usize) -> Option<usize> {
    let held = 3 + n.div_ceil(4);
    n.checked_sub(held).filter(|&k| k >= 2)
}

/// Multi-step forecast error of a parameter set: the model filters the first `k` points and its
/// forecasts are scored against the rest; without a hold-out, the in-sample one-step errors.
fn holdout_cost(y: &[f64], init: &Init, p: Params, split: Option<usize>) -> f64 {
    let cost = match split.and_then(|k| Some((k, y.get(..k)?, y.get(k..)?))) {
        Some((k, train, test)) => {
            let state = filter(train, init, p, None);
            test.iter().enumerate().map(|(h, v)| v - state.at(k.saturating_sub(1), (h + 1) as f64)).map(|e| e * e).sum()
        }
        None => filter(y, init, p, None).sse,
    };
    if cost.is_finite() { cost } else { f64::INFINITY }
}

/// In-sample squared one-step errors of a parameter set.
fn in_sample_cost(y: &[f64], init: &Init, p: Params) -> f64 {
    let cost = filter(y, init, p, None).sse;
    if cost.is_finite() { cost } else { f64::INFINITY }
}

/// Candidate smoothing values without seasonality.
const GRID: [f64; 10] = [0.001, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9];

/// Candidate α without seasonality, largest first: the grid from 0.1 up plus the α values Excel's
/// seasonal search lands on (0.126, 0.251, 0.501, 0.751) and 0.002. Excel answers α 0.126 for an
/// alternating rising series fitted with seasonality 0, and 0.002 when a missing point is
/// completed with zero.
const ALPHAS: [f64; 14] = [0.9, 0.8, 0.751, 0.7, 0.6, 0.501, 0.5, 0.4, 0.3, 0.251, 0.2, 0.126, 0.1, 0.002];

/// Steps of the seasonal search: the share of the smoothing budget given to α − β, β and γ.
const SEASON_STEPS: [f64; 5] = [0.0, 0.125, 0.25, 0.5, 0.75];

/// A seasonal candidate from shares of the budget: every parameter is at least 0.001, β < α
/// (α is β plus its own share) and α + γ ≤ 0.999 (an excess is taken from α and γ equally).
fn seasonal_params(da: f64, b: f64, g: f64) -> Params {
    let (mut da, b, mut g) = (da.max(0.001), b.max(0.001), g.max(0.001));
    let excess = da + b + g - 0.999;
    if excess > 1e-12 {
        da -= excess / 2.0;
        g -= excess / 2.0;
    }
    [round6(da + b), round6(b), round6(g)]
}

fn round6(v: f64) -> f64 {
    (v * 1e6).round() / 1e6
}

/// Chooses α, β and, with seasonality, γ.
///
/// Without seasonality: α from [`ALPHAS`], β from the grid (0.001, then 0.1 to 0.9, β ≤ α), scored
/// by the forecast error over the last points ([`selection_split`], [`holdout_cost`]); ties keep α from the largest down and β from
/// the smallest up. This reproduces Excel's choice on the series measured (α 0.9 on exact data and
/// a noisy trend, 0.1 on a smooth wave, 0.126 on an alternating rise; β 0.001).
///
/// With seasonality Excel reports values on a coarse lattice (α 0.751, 0.501, 0.251, 0.126 or
/// 0.002; γ 0.001, 0.125 … 0.75; points on α + γ = 0.999), and α 0.751, β 0.001, γ 0.001 when
/// nothing improves on it (exactly fitted data). Its search path is not identified: this scans
/// that lattice by greedy descent of the in-sample squared error from that point, which agrees
/// with Excel on a minority (about a fifth) of the noisy seasonal series measured.
fn optimise(y: &[f64], init: &Init) -> Params {
    // Costs within rounding noise of the best (exactly fitted data) are ties.
    let noise = 1e-18 * y.iter().map(|v| v * v).sum::<f64>();
    let better = |v: f64, best: f64| v < best - noise.max(best * 1e-12);
    if init.season.is_empty() {
        let split = selection_split(y.len());
        let mut best: Option<(Params, f64)> = None;
        for &a in &ALPHAS {
            for &b in GRID.iter().filter(|&&b| b <= a) {
                let p = [a, b, 0.0];
                let v = holdout_cost(y, init, p, split);
                if best.is_none_or(|(_, bv)| better(v, bv)) {
                    best = Some((p, v));
                }
            }
        }
        return best.map_or([0.9, 0.001, 0.0], |(p, _)| p);
    }
    // Shares as indices into SEASON_STEPS, starting from α − β = 0.75, β = γ = 0.
    let at = |idx: [usize; 3]| -> Option<Params> {
        let [da, b, g] = idx.map(|i| SEASON_STEPS.get(i).copied());
        let (da, b, g) = (da?, b?, g?);
        (da + b + g <= 1.0 + 1e-12).then(|| seasonal_params(da, b, g))
    };
    let mut idx = [4usize, 0, 0];
    let mut best = at(idx).map_or((seasonal_params(0.75, 0.0, 0.0), f64::INFINITY), |p| (p, in_sample_cost(y, init, p)));
    // Greedy descent: move one share to a neighbouring step while that lowers the cost most.
    for _ in 0..SEASON_STEPS.len() * 3 * 2 {
        let mut step: Option<([usize; 3], Params, f64)> = None;
        for d in 0..3 {
            for up in [false, true] {
                let mut next = idx;
                let Some(slot) = next.get_mut(d) else { continue };
                *slot = match (up, slot.checked_sub(1)) {
                    (true, _) => *slot + 1,
                    (false, Some(v)) => v,
                    (false, None) => continue,
                };
                let Some(p) = at(next) else { continue };
                let v = in_sample_cost(y, init, p);
                if step.as_ref().is_none_or(|(_, _, sv)| v < *sv) {
                    step = Some((next, p, v));
                }
            }
        }
        match step {
            Some((next, p, v)) if better(v, best.1) => {
                idx = next;
                best = (p, v);
            }
            _ => break,
        }
    }
    best.0
}

/// A fitted model.
#[derive(Clone, Debug)]
pub(crate) struct Fit {
    pub alpha: f64,
    pub beta: f64,
    /// γ, reported as machine epsilon without seasonality (as Excel does).
    pub gamma: f64,
    pub m: usize,
    n: usize,
    state: State,
    pub errors: Vec<f64>,
    /// Points before the hold-out the error statistics are measured on.
    pub train: usize,
}

pub(crate) fn fit(y: &[f64], m: usize) -> Fit {
    let m = if m >= 2 { m } else { 0 };
    let init = initial_states(y, m);
    let p = optimise(y, &init);
    let mut errors = Vec::with_capacity(y.len());
    let state = filter(y, &init, p, Some(&mut errors));
    let [alpha, beta, gamma] = p;
    let gamma = if m == 0 { f64::EPSILON } else { gamma };
    Fit { alpha, beta, gamma, m, n: y.len(), state, errors, train: holdout(y.len(), m).unwrap_or(0) }
}

impl Fit {
    fn at(&self, k: f64) -> f64 {
        self.state.at(self.n.saturating_sub(1), k)
    }

    /// Point value `h` steps after the last point (fractional steps interpolate). Negative `h`
    /// (a time stamp inside the timeline) continues the final level, trend and season backwards,
    /// as Excel does.
    pub fn forecast(&self, h: f64) -> f64 {
        let lo = h.floor();
        let a = self.at(lo);
        if h == lo { a } else { a + (h - lo) * (self.at(lo + 1.0) - a) }
    }

    /// Standard deviation of the forecast error `h` steps ahead.
    pub fn forecast_sd(&self, h: f64) -> f64 {
        let sigma2 = self.state.sse / self.n.max(1) as f64;
        let k = (h.ceil().max(1.0)) - 1.0;
        let (a, b, g) = (self.alpha, self.beta, if self.m > 0 { self.gamma } else { 0.0 });
        // Σ_{j=1}^{k} (a + b·j)² + seasonal terms, in closed form.
        let mut sum = k * a * a + a * b * k * (k + 1.0) + b * b * k * (k + 1.0) * (2.0 * k + 1.0) / 6.0;
        if self.m > 0 {
            let m = self.m as f64;
            let q = (k / m).floor();
            sum += 2.0 * g * (q * a + b * m * q * (q + 1.0) / 2.0) + g * g * q;
        }
        (sigma2 * (1.0 + sum)).max(0.0).sqrt()
    }
}

// ---------------------------------------------------------------------------------------------
// Worksheet functions
// ---------------------------------------------------------------------------------------------

struct Prepared {
    series: Series,
    m: usize,
}

fn prepare(a: &[Arg], c: C, values: usize, timeline: usize, opts: Options) -> R<Prepared> {
    let series = series(&arg(a, values)?.value, &arg(a, timeline)?.value, &opts, c.date_system())?;
    let m = match opts.seasonality {
        Season::Detect => detect_season(&series.y),
        Season::None => 0,
        // A season needs two full cycles; a longer one fits without seasonality.
        Season::Fixed(m) if m.saturating_mul(2) <= series.y.len() => m,
        Season::Fixed(_) => 0,
    };
    Ok(Prepared { series, m })
}

fn options(a: &[Arg], season: Option<usize>, completion: usize, aggregation: usize) -> R<Options> {
    Ok(Options {
        seasonality: match season {
            Some(i) => season_arg(a, i)?,
            None => Season::Detect,
        },
        interpolate: completion_arg(a, completion)?,
        aggregate: aggregate_arg(a, aggregation)?,
    })
}

/// Excel answers #DIV/0! when the values and timeline hold a single point, before it checks
/// the other arguments' ranges. An error in that point still propagates.
fn single_point(a: &[Arg], values: usize, timeline: usize) -> R<()> {
    let (va, ta) = (as_array(&arg(a, values)?.value), as_array(&arg(a, timeline)?.value));
    match (va.data.as_slice(), ta.data.as_slice()) {
        ([Value::Error(e)], [_]) | ([_], [Value::Error(e)]) => Err(*e),
        ([_], [_]) => Err(CellError::Div0),
        _ => Ok(()),
    }
}

fn forecast_ets(a: &[Arg], c: C) -> R<Value> {
    single_point(a, 1, 2)?;
    let target = num(a, 0)?;
    let opts = options(a, Some(3), 4, 5)?;
    let p = prepare(a, c, 1, 2, opts)?;
    let h = p.series.horizon(target)?;
    num_val(fit(&p.series.y, p.m).forecast(h))
}

fn forecast_ets_confint(a: &[Arg], c: C) -> R<Value> {
    single_point(a, 1, 2)?;
    let target = num(a, 0)?;
    let level = if has(a, 3) { num(a, 3)? } else { 0.95 };
    if !(0.0..1.0).contains(&level) {
        return Err(CellError::Num);
    }
    let opts = options(a, Some(4), 5, 6)?;
    let p = prepare(a, c, 1, 2, opts)?;
    let h = p.series.horizon(target)?;
    // No interval for a target on or before the last time stamp (Excel answers #NUM!).
    if h <= 0.0 {
        return Err(CellError::Num);
    }
    let z = norm_inv((1.0 + level) / 2.0);
    num_val(z * fit(&p.series.y, p.m).forecast_sd(h))
}

fn forecast_ets_seasonality(a: &[Arg], c: C) -> R<Value> {
    single_point(a, 0, 1)?;
    let opts = options(a, None, 2, 3)?;
    let p = prepare(a, c, 0, 1, opts)?;
    num_val(p.m as f64)
}

fn forecast_ets_stat(a: &[Arg], c: C) -> R<Value> {
    single_point(a, 0, 1)?;
    let kind = num(a, 2)?;
    if !kind.is_finite() || !(1.0..9.0).contains(&kind.trunc()) {
        return Err(CellError::Num);
    }
    let kind = kind.trunc() as u8;
    let opts = options(a, Some(3), 4, 5)?;
    let p = prepare(a, c, 0, 1, opts)?;
    if kind == 8 {
        return num_val(p.series.step);
    }
    let y = &p.series.y;
    let f = fit(y, p.m);
    // Error statistics cover the hold-out's one-step errors; MASE's scale is the naive
    // (previous-value) error over the training points.
    let errors = f.errors.get(f.train..).unwrap_or(&f.errors);
    let actual = y.get(f.train..).unwrap_or(y);
    let train = if f.train > 0 { y.get(..f.train).unwrap_or(y) } else { y };
    let n = errors.len().max(1) as f64;
    let mae = errors.iter().map(|e| e.abs()).sum::<f64>() / n;
    num_val(match kind {
        1 => f.alpha,
        2 => f.beta,
        3 => f.gamma,
        4 => {
            let naive: Vec<f64> = train.windows(2).filter_map(|w| Some((w.get(1)? - w.first()?).abs())).collect();
            let d = naive.iter().sum::<f64>() / naive.len().max(1) as f64;
            if d == 0.0 {
                return Err(CellError::Div0);
            }
            mae / d
        }
        5 => {
            let terms: Vec<f64> = actual
                .iter()
                .zip(errors)
                .filter_map(|(v, e)| {
                    let denom = (v.abs() + (v - e).abs()) / 2.0;
                    (denom > 0.0).then(|| e.abs() / denom)
                })
                .collect();
            terms.iter().sum::<f64>() / terms.len().max(1) as f64
        }
        6 => mae,
        7 => (errors.iter().map(|e| e * e).sum::<f64>() / n).sqrt(),
        _ => return Err(CellError::Num),
    })
}

const S_ETS: &[bool] = &[true, false, false, true, true, true, true];
const S_ETS_SEASON: &[bool] = &[false, false, true, true];
const S_ETS_STAT: &[bool] = &[false, false, true, true, true, true];

pub(crate) fn specs() -> Vec<FnSpec> {
    vec![
        f!(
            "FORECAST.ETS",
            3,
            6,
            Statistical,
            S_ETS,
            "FORECAST.ETS(target_date, values, timeline, [seasonality], [data_completion], [aggregation])",
            "Forecasts a value by additive (AAA) exponential smoothing.",
            forecast_ets
        ),
        f!(
            "FORECAST.ETS.CONFINT",
            3,
            7,
            Statistical,
            S_ETS,
            "FORECAST.ETS.CONFINT(target_date, values, timeline, [confidence_level], [seasonality], [data_completion], [aggregation])",
            "Half-width of the confidence interval around a FORECAST.ETS value.",
            forecast_ets_confint
        ),
        f!(
            "FORECAST.ETS.SEASONALITY",
            2,
            4,
            Statistical,
            S_ETS_SEASON,
            "FORECAST.ETS.SEASONALITY(values, timeline, [data_completion], [aggregation])",
            "Length of the repeating pattern detected in a time series.",
            forecast_ets_seasonality
        ),
        f!(
            "FORECAST.ETS.STAT",
            3,
            6,
            Statistical,
            S_ETS_STAT,
            "FORECAST.ETS.STAT(values, timeline, statistic_type, [seasonality], [data_completion], [aggregation])",
            "A statistic of the FORECAST.ETS model: 1 alpha, 2 beta, 3 gamma, 4 MASE, 5 SMAPE, 6 MAE, 7 RMSE, 8 step size.",
            forecast_ets_stat
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::testutil::*;

    thread_local! {
        pub(super) static INTERPOLATION_VISITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    #[test]
    fn interpolation_preserves_gaps_and_endpoint_values() {
        for (slots, expected) in [
            (
                vec![None, Some(4.0), None, None, Some(13.0), Some(-2.0), None, Some(8.0), None, None],
                vec![4.0, 4.0, 7.0, 10.0, 13.0, -2.0, 3.0, 8.0, 8.0, 8.0],
            ),
            (vec![Some(-7.0), None, Some(4.0)], vec![-7.0, -1.5, 4.0]),
            (vec![Some(3.0), Some(-7.0), Some(2.0)], vec![3.0, -7.0, 2.0]),
            (vec![None, None, None], vec![0.0, 0.0, 0.0]),
            (vec![Some(6.0)], vec![6.0]),
            (vec![], vec![]),
        ] {
            assert_eq!(interpolate(&slots), expected, "{slots:?}");
        }
    }

    #[test]
    fn interpolation_lookahead_work_is_linear() {
        let mut measured = Vec::new();
        for len in [2_000, 4_000] {
            let missing = len * 3 / 10;
            let gap = (len - missing) / 2..(len + missing) / 2;
            let expected: Vec<f64> = (0..len).map(|i| (3 * i + 5) as f64).collect();
            let slots: Vec<Option<f64>> = expected.iter().enumerate().map(|(i, &v)| (!gap.contains(&i)).then_some(v)).collect();
            INTERPOLATION_VISITS.with(|visits| visits.set(0));
            let actual = interpolate(&slots);
            let visits = INTERPOLATION_VISITS.with(|visits| visits.get());
            assert_eq!(actual, expected);
            measured.push((len, visits));
        }
        // Record both sizes before asserting the work bound, including on the old algorithm.
        eprintln!("interpolation lookahead visits (slots, visits): {measured:?}");
        for (len, visits) in measured {
            assert!(visits > 0 && visits <= 2 * len, "{len} slots required {visits} lookahead visits");
        }
    }

    #[test]
    fn series_completes_a_long_gap_at_the_missing_point_limit() {
        let len = 2_000;
        let gap = 700..1_300; // Exactly 30% of the completed timeline.
        let mut times: Vec<f64> = (0..len).filter(|i| !gap.contains(i)).map(|i| (i + 1) as f64).collect();
        let mut values: Vec<f64> = times.iter().map(|t| 3.0 * t + 2.0).collect();
        let options = Options::default();
        let completed = series(&col(&values), &col(&times), &options, DateSystem::D1900).unwrap();
        let expected: Vec<f64> = (0..len).map(|i| (3 * i + 5) as f64).collect();
        assert_eq!(completed.y, expected);
        assert_eq!(completed.step, 1.0);
        assert_eq!(completed.horizon((len + 1) as f64), Ok(1.0));

        let zeroes = series(&col(&values), &col(&times), &Options { interpolate: false, ..options }, DateSystem::D1900).unwrap();
        for (i, &value) in zeroes.y.iter().enumerate() {
            assert_eq!(value, if gap.contains(&i) { 0.0 } else { expected[i] });
        }

        // Remove the first known point after the gap without changing either timeline endpoint.
        times.remove(gap.start);
        values.remove(gap.start);
        assert!(matches!(series(&col(&values), &col(&times), &options, DateSystem::D1900), Err(CellError::Num)));
    }

    fn range(xs: &[f64]) -> Arg {
        rf(col(xs))
    }

    fn timeline(n: usize) -> Vec<f64> {
        (1..=n).map(|t| t as f64).collect()
    }

    /// y = 3 + 2t plus a four-step season, over `n` points.
    fn seasonal(n: usize) -> Vec<f64> {
        let pattern = [4.0, -2.0, 7.0, -9.0];
        (1..=n).map(|t| 3.0 + 2.0 * t as f64 + pattern[(t - 1) % 4]).collect()
    }

    #[test]
    fn straight_line_forecasts_exactly() {
        let ys: Vec<f64> = (1..=20).map(|t| 3.0 + 2.0 * t as f64).collect();
        let ts = timeline(20);
        close_tol(ev("FORECAST.ETS", vec![n(25.0), range(&ys), range(&ts)]), 53.0, 1e-9);
        close_tol(ev("FORECAST.ETS", vec![n(20.5), range(&ys), range(&ts), n(0.0)]), 44.0, 1e-9);
        close(ev("FORECAST.ETS.SEASONALITY", vec![range(&ys), range(&ts)]), 0.0);
        close_tol(ev("FORECAST.ETS.CONFINT", vec![n(25.0), range(&ys), range(&ts)]), 0.0, 1e-9);
        close(ev("FORECAST.ETS.STAT", vec![range(&ys), range(&ts), n(8.0)]), 1.0);
        close_tol(ev("FORECAST.ETS.STAT", vec![range(&ys), range(&ts), n(6.0)]), 0.0, 1e-9);
        // Target dates are lifted over arrays.
        let v = ev("FORECAST.ETS", vec![av(row(&[21.0, 22.0])), range(&ys), range(&ts)]);
        let r = rows_of(&v);
        close_tol(r[0][0].clone(), 45.0, 1e-9);
        close_tol(r[0][1].clone(), 47.0, 1e-9);
    }

    #[test]
    fn seasonal_series_is_detected_and_continued() {
        let ys = seasonal(24);
        let ts = timeline(24);
        close(ev("FORECAST.ETS.SEASONALITY", vec![range(&ys), range(&ts)]), 4.0);
        // t = 27 is the third position of the pattern: 3 + 54 + 7.
        close_tol(ev("FORECAST.ETS", vec![n(27.0), range(&ys), range(&ts)]), 64.0, 1e-7);
        close_tol(ev("FORECAST.ETS", vec![n(28.0), range(&ys), range(&ts), n(4.0)]), 50.0, 1e-7);
        // Timeline order does not matter.
        let mut rev_y = ys.clone();
        let mut rev_t = ts.clone();
        rev_y.reverse();
        rev_t.reverse();
        close_tol(ev("FORECAST.ETS", vec![n(27.0), range(&rev_y), range(&rev_t)]), 64.0, 1e-7);
    }

    #[test]
    fn long_season_needs_three_cycles() {
        let wave = [0.0, 6.0, 11.0, 14.0, 12.0, 7.0, 1.0, -5.0, -10.0, -13.0, -11.0, -6.0];
        let ys = |len: usize| -> Vec<f64> { (0..len).map(|t| 100.0 + t as f64 + wave[t % 12]).collect() };
        close(ev("FORECAST.ETS.SEASONALITY", vec![range(&ys(36)), range(&timeline(36))]), 12.0);
        close(ev("FORECAST.ETS.SEASONALITY", vec![range(&ys(24)), range(&timeline(24))]), 0.0);
    }

    #[test]
    fn noisy_series_statistics_are_consistent() {
        // A seasonal series with deterministic pseudo-noise.
        let ys: Vec<f64> = seasonal(48).iter().enumerate().map(|(i, v)| v + ((i * 37 % 11) as f64 - 5.0) * 0.4).collect();
        let ts = timeline(48);
        let stat = |k: f64| match ev("FORECAST.ETS.STAT", vec![range(&ys), range(&ts), n(k)]) {
            Value::Number(x) => x,
            other => panic!("statistic {k}: {other:?}"),
        };
        for k in [1.0, 2.0, 3.0] {
            assert!((0.0..=1.0).contains(&stat(k)), "parameter {k} out of range");
        }
        let (mase, smape, mae, rmse) = (stat(4.0), stat(5.0), stat(6.0), stat(7.0));
        assert!(mae > 0.0 && rmse >= mae && mase > 0.0 && smape > 0.0 && smape < 2.0);
        let conf = |t: f64, c: f64| match ev("FORECAST.ETS.CONFINT", vec![n(t), range(&ys), range(&ts), n(c)]) {
            Value::Number(x) => x,
            other => panic!("confint: {other:?}"),
        };
        assert!(conf(49.0, 0.95) > 0.0);
        assert!(conf(60.0, 0.95) > conf(49.0, 0.95), "the interval widens with the horizon");
        assert!(conf(49.0, 0.99) > conf(49.0, 0.95));
        // The forecast stays close to the noise-free continuation.
        match ev("FORECAST.ETS", vec![n(51.0), range(&ys), range(&ts)]) {
            Value::Number(x) => assert!((x - (3.0 + 102.0 + 7.0)).abs() < 3.0, "forecast {x}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn monthly_dates_missing_points_and_duplicates() {
        // First of each month, 2024-01 … 2025-12 (serials of 1 Jan 2024 = 45292).
        let mut ts = Vec::new();
        let mut serial = 45292.0;
        for i in 0..24 {
            ts.push(serial);
            let (y, m) = (2024 + i / 12, (i % 12) as u32 + 1);
            serial += f64::from(gridcraft_core::date::days_in_month(y, m));
        }
        let ys: Vec<f64> = (0..24).map(|i| 100.0 + 5.0 * i as f64).collect();
        // 2026-01-01 = 46023, 2026-03-01 = 46082.
        close_tol(ev("FORECAST.ETS", vec![n(46023.0), range(&ys), range(&ts), n(0.0)]), 220.0, 1e-9);
        close_tol(ev("FORECAST.ETS", vec![n(46082.0), range(&ys), range(&ts), n(0.0)]), 230.0, 1e-9);
        // Missing points are interpolated (or zero with data_completion 0).
        let gaps_t: Vec<f64> = [1.0, 2.0, 4.0, 5.0, 6.0, 8.0, 9.0, 10.0].to_vec();
        let gaps_y: Vec<f64> = gaps_t.iter().map(|t| 10.0 * t).collect();
        close_tol(ev("FORECAST.ETS", vec![n(12.0), range(&gaps_y), range(&gaps_t), n(0.0)]), 120.0, 1e-9);
        assert_ne!(ev("FORECAST.ETS", vec![n(12.0), range(&gaps_y), range(&gaps_t), n(0.0), n(0.0)]), Value::Number(120.0));
        // Duplicate time stamps are averaged by default, summed with aggregation 7.
        let dup_t = [1.0, 2.0, 2.0, 3.0, 4.0, 5.0];
        let dup_y = [2.0, 3.0, 5.0, 6.0, 8.0, 10.0];
        close_tol(ev("FORECAST.ETS", vec![n(6.0), range(&dup_y), range(&dup_t), n(0.0)]), 12.0, 1e-9);
        close_tol(ev("FORECAST.ETS.STAT", vec![range(&dup_y), range(&dup_t), n(8.0)]), 1.0, 1e-12);
        assert_ne!(ev("FORECAST.ETS", vec![n(6.0), range(&dup_y), range(&dup_t), n(0.0), n(1.0), n(7.0)]), Value::Number(12.0));
    }

    /// With the parameters Excel reported for these series pinned, the initial states give
    /// Excel's next-point forecast and hold-out MAE (values measured in Excel, probe 1130s).
    /// Seasons of 3, 4, 2 and 6 points cover each start offset of the seasonal rule.
    #[test]
    fn initial_states_reproduce_excel_with_its_parameters() {
        let cases: [(&[f64], usize, Params, f64, f64); 4] = [
            (
                &[108.0, 109.0, 99.0, 114.0, 105.0, 105.0, 120.0, 111.0, 111.0, 126.0, 117.0, 117.0],
                3,
                [0.002, 0.001, 0.125],
                128.6970443452718,
                2.093194914395017,
            ),
            (
                &[112.0, 115.0, 98.0, 97.0, 120.0, 113.0, 106.0, 105.0, 128.0, 121.0, 114.0, 113.0, 136.0, 129.0, 122.0, 121.0],
                4,
                [0.002, 0.001, 0.125],
                141.96258095746387,
                1.900218687971659,
            ),
            (
                &[
                    107.241, 93.939, 110.4, 95.354, 112.133, 101.417, 115.82, 103.46, 116.053, 106.493, 123.605, 107.882, 122.382, 114.648, 129.317,
                    120.402, 132.405, 119.214, 133.312, 123.504, 134.0, 127.131, 140.73, 132.336,
                ],
                2,
                [0.002, 0.001, 0.25],
                143.43567403346978,
                1.6820043248210763,
            ),
            (
                &[
                    107.054, 104.363, 105.838, 99.983, 102.867, 99.343, 117.359, 113.677, 114.82, 109.474, 107.569, 109.788, 124.128, 128.414,
                    125.234, 120.475, 115.024, 119.802, 134.598, 132.749, 133.73, 131.68, 128.915, 127.347,
                ],
                6,
                [0.126, 0.001, 0.001],
                144.08924101620207,
                1.5607321722459315,
            ),
        ];
        for (y, m, p, next, mae) in cases {
            let init = initial_states(y, m);
            let mut errors = Vec::new();
            let state = filter(y, &init, p, Some(&mut errors));
            let got = state.at(y.len() - 1, 1.0);
            assert!((got - next).abs() <= next.abs() * 1e-9, "m = {m}: forecast {got}, Excel {next}");
            let held = &errors[holdout(y.len(), m).unwrap_or(0)..];
            let got = held.iter().map(|e| e.abs()).sum::<f64>() / held.len() as f64;
            assert!((got - mae).abs() <= mae * 1e-9, "m = {m}: MAE {got}, Excel {mae}");
        }
    }

    #[test]
    fn documented_errors() {
        let ys = seasonal(12);
        let ts = timeline(12);
        let ets = |args: Vec<Arg>| ev("FORECAST.ETS", args);
        // Targets inside the timeline return a value (Excel measured one); before it is an error.
        assert!(matches!(ets(vec![n(5.0), range(&ys), range(&ts)]), Value::Number(v) if v.is_finite()));
        assert!(matches!(ets(vec![n(1.0), range(&ys), range(&ts)]), Value::Number(v) if v.is_finite()));
        is_err(ets(vec![n(0.0), range(&ys), range(&ts)]), CellError::Num);
        // Timeline and values of different sizes.
        is_err(ets(vec![n(13.0), range(&ys), range(&ts[..11])]), CellError::NA);
        // No constant step.
        is_err(ets(vec![n(5.0), range(&[1.0, 2.0, 3.0]), range(&[1.0, 2.0, 4.5])]), CellError::Num);
        // Seasonality, completion, aggregation out of range.
        for (i, bad) in [(3, 4.9), (3, -1.0), (4, 2.0), (5, 8.0), (5, 0.0), (5, 1.5)] {
            let mut args = vec![n(13.0), range(&ys), range(&ts), n(1.0), n(1.0), n(0.0)];
            args[i] = n(bad);
            is_err(ets(args), CellError::Num);
        }
        // More than 30% of the points missing.
        is_err(ets(vec![n(30.0), range(&[1.0, 2.0, 3.0]), range(&[1.0, 2.0, 20.0])]), CellError::Num);
        // A text time stamp drops its point (one point left is too few); errors propagate.
        is_err(ets(vec![n(13.0), range(&[1.0, 2.0]), rf(arr(vec![vec![nv(1.0)], vec![tv("x")]]))]), CellError::Num);
        is_err(ets(vec![n(13.0), rf(arr(vec![vec![nv(1.0)], vec![Value::Error(CellError::Div0)]])), range(&[1.0, 2.0])]), CellError::Div0);
        // Confidence level outside (0, 1); statistic type outside 1–8.
        is_err(ev("FORECAST.ETS.CONFINT", vec![n(13.0), range(&ys), range(&ts), n(1.0)]), CellError::Num);
        is_err(ev("FORECAST.ETS.CONFINT", vec![n(13.0), range(&ys), range(&ts), n(-0.1)]), CellError::Num);
        is_err(ev("FORECAST.ETS.STAT", vec![range(&ys), range(&ts), n(9.0)]), CellError::Num);
        is_err(ev("FORECAST.ETS.STAT", vec![range(&ys), range(&ts), n(0.0)]), CellError::Num);
        // Hostile spans: a huge gap is rejected before anything is allocated.
        is_err(ets(vec![n(1e15), range(&[1.0, 2.0, 3.0]), range(&[0.0, 1.0, 1e12])]), CellError::Num);
        is_err(ets(vec![n(1e308), range(&ys), range(&ts)]), CellError::Num);
    }

    #[test]
    fn timelines_continue_past_their_last_point() {
        let tl = Timeline::detect(&[3.0, 1.0, 2.0, 2.0, 5.0], DateSystem::D1900).expect("numeric step");
        assert_eq!(tl.after_last(1), Some(6.0));
        assert_eq!(tl.steps_after_last(8.5), Some(3.5));
        // Month ends: 2024-01-31 (45322), 2024-02-29 (45351), 2024-03-31 (45382).
        let tl = Timeline::detect(&[45322.0, 45351.0, 45382.0], DateSystem::D1900).expect("months");
        assert_eq!(tl.after_last(1), Some(45412.0)); // 2024-04-30
        assert_eq!(tl.steps_after_last(45412.0), Some(1.0));
        assert!(Timeline::detect(&[1.0, 2.0, 4.5], DateSystem::D1900).is_none());
        assert!(Timeline::detect(&[1.0, 2.0, 9.0], DateSystem::D1900).is_none(), "too many missing points");
        assert!(Timeline::detect(&[1.0], DateSystem::D1900).is_none());
        assert!(Timeline::detect(&[1.0, f64::NAN], DateSystem::D1900).is_none());
    }
}
