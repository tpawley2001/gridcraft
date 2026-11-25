//! Up/down bars of a line chart: from the first line series to the last, behind the lines.

use super::*;

const UP: Rgba = [0, 200, 0, 255];
const DOWN: Rgba = [200, 0, 0, 255];

fn bars_data() -> ChartData {
    let look = |fill| BarLook { fill, stroke: None, shadow: None };
    ChartData {
        categories: vec!["a".into(), "b".into()],
        series: vec![series("First", &[10.0, 30.0], [1, 2, 3, 255], ChartKind::Line), series("Last", &[30.0, 10.0], [4, 5, 6, 255], ChartKind::Line)],
        up_down_bars: Some(UpDownBarsData { gap_width: 150, up: look(UP), down: look(DOWN) }),
        ..Default::default()
    }
}

/// The bars drawn in a fill: (x, y, w, h, index in the primitive list).
fn bars(prims: &[Prim], fill: Rgba) -> Vec<(f32, f32, f32, f32, usize)> {
    prims
        .iter()
        .enumerate()
        .filter_map(|(i, p)| match p {
            Prim::Rect { x, y, w, h, fill: Some(f), .. } if *f == fill => Some((*x, *y, *w, *h, i)),
            _ => None,
        })
        .collect()
}

#[test]
fn up_down_bars_span_the_first_and_last_lines_behind_them() {
    let c = chart(ChartKind::Line);
    let d = bars_data();
    let prims = render(&c, &d, 400.0, 300.0, &ApproxMeasure);
    // The first series' line (its legend swatch is a short line too): the widest one in its colour.
    let width = |p: &Prim| match p {
        Prim::Line { pts, color, .. } if *color == [1, 2, 3, 255] => pts.last().zip(pts.first()).map(|(l, f)| l[0] - f[0]),
        _ => None,
    };
    let first = (0..prims.len()).filter(|i| width(&prims[*i]).is_some()).max_by(|a, b| width(&prims[*a]).partial_cmp(&width(&prims[*b])).unwrap());
    let Some(Prim::Line { pts, .. }) = first.and_then(|i| prims.get(i)) else { panic!("no first line: {prims:?}") };
    let ([x0, y10], [x1, y30]) = (pts[0], pts[pts.len() - 1]);
    assert!(y30 < y10, "30 is above 10");
    let (up, down) = (bars(&prims, UP), bars(&prims, DOWN));
    assert_eq!((up.len(), down.len()), (1, 1), "first category rises, second falls: {prims:?}");
    for ((x, y, w, h, i), center) in [(up[0], x0), (down[0], x1)] {
        assert!((y - y30).abs() < 0.5 && (y + h - y10).abs() < 0.5, "bar spans 10..30: {y}..{}", y + h);
        assert!(x < center && x + w > center, "bar is centered on its category");
        assert!(i < first.unwrap_or(0), "bars lie behind the lines");
    }
    // A wider gap makes narrower bars.
    let mut wide = bars_data();
    if let Some(u) = wide.up_down_bars.as_mut() {
        u.gap_width = 400;
    }
    let narrow = bars(&render(&c, &wide, 400.0, 300.0, &ApproxMeasure), UP);
    assert!(narrow[0].2 < up[0].2, "gap width narrows the bars");
    // Without them there are none.
    let none = ChartData { up_down_bars: None, ..bars_data() };
    assert!(bars(&render(&c, &none, 400.0, 300.0, &ApproxMeasure), UP).is_empty());
}

#[test]
fn default_up_bars_are_lighter_than_down_bars() {
    let mut c = chart(ChartKind::Line);
    c.up_down_bars = Some(gridcraft_model::ChartUpDownBars::default());
    let wb = Workbook::new();
    let u = resolve(&wb, 0, &c).up_down_bars.unwrap();
    let light = |c: Rgba| u32::from(c[0]) + u32::from(c[1]) + u32::from(c[2]);
    assert!(light(u.up.fill) > light(u.down.fill));
    assert!(u.up.stroke.is_some() && u.down.stroke.is_some(), "default outline");
}
