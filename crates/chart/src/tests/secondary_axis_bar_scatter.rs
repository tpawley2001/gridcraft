//! Horizontal bar and scatter charts draw a secondary value axis for the series plotted on it
//! (bars: along the top of the plot; scatter: on the right), so a small-valued group is not drawn
//! against the other group's scale (storytold/gridcraft#4704).

use super::*;

const NORTH: Rgba = [20, 96, 130, 255];
const EAST: Rgba = [200, 80, 40, 255];

fn plain(kind: ChartKind) -> Chart {
    let mut c = chart(kind);
    c.data_labels = false;
    c.legend = LegendPos::None;
    c
}

/// North (primary, single dollars) and East (secondary, tens of thousands).
fn two_scales(kind: ChartKind, east_secondary: bool, north_secondary: bool) -> ChartData {
    let mut north = series("North", &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], NORTH, kind);
    north.secondary = north_secondary;
    let mut east = series("East", &[38000.0, 30000.0, 45000.0, 61870.0, 52000.0, 41000.0], EAST, kind);
    east.secondary = east_secondary;
    ChartData {
        category_levels: vec![],
        palette: vec![],
        categories: ["Q1", "Q2", "Q3", "Q4", "Q5", "Q6"].iter().map(ToString::to_string).collect(),
        series: vec![north, east],
        vary_colors: Chart::default_vary_colors(kind),
        ..Default::default()
    }
}

fn rects_of(prims: &[Prim], color: Rgba) -> Vec<(f32, f32, f32, f32)> {
    prims
        .iter()
        .filter_map(|p| match p {
            Prim::Rect { x, y, w, h, fill: Some(f), .. } if *f == color && *h > 0.5 => Some((*x, *y, *w, *h)),
            _ => None,
        })
        .collect()
}

fn line_pts(prims: &[Prim], color: Rgba) -> Vec<[f32; 2]> {
    prims
        .iter()
        .find_map(|p| match p {
            Prim::Line { pts, color: c, .. } if *c == color && pts.len() >= 6 => Some(pts.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no line: {prims:?}"))
}

/// Value-axis labels with a thousands separator ("$10,000"): only East's scale produces them.
fn thousands_labels(prims: &[Prim]) -> Vec<(f32, f32)> {
    prims
        .iter()
        .filter_map(|p| match p {
            Prim::Text { text, x, y, .. }
                if text.starts_with('$') && text.contains(',') && text[1..].chars().all(|c| c.is_ascii_digit() || c == ',') =>
            {
                Some((*x, *y))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn bar_secondary_series_gets_its_own_scale() {
    let c = plain(ChartKind::BarClustered);
    let prims = render(&c, &two_scales(c.kind, true, false), 640.0, 400.0, &ApproxMeasure);
    assert_sane(&prims, 640.0, 400.0);
    let (north, east) = (rects_of(&prims, NORTH), rects_of(&prims, EAST));
    assert_eq!((north.len(), east.len()), (6, 6), "{prims:?}");
    let longest = |v: &[(f32, f32, f32, f32)]| v.iter().map(|b| b.2).fold(0.0f32, f32::max);
    // On its own axis North's 6 reaches most of the plot width; on East's axis it would be a sliver.
    assert!(longest(&north) >= 0.5 * longest(&east), "north {north:?} east {east:?}");
}

#[test]
fn bar_secondary_axis_labels_sit_above_the_plot() {
    let c = plain(ChartKind::BarClustered);
    let prims = render(&c, &two_scales(c.kind, true, false), 640.0, 400.0, &ApproxMeasure);
    assert_sane(&prims, 640.0, 400.0);
    let labels = thousands_labels(&prims);
    assert!(labels.len() >= 3, "secondary axis labels missing: {prims:?}");
    let bars_top = rects_of(&prims, NORTH).iter().chain(&rects_of(&prims, EAST)).map(|b| b.1).fold(f32::MAX, f32::min);
    assert!(labels.iter().all(|(_, y)| *y < bars_top), "labels {labels:?} bars top {bars_top}");
}

#[test]
fn bar_all_secondary_keeps_one_axis() {
    let c = plain(ChartKind::BarClustered);
    let prims = render(&c, &two_scales(c.kind, true, true), 640.0, 400.0, &ApproxMeasure);
    assert_sane(&prims, 640.0, 400.0);
    let labels = thousands_labels(&prims);
    assert!(!labels.is_empty(), "{prims:?}");
    let bars_top = rects_of(&prims, NORTH).iter().chain(&rects_of(&prims, EAST)).map(|b| b.1).fold(f32::MAX, f32::min);
    // One shared value axis, at the bottom as usual.
    assert!(labels.iter().all(|(_, y)| *y > bars_top), "labels {labels:?} bars top {bars_top}");
}

#[test]
fn scatter_secondary_series_gets_its_own_scale() {
    let c = plain(ChartKind::ScatterLines);
    let prims = render(&c, &two_scales(c.kind, true, false), 640.0, 400.0, &ApproxMeasure);
    assert_sane(&prims, 640.0, 400.0);
    let north = line_pts(&prims, NORTH);
    let (lo, hi) = north.iter().fold((f32::MAX, f32::MIN), |(lo, hi), q| (lo.min(q[1]), hi.max(q[1])));
    assert!(hi - lo > 0.25 * 400.0, "north spans {lo}..{hi}");
}

#[test]
fn scatter_secondary_axis_labels_on_the_right() {
    let c = plain(ChartKind::ScatterLines);
    let prims = render(&c, &two_scales(c.kind, true, false), 640.0, 400.0, &ApproxMeasure);
    assert_sane(&prims, 640.0, 400.0);
    let labels = thousands_labels(&prims);
    assert!(labels.len() >= 3, "secondary axis labels missing: {prims:?}");
    let right = line_pts(&prims, NORTH).iter().chain(&line_pts(&prims, EAST)).map(|q| q[0]).fold(f32::MIN, f32::max);
    assert!(labels.iter().all(|(x, _)| *x > right), "labels {labels:?} rightmost point {right}");
}
