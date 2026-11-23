//! "Categories in reverse order" and "Values in reverse order" (`c:orientation val="maxMin"`) draw
//! the chart mirrored, as Excel (port of storytold/gridcraft#1895).

use super::*;

const NORTH: Rgba = [20, 96, 130, 255];

/// North's column/bar rectangles, in drawing order: (x, y, w, h).
fn north_rects(prims: &[Prim]) -> Vec<(f32, f32, f32, f32)> {
    prims
        .iter()
        .filter_map(|p| match p {
            Prim::Rect { x, y, w, h, fill: Some(f), .. } if *f == NORTH && *w > 0.5 && *h > 0.5 => Some((*x, *y, *w, *h)),
            _ => None,
        })
        .collect()
}

fn column(cat_reverse: bool, val_reverse: bool) -> Vec<Prim> {
    let mut c = chart(ChartKind::ColumnClustered);
    c.data_labels = false;
    c.legend = LegendPos::None;
    c.scale.cat_reverse = cat_reverse;
    c.scale.y.reverse = val_reverse;
    let prims = render(&c, &sample(ChartKind::ColumnClustered), 640.0, 400.0, &ApproxMeasure);
    assert_sane(&prims, 640.0, 400.0);
    prims
}

fn label_x(prims: &[Prim], text: &str) -> f32 {
    prims
        .iter()
        .find_map(|p| match p {
            Prim::Text { text: t, x, .. } if t == text => Some(*x),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no label {text}: {:?}", texts(prims)))
}

fn label_y(prims: &[Prim], text: &str) -> f32 {
    prims
        .iter()
        .find_map(|p| match p {
            Prim::Text { text: t, y, .. } if t == text => Some(*y),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no label {text}: {:?}", texts(prims)))
}

/// Index (left to right) of North's tallest column: Q4 = 31,000 is the 4th of 6 categories.
fn tallest_slot(rects: &[(f32, f32, f32, f32)]) -> usize {
    let mut by_x = rects.to_vec();
    by_x.sort_by(|a, b| a.0.total_cmp(&b.0));
    by_x.iter().enumerate().max_by(|a, b| a.1.3.total_cmp(&b.1.3)).unwrap().0
}

#[test]
fn reversed_categories_draw_right_to_left() {
    let normal = column(false, false);
    let rev = column(true, false);
    let (n, r) = (north_rects(&normal), north_rects(&rev));
    assert_eq!((n.len(), r.len()), (6, 6), "{n:?} {r:?}");
    assert_eq!(tallest_slot(&n), 3);
    assert_eq!(tallest_slot(&r), 2, "Q4 mirrors to the 3rd slot from the left: {r:?}");
    assert!(label_x(&normal, "Q1") < label_x(&normal, "Q6"));
    assert!(label_x(&rev, "Q1") > label_x(&rev, "Q6"), "Q1 is the rightmost category label");
}

#[test]
fn reversed_categories_move_the_value_axis_to_the_right() {
    // With the default crossing (autoZero) the value axis sits at the first category, which is
    // now on the right: its labels move to the right of the plot.
    let normal = column(false, false);
    let rev = column(true, false);
    let first_cat_n = label_x(&normal, "Q1");
    let first_cat_r = label_x(&rev, "Q1");
    let axis_label =
        |p: &[Prim]| texts(p).into_iter().find(|t| t.starts_with('$') && t.contains("30")).map(|t| t.to_string()).expect("a $30,000 tick label");
    let t = axis_label(&normal);
    assert!(label_x(&normal, &t) < first_cat_n, "normal: value labels left of Q1");
    assert!(label_x(&rev, &t) > first_cat_r, "reversed: value labels right of Q1");
}

#[test]
fn reversed_values_hang_columns_from_the_top() {
    let normal = column(false, false);
    let rev = column(false, true);
    let n = north_rects(&normal);
    let r = north_rects(&rev);
    assert_eq!((n.len(), r.len()), (6, 6));
    // Normal: the tallest positive column has the smallest top; reversed it has the largest bottom.
    let top = |v: &[(f32, f32, f32, f32)]| v.iter().max_by(|a, b| a.3.total_cmp(&b.3)).copied().unwrap();
    let (tn, tr) = (top(&n), top(&r));
    assert!(n.iter().all(|b| b.1 >= tn.1 - 0.01), "normal: tallest column reaches highest");
    assert!(r.iter().all(|b| b.1 + b.3 <= tr.1 + tr.3 + 0.01), "reversed: tallest column reaches lowest: {r:?}");
    // Category labels move to the top (the axis crosses at 0, now near the top of the plot).
    let mid = n.iter().map(|b| b.1 + b.3 / 2.0).sum::<f32>() / 6.0;
    assert!(label_y(&normal, "Q1") > mid);
    assert!(label_y(&rev, "Q1") < label_y(&normal, "Q1") - 100.0, "reversed: category labels at the top");
}

#[test]
fn reversed_bar_chart_puts_the_first_category_on_top() {
    let mut c = chart(ChartKind::BarClustered);
    c.data_labels = false;
    c.legend = LegendPos::None;
    let d = sample(ChartKind::BarClustered);
    let normal = render(&c, &d, 640.0, 400.0, &ApproxMeasure);
    c.scale.cat_reverse = true;
    let rev = render(&c, &d, 640.0, 400.0, &ApproxMeasure);
    assert_sane(&rev, 640.0, 400.0);
    assert!(label_y(&normal, "Q1") > label_y(&normal, "Q6"), "bar charts list the first category at the bottom");
    assert!(label_y(&rev, "Q1") < label_y(&rev, "Q6"), "reversed: first category at the top");
}

#[test]
fn reversed_scatter_x_grows_leftward() {
    let mut c = chart(ChartKind::Scatter);
    c.data_labels = false;
    c.legend = LegendPos::None;
    let d = sample(ChartKind::Scatter);
    let pts = |p: &[Prim]| -> Vec<f32> {
        p.iter()
            .filter_map(|q| match q {
                Prim::Circle { cx, fill: Some(f), .. } if *f == NORTH => Some(*cx),
                _ => None,
            })
            .collect()
    };
    let n = pts(&render(&c, &d, 640.0, 400.0, &ApproxMeasure));
    c.scale.x.reverse = true;
    let rev = render(&c, &d, 640.0, 400.0, &ApproxMeasure);
    assert_sane(&rev, 640.0, 400.0);
    let r = pts(&rev);
    assert!(n.len() >= 6 && n.len() == r.len(), "{n:?} {r:?}");
    // North's x values rise with the point index (2.0, 3.5, ...): left to right normally, right to left reversed.
    assert!(n.windows(2).all(|w| w[0] < w[1]), "{n:?}");
    assert!(r.windows(2).all(|w| w[0] > w[1]), "{r:?}");
}
