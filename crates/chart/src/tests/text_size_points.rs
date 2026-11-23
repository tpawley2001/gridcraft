//! Excel's default chart text sizes are points (title 14, labels 9, axis titles 10). The renderer
//! draws in pixels at 100% zoom, so they come out as 96/72 pixels per point, as large as in Excel.

use super::*;

/// The size of the first text primitive reading `s`.
fn size_of(p: &[Prim], s: &str) -> f32 {
    p.iter()
        .find_map(|p| match p {
            Prim::Text { text, size, .. } if text == s => Some(*size),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no text {s:?}"))
}

#[test]
fn default_chart_text_is_drawn_at_excels_point_sizes() {
    let mut c = chart(ChartKind::ColumnClustered);
    c.data_labels = false;
    let d = sample(c.kind);
    // Large enough that no small-chart cap shrinks the text.
    let p = render(&c, &d, 900.0, 600.0, &ApproxMeasure);
    assert_sane(&p, 900.0, 600.0);
    let px = |pt: f32| pt * 96.0 / 72.0;
    let near = |got: f32, want: f32, what: &str| assert!((got - want).abs() < 0.01, "{what}: {got} px, want {want}");
    near(size_of(&p, "Quarterly Sales"), px(14.0), "chart title (14 pt)");
    near(size_of(&p, "Quarter"), px(10.0), "category axis title (10 pt)");
    near(size_of(&p, "Revenue"), px(10.0), "value axis title (10 pt)");
    near(size_of(&p, "Q1"), px(9.0), "category label (9 pt)");
}
