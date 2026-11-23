//! Value-axis scaling ("nice numbers") and label formatting.

use gridcraft_core::{DateSystem, Value, number_to_text};
use gridcraft_numfmt::{NumberFormat, format_value};

/// Largest magnitude we plot; bigger values are clamped so ranges stay finite.
pub(crate) const MAX_ABS: f64 = 1e300;

/// A linear axis scale: `min..=max` with gridlines every `step`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scale {
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

impl Scale {
    /// Tick values from `min` to `max` (at most 51).
    pub fn ticks(&self) -> Vec<f64> {
        let span = self.max - self.min;
        if !(span.is_finite() && self.step.is_finite() && self.step > 0.0 && span > 0.0) {
            return vec![self.min];
        }
        let n = ((span / self.step).floor() as i64 + i64::from((span / self.step).fract() > 1.0 - 1e-9)).clamp(1, 50);
        (0..=n)
            .map(|i| {
                let v = self.min + i as f64 * self.step;
                // Snap away accumulated float error, but only onto a multiple of the step that is
                // really that close: a `min` off the step grid must keep its own ticks.
                let snapped = (v / self.step).round() * self.step;
                let v = if (snapped - v).abs() < self.step * 1e-9 { snapped } else { v };
                if v.abs() < self.step * 1e-9 { 0.0 } else { v }
            })
            .collect()
    }
    /// Position of `v` along the axis, 0 at `min`, 1 at `max` (clamped to a sane band).
    pub fn frac(&self, v: f64) -> f32 {
        let span = self.max - self.min;
        if !(span.is_finite() && span > 0.0 && v.is_finite()) {
            return 0.0;
        }
        (((v - self.min) / span).clamp(-0.5, 1.5)) as f32
    }
}

pub(crate) fn clean(v: f64) -> f64 {
    if v.is_finite() { v.clamp(-MAX_ABS, MAX_ABS) } else { 0.0 }
}

/// Picks a "nice" scale (steps of 1, 2 or 5 × 10ⁿ, 4–9 gridlines) covering `lo..=hi`.
///
/// `force_zero` always includes 0 (columns, bars, areas). Otherwise 0 is still included when the
/// data sits reasonably close to it (min below 5/6 of max), like common spreadsheet behaviour.
/// A little headroom is added past the data so the extreme value doesn't touch the frame.
pub fn nice_scale(lo: f64, hi: f64, force_zero: bool) -> Scale {
    let (mut lo, mut hi) = (clean(lo), clean(hi));
    if lo > hi {
        std::mem::swap(&mut lo, &mut hi);
    }
    if force_zero || (lo > 0.0 && lo < hi * 5.0 / 6.0) || lo == hi {
        lo = lo.min(0.0);
    }
    if force_zero || (hi < 0.0 && hi > lo * 5.0 / 6.0) || lo == hi {
        hi = hi.max(0.0);
    }
    if lo == hi {
        // Both zero.
        return Scale { min: 0.0, max: 1.0, step: 0.2 };
    }
    let range = hi - lo;
    if hi > 0.0 {
        hi += range * 0.05;
    }
    if lo < 0.0 {
        lo -= range * 0.05;
    }
    nice_steps(lo, hi)
}

/// The 1-2-5 step (at most 8 intervals) and the step-aligned bounds covering `lo..=hi`, with no
/// headroom or 0 added.
fn nice_steps(lo: f64, hi: f64) -> Scale {
    let range = hi - lo;
    if !range.is_finite() || range <= 0.0 {
        return Scale { min: 0.0, max: 1.0, step: 0.2 };
    }
    let e = (range / 8.0).log10().floor();
    let mut chosen = None;
    'outer: for k in [e - 1.0, e, e + 1.0, e + 2.0] {
        let p = 10f64.powf(k);
        for m in [1.0, 2.0, 5.0] {
            let s = m * p;
            if !(s.is_finite() && s > 0.0) {
                continue;
            }
            let intervals = (hi / s - 1e-9).ceil() - (lo / s + 1e-9).floor();
            if intervals <= 8.0 {
                chosen = Some(s);
                break 'outer;
            }
        }
    }
    let step = chosen.unwrap_or(range);
    let mut min = (lo / step + 1e-9).floor() * step;
    let mut max = (hi / step - 1e-9).ceil() * step;
    if min.abs() < step * 1e-9 {
        min = 0.0;
    }
    if max.abs() < step * 1e-9 {
        max = 0.0;
    }
    if !(min.is_finite() && max.is_finite()) || max <= min {
        return Scale { min: lo, max: hi, step: range };
    }
    Scale { min, max, step }
}

/// Excel's automatic scale for a radar chart's value axis: no headroom past the data, and the
/// smallest 1-2-5 step whose rings are at least 1.1 label heights apart on a `radius`-long axis.
///
/// The axis always includes 0; its maximum is the smallest multiple of the step at or above the
/// data maximum (and its minimum the largest multiple at or below the data minimum). When the room
/// is unusable or too small for any step, one step covers the whole range.
pub fn radar_scale(lo: f64, hi: f64, radius: f32, label_size: f32) -> Scale {
    let (mut lo, mut hi) = (clean(lo), clean(hi));
    if lo > hi {
        std::mem::swap(&mut lo, &mut hi);
    }
    lo = lo.min(0.0);
    hi = hi.max(0.0);
    if lo == hi {
        // Both zero.
        return Scale { min: 0.0, max: 1.0, step: 0.2 };
    }
    let span = hi - lo;
    if !span.is_finite() || span <= 0.0 {
        return Scale { min: 0.0, max: 1.0, step: 0.2 };
    }
    let (radius, label) = (f64::from(radius), f64::from(label_size));
    let room = radius.is_finite() && label.is_finite() && radius > 0.0 && label > 0.0;
    // Fewest rings any step can give: one when the data is on one side of 0, else one per side.
    let fewest = if lo < 0.0 && hi > 0.0 { 2.0 } else { 1.0 };
    // Start at the power of ten that needs at most 50 intervals for the span.
    let mut exp = (span / 50.0).log10().ceil() as i32;
    let mut best: Option<Scale> = None;
    for i in 0..60 {
        if i > 0 && i % 3 == 0 {
            exp = exp.saturating_add(1);
        }
        let m = [1.0, 2.0, 5.0][i % 3];
        // `m / 10^k` keeps decimal steps exact (0.1, not 0.1000000000000001).
        let unit = |k: f64| if exp >= 0 { k * m * 10f64.powi(exp) } else { k * m / 10f64.powi(exp.saturating_neg()) };
        let step = unit(1.0);
        if !(step.is_finite() && step > 0.0) {
            continue;
        }
        let k_lo = (lo / step + 1e-9).floor();
        let k_hi = (hi / step - 1e-9).ceil();
        let n = k_hi - k_lo;
        let (min, max) = (unit(k_lo), unit(k_hi));
        if !(n >= 1.0 && min.is_finite() && max.is_finite() && max > min) {
            continue;
        }
        let min = if min == 0.0 { 0.0 } else { min };
        let sc = Scale { min, max, step };
        if room && radius / n >= 1.1 * label {
            return sc;
        }
        if n <= fewest {
            return sc;
        }
        best = Some(sc);
    }
    best.unwrap_or(Scale { min: lo, max: hi, step: span })
}

/// `auto` with a chart's fixed bounds and major unit applied (Format Axis ▸ Bounds and Units).
/// Unusable settings (not finite, minimum not below maximum, more than 50 gridlines) fall back to
/// the automatic values.
pub fn with_fixed(auto: Scale, fixed: &gridcraft_model::AxisScale) -> Scale {
    let given = |v: Option<f64>| v.filter(|v| v.is_finite()).map(clean);
    let (min, max) = (given(fixed.min).unwrap_or(auto.min), given(fixed.max).unwrap_or(auto.max));
    if max <= min || !(max - min).is_finite() {
        return auto;
    }
    let span = max - min;
    let step = match given(fixed.major_unit).filter(|u| *u > 0.0 && span / *u <= 50.0) {
        Some(u) => u,
        None if (min, max) == (auto.min, auto.max) => auto.step,
        None => nice_scale(min, max, false).step,
    };
    Scale { min, max, step }
}

/// A number format prepared once and reused for many labels.
pub(crate) struct Fmt {
    general: bool,
    fmt: NumberFormat,
}

impl Fmt {
    pub fn new(code: &str) -> Fmt {
        let t = code.trim();
        let general = t.is_empty() || t.eq_ignore_ascii_case("general");
        Fmt { general, fmt: NumberFormat::parse_cached(if general { "General" } else { t }) }
    }
    /// Formats `v`; `step` (axis labels) fixes the decimals for General.
    pub fn format(&self, v: f64, step: Option<f64>) -> String {
        let mut v = clean(v);
        if let Some(s) = step
            && s > 0.0
            && (v / s).abs() < 1e-9
        {
            v = 0.0;
        }
        if self.general {
            return general_text(v, step);
        }
        let mut t = format_value(&Value::Number(v), &self.fmt, DateSystem::D1900).text;
        if t.chars().count() > 40 {
            t = t.chars().take(40).collect();
        }
        t
    }
}

fn general_text(v: f64, step: Option<f64>) -> String {
    if v == 0.0 {
        return "0".into();
    }
    match step {
        Some(s) if s.is_finite() && s > 0.0 && v.abs() < 1e11 && v.abs() >= 1e-9 => {
            // Enough decimals for the step itself: 0.2 needs one, and so does 2.5 (not "2", "8").
            let mut d = (-s.log10().floor()).clamp(0.0, 10.0) as usize;
            while d < 10 {
                let scaled = s * 10f64.powi(d as i32);
                if (scaled - scaled.round()).abs() <= scaled.abs() * 1e-9 {
                    break;
                }
                d += 1;
            }
            let t = format!("{:.*}", d, v);
            if t.trim_start_matches('-').chars().all(|c| c == '0' || c == '.') { "0".into() } else { t }
        }
        _ => number_to_text(v),
    }
}

/// Formats a number with a format code (General shows up to the precision implied by `step`).
pub fn format_number(v: f64, code: &str, step: Option<f64>) -> String {
    Fmt::new(code).format(v, step)
}

/// Automatic bounds of a column, bar, area or line chart's value axis, as Excel picks them.
///
/// 0 is on the axis unless every value is at least 5/6 of the largest (or, all negative, at most
/// 5/6 of the smallest). Without 0, the axis starts half the data range below the smallest value
/// (rounded down to a major step) and ends a little past the largest; all-negative data mirrors
/// this at the top. Otherwise this is [`nice_scale`] without forcing 0.
pub fn value_axis_scale(lo: f64, hi: f64) -> Scale {
    let (mut lo, mut hi) = (clean(lo), clean(hi));
    if lo > hi {
        std::mem::swap(&mut lo, &mut hi);
    }
    if lo < hi && lo > 0.0 && lo >= hi * 5.0 / 6.0 {
        return far_from_zero(lo, hi);
    }
    if lo < hi && hi < 0.0 && hi <= lo * 5.0 / 6.0 {
        let s = far_from_zero(-hi, -lo);
        return Scale { min: -s.max, max: -s.min, step: s.step };
    }
    nice_scale(lo, hi, false)
}

/// The axis of positive data `lo..hi` (`0 < lo < hi`) that leaves 0 off.
fn far_from_zero(lo: f64, hi: f64) -> Scale {
    let min = lo - (hi - lo) / 2.0;
    let max = hi + (hi - min) * 0.05;
    let s = nice_steps(min, max);
    if s.min.is_finite() && s.max.is_finite() && s.max > s.min && s.step > 0.0 && (s.max - s.min) / s.step <= 50.0 {
        s
    } else {
        nice_scale(lo, hi, false)
    }
}
