//! Drop lines and high-low lines of line, area and stock charts: vertical lines in their own
//! colour, under the series lines.

use super::*;

const DROP: Rgba = [0, 120, 200, 255];
const HILO: Rgba = [200, 60, 0, 255];
const FIRST: Rgba = [1, 2, 3, 255];

fn look(color: Rgba) -> ChartLineLook {
    ChartLineLook { color, width: 1.0, dash: false }
}

fn lines_data(kind: ChartKind) -> ChartData {
    ChartData {
        categories: vec!["a".into(), "b".into(), "c".into()],
        series: vec![series("First", &[10.0, 30.0, 20.0], FIRST, kind), series("Last", &[30.0, 10.0, 25.0], [4, 5, 6, 255], kind)],
        drop_lines: Some(look(DROP)),
        hi_low_lines: Some(look(HILO)),
        ..Default::default()
    }
}

/// Vertical lines in `color`: (x, top y, bottom y, index in the primitive list).
fn verticals(prims: &[Prim], color: Rgba) -> Vec<(f32, f32, f32, usize)> {
    prims
        .iter()
        .enumerate()
        .filter_map(|(i, p)| match p {
            Prim::Line { pts, color: c, .. } if *c == color && pts.len() == 2 && (pts[0][0] - pts[1][0]).abs() < 0.01 => {
                Some((pts[0][0], pts[0][1].min(pts[1][1]), pts[0][1].max(pts[1][1]), i))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn line_chart_draws_drop_lines_to_the_axis_and_high_low_lines_between_series() {
    let c = chart(ChartKind::Line);
    let prims = render(&c, &lines_data(ChartKind::Line), 400.0, 300.0, &ApproxMeasure);
    let (drop, hilo) = (verticals(&prims, DROP), verticals(&prims, HILO));
    assert_eq!(drop.len(), 6, "one drop line per point: {prims:?}");
    assert_eq!(hilo.len(), 3, "one high-low line per category: {prims:?}");
    // Every drop line ends at the same place (the category axis), below every point.
    let bottom = drop[0].2;
    assert!(drop.iter().all(|d| (d.2 - bottom).abs() < 0.5 && d.1 < d.2));
    // A high-low line runs between the two values of its category, so it is shorter than the
    // drop line from the higher one.
    for h in &hilo {
        let from_top = drop.iter().find(|d| (d.0 - h.0).abs() < 0.5 && (d.1 - h.1).abs() < 0.5).expect("a drop line from the high value");
        assert!(h.2 < from_top.2, "high-low line stops at the low value");
    }
    // Under the series lines.
    let first_line = prims.iter().position(|p| matches!(p, Prim::Line { color, pts, .. } if *color == FIRST && pts.len() >= 3));
    let last_drawn = drop.iter().chain(&hilo).map(|d| d.3).max();
    assert!(last_drawn < first_line, "drop and high-low lines lie under the series lines");
    // Without them there are none.
    let none = ChartData { drop_lines: None, hi_low_lines: None, ..lines_data(ChartKind::Line) };
    let plain = render(&c, &none, 400.0, 300.0, &ApproxMeasure);
    assert!(verticals(&plain, DROP).is_empty() && verticals(&plain, HILO).is_empty());
}

#[test]
fn high_low_lines_skip_a_category_with_one_value() {
    let c = chart(ChartKind::Line);
    let mut d = lines_data(ChartKind::Line);
    d.series[1].values[1] = None;
    let hilo = verticals(&render(&c, &d, 400.0, 300.0, &ApproxMeasure), HILO);
    assert_eq!(hilo.len(), 2);
}

#[test]
fn area_chart_draws_drop_lines() {
    let c = chart(ChartKind::Area);
    let d = ChartData { hi_low_lines: None, ..lines_data(ChartKind::Area) };
    assert_eq!(verticals(&render(&c, &d, 400.0, 300.0, &ApproxMeasure), DROP).len(), 6);
}

#[test]
fn stock_chart_draws_its_high_low_lines_in_their_own_look() {
    let c = chart(ChartKind::Stock);
    let mut d = lines_data(ChartKind::Stock);
    d.series.push(series("Close", &[20.0, 20.0, 22.0], [7, 8, 9, 255], ChartKind::Stock));
    assert_eq!(verticals(&render(&c, &d, 400.0, 300.0, &ApproxMeasure), HILO).len(), 3);
    d.hi_low_lines = None;
    assert!(verticals(&render(&c, &d, 400.0, 300.0, &ApproxMeasure), HILO).is_empty(), "a stock chart without them draws none");
}
