//! "Categories in reverse order" (`c:catAx`/`c:dateAx` `c:orientation val="maxMin"`) survives
//! open + save for category charts; it used to be dropped (port of storytold/gridcraft#1895).

use std::io::Read;
use std::sync::Arc;

use gridcraft_model::{Anchor, AxisScale, Chart, ChartKind, ChartScale, LegendPos, Series, Sheet, Workbook};

use crate::{read_xlsx, write_xlsx};

fn chart(id: u32, kind: ChartKind, scale: ChartScale) -> Chart {
    Chart {
        up_down_bars: None,
        drop_lines: None,
        hi_low_lines: None,
        rounded_corners: false,
        lang: None,
        print_settings: None,
        of_pie: None,
        alt: String::new(),
        theme_override: None,
        hidden: false,
        show_hidden_data: false,
        no_print: false,
        unlocked: false,
        alt_title: String::new(),
        id,
        kind,
        anchor: Anchor { cell: gridcraft_core::CellRef::new(0, 3), width: 480.0, height: 300.0, ..Anchor::default() },
        title: None,
        vary_colors: None,
        series: vec![Series {
            line_width: None,
            error_bars: Vec::new(),
            name: None,
            categories: Some("Data!$A$2:$A$5".into()),
            values: "Data!$B$2:$B$5".into(),
            bubble_sizes: None,
            color: None,
            secondary: false,
            kind: None,
            quartiles: Default::default(),
            smooth: false,
            trendlines: Vec::new(),
            explosion: 0,
            points: Vec::new(),
            invert_if_negative: false,
            invert_color: None,
            group_vary_colors: None,
            bar_shape: None,
            number_format: None,
            innermost_categories: false,
        }],
        legend: LegendPos::Bottom,
        data_labels: false,
        gridlines: true,
        style: 2,
        hole_size: 75,
        first_slice_angle: 0,
        x_title: None,
        y_title: None,
        source: None,
        by_rows: false,
        pivot: None,
        data_table: None,
        scale,
        view_3d: None,
    }
}

fn round_trip(charts: Vec<Chart>) -> (Vec<Chart>, String) {
    let mut wb = Workbook::default();
    let mut s = Sheet::new("Data");
    s.charts = charts;
    wb.sheets = vec![Arc::new(s)];
    let bytes = write_xlsx(&wb).unwrap();
    let mut xml = String::new();
    zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap().by_name("xl/charts/chart1.xml").unwrap().read_to_string(&mut xml).unwrap();
    let (back, _) = read_xlsx(&bytes).unwrap();
    (back.sheets[0].charts.clone(), xml)
}

/// The `c:scaling` of the axis element `tag` (`catAx`, `valAx`, `dateAx`) in chart XML.
fn scaling_of<'a>(xml: &'a str, tag: &str) -> &'a str {
    let open = format!("<c:{tag}>");
    let at = xml.find(&open).unwrap_or_else(|| panic!("no {open}: {xml}"));
    let rest = &xml[at..];
    let a = rest.find("<c:scaling>").unwrap();
    let b = rest.find("</c:scaling>").unwrap();
    &rest[a..b]
}

#[test]
fn reversed_category_axis_round_trips() {
    for kind in [ChartKind::ColumnClustered, ChartKind::BarClustered, ChartKind::Line, ChartKind::Area] {
        let scale = ChartScale { cat_reverse: true, ..ChartScale::default() };
        let (back, xml) = round_trip(vec![chart(1, kind, scale)]);
        assert!(scaling_of(&xml, "catAx").contains("maxMin"), "{kind:?}: {xml}");
        assert!(scaling_of(&xml, "valAx").contains("minMax"), "{kind:?}: value axis untouched: {xml}");
        assert!(back[0].scale.cat_reverse, "{kind:?}");
        assert!(!back[0].scale.y.reverse, "{kind:?}");
    }
}

#[test]
fn both_axes_reversed_stay_independent() {
    let scale = ChartScale { cat_reverse: true, y: AxisScale { reverse: true, ..AxisScale::default() }, ..ChartScale::default() };
    let (back, xml) = round_trip(vec![chart(1, ChartKind::ColumnClustered, scale)]);
    assert!(scaling_of(&xml, "catAx").contains("maxMin"));
    assert!(scaling_of(&xml, "valAx").contains("maxMin"));
    assert!(back[0].scale.cat_reverse && back[0].scale.y.reverse);
}

#[test]
fn normal_category_axis_stays_min_max() {
    let (back, xml) = round_trip(vec![chart(1, ChartKind::ColumnClustered, ChartScale::default())]);
    assert!(scaling_of(&xml, "catAx").contains("minMax"), "{xml}");
    assert!(!back[0].scale.cat_reverse);
    assert!(back[0].scale.is_auto());
}

#[test]
fn reversed_date_axis_round_trips() {
    let scale = ChartScale { cat_reverse: true, date_axis: Some(gridcraft_model::DateAxis::default()), ..ChartScale::default() };
    let (back, xml) = round_trip(vec![chart(1, ChartKind::Line, scale)]);
    assert!(scaling_of(&xml, "dateAx").contains("maxMin"), "{xml}");
    assert!(back[0].scale.cat_reverse);
}

#[test]
fn scatter_keeps_using_the_x_value_axis_flag() {
    let scale = ChartScale { x: AxisScale { reverse: true, ..AxisScale::default() }, ..ChartScale::default() };
    let (back, _) = round_trip(vec![chart(1, ChartKind::Scatter, scale)]);
    assert!(back[0].scale.x.reverse);
    assert!(!back[0].scale.cat_reverse, "a scatter chart has no category axis");
}
