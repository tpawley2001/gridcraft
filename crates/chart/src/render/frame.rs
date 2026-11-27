use gridcraft_core::number_to_text;
use gridcraft_model::{AxisCrosses, DisplayUnit, DisplayUnits};

use super::{AXIS, AXIS_TITLE_SIZE, Chart, ChartData, Ctx, DARK_TEXT, Fmt, GRID, HAlign, LABEL_SIZE, PI, Prim, Rgba, Scale, TEXT, VAlign, WHITE};

#[derive(Clone, Copy, Debug)]
pub(super) struct Bx {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) w: f32,
    pub(super) h: f32,
}

impl Bx {
    pub(super) fn right(&self) -> f32 {
        self.x + self.w
    }
    pub(super) fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub(super) fn ok(&self) -> bool {
        self.w.is_finite() && self.h.is_finite() && self.w > 4.0 && self.h > 4.0
    }
    pub(super) fn cx(&self) -> f32 {
        self.x + self.w / 2.0
    }
    pub(super) fn cy(&self) -> f32 {
        self.y + self.h / 2.0
    }
}

/// Text colour readable on `fill`.
pub(super) fn on(fill: Rgba) -> Rgba {
    let l = 0.299 * fill[0] as f32 + 0.587 * fill[1] as f32 + 0.114 * fill[2] as f32;
    if l < 150.0 { WHITE } else { DARK_TEXT }
}

pub(super) fn chart_title(chart: &Chart, data: &ChartData) -> Option<String> {
    match &chart.title {
        Some(t) => Some(t.trim().to_string()).filter(|t| !t.is_empty()),
        None if data.series.len() == 1 => data.series.first().map(|s| s.name.clone()).filter(|t| !t.is_empty()),
        None => None,
    }
}

pub(super) fn axis_titles(ctx: &mut Ctx, chart: &Chart, mut area: Bx) -> Bx {
    let lh = AXIS_TITLE_SIZE * 1.4 + 2.0;
    if let Some(t) = chart.x_title.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        let t = ctx.fit(t, AXIS_TITLE_SIZE, area.w);
        ctx.text(area.cx(), area.bottom(), &t, AXIS_TITLE_SIZE, TEXT, (HAlign::Center, VAlign::Bottom));
        area.h -= lh;
    }
    if let Some(t) = chart.y_title.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        let t = ctx.fit(t, AXIS_TITLE_SIZE, area.h);
        if !t.is_empty() {
            ctx.out.push(Prim::Text {
                x: area.x,
                y: area.cy(),
                text: t,
                size: AXIS_TITLE_SIZE,
                color: TEXT,
                bold: false,
                align: HAlign::Center,
                valign: VAlign::Top,
                rotation: -PI / 2.0,
            });
        }
        area.x += lh;
        area.w -= lh;
    }
    area
}

// ---------------------------------------------------------------- axes frame

pub(super) enum CatAxis<'a> {
    /// Category labels and, for a multi-level axis, the outer levels (nearest the labels first;
    /// one entry per category, non-empty where a group starts), and the interval between labels
    /// (`c:tickLblSkip`; `None` picks a step from the label widths).
    Labels(&'a [String], &'a [Vec<String>], Option<u32>),
    /// A data table supplies the labels below a vertical chart. Its stub must clear the plot.
    Table(&'a [String], f32),
    Numeric(Scale, &'a Fmt),
}

/// Groups of an outer category level: `(first, end)` index pairs, a group starting at every
/// non-empty entry (and at the first category).
pub(super) fn level_groups(level: &[String], n: usize) -> Vec<(usize, usize)> {
    let mut starts: Vec<usize> = (0..n).filter(|&j| j == 0 || level.get(j).is_some_and(|t| !t.is_empty())).collect();
    starts.push(n);
    starts.windows(2).filter_map(|w| Some((*w.first()?, *w.get(1)?))).collect()
}

pub(super) struct ValAxis<'a> {
    pub(super) scale: Scale,
    pub(super) fmt: &'a Fmt,
    /// Display units: labels show values divided by the unit.
    pub(super) units: Option<DisplayUnits>,
    /// Where the category (or X) axis crosses this axis, in this axis's values.
    pub(super) cross: AxisCrosses,
    /// Where this axis crosses the category axis (a category number) or the X axis (an X value).
    pub(super) at: AxisCrosses,
    /// Values in reverse order: the maximum at the start of the axis (`orientation maxMin`).
    pub(super) reverse: bool,
    /// The perpendicular category (or X) axis runs in reverse order.
    pub(super) cat_reverse: bool,
}

impl<'a> ValAxis<'a> {
    pub(super) fn new(scale: Scale, fmt: &'a Fmt) -> Self {
        ValAxis { scale, fmt, units: None, cross: AxisCrosses::AutoZero, at: AxisCrosses::AutoZero, reverse: false, cat_reverse: false }
    }
    /// Position of `v` from the start of the axis (0) to its end (1): [`Scale::frac`], mirrored
    /// when the values run in reverse order.
    pub(super) fn frac(&self, v: f64) -> f32 {
        mirror(self.scale.frac(v), self.reverse)
    }
    /// The category axis crosses this one at its far end: at the maximum, or at the minimum
    /// (or zero) of reversed values, so its labels go on the far side of the plot.
    fn cat_far(&self) -> bool {
        (self.cross == AxisCrosses::Max) != self.reverse
    }
    /// This axis sits at the far end of the category (or X) axis: crossing at the last category
    /// (maximum), or at the first one (minimum) of a reversed category axis.
    fn val_far(&self) -> bool {
        (self.at == AxisCrosses::Max) != self.cat_reverse
    }
    fn factor(&self) -> f64 {
        self.units.map_or(1.0, |u| u.unit.factor())
    }
    pub(super) fn labels(&self) -> Vec<(f64, String)> {
        let f = self.factor();
        self.scale.ticks().into_iter().map(|v| (v, self.fmt.format(v / f, Some(self.scale.step / f)))).collect()
    }
    /// The display units label, when shown.
    fn unit_label(&self) -> Option<String> {
        self.units.filter(|u| u.show_label).map(|u| display_unit_label(u.unit))
    }
}

/// A fraction along an axis, from the other end when `reverse` is set.
pub(super) fn mirror(f: f32, reverse: bool) -> f32 {
    if reverse { 1.0 - f } else { f }
}

/// The value at which the perpendicular axis crosses an axis with scale `s`; `None` is automatic
/// (zero, or the minimum when zero is outside the axis).
pub(super) fn cross_value(c: AxisCrosses, s: &Scale) -> Option<f64> {
    let (lo, hi) = (s.min.min(s.max), s.max.max(s.min));
    match c {
        AxisCrosses::AutoZero => None,
        AxisCrosses::Min => Some(s.min),
        AxisCrosses::Max => Some(s.max),
        AxisCrosses::At(v) if v.is_finite() => Some(v.clamp(lo, hi)),
        AxisCrosses::At(_) => None,
    }
}

/// Offset in category slots (0 = the first category's leading edge) where a value axis crossing
/// the category axis at `c` sits, for `n` categories (`crossBetween between`); `None` is automatic.
pub(super) fn cross_slot(c: AxisCrosses, n: usize) -> Option<f32> {
    match c {
        AxisCrosses::AutoZero | AxisCrosses::Min => None,
        AxisCrosses::Max => Some(n as f32),
        AxisCrosses::At(k) if k.is_finite() => Some((k - 1.0).clamp(0.0, n as f64) as f32),
        AxisCrosses::At(_) => None,
    }
}

/// Fraction along the category (or X) axis where the value axis sits; `None` is automatic.
fn at_frac(cat: &CatAxis, at: AxisCrosses) -> Option<f32> {
    match cat {
        CatAxis::Numeric(s, _) => cross_value(at, s).map(|v| s.frac(v)),
        CatAxis::Labels(l, _, _) | CatAxis::Table(l, _) => {
            let n = l.len().max(1);
            cross_slot(at, n).map(|k| k / n as f32)
        }
    }
}

/// The text of a display units label.
fn display_unit_label(u: DisplayUnit) -> String {
    match u {
        DisplayUnit::Hundreds => "Hundreds".into(),
        DisplayUnit::Thousands => "Thousands".into(),
        DisplayUnit::Millions => "Millions".into(),
        DisplayUnit::Billions => "Billions".into(),
        DisplayUnit::Trillions => "Trillions".into(),
        u => format!("x {}", number_to_text(u.factor())),
    }
}

/// The step between drawn category labels for a set interval `skip` (`c:tickLblSkip`) on `n`
/// categories: every `skip`-th label from the first, at least 1 and at most `n` (only the first).
fn label_step(skip: u32, n: usize) -> usize {
    usize::try_from(skip).unwrap_or(usize::MAX).clamp(1, n.max(1))
}

/// Most lines a wrapped category label takes under the axis, and most categories wrapped (more
/// are rarely readable and are thinned out instead).
const MAX_LABEL_LINES: usize = 3;
const MAX_WRAPPED_CATEGORIES: usize = 200;

/// Each label as the lines it wraps to at spaces within `maxw`; `None` when every label fits on
/// one line already, or when one can't wrap into `max_lines` (a word wider than the slot).
pub(super) fn wrap_labels(ctx: &Ctx, labels: &[String], size: f32, maxw: f32, max_lines: usize) -> Option<Vec<Vec<String>>> {
    if labels.is_empty() || labels.len() > MAX_WRAPPED_CATEGORIES || maxw <= 0.0 || labels.iter().all(|t| ctx.tw(t, size) <= maxw) {
        return None;
    }
    labels
        .iter()
        .map(|t| {
            let mut lines: Vec<String> = Vec::new();
            for word in t.split_whitespace() {
                if ctx.tw(word, size) > maxw {
                    return None;
                }
                match lines.last_mut() {
                    Some(line) if ctx.tw(&format!("{line} {word}"), size) <= maxw => {
                        line.push(' ');
                        line.push_str(word);
                    }
                    _ => lines.push(word.to_string()),
                }
            }
            (lines.len() <= max_lines).then_some(lines)
        })
        .collect()
}

/// How category names are drawn under a vertical plot.
#[derive(Clone, Copy)]
enum CatText<'a> {
    /// On one line each, every `k`th one when they don't all fit.
    OneLine,
    /// Wrapped onto these lines.
    Wrapped(&'a [Vec<String>]),
    /// Left out: the chart is too short for them.
    Hidden,
}

/// The most lines any wrapped label takes (1 when not wrapped).
pub(super) fn wrapped_rows(wrapped: Option<&[Vec<String>]>) -> usize {
    wrapped.and_then(|w| w.iter().map(Vec::len).max()).unwrap_or(1).max(1)
}

/// Draws gridlines, axis labels and the category axis line; returns the plot rectangle.
pub(super) fn frame(ctx: &mut Ctx, area: Bx, cat: CatAxis, y: &ValAxis, y2: Option<&ValAxis>, horizontal: bool, grid: bool) -> Bx {
    if horizontal { frame_horizontal(ctx, area, cat, y, y2, grid) } else { frame_vertical(ctx, area, cat, y, y2, grid) }
}

fn max_label_w(ctx: &Ctx, l: &[(f64, String)]) -> f32 {
    l.iter().map(|(_, t)| ctx.tw(t, LABEL_SIZE)).fold(0.0f32, f32::max)
}

fn stub_w(cat: &CatAxis) -> f32 {
    match cat {
        CatAxis::Table(_, width) => *width,
        _ => 0.0,
    }
}

/// The value where the category axis line crosses `y`, and whether it was moved from automatic.
fn cat_axis_value(y: &ValAxis) -> (f64, bool) {
    match cross_value(y.cross, &y.scale) {
        Some(v) => (v, true),
        // Automatic: at 0, else where bars start (the minimum, or the maximum of all-negative values).
        None => (
            if y.scale.min <= 0.0 && y.scale.max >= 0.0 {
                0.0
            } else if y.scale.max < 0.0 {
                y.scale.max
            } else {
                y.scale.min
            },
            false,
        ),
    }
}

/// Columns, lines and the like: the value axis on the left (or where it crosses), categories below.
fn frame_vertical(ctx: &mut Ctx, area: Bx, cat: CatAxis, y: &ValAxis, y2: Option<&ValAxis>, grid: bool) -> Bx {
    let ls = LABEL_SIZE;
    let lh = ls * 1.4;
    let ylabels = y.labels();
    let unit_w = if y.unit_label().is_some() { lh } else { 0.0 };
    // An axis crossing its perpendicular one at the far end has its labels on the far side.
    let cat_far = y.cat_far();
    let val_far = y.val_far();
    let mut left = (max_label_w(ctx, &ylabels) + 6.0 + unit_w).min(area.w * 0.4);
    let y2labels = y2.map(ValAxis::labels);
    let mut right = match (&y2labels, &cat) {
        (Some(l), _) => (max_label_w(ctx, l) + 6.0).min(area.w * 0.3),
        (None, CatAxis::Numeric(s, f)) => (ctx.tw(&f.format(s.max, Some(s.step)), ls) / 2.0).min(area.w * 0.2),
        _ => 4.0,
    };
    if val_far && y2.is_none() {
        std::mem::swap(&mut left, &mut right);
    }
    // A data table's stub stands left of the plot.
    left = left.max(stub_w(&cat));
    let levels = match &cat {
        CatAxis::Labels(_, o, _) => o.len() as f32,
        CatAxis::Numeric(..) | CatAxis::Table(..) => 0.0,
    };
    // Category labels too wide for their slot wrap at spaces, as in Excel, when every one fits
    // in a few lines; otherwise some are left out.
    let width = area.w - left - right;
    let mut wrapped = match &cat {
        CatAxis::Labels(l, _, None) => wrap_labels(ctx, l, ls, width / l.len().max(1) as f32 - 2.0, MAX_LABEL_LINES),
        _ => None,
    };
    // The plot above (below, at the far end) `rows` rows of category text.
    let place = |rows: f32| {
        let below = lh * rows + 4.0;
        let top = if cat_far { below } else { lh * 0.5 };
        Bx { x: area.x + left, y: area.y + top, w: width, h: area.h - lh * (0.5 + rows) - 4.0 }
    };
    let mut plot = place(wrapped_rows(wrapped.as_deref()) as f32 + levels);
    // A chart too short for the wrapped rows keeps one row and thins its labels instead.
    if wrapped.is_some() && !plot.ok() {
        wrapped = None;
        plot = place(1.0 + levels);
    }
    let mut text = match wrapped.as_deref() {
        Some(w) => CatText::Wrapped(w),
        None => CatText::OneLine,
    };
    // One too short even for a row of category names keeps its plot and leaves the names out.
    if !plot.ok() && matches!(cat, CatAxis::Labels(..)) && place(0.0).ok() {
        plot = place(0.0);
        text = CatText::Hidden;
    }
    if !plot.ok() {
        return plot;
    }
    let vx = at_frac(&cat, y.at).map(|f| plot.x + mirror(f, y.cat_reverse) * plot.w);
    vertical_value_labels(ctx, plot, y, &ylabels, vx, grid, val_far);
    if let (Some(a), Some(l)) = (y2, &y2labels) {
        for (v, t) in l {
            let yy = plot.bottom() - a.frac(*v) * plot.h;
            ctx.text(plot.right() + 4.0, yy, t, ls, TEXT, (HAlign::Left, VAlign::Middle));
        }
    }
    let (cv, moved) = cat_axis_value(y);
    let y0 = plot.bottom() - y.frac(cv) * plot.h;
    ctx.hline(plot.x, plot.right(), y0, AXIS, 0.75);
    // Category labels stay beside the category axis line when it is moved (below it, above it
    // at the far end); an automatic axis keeps them under the plot (over it at the far end).
    let base = match (moved, cat_far) {
        (true, _) => y0,
        (false, true) => plot.y,
        (false, false) => plot.bottom(),
    };
    vertical_cat_labels(ctx, cat, plot, (base, cat_far), vx, y.cat_reverse, text);
    plot
}

/// Gridlines and value labels beside the value axis line `vx` (left of it, right when it is at the
/// far end; the plot's left or right edge when automatic), and the display units label beyond them.
fn vertical_value_labels(ctx: &mut Ctx, plot: Bx, y: &ValAxis, ylabels: &[(f64, String)], vx: Option<f32>, grid: bool, far: bool) {
    let ls = LABEL_SIZE;
    let x = vx.unwrap_or(if far { plot.right() } else { plot.x });
    let (lx, lalign) = if far { (x + 4.0, HAlign::Left) } else { (x - 4.0, HAlign::Right) };
    for (v, t) in ylabels {
        let yy = plot.bottom() - y.frac(*v) * plot.h;
        if grid {
            ctx.hline(plot.x, plot.right(), yy, GRID, 0.75);
        }
        ctx.text(lx, yy, t, ls, TEXT, (lalign, VAlign::Middle));
    }
    if let Some(t) = y.unit_label() {
        let vw = max_label_w(ctx, ylabels);
        let t = ctx.fit(&t, ls, plot.h);
        let x = if lalign == HAlign::Left { lx + vw + 2.0 } else { lx - vw - 2.0 - ls * 1.4 };
        let yy = plot.y + ctx.tw(&t, ls) / 2.0;
        ctx.out.push(Prim::Text {
            x,
            y: yy,
            text: t,
            size: ls,
            color: TEXT,
            bold: false,
            align: HAlign::Center,
            valign: VAlign::Top,
            rotation: -PI / 2.0,
        });
    }
}

/// Category names beside the category axis line at `base` (`dir` -1 above it, at the far end):
/// on their wrapped lines, centred on the category; else on one line each, every `k`th one when
/// they don't all fit.
fn draw_category_labels(ctx: &mut Ctx, (l, skip): (&[String], Option<u32>), plot: Bx, (base, dir): (f32, f32), reverse: bool, text: CatText) {
    let ls = LABEL_SIZE;
    let lh = ls * 1.4;
    let n = l.len().max(1);
    let cw = plot.w / n as f32;
    let valign = if dir < 0.0 { VAlign::Bottom } else { VAlign::Top };
    let at = |d: f32| if reverse { plot.right() - d } else { plot.x + d };
    match text {
        CatText::Hidden => {}
        CatText::Wrapped(wrapped) => {
            for (j, lines) in wrapped.iter().enumerate() {
                let count = lines.len();
                for (r, line) in lines.iter().enumerate() {
                    // Above the axis the last line sits next to it.
                    let row = if dir < 0.0 { count - 1 - r } else { r };
                    let y = base + dir * (3.0 + lh * row as f32);
                    ctx.text(at((j as f32 + 0.5) * cw), y, line, ls, TEXT, (HAlign::Center, valign));
                }
            }
        }
        CatText::OneLine => {
            let k = match skip {
                Some(s) => label_step(s, n),
                None => {
                    let lw = l.iter().take(2000).map(|t| ctx.tw(t, ls)).fold(0.0f32, f32::max);
                    (((lw + 6.0) / cw.max(1e-3)).ceil() as usize).clamp(1, n)
                }
            };
            for (j, t) in l.iter().enumerate().step_by(k) {
                let t = ctx.fit(t, ls, cw * k as f32 - 2.0);
                ctx.text(at((j as f32 + 0.5) * cw), base + dir * 3.0, &t, ls, TEXT, (HAlign::Center, valign));
            }
        }
    }
}

/// Category labels (and outer levels) beside the category axis line at `base`: below it, above it
/// when the axis is at the far end; right to left when `reverse`. A numeric (scatter) X axis also
/// draws the Y axis line.
fn vertical_cat_labels(ctx: &mut Ctx, cat: CatAxis, plot: Bx, (base, far): (f32, bool), vx: Option<f32>, reverse: bool, text: CatText) {
    let ls = LABEL_SIZE;
    let lh = ls * 1.4;
    let (dir, cvalign) = if far { (-1.0, VAlign::Bottom) } else { (1.0, VAlign::Top) };
    // `d` pixels from the start of the category axis.
    let at = |d: f32| if reverse { plot.right() - d } else { plot.x + d };
    match cat {
        CatAxis::Table(..) => {}
        CatAxis::Labels(_, _, _) if matches!(text, CatText::Hidden) => {}
        CatAxis::Labels(l, outer, skip) => {
            let n = l.len().max(1);
            let cw = plot.w / n as f32;
            let rows = match text {
                CatText::Wrapped(w) => wrapped_rows(Some(w)),
                CatText::OneLine | CatText::Hidden => 1,
            };
            draw_category_labels(ctx, (l, skip), plot, (base, dir), reverse, text);
            // Outer levels, one row each beyond the labels: a group's name centred under its
            // categories, and a separator at each group boundary down through the rows.
            for (i, level) in outer.iter().enumerate() {
                let row = base + dir * (3.0 + lh * (i as f32 + rows as f32));
                let end = row + dir * (lh - 2.0);
                for (first, last) in level_groups(level, n) {
                    let (x0, x1) = (at(first as f32 * cw), at(last as f32 * cw));
                    if let Some(t) = level.get(first).filter(|t| !t.is_empty()) {
                        let t = ctx.fit(t, ls, (x1 - x0).abs() - 2.0);
                        ctx.text((x0 + x1) / 2.0, row, &t, ls, TEXT, (HAlign::Center, cvalign));
                    }
                    if first > 0 {
                        ctx.vline(x0, base, end, AXIS, 0.75);
                    }
                }
                ctx.vline(at(plot.w), base, end, AXIS, 0.75);
            }
        }
        CatAxis::Numeric(s, f) => {
            let ticks = s.ticks();
            let labels: Vec<String> = ticks.iter().map(|v| f.format(*v, Some(s.step))).collect();
            let lw = labels.iter().map(|t| ctx.tw(t, ls)).fold(0.0f32, f32::max);
            let slot = plot.w / ticks.len().max(1) as f32;
            let k = (((lw + 6.0) / slot.max(1e-3)).ceil() as usize).max(1);
            for (v, t) in ticks.iter().zip(&labels).step_by(k) {
                let xx = plot.x + mirror(s.frac(*v), reverse) * plot.w;
                ctx.text(xx, base + dir * 3.0, t, ls, TEXT, (HAlign::Center, cvalign));
            }
            if let Some(x) = vx {
                ctx.vline(x, plot.y, plot.bottom(), AXIS, 0.75);
            } else if s.min <= 0.0 && s.max >= 0.0 {
                let xx = plot.x + mirror(s.frac(0.0), reverse) * plot.w;
                ctx.vline(xx, plot.y, plot.bottom(), AXIS, 0.75);
            }
        }
    }
}

/// Bar charts: categories up the left (or where the category axis crosses), values along the bottom,
/// a secondary value axis `y2` along the top (the bottom when the primary one is at the top).
fn frame_horizontal(ctx: &mut Ctx, area: Bx, cat: CatAxis, y: &ValAxis, y2: Option<&ValAxis>, grid: bool) -> Bx {
    let ls = LABEL_SIZE;
    let lh = ls * 1.4;
    let ylabels = y.labels();
    let unit_w = if y.unit_label().is_some() { lh } else { 0.0 };
    let cat_far = y.cat_far();
    let val_far = y.val_far();
    let stub = stub_w(&cat);
    let (labels, outer, skip): (Vec<String>, &[Vec<String>], Option<u32>) = match cat {
        CatAxis::Labels(l, o, s) => (l.to_vec(), o, s),
        CatAxis::Table(l, _) => (l.to_vec(), &[], None),
        CatAxis::Numeric(..) => (vec![], &[], None),
    };
    let lw = (labels.iter().take(2000).map(|t| ctx.tw(t, ls)).fold(0.0f32, f32::max) + 6.0).min(area.w * 0.35);
    // Outer levels stand in columns beside the labels, each as wide as its longest name.
    let level_w: Vec<f32> =
        outer.iter().map(|l| (l.iter().take(2000).map(|t| ctx.tw(t, ls)).fold(0.0f32, f32::max) + 6.0).min(area.w * 0.15)).collect();
    let levels_w: f32 = level_w.iter().sum();
    let y2labels = y2.map(ValAxis::labels);
    let half_last = |l: &[(f64, String)]| l.last().map(|(_, t)| ctx.tw(t, ls) / 2.0).unwrap_or(0.0);
    let half = half_last(&ylabels).max(y2labels.as_deref().map_or(0.0, half_last));
    let mut right = half.min(area.w * 0.2) + 2.0;
    let mut left = (lw + levels_w).max(stub);
    if cat_far {
        std::mem::swap(&mut left, &mut right);
    }
    let vh = lh + 6.0 + unit_w;
    // The secondary axis's labels take a row on the side away from the primary ones.
    let vh2 = if y2.is_some() { lh + 4.0 } else { 0.0 };
    let top = if val_far { vh - 2.0 } else { 2.0 + vh2 };
    let plot = Bx { x: area.x + left, y: area.y + top, w: area.w - left - right, h: area.h - vh - vh2 };
    if !plot.ok() {
        return plot;
    }
    let n = labels.len().max(1);
    let ch = plot.h / n as f32;
    // `k` category slots from the start of the axis: up from the bottom, down from the top when reversed.
    let at = |k: f32| if y.cat_reverse { plot.y + k * ch } else { plot.bottom() - k * ch };
    horizontal_value_labels(ctx, plot, y, &ylabels, cross_slot(y.at, n).map(at), grid, val_far);
    if let (Some(a), Some(l)) = (y2, &y2labels) {
        let (ly, valign) = if val_far { (plot.bottom() + 3.0, VAlign::Top) } else { (plot.y - 3.0, VAlign::Bottom) };
        let slot = plot.w / l.len().max(1) as f32;
        let k = (((max_label_w(ctx, l) + 6.0) / slot.max(1e-3)).ceil() as usize).max(1);
        for (v, t) in l.iter().step_by(k) {
            ctx.text(plot.x + a.frac(*v) * plot.w, ly, t, ls, TEXT, (HAlign::Center, valign));
        }
    }
    let (cv, moved) = cat_axis_value(y);
    let x0 = plot.x + y.frac(cv) * plot.w;
    ctx.vline(x0, plot.y, plot.bottom(), AXIS, 0.75);
    // Category labels beside the moved category axis (left of it, right at the far end).
    let base = match (moved, cat_far) {
        (true, _) => x0,
        (false, true) => plot.right(),
        (false, false) => plot.x,
    };
    let (dir, calign) = if cat_far { (1.0, HAlign::Left) } else { (-1.0, HAlign::Right) };
    let k = match skip {
        Some(s) => label_step(s, n),
        None => ((lh / ch.max(1e-3)).ceil() as usize).clamp(1, n),
    };
    for (j, t) in labels.iter().enumerate().step_by(k) {
        let t = ctx.fit(t, ls, lw - 6.0);
        ctx.text(base + dir * 4.0, at(j as f32 + 0.5), &t, ls, TEXT, (calign, VAlign::Middle));
    }
    // Outer levels: a group's name centred beside its categories, separators at the
    // boundaries running to the axis.
    let mut x1 = base + dir * lw;
    for (level, w) in outer.iter().zip(&level_w) {
        let x0 = x1 + dir * w;
        for (first, last) in level_groups(level, n) {
            let (y0, y1) = (at(last as f32), at(first as f32));
            if let Some(t) = level.get(first).filter(|t| !t.is_empty()) {
                let t = ctx.fit(t, ls, w - 4.0);
                ctx.text((x0 + x1) / 2.0, (y0 + y1) / 2.0, &t, ls, TEXT, (HAlign::Center, VAlign::Middle));
            }
            if first > 0 {
                ctx.hline(x0.min(base), x0.max(base), y1, AXIS, 0.75);
            }
        }
        ctx.hline(x0.min(base), x0.max(base), at(n as f32), AXIS, 0.75);
        x1 = x0;
    }
    plot
}

/// Gridlines and value labels of a bar chart: under the plot, or beside the value axis line `vy`
/// (below it, above it at the far end), with the display units label beyond them on the right.
fn horizontal_value_labels(ctx: &mut Ctx, plot: Bx, y: &ValAxis, ylabels: &[(f64, String)], vy: Option<f32>, grid: bool, far: bool) {
    let ls = LABEL_SIZE;
    let yy = vy.unwrap_or(if far { plot.y } else { plot.bottom() });
    let (ly, lvalign) = if far { (yy - 3.0, VAlign::Bottom) } else { (yy + 3.0, VAlign::Top) };
    let slot = plot.w / ylabels.len().max(1) as f32;
    let k = (((max_label_w(ctx, ylabels) + 6.0) / slot.max(1e-3)).ceil() as usize).max(1);
    for (i, (v, t)) in ylabels.iter().enumerate() {
        let xx = plot.x + y.frac(*v) * plot.w;
        if grid {
            ctx.vline(xx, plot.y, plot.bottom(), GRID, 0.75);
        }
        if i % k == 0 {
            ctx.text(xx, ly, t, ls, TEXT, (HAlign::Center, lvalign));
        }
    }
    if let Some(t) = y.unit_label() {
        let t = ctx.fit(&t, ls, plot.w);
        let lh = ls * 1.4;
        let yy = if lvalign == VAlign::Top { ly + lh } else { ly - lh };
        ctx.text(plot.right(), yy, &t, ls, TEXT, (HAlign::Right, lvalign));
    }
}

pub(super) fn value_range(it: impl Iterator<Item = f64>) -> Option<(f64, f64)> {
    it.fold(None, |acc, v| match acc {
        None => Some((v, v)),
        Some((a, b)) => Some((a.min(v), b.max(v))),
    })
}
