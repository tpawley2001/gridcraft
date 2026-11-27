use super::frame::{Bx, CatAxis, ValAxis, cross_value, frame, mirror, on, value_range};
use super::legend::cat_label;
use super::lines::{decimate_area, draw_point_markers, draw_point_segments, draw_runs};
use super::trend::{draw_trend_labels, draw_trendlines, max_backward, max_forward, max_forward_slots, supports_trendline};
use super::{
    Chart, ChartData, ChartKind, Ctx, ErrSeg, ErrorBarData, ErrorBarDirection, Fmt, HAlign, LABEL_SIZE, MAX_CATS, MAX_ERR_BARS, MAX_LABELS,
    MAX_LINE_PTS, MAX_MARKERS, MIN_BAR_PX, Prim, Rgba, Scale, SeriesData, TEXT, VAlign, WHITE, clean, draw_error_bar, error_segments, nice_scale,
    value_axis_scale, with_fixed,
};
use crate::errbars::supports_error_bars;

/// Per series: the Y error bars drawn on it and their segments (`None` when it has none).
type ErrSegs<'a> = Vec<Option<(&'a ErrorBarData, Vec<ErrSeg>)>>;
use crate::points;

// ---------------------------------------------------------------- cartesian (column/bar/line/area/combo)

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fam {
    Col,
    ColStack,
    Col100,
    Line,
    LineStack,
    Line100,
    Area,
    AreaStack,
    Area100,
}

/// Stack accumulator: (axis, family) key with positive and negative running sums.
type Stack = ((bool, Fam), Vec<f64>, Vec<f64>);

pub(super) fn family(k: ChartKind) -> Fam {
    use ChartKind::*;
    match k {
        ColumnStacked | BarStacked => Fam::ColStack,
        ColumnStacked100 | BarStacked100 => Fam::Col100,
        Line | LineMarkers | Scatter | ScatterLines | Radar | RadarMarkers | Stock => Fam::Line,
        LineStacked => Fam::LineStack,
        LineStacked100 | LineStacked100Markers => Fam::Line100,
        Area => Fam::Area,
        AreaStacked => Fam::AreaStack,
        AreaStacked100 => Fam::Area100,
        _ => Fam::Col,
    }
}

/// Families stacked to 100%: each category's values are shares of its total.
fn is_100(f: Fam) -> bool {
    matches!(f, Fam::Col100 | Fam::Line100 | Fam::Area100)
}

fn is_col(f: Fam) -> bool {
    matches!(f, Fam::Col | Fam::ColStack | Fam::Col100)
}

fn is_line(f: Fam) -> bool {
    matches!(f, Fam::Line | Fam::LineStack | Fam::Line100)
}

/// Line kinds that draw a marker at each point.
fn has_markers(k: ChartKind) -> bool {
    matches!(k, ChartKind::LineMarkers | ChartKind::LineStacked100Markers)
}

/// Bars that fall into one pixel column, merged: extent along the category axis (`a0..=a1`, the
/// bars' start positions) and along the value axis (`lo..hi`).
struct BarRun {
    bucket: f32,
    a0: f32,
    a1: f32,
    lo: f32,
    hi: f32,
    /// More than one bar was merged.
    merged: bool,
}

impl BarRun {
    /// Starts a single-bar run at `pos` spanning `lo..hi`.
    fn new(pos: f32, lo: f32, hi: f32) -> Self {
        BarRun { bucket: pos.floor(), a0: pos, a1: pos, lo, hi, merged: false }
    }
    /// Whether `lo..hi` touches the run's value span; a disjoint bar would be joined by a filled gap.
    fn touches(&self, lo: f32, hi: f32) -> bool {
        lo <= self.hi && hi >= self.lo
    }
    /// Extends the merged run to cover `pos` and `lo..hi`.
    fn add(&mut self, pos: f32, lo: f32, hi: f32) {
        self.merged = true;
        self.a0 = self.a0.min(pos);
        self.a1 = self.a1.max(pos);
        self.lo = self.lo.min(lo);
        self.hi = self.hi.max(hi);
    }
    /// `band` is the part of the pixel column reserved for this series (`start`, `len`): in a
    /// clustered chart a merged run stays inside it, so the other series keep a visible strip.
    fn draw(&self, ctx: &mut Ctx, bw: f32, horizontal: bool, color: Rgba, band: Option<(f32, f32)>) {
        let (a0, along) = match band {
            Some((start, len)) if self.merged => (self.bucket + start, len),
            _ => (self.a0, self.a1 - self.a0 + bw),
        };
        if horizontal {
            ctx.rect(self.lo, a0, self.hi - self.lo, along, color, None);
        } else {
            ctx.rect(a0, self.lo, along, self.hi - self.lo, color, None);
        }
    }
}

/// Whether bars of width `bw` are merged per pixel column (never when they carry data labels).
fn merge_hairlines(bw: f32, labels_on: bool) -> bool {
    bw < MIN_BAR_PX && !labels_on
}

/// Draws the bars of one series: a rectangle each, or, for hairline bars, one merged [`BarRun`]
/// per pixel column.
struct BarSink {
    run: Option<BarRun>,
    bw: f32,
    horizontal: bool,
    /// The series slots run toward smaller coordinates (up a bar chart, leftward on a reversed
    /// column chart): see [`slots_flip`].
    flip: bool,
    color: Rgba,
    stroke: Option<(Rgba, f32)>,
    nslots: f32,
    k: f32,
}

impl BarSink {
    /// Creates a bar emitter for series slot `k` of `nslots`.
    fn new(bw: f32, (horizontal, flip): (bool, bool), color: Rgba, stroke: Option<(Rgba, f32)>, nslots: f32, k: f32) -> Self {
        BarSink { run: None, bw, horizontal, flip, color, stroke, nslots, k }
    }
    /// Start of this series' slot along the category axis, for the category centered at `c`.
    fn pos(&self, c: f32) -> f32 {
        c + slot_mid(self.flip, self.nslots, self.bw, self.k) - self.bw / 2.0
    }
    /// This series' strip of a pixel column (offset, length) when the columns hold several
    /// clustered series, in the direction the slots run.
    fn band(&self) -> Option<(f32, f32)> {
        (self.nslots > 1.0).then(|| {
            let idx = if self.flip { self.nslots - 1.0 - self.k } else { self.k };
            (idx / self.nslots, 1.0 / self.nslots)
        })
    }
    /// Draws the bar at category center `c` spanning `lo..lo + len` on the value axis in `look`
    /// (fill, outline), or, when `merge` is set and the bar has the series' plain look, adds it
    /// to the current run.
    fn bar(&mut self, ctx: &mut Ctx, merge: bool, c: f32, (lo, len): (f32, f32), look: (Rgba, Option<(Rgba, f32)>)) {
        let pos = self.pos(c);
        let band = self.band();
        let (fill, own) = look;
        if !merge || fill != self.color || own.is_some() {
            let (x, y, w, h) = if self.horizontal { (lo, pos, len, self.bw) } else { (pos, lo, self.bw, len) };
            // A point's own outline wins; the chart style's outline is omitted when a bar is no
            // wider/taller than the stroke, so the inner fill never disappears.
            let stroke = own.or_else(|| self.stroke.filter(|(_, sw)| w > *sw && h > *sw));
            ctx.rect(x, y, w, h, fill, stroke);
            return;
        }
        match &mut self.run {
            Some(m) if m.bucket == pos.floor() && m.touches(lo, lo + len) => m.add(pos, lo, lo + len),
            run => {
                if let Some(m) = run.replace(BarRun::new(pos, lo, lo + len)) {
                    m.draw(ctx, self.bw, self.horizontal, self.color, band);
                }
            }
        }
    }
    /// Flushes any pending hairline bar run at the end of the series.
    fn finish(self, ctx: &mut Ctx) {
        let band = self.band();
        if let Some(m) = self.run {
            m.draw(ctx, self.bw, self.horizontal, self.color, band);
        }
    }
}

/// One series' (base, top) per category, `None` where it has no value.
type SpanRow = Vec<Option<(f64, f64)>>;

/// Up/down bars between the first and last line series on the primary axis, per category: `cw`
/// is the category width, `center` a category's centre and `y` a primary-axis value's position.
fn draw_up_down_bars(
    ctx: &mut Ctx,
    u: &crate::UpDownBarsData,
    (fams, sec, spans): (&[Fam], &[bool], &[SpanRow]),
    cw: f32,
    center: &dyn Fn(usize) -> f32,
    y: &dyn Fn(f64) -> f32,
) {
    let lines: Vec<usize> = (0..fams.len()).filter(|i| fams.get(*i).is_some_and(|f| is_line(*f)) && !sec.get(*i).copied().unwrap_or(false)).collect();
    let (Some(first), Some(last)) = (lines.first(), lines.last()) else { return };
    let (Some(a), Some(b)) = (spans.get(*first), spans.get(*last)) else { return };
    if first == last {
        return;
    }
    let bar_w = cw / (1.0 + f32::from(u.gap_width.min(500)) / 100.0);
    for (j, (a, b)) in a.iter().zip(b).enumerate() {
        let (Some((_, from)), Some((_, to))) = (a, b) else { continue };
        let look = if to >= from { &u.up } else { &u.down };
        let (ya, yb) = (y(*from), y(*to));
        draw_up_down_bar(ctx, (center(j) - bar_w / 2.0, ya.min(yb), bar_w, (ya - yb).abs()), look);
    }
}

/// What a line chart draws behind its lines: up/down bars, then drop lines and high-low lines
/// over them. `cw` is the category width, `base` where the category axis crosses.
fn draw_behind_lines(
    ctx: &mut Ctx,
    data: &ChartData,
    groups: (&[Fam], &[bool], &[SpanRow]),
    (cw, base): (f32, f64),
    center: &dyn Fn(usize) -> f32,
    y: &dyn Fn(f64) -> f32,
) {
    if let Some(u) = &data.up_down_bars {
        draw_up_down_bars(ctx, u, groups, cw, center, y);
    }
    if data.drop_lines.is_some() || data.hi_low_lines.is_some() {
        draw_chart_lines(ctx, data, groups, base, center, y);
    }
}

/// Drop lines and high-low lines on the primary axis: a drop line from the top of each line or
/// area point down to `base` (where the category axis crosses), a high-low line per category
/// from the highest to the lowest line value (where at least two series have one).
fn draw_chart_lines(
    ctx: &mut Ctx,
    data: &ChartData,
    (fams, sec, spans): (&[Fam], &[bool], &[SpanRow]),
    base: f64,
    center: &dyn Fn(usize) -> f32,
    y: &dyn Fn(f64) -> f32,
) {
    let primary = |i: usize| !sec.get(i).copied().unwrap_or(false);
    let push = |ctx: &mut Ctx, look: &crate::ChartLineLook, x: f32, (y0, y1): (f32, f32)| {
        ctx.out.push(Prim::Line { pts: vec![[x, y0], [x, y1]], color: look.color, width: look.width * super::PX_PER_PT, dash: look.dash });
    };
    if let Some(look) = &data.drop_lines {
        let yb = y(base);
        for (i, row) in spans.iter().enumerate() {
            let fam = fams.get(i).copied().unwrap_or(Fam::Col);
            if !primary(i) || !(is_line(fam) || matches!(fam, Fam::Area | Fam::AreaStack | Fam::Area100)) {
                continue;
            }
            for (j, sp) in row.iter().enumerate().take(MAX_CATS) {
                if let Some((_, top)) = sp {
                    push(ctx, look, center(j), (y(*top), yb));
                }
            }
        }
    }
    if let Some(look) = &data.hi_low_lines {
        let lines: Vec<&SpanRow> =
            spans.iter().enumerate().filter(|(i, _)| primary(*i) && fams.get(*i).is_some_and(|f| is_line(*f))).map(|(_, r)| r).collect();
        let ncat = lines.iter().map(|r| r.len()).max().unwrap_or(0).min(MAX_CATS);
        for j in 0..ncat {
            let tops: Vec<f64> = lines.iter().filter_map(|r| r.get(j).copied().flatten()).map(|(_, t)| t).collect();
            if tops.len() < 2 {
                continue;
            }
            let (lo, hi) = tops.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
            push(ctx, look, center(j), (y(hi), y(lo)));
        }
    }
}

/// One up/down bar at `(x, y, w, h)`: its fill, an inner shadow as bands along the edges the
/// shadow falls on, then its outline.
fn draw_up_down_bar(ctx: &mut Ctx, (x, y, w, h): (f32, f32, f32, f32), look: &crate::BarLook) {
    let Some(s) = look.shadow else {
        ctx.rect(x, y, w, h, look.fill, look.stroke);
        return;
    };
    ctx.rect(x, y, w, h, look.fill, None);
    {
        let (dx, dy) = {
            let r = s.direction.to_radians();
            (r.cos() * s.distance, r.sin() * s.distance)
        };
        let soft = s.blur / 2.0;
        let [r, g, b, a] = s.color;
        let color = [r, g, b, a / 2];
        // The shadow moves by (dx, dy): it shows along the edges it moves away from.
        let band = |d: f32, max: f32| (d.max(0.0) + soft).min(max / 2.0);
        let (left, right, top, bottom) = (band(dx, w), band(-dx, w), band(dy, h), band(-dy, h));
        for (bx, by, bw, bh) in [(x, y, left, h), (x + w - right, y, right, h), (x, y, w, top), (x, y + h - bottom, w, bottom)] {
            if bw > 0.01 && bh > 0.01 {
                ctx.rect(bx, by, bw, bh, color, None);
            }
        }
    }
    if let Some(stroke) = look.stroke {
        ctx.out.push(Prim::Rect { x, y, w, h, fill: None, stroke: Some(stroke), radius: 0.0 });
    }
}

/// One line series of a category chart: its line, the segments its points recolour, and its
/// markers (all of them when `markers`, else only points that set a marker shape, when `room`).
fn draw_line_series(ctx: &mut Ctx, data: &ChartData, s: &SeriesData, pts: &[Option<[f32; 2]>], (plot, markers, room, width): (Bx, bool, bool, f32)) {
    use gridcraft_model::MarkerSymbol;
    draw_runs(ctx, pts, s.color, width, s.smooth.then_some(plot));
    // Point colours are drawn on straight segments only (a smoothed line keeps the series colour).
    if !s.smooth {
        draw_point_segments(ctx, data, s, pts, width);
    }
    if markers {
        draw_point_markers(ctx, data, s, pts, 3.5);
    } else if room {
        // A line without markers still shows a point that sets a marker shape.
        for p in s.points.iter().filter(|p| !matches!(p.marker_symbol, MarkerSymbol::Auto | MarkerSymbol::None)) {
            if let (Some(Some(at)), Some(m)) = (pts.get(p.index), points::mark(data, s, p.index, 3.5)) {
                points::draw_mark(&mut ctx.out, *at, &m);
            }
        }
    }
}

pub(super) fn series_spans(data: &ChartData, fams: &[Fam], sec: &[bool], ncat: usize) -> Vec<Vec<Option<(f64, f64)>>> {
    // Totals for 100% stacking, per axis and family (100% columns, lines and areas stack apart).
    let mut totals: Vec<((bool, Fam), Vec<f64>)> = Vec::new();
    for (i, s) in data.series.iter().enumerate() {
        let fam = fams.get(i).copied().unwrap_or(Fam::Col);
        if is_100(fam) {
            let key = (sec.get(i).copied().unwrap_or(false), fam);
            let p = match totals.iter().position(|(k, _)| *k == key) {
                Some(p) => p,
                None => {
                    totals.push((key, vec![0.0; ncat]));
                    totals.len() - 1
                }
            };
            for (j, v) in s.values.iter().take(ncat).enumerate() {
                if let (Some(v), Some(t)) = (v, totals.get_mut(p).and_then(|(_, t)| t.get_mut(j))) {
                    *t += v.abs();
                }
            }
        }
    }
    // A value's share of its category's total, for the 100% families.
    let share = |key: (bool, Fam), j: usize, v: f64| {
        let t = totals.iter().find(|(k, _)| *k == key).and_then(|(_, t)| t.get(j)).copied().unwrap_or(0.0);
        if t > 0.0 { v / t } else { 0.0 }
    };
    // Stack accumulators keyed by (axis, family): positive and negative running sums.
    let mut stacks: Vec<Stack> = Vec::new();
    let mut spans: Vec<Vec<Option<(f64, f64)>>> = Vec::with_capacity(data.series.len());
    for (i, s) in data.series.iter().enumerate() {
        let fam = fams.get(i).copied().unwrap_or(Fam::Col);
        let a = sec.get(i).copied().unwrap_or(false);
        let stacked = matches!(fam, Fam::ColStack | Fam::Col100 | Fam::LineStack | Fam::Line100 | Fam::AreaStack | Fam::Area100);
        let key = (a, fam);
        let si = if stacked {
            match stacks.iter().position(|(k, _, _)| *k == key) {
                Some(p) => Some(p),
                None => {
                    stacks.push((key, vec![0.0; ncat], vec![0.0; ncat]));
                    Some(stacks.len() - 1)
                }
            }
        } else {
            None
        };
        // A series without values has no spans: 255 empty series over 20,000 categories would
        // otherwise fill ~5 million entries.
        let n = if s.values.is_empty() { 0 } else { ncat };
        let mut row = Vec::with_capacity(n);
        for j in 0..n {
            let v = s.values.get(j).copied().flatten();
            let span = match (si.and_then(|p| stacks.get_mut(p)), fam) {
                (Some((_, pos, neg)), Fam::ColStack | Fam::Col100) => v.and_then(|v| {
                    let v = if fam == Fam::Col100 { share(key, j, v) } else { v };
                    let acc = if v >= 0.0 { pos.get_mut(j) } else { neg.get_mut(j) }?;
                    let base = *acc;
                    *acc += v;
                    Some((base, *acc))
                }),
                (Some((_, pos, _)), _) => {
                    let v = v.unwrap_or(0.0);
                    let v = if is_100(fam) { share(key, j, v) } else { v };
                    pos.get_mut(j).map(|acc| {
                        let base = *acc;
                        *acc = clean(*acc + v);
                        (base, *acc)
                    })
                }
                (None, _) => v.map(|v| (0.0, v)),
            };
            row.push(span);
        }
        spans.push(row);
    }

    spans
}

pub(super) fn axis_scales(
    chart: &Chart,
    data: &ChartData,
    fams: &[Fam],
    sec: &[bool],
    spans: &[Vec<Option<(f64, f64)>>],
    err_segs: &ErrSegs<'_>,
    tops_only: bool,
) -> Vec<(Scale, Fmt)> {
    // Axis scales.
    let mut axes: Vec<(Scale, Fmt)> = Vec::new();
    for axis in [false, true] {
        let members: Vec<usize> = (0..data.series.len()).filter(|i| sec.get(*i).copied().unwrap_or(false) == axis).collect();
        if members.is_empty() {
            continue;
        }
        let force_zero = members.iter().any(|i| fams.get(*i).is_some_and(|f| !is_line(*f)));
        let all100 = members.iter().all(|i| fams.get(*i).is_some_and(|f| is_100(*f)));
        let range = value_range(
            members
                .iter()
                .flat_map(|i| {
                    // 2-D charts scale on the plotted positions (point, bar and stack-segment
                    // tops) of values that are there, not on the 0 a bar starts from; 3-D charts
                    // count lines' tops and bars' both ends (no per-point `Vec`).
                    let skip = usize::from(tops_only || fams.get(*i).is_some_and(|f| is_line(*f)));
                    let values = data.series.get(*i).map(|s| s.values.as_slice()).unwrap_or(&[]);
                    spans
                        .get(*i)
                        .into_iter()
                        .flatten()
                        .enumerate()
                        .filter(move |(j, _)| !tops_only || values.get(*j).copied().flatten().is_some())
                        .filter_map(|(_, sp)| *sp)
                        .flat_map(move |(b, t)| [b, t].into_iter().skip(skip))
                })
                // Error bars widen the axis to their ends.
                .chain(members.iter().filter_map(|i| err_segs.get(*i)?.as_ref()).flat_map(|(_, segs)| segs.iter().flat_map(|e| [e.lo, e.hi]))),
        );
        let (lo, hi) = range.unwrap_or((0.0, 0.0));
        let (scale, fmt) = if all100 {
            (Scale { min: if lo < -1e-9 { -1.0 } else { 0.0 }, max: if hi > 1e-9 || lo >= -1e-9 { 1.0 } else { 0.0 }, step: 0.2 }, Fmt::new("0%"))
        } else {
            let code = members.first().and_then(|i| data.series.get(*i)).map(|s| s.number_format.as_str()).unwrap_or("General");
            // The primary axis takes the chart's fixed bounds and units.
            let auto = if tops_only { value_axis_scale(lo, hi) } else { nice_scale(lo, hi, force_zero) };
            (if axis { auto } else { with_fixed(auto, &chart.scale.y) }, Fmt::new(code))
        };
        axes.push((scale, fmt));
        if !axis && sec.iter().all(|s| !s) {
            break;
        }
    }
    axes
}

/// Where a bar starts: clustered bars on the primary axis grow from the category axis crossing
/// (`col_base`, when set); stacked ones from their stack.
fn bar_base(col_base: Option<f64>, fam: Fam, secondary: bool, b: f64) -> f64 {
    match col_base {
        Some(base) if fam == Fam::Col && !secondary => base,
        _ => b,
    }
}

fn column_slots(fams: &[Fam], sec: &[bool]) -> (Vec<usize>, f32) {
    // Column slots: each clustered series gets one, each stack group shares one.
    let mut slot_keys: Vec<(bool, Fam, usize)> = Vec::new();
    let mut slot_of = vec![0usize; fams.len()];
    for (i, f) in fams.iter().enumerate() {
        if !is_col(*f) {
            continue;
        }
        let a = sec.get(i).copied().unwrap_or(false);
        let key = if *f == Fam::Col { (a, *f, i) } else { (a, *f, usize::MAX) };
        let k = match slot_keys.iter().position(|k| *k == key) {
            Some(p) => p,
            None => {
                slot_keys.push(key);
                slot_keys.len() - 1
            }
        };
        if let Some(s) = slot_of.get_mut(i) {
            *s = k;
        }
    }
    (slot_of, slot_keys.len().max(1) as f32)
}

/// Renders Cartesian column, bar, line, area, and combination charts.
///
/// Resolves series families and their axes, calculates stacking and
/// category positions, and draws the corresponding primitives.
/// Explicit chart style 9 adds white outlines to column and bar
/// rectangles, including stacked and 100%-stacked variants.
pub(super) fn cartesian(ctx: &mut Ctx, chart: &Chart, data: &ChartData, area: Bx, horizontal: bool) {
    let ncat = data.categories.len().max(data.series.iter().map(|s| s.values.len()).max().unwrap_or(0)).min(MAX_CATS);
    if ncat == 0 {
        return;
    }
    let kinds: Vec<ChartKind> = data.series.iter().map(|s| if horizontal { chart.kind } else { s.kind }).collect();
    let fams: Vec<Fam> = kinds.iter().map(|k| family(*k)).collect();
    let any_primary = data.series.iter().any(|s| !s.secondary);
    let sec: Vec<bool> = data.series.iter().map(|s| s.secondary && any_primary).collect();

    let spans = series_spans(data, &fams, &sec, ncat);
    let err_segs = cartesian_error_segments(data, &kinds, &fams, &spans, ncat);

    let axes = axis_scales(chart, data, &fams, &sec, &spans, &err_segs, true);
    let Some((s1, f1)) = axes.first() else { return };
    let cat_rev = chart.scale.cat_reverse;
    let y1 = ValAxis {
        units: chart.scale.y.display_units,
        cross: chart.scale.cat_crosses,
        at: chart.scale.y.crosses,
        reverse: chart.scale.y.reverse,
        cat_reverse: cat_rev,
        ..ValAxis::new(*s1, f1)
    };
    let y2 = axes.get(1).map(|(s, f)| ValAxis { cat_reverse: cat_rev, ..ValAxis::new(*s, f) });
    // Clustered columns and bars on the primary axis grow from where the category axis crosses it.
    let col_base = cross_value(chart.scale.cat_crosses, s1);
    // A forward forecast on a category axis adds empty category slots after the data.
    let fwd = data
        .series
        .iter()
        .enumerate()
        .filter(|(i, _)| kinds.get(*i).is_some_and(|k| supports_trendline(*k)))
        .map(|(_, s)| max_forward(s))
        .fold(0.0, f64::max);
    let ncat_slots = ncat.saturating_add(fwd.min(max_forward_slots(ncat)).ceil() as usize).min(MAX_CATS.max(ncat));
    let labels: Vec<String> = (0..ncat_slots).map(|j| if j < ncat { cat_label(data, j) } else { String::new() }).collect();
    // Outer levels padded to the slots (forecast slots stay in the last group).
    let outer: Vec<Vec<String>> =
        data.category_levels.iter().map(|l| (0..ncat_slots).map(|j| l.get(j).cloned().unwrap_or_default()).collect()).collect();
    // The plot's margins as the frame lays them out, for the table's columns. Columns: the value
    // labels on the left, a secondary axis's on the right. Bars: the category labels on the left,
    // half the last value label (of either value axis) on the right.
    let widest = |a: &ValAxis| a.labels().iter().map(|(_, t)| ctx.tw(t, LABEL_SIZE)).fold(0.0f32, f32::max) + 6.0;
    let margins = if horizontal {
        let names = labels.iter().take(2000).map(|t| ctx.tw(t, LABEL_SIZE)).fold(0.0f32, f32::max) + 6.0;
        let half_last = |a: &ValAxis| a.labels().last().map_or(0.0, |(_, t)| ctx.tw(t, LABEL_SIZE) / 2.0);
        let last = half_last(&y1).max(y2.as_ref().map_or(0.0, half_last));
        (names.min(area.w * 0.35), last.min(area.w * 0.2) + 2.0)
    } else {
        (widest(&y1), y2.as_ref().map_or(4.0, |a| widest(a).min(area.w * 0.3)))
    };
    let (area, table) = super::table::reserve(ctx, chart, data, area, ncat_slots, margins);
    let category_axis = super::table::category_axis(&table, &labels, &outer, chart.scale.tick_label_skip);
    let plot = frame(ctx, area, category_axis, &y1, y2.as_ref(), horizontal, chart.gridlines);
    if !plot.ok() {
        return;
    }
    // A series' value scale and whether it runs reversed (the secondary axis never does).
    let scale_of = |i: usize| -> (Scale, bool) {
        match y2.as_ref().filter(|_| sec.get(i).copied().unwrap_or(false)) {
            Some(a) => (a.scale, a.reverse),
            None => (*s1, y1.reverse),
        }
    };
    let cat_len = if horizontal { plot.h } else { plot.w };
    let cw = cat_len / ncat_slots as f32;
    // Categories run up a bar chart and rightward otherwise; reversed, down and leftward.
    let center = |j: usize| {
        let d = (j as f32 + 0.5) * cw;
        match (horizontal, cat_rev) {
            (true, false) => plot.bottom() - d,
            (true, true) => plot.y + d,
            (false, false) => plot.x + d,
            (false, true) => plot.right() - d,
        }
    };
    let flip = slots_flip(horizontal, cat_rev);
    let vpos = |v: f64, (sc, rev): (Scale, bool)| {
        let f = mirror(sc.frac(v), rev);
        if horizontal { plot.x + f * plot.w } else { plot.bottom() - f * plot.h }
    };
    // Bars and areas stop at the plot edge: where fixed bounds cut through them (Excel clips them
    // there), and at an automatic axis that leaves 0 off, where they start from the axis bound.
    let inside = |v: f64, sc: &Scale| if sc.max > sc.min { v.clamp(sc.min, sc.max) } else { v };

    let (slot_of, nslots) = column_slots(&fams, &sec);
    let bw = cw / (nslots + 1.5);
    let labels_on = chart.data_labels && ncat <= MAX_LABELS;
    // Area labels wait until every area is filled, so a later (stacked) area can't paint over them.
    let mut area_labels = Vec::new();

    // Areas first, then columns, then lines on top.
    for pass in 0..3 {
        // Up/down bars, then drop and high-low lines, lie behind the lines.
        if pass == 2 && !horizontal {
            let ax = (*s1, y1.reverse);
            let base = inside(col_base.unwrap_or(0.0), s1);
            draw_behind_lines(ctx, data, (&fams, &sec, &spans), (cw, base), &center, &|v| vpos(inside(v, s1), ax));
        }
        for (i, s) in data.series.iter().enumerate() {
            let fam = fams.get(i).copied().unwrap_or(Fam::Col);
            let want = match pass {
                0 => matches!(fam, Fam::Area | Fam::AreaStack | Fam::Area100),
                1 => is_col(fam),
                _ => is_line(fam),
            };
            if !want {
                continue;
            }
            let ax = scale_of(i);
            let sc = ax.0;
            let fmt = Fmt::new(&s.number_format);
            let row = match spans.get(i) {
                Some(r) => r,
                None => continue,
            };
            match pass {
                0 => {
                    let mut top = Vec::with_capacity(ncat * 2);
                    let mut base = Vec::with_capacity(ncat);
                    for (j, sp) in row.iter().enumerate() {
                        let (b, t) = sp.unwrap_or((0.0, 0.0));
                        let c = center(j);
                        top.push([c, vpos(inside(t, &sc), ax)]);
                        base.push([c, vpos(inside(b, &sc), ax)]);
                        // Source values (not stack totals), just above the top edge like the line labels.
                        if labels_on
                            && sp.is_some()
                            && let Some(v) = s.values.get(j).copied().flatten()
                        {
                            area_labels.push((c, vpos(t, ax) - 5.0, fmt.format(v, None)));
                        }
                    }
                    if top.len() == 1 {
                        // A single point: give it some width.
                        if let (Some(t), Some(b)) = (top.first().copied(), base.first().copied()) {
                            top = vec![[t[0] - cw * 0.3, t[1]], [t[0] + cw * 0.3, t[1]]];
                            base = vec![[b[0] - cw * 0.3, b[1]], [b[0] + cw * 0.3, b[1]]];
                        }
                    }
                    let poly = decimate_area(top, base, MAX_LINE_PTS * 2);
                    if poly.len() >= 3 {
                        ctx.out.push(Prim::Polygon { pts: poly, fill: s.color, stroke: None });
                    }
                }
                1 => {
                    let k = slot_of.get(i).copied().unwrap_or(0) as f32;
                    // Hairline bars are merged per pixel column (their envelope is what shows).
                    let cull = merge_hairlines(bw, labels_on);
                    let stroke = (chart.style == 9).then_some((WHITE, 1.0));
                    let mut sink = BarSink::new(bw, (horizontal, flip), s.color, stroke, nslots, k);
                    for (j, sp) in row.iter().enumerate() {
                        let Some((b, t)) = *sp else { continue };
                        let b = bar_base(col_base, fam, sec.get(i).copied().unwrap_or(false), b);
                        let (pb, pt) = (vpos(inside(b, &sc), ax), vpos(inside(t, &sc), ax));
                        let c = center(j);
                        let lo = pb.min(pt);
                        let len = (pb - pt).abs();
                        let (fill, stroke) = points::fill(data, s, j, s.values.get(j).copied().flatten());
                        sink.bar(ctx, cull, c, (lo, len), (fill, stroke));
                        // The bar's end lies toward the axis end (right, or up) unless one of
                        // a negative value and reversed values flips it.
                        let toward_end = (t >= b) != ax.1;
                        if labels_on && let Some(v) = s.values.get(j).copied().flatten() {
                            let t = fmt.format(v, None);
                            let stacked = fam != Fam::Col;
                            let mid = (pb + pt) / 2.0;
                            let along = c + slot_mid(flip, nslots, bw, k);
                            if horizontal {
                                if stacked {
                                    ctx.text(mid, along, &t, LABEL_SIZE, on(fill), (HAlign::Center, VAlign::Middle));
                                } else if toward_end {
                                    ctx.text(pt + 3.0, along, &t, LABEL_SIZE, TEXT, (HAlign::Left, VAlign::Middle));
                                } else {
                                    ctx.text(pt - 3.0, along, &t, LABEL_SIZE, TEXT, (HAlign::Right, VAlign::Middle));
                                }
                            } else if stacked {
                                ctx.text(along, mid, &t, LABEL_SIZE, on(fill), (HAlign::Center, VAlign::Middle));
                            } else if toward_end {
                                ctx.text(along, pt - 2.0, &t, LABEL_SIZE, TEXT, (HAlign::Center, VAlign::Bottom));
                            } else {
                                ctx.text(along, pt + 2.0, &t, LABEL_SIZE, TEXT, (HAlign::Center, VAlign::Top));
                            }
                        }
                    }
                    sink.finish(ctx);
                }
                _ => {
                    let pts: Vec<Option<[f32; 2]>> = row.iter().enumerate().map(|(j, sp)| sp.map(|(_, t)| [center(j), vpos(t, ax)])).collect();
                    let markers = has_markers(kinds.get(i).copied().unwrap_or(ChartKind::Line)) && cw >= 3.0;
                    draw_line_series(ctx, data, s, &pts, (plot, markers, cw >= 3.0, super::series_line_px(chart, s)));
                    if labels_on {
                        for (j, p) in pts.iter().enumerate() {
                            if let (Some(p), Some(v)) = (p, s.values.get(j).copied().flatten()) {
                                ctx.text(p[0], p[1] - 5.0, &fmt.format(v, None), LABEL_SIZE, TEXT, (HAlign::Center, VAlign::Bottom));
                            }
                        }
                    }
                }
            }
        }
        for (x, y, t) in area_labels.drain(..) {
            ctx.text(x, y, &t, LABEL_SIZE, TEXT, (HAlign::Center, VAlign::Bottom));
        }
    }
    // Trendlines on top: x is the category number 1..n.
    let mut trend_labels = Vec::new();
    for (i, s) in data.series.iter().enumerate() {
        if s.trendlines.is_empty() || !kinds.get(i).is_some_and(|k| supports_trendline(*k)) {
            continue;
        }
        let (sc, vrev) = scale_of(i);
        let pts: Vec<(f64, f64)> = s.values.iter().take(ncat).enumerate().filter_map(|(j, v)| v.map(|v| ((j + 1) as f64, v))).collect();
        let frac = |x: f64, y: f64| ((x - 0.5) / ncat_slots as f64, (y - sc.min) / (sc.max - sc.min));
        let px = |(fx, fy): (f64, f64)| {
            let (fx, fy) = (mirror(fx as f32, cat_rev), mirror(fy as f32, vrev));
            if horizontal { [plot.x + fy * plot.w, plot.bottom() - fx * plot.h] } else { [plot.x + fx * plot.w, plot.bottom() - fy * plot.h] }
        };
        draw_trendlines(ctx, s, &pts, &frac, &px, &mut trend_labels, (0.5, ncat_slots as f64 + 0.5));
    }
    draw_trend_labels(ctx, plot, &trend_labels);
    // Error bars over everything, at the column's slot or the line/area point.
    draw_error_bars(ctx, plot, &err_segs, |i, e| {
        let fam = fams.get(i).copied().unwrap_or(Fam::Col);
        let k = slot_of.get(i).copied().unwrap_or(0) as f32;
        let c = center(e.j) + if is_col(fam) { slot_mid(flip, nslots, bw, k) } else { 0.0 };
        let ax = scale_of(i);
        let (a, b) = (vpos(e.lo, ax), vpos(e.hi, ax));
        if horizontal { ([a, c], [b, c]) } else { ([c, a], [c, b]) }
    });
    super::table::draw(ctx, chart, data, plot, table.as_ref());
}

/// The Y error bars of every series on a category chart, anchored at the plotted point (the
/// stack top); none on 100% stacked series (shares, not data units) or kinds without them.
fn cartesian_error_segments<'a>(
    data: &'a ChartData,
    kinds: &[ChartKind],
    fams: &[Fam],
    spans: &[Vec<Option<(f64, f64)>>],
    ncat: usize,
) -> ErrSegs<'a> {
    data.series
        .iter()
        .enumerate()
        .map(|(i, series)| {
            let family = fams.get(i).copied()?;
            let kind = kinds.get(i).copied()?;
            if is_100(family) || !supports_error_bars(kind) {
                return None;
            }
            let bars = series.error_bars.iter().find(|bar| bar.spec.direction == ErrorBarDirection::Y)?;
            let anchors: Vec<Option<f64>> = spans.get(i)?.iter().map(|span| span.map(|(_, top)| top)).collect();
            let values: Vec<Option<f64>> = series.values.iter().take(ncat).copied().collect();
            Some((bars, error_segments(bars, &values, &anchors)))
        })
        .collect()
}

/// Draws the error bars of every series, at most [`MAX_ERR_BARS`] in all; `ends` gives the
/// pixel ends of series `i`'s segment.
fn draw_error_bars(ctx: &mut Ctx, plot: Bx, err_segs: &ErrSegs<'_>, ends: impl Fn(usize, &ErrSeg) -> ([f32; 2], [f32; 2])) {
    let mut budget = MAX_ERR_BARS;
    for (i, segs) in err_segs.iter().enumerate() {
        let Some((eb, segs)) = segs else { continue };
        let n = segs.len().min(budget);
        budget = budget.saturating_sub(n);
        for e in segs.iter().take(n) {
            let (a, b) = ends(i, e);
            draw_error_bar(ctx, plot, a, b, (e.cap_lo, e.cap_hi), eb);
        }
    }
}

/// Whether a cluster's series slots run toward smaller pixel coordinates: up a bar chart, whose
/// categories run up, and leftward on a column chart with reversed categories. The slots follow
/// the category axis, so reversing it mirrors each cluster too.
fn slots_flip(horizontal: bool, cat_reverse: bool) -> bool {
    horizontal != cat_reverse
}

/// Offset from the category centre to the middle of column/bar slot `k` of `nslots`.
fn slot_mid(flip: bool, nslots: f32, bw: f32, k: f32) -> f32 {
    let d = -nslots * bw / 2.0 + (k + 0.5) * bw;
    if flip { -d } else { d }
}

// ---------------------------------------------------------------- scatter & bubble

/// The size of bubble `j`, `None` when it is not drawn (a missing or non-positive size; no sizes
/// at all means 1).
fn bubble_size(s: &SeriesData, j: usize) -> Option<f64> {
    let sizes = s.sizes.as_deref().unwrap_or(&[]);
    let sz = if sizes.is_empty() { Some(1.0) } else { sizes.get(j).copied().flatten() };
    sz.filter(|sz| *sz > 0.0)
}

/// Per series, its error bars by direction (the first set of each) and their segments; a bubble
/// that is not drawn (no or non-positive size, or past the marker cap) carries no error bar.
fn scatter_error_bars<'a>(
    data: &'a ChartData,
    all: &[Vec<Option<(f64, f64)>>],
    bubble_chart: bool,
) -> Vec<Vec<(ErrorBarDirection, &'a ErrorBarData, Vec<ErrSeg>)>> {
    data.series
        .iter()
        .zip(all)
        .map(|(s, pts)| {
            let mut room = MAX_MARKERS;
            let shown: Vec<bool> = pts
                .iter()
                .enumerate()
                .map(|(j, p)| {
                    let drawn = !bubble_chart || (p.is_some() && bubble_size(s, j).is_some() && room > 0);
                    if bubble_chart && drawn {
                        room -= 1;
                    }
                    drawn
                })
                .collect();
            let xs: Vec<Option<f64>> = pts.iter().zip(&shown).map(|(p, on)| p.filter(|_| *on).map(|p| p.0)).collect();
            let ys: Vec<Option<f64>> = pts.iter().zip(&shown).map(|(p, on)| p.filter(|_| *on).map(|p| p.1)).collect();
            let mut seen = Vec::new();
            s.error_bars
                .iter()
                .filter(|e| {
                    let new = !seen.contains(&e.spec.direction);
                    seen.push(e.spec.direction);
                    new
                })
                .map(|e| {
                    let v = if e.spec.direction == ErrorBarDirection::X { &xs } else { &ys };
                    (e.spec.direction, e, error_segments(e, v, v))
                })
                .collect()
        })
        .collect()
}

pub(super) fn scatter(ctx: &mut Ctx, chart: &Chart, data: &ChartData, area: Bx) {
    let pts_of = |s: &SeriesData| -> Vec<Option<(f64, f64)>> {
        s.values
            .iter()
            .enumerate()
            .map(|(j, v)| {
                let x = match &s.x {
                    Some(xs) => xs.get(j).copied().flatten(),
                    None => Some((j + 1) as f64),
                };
                match (x, v) {
                    (Some(x), Some(y)) => Some((x, *y)),
                    _ => None,
                }
            })
            .collect()
    };
    let all: Vec<Vec<Option<(f64, f64)>>> = data.series.iter().map(pts_of).collect();
    let Some((mut xlo, mut xhi)) = value_range(all.iter().flatten().flatten().map(|p| p.0)) else { return };
    // Forecasts extend the x axis to the trendline's ends.
    for (s, pts) in data.series.iter().zip(&all) {
        if let Some((lo, hi)) = value_range(pts.iter().flatten().map(|p| p.0)).filter(|_| !s.trendlines.is_empty()) {
            xlo = xlo.min(lo - max_backward(s));
            xhi = xhi.max(hi + max_forward(s));
        }
    }
    // Series on the secondary axis get their own Y scale when some series stay on the primary one.
    let any_primary = data.series.iter().any(|s| !s.secondary);
    let sec: Vec<bool> = data.series.iter().map(|s| s.secondary && any_primary).collect();
    let on = |i: usize| sec.get(i).copied().unwrap_or(false);
    let err = scatter_error_bars(data, &all, chart.kind == ChartKind::Bubble);
    // Each axis's Y range: its series' points, widened by their Y error bars.
    let y_range = |axis: bool| -> Option<(f64, f64)> {
        let pts = all.iter().enumerate().filter(|(i, _)| on(*i) == axis).flat_map(|(_, p)| p.iter().flatten().map(|p| p.1));
        let bars = err
            .iter()
            .enumerate()
            .filter(|(i, _)| on(*i) == axis)
            .flat_map(|(_, b)| b.iter())
            .filter(|(dir, _, _)| *dir != ErrorBarDirection::X)
            .flat_map(|(_, _, segs)| segs.iter().flat_map(|e| [e.lo, e.hi]));
        value_range(pts.chain(bars))
    };
    let Some((ylo, yhi)) = y_range(false) else { return };
    // X error bars widen the X axis to their ends.
    for (dir, _, segs) in err.iter().flatten() {
        if let Some((lo, hi)) = value_range(segs.iter().flat_map(|e| [e.lo, e.hi])).filter(|_| *dir == ErrorBarDirection::X) {
            xlo = xlo.min(lo);
            xhi = xhi.max(hi);
        }
    }
    let xs = with_fixed(nice_scale(xlo, xhi, false), &chart.scale.x);
    let ys = with_fixed(nice_scale(ylo, yhi, false), &chart.scale.y);
    // The chart's fixed bounds belong to the primary axis; the secondary one is automatic.
    let ys2 = if sec.iter().any(|s| *s) { y_range(true).map(|(lo, hi)| nice_scale(lo, hi, false)) } else { None };
    let fx = Fmt::new("General");
    let fy = Fmt::new(data.series.first().map(|s| s.number_format.as_str()).unwrap_or("General"));
    // The X axis crosses the Y axis at `x.crosses` (a Y value), the Y axis the X axis at `y.crosses`.
    let (xrev, yrev) = (chart.scale.x.reverse, chart.scale.y.reverse);
    let y_axis = ValAxis {
        units: chart.scale.y.display_units,
        cross: chart.scale.x.crosses,
        at: chart.scale.y.crosses,
        reverse: yrev,
        cat_reverse: xrev,
        ..ValAxis::new(ys, &fy)
    };
    let fy2 = Fmt::new(data.series.iter().zip(&sec).find(|(_, s)| **s).map(|(s, _)| s.number_format.as_str()).unwrap_or("General"));
    let y2_axis = ys2.map(|s| ValAxis { cat_reverse: xrev, ..ValAxis::new(s, &fy2) });
    let plot = frame(ctx, area, CatAxis::Numeric(xs, &fx), &y_axis, y2_axis.as_ref(), false, chart.gridlines);
    if !plot.ok() {
        return;
    }
    // A series' Y scale and whether it runs reversed (the secondary axis never does).
    let yscale = |i: usize| match ys2.filter(|_| on(i)) {
        Some(s) => (s, false),
        None => (ys, yrev),
    };
    let map_on = |i: usize| {
        let (ys, yrev) = yscale(i);
        move |(x, y): (f64, f64)| [plot.x + mirror(xs.frac(x), xrev) * plot.w, plot.bottom() - mirror(ys.frac(y), yrev) * plot.h]
    };
    let bubble = chart.kind == ChartKind::Bubble;
    let rmax = plot.w.min(plot.h) * 0.12;
    for (i, (s, pts)) in data.series.iter().zip(&all).enumerate() {
        let map = map_on(i);
        let px: Vec<Option<[f32; 2]>> = pts.iter().map(|p| p.map(map)).collect();
        if bubble {
            let sizes = s.sizes.as_deref().unwrap_or(&[]);
            let smax = sizes.iter().flatten().fold(0.0f64, |a, b| a.max(*b));
            let mut bubbles: Vec<(usize, [f32; 2], f64)> =
                px.iter().enumerate().filter_map(|(j, p)| Some((j, (*p)?, bubble_size(s, j)?))).take(MAX_MARKERS).collect();
            bubbles.sort_by(|a, b| b.2.total_cmp(&a.2));
            let smax = if sizes.is_empty() { 1.0 } else { smax };
            for (j, p, sz) in bubbles {
                let r = ((sz / smax).sqrt() as f32 * rmax).max(1.0);
                let (c, stroke) = points::fill(data, s, j, None);
                let fill = [c[0], c[1], c[2], 0xC0];
                ctx.out.push(Prim::Circle { cx: p[0], cy: p[1], r, fill: Some(fill), stroke: Some(stroke.unwrap_or((WHITE, 0.75))) });
            }
        } else {
            let lines = s.kind == ChartKind::ScatterLines;
            if lines {
                let width = super::series_line_px(chart, s);
                draw_runs(ctx, &px, s.color, width, s.smooth.then_some(plot));
                if !s.smooth {
                    draw_point_segments(ctx, data, s, &px, width);
                }
            }
            if !lines || px.len() <= 500 {
                draw_point_markers(ctx, data, s, &px, 3.5);
            }
        }
        if chart.data_labels && pts.len() <= MAX_LABELS {
            for (p, raw) in px.iter().zip(pts) {
                if let (Some(p), Some((_, y))) = (p, raw) {
                    ctx.text(p[0], p[1] - 6.0, &fy.format(*y, None), LABEL_SIZE, TEXT, (HAlign::Center, VAlign::Bottom));
                }
            }
        }
    }
    let mut trend_labels = Vec::new();
    for (i, (s, pts)) in data.series.iter().zip(&all).enumerate() {
        if s.trendlines.is_empty() {
            continue;
        }
        let (ys, yrev) = yscale(i);
        let pts: Vec<(f64, f64)> = pts.iter().flatten().copied().collect();
        let frac = |x: f64, y: f64| ((x - xs.min) / (xs.max - xs.min), (y - ys.min) / (ys.max - ys.min));
        let px = |(fx, fy): (f64, f64)| [plot.x + mirror(fx as f32, xrev) * plot.w, plot.bottom() - mirror(fy as f32, yrev) * plot.h];
        draw_trendlines(ctx, s, &pts, &frac, &px, &mut trend_labels, (xs.min, xs.max));
    }
    draw_trend_labels(ctx, plot, &trend_labels);
    let mut budget = MAX_ERR_BARS;
    for (i, (pts, bars)) in all.iter().zip(&err).enumerate() {
        let map = map_on(i);
        for (dir, eb, segs) in bars {
            let n = segs.len().min(budget);
            budget = budget.saturating_sub(n);
            for e in segs.iter().take(n) {
                let Some((x, y)) = pts.get(e.j).copied().flatten() else { continue };
                let (a, b) = if *dir == ErrorBarDirection::X { (map((e.lo, y)), map((e.hi, y))) } else { (map((x, e.lo)), map((x, e.hi))) };
                draw_error_bar(ctx, plot, a, b, (e.cap_lo, e.cap_hi), eb);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_series_get_no_span_entries() {
        let empty = SeriesData::default();
        let full = SeriesData { values: vec![Some(1.0); 3], ..SeriesData::default() };
        let data = ChartData { series: vec![empty.clone(), full, empty], ..ChartData::default() };
        let fams = [Fam::Col; 3];
        let spans = series_spans(&data, &fams, &[false; 3], MAX_CATS);
        assert_eq!(spans.iter().map(Vec::len).collect::<Vec<_>>(), [0, MAX_CATS, 0]);
    }
}
