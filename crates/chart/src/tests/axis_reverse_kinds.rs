//! Reversed axes on more chart kinds: bar value axis, lines, combo, fixed bounds, data labels and
//! data tables (storytold/gridcraft#1895).

use super::*;
use gridcraft_model::{AxisScale, ChartDataTable};

const NORTH: Rgba = [20, 96, 130, 255];
const EAST: Rgba = [200, 80, 40, 255];

fn rects_of(prims: &[Prim], color: Rgba) -> Vec<(f32, f32, f32, f32)> {
    prims
        .iter()
        .filter_map(|p| match p {
            Prim::Rect { x, y, w, h, fill: Some(f), .. } if *f == color && *w > 0.5 && *h > 0.5 => Some((*x, *y, *w, *h)),
            _ => None,
        })
        .collect()
}

fn line_xs(prims: &[Prim], color: Rgba) -> Vec<f32> {
    prims
        .iter()
        .find_map(|p| match p {
            Prim::Line { pts, color: c, .. } if *c == color && pts.len() >= 6 => Some(pts.iter().map(|q| q[0]).collect()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no line: {prims:?}"))
}

fn text_pos(prims: &[Prim], text: &str) -> Option<(f32, f32)> {
    prims.iter().find_map(|p| match p {
        Prim::Text { text: t, x, y, .. } if t == text => Some((*x, *y)),
        _ => None,
    })
}

fn plain(kind: ChartKind) -> Chart {
    let mut c = chart(kind);
    c.data_labels = false;
    c.legend = LegendPos::None;
    c
}

#[test]
fn reversed_bar_values_grow_leftward() {
    let mut c = plain(ChartKind::BarClustered);
    let d = sample(c.kind);
    let normal = rects_of(&render(&c, &d, 640.0, 400.0, &ApproxMeasure), NORTH);
    c.scale.y.reverse = true;
    let rev_prims = render(&c, &d, 640.0, 400.0, &ApproxMeasure);
    assert_sane(&rev_prims, 640.0, 400.0);
    let rev = rects_of(&rev_prims, NORTH);
    assert_eq!((normal.len(), rev.len()), (6, 6));
    // North's longest positive bar (Q4) starts furthest left when reversed, and ends furthest right normally.
    let longest = |v: &[(f32, f32, f32, f32)]| v.iter().copied().max_by(|a, b| a.2.total_cmp(&b.2)).unwrap();
    let (ln, lr) = (longest(&normal), longest(&rev));
    assert!(normal.iter().all(|b| b.0 + b.2 <= ln.0 + ln.2 + 0.01), "{normal:?}");
    assert!(rev.iter().all(|b| b.0 >= lr.0 - 0.01), "{rev:?}");
}

#[test]
fn reversed_categories_run_a_line_right_to_left() {
    let mut c = plain(ChartKind::Line);
    let d = sample(c.kind);
    let n = line_xs(&render(&c, &d, 640.0, 400.0, &ApproxMeasure), NORTH);
    c.scale.cat_reverse = true;
    let rev = render(&c, &d, 640.0, 400.0, &ApproxMeasure);
    assert_sane(&rev, 640.0, 400.0);
    let r = line_xs(&rev, NORTH);
    assert!(n.windows(2).all(|w| w[0] < w[1]), "{n:?}");
    assert!(r.windows(2).all(|w| w[0] > w[1]), "{r:?}");
}

#[test]
fn combo_columns_and_lines_mirror_together() {
    let mut c = plain(ChartKind::Combo);
    let d = sample(c.kind);
    let normal = render(&c, &d, 640.0, 400.0, &ApproxMeasure);
    c.scale.cat_reverse = true;
    let rev = render(&c, &d, 640.0, 400.0, &ApproxMeasure);
    assert_sane(&rev, 640.0, 400.0);
    // The first column and the first line point stay together, at the other end of the plot.
    let first_col = |p: &[Prim]| {
        let r = rects_of(p, NORTH);
        r.iter().map(|b| b.0 + b.2 / 2.0).fold(f32::NAN, |a, x| if a.is_nan() { x } else { a })
    };
    let first_pt = |p: &[Prim]| line_xs(p, EAST).first().copied().unwrap();
    let (cn, cr) = (first_col(&normal), first_col(&rev));
    let (pn, pr) = (first_pt(&normal), first_pt(&rev));
    assert!(cr > cn && pr > pn, "{cn} {cr} {pn} {pr}");
    assert!((cn - pn).abs() < 40.0 && (cr - pr).abs() < 40.0, "{cn} {pn} {cr} {pr}");
}

#[test]
fn fixed_bounds_combine_with_reversed_values() {
    let mut c = plain(ChartKind::ColumnClustered);
    c.scale.y = AxisScale { min: Some(0.0), max: Some(40000.0), major_unit: Some(10000.0), reverse: true, ..AxisScale::default() };
    let prims = render(&c, &sample(c.kind), 640.0, 400.0, &ApproxMeasure);
    assert_sane(&prims, 640.0, 400.0);
    let label = |v: &str| texts(&prims).into_iter().find(|t| t.starts_with('$') && t.contains(v)).map(|t| text_pos(&prims, t).unwrap()).expect(v);
    let (zero, top) = (label("$0"), label("40,000"));
    assert!(zero.1 < top.1, "the minimum is at the top of a reversed value axis: {zero:?} {top:?}");
}

#[test]
fn reversed_values_put_data_labels_past_the_column_end() {
    let mut c = plain(ChartKind::ColumnClustered);
    c.data_labels = true;
    c.scale.y.reverse = true;
    let d = sample(c.kind);
    let prims = render(&c, &d, 640.0, 400.0, &ApproxMeasure);
    assert_sane(&prims, 640.0, 400.0);
    let q4 = rects_of(&prims, NORTH).into_iter().max_by(|a, b| a.3.total_cmp(&b.3)).unwrap();
    let (_, y) = text_pos(&prims, "$31,000").or_else(|| text_pos(&prims, "31000")).expect("Q4's label");
    assert!(y > q4.1 + q4.3, "label below the hanging column's end: {y} {q4:?}");
}

#[test]
fn data_table_columns_follow_reversed_categories() {
    let mut c = plain(ChartKind::ColumnClustered);
    c.data_table = Some(ChartDataTable::default());
    let d = sample(c.kind);
    c.scale.cat_reverse = true;
    let prims = render(&c, &d, 900.0, 500.0, &ApproxMeasure);
    assert_sane(&prims, 900.0, 500.0);
    // Q1's table header sits under Q1's (rightmost) column.
    let q1 = rects_of(&prims, NORTH).into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
    let (x, _) = text_pos(&prims, "Q1").unwrap();
    assert!(x > q1.0 - 40.0 && x < q1.0 + 80.0, "{x} {q1:?}");
}
