//! `.xls` 3-D charts: the Chart3d record ([MS-XLS] 2.4.46, 0x103A: anRot, anElev, pcDist, pcHeight,
//! pcDepth, pcGap, flags fPerspective/fCluster/f3DScaling/fNotPieChart) becomes the chart's
//! `view_3d`, Chart3DBarShape ([MS-XLS] 2.4.47, 0x105F: riser, taper) the 3-D bar shape, and the
//! Surf record ([MS-XLS] 2.4.311, 0x103F: fFillSurface) a surface or contour chart. All survive
//! saving as `.xlsx` (`c:view3D`, `c:shape`, `c:surfaceChart`/`c:surface3DChart`; ECMA-376 Part 1
//! §21.2.2.228, §21.2.2.177, §21.2.2.203/§21.2.2.204).

use gridcraft_model::{Chart, Chart3d, ChartKind};

use crate::{read_xlsx, write_xlsx};

use super::xls_chart_tests::{cat, chart, embedded, read, rec, series, u16s};

const F_PERSPECTIVE: u16 = 0x0001;
const F_CLUSTER: u16 = 0x0002;
const F_3D_SCALING: u16 = 0x0004;
const F_NOT_PIE: u16 = 0x0010;

/// A Chart3d record: (anRot, anElev, pcDist, pcHeight, pcDepth, pcGap, flags).
fn chart3d(rot: i16, elev: i16, dist: i16, height: i16, depth: i16, gap: u16, flags: u16) -> Vec<u8> {
    let mut p = Vec::new();
    for v in [rot, elev, dist, height, depth] {
        p.extend_from_slice(&v.to_le_bytes());
    }
    p.extend(u16s(&[gap, flags]));
    rec(0x103A, &p)
}

/// Bar record: pcOverlap 0, pcGap 150, flags (bit0 transpose, bit1 stacked, bit2 percent).
fn bar(flags: u16) -> Vec<u8> {
    rec(0x1017, &u16s(&[0, 150, flags]))
}

fn line(flags: u16) -> Vec<u8> {
    rec(0x1018, &u16s(&[flags]))
}

fn area(flags: u16) -> Vec<u8> {
    rec(0x101A, &u16s(&[flags]))
}

fn pie() -> Vec<u8> {
    rec(0x1019, &u16s(&[0, 0, 0]))
}

fn surf(fill: bool) -> Vec<u8> {
    rec(0x103F, &u16s(&[u16::from(fill)]))
}

/// A whole-series DataFormat holding a Chart3DBarShape (riser, taper).
fn bar_shape(riser: u8, taper: u8) -> Vec<u8> {
    cat(&[&rec(0x1006, &u16s(&[0xFFFF, 0, 0, 0])), &rec(0x1033, &[]), &rec(0x105F, &[riser, taper]), &rec(0x1034, &[])])
}

/// The one chart of an embedded `.xls` chart with two series, the given series extra records and
/// the given chart group records (group type record, then Chart3d if any).
fn read_chart(series_extra: &[u8], group: &[u8]) -> (Chart, Vec<String>) {
    let two = cat(&[&series(1, series_extra), &series(2, series_extra)]);
    let (wb, warnings) = read(&embedded(&chart(&two, group, &[])));
    let ch = wb.sheets[0].charts.first().cloned().unwrap_or_else(|| panic!("no chart: {warnings:?}"));
    (ch, warnings)
}

fn view(ch: &Chart) -> Chart3d {
    ch.view_3d.clone().unwrap_or_else(|| panic!("{:?} chart has no 3-D view", ch.kind))
}

fn roundtrip(ch_group: &[u8], series_extra: &[u8]) -> Chart {
    let two = cat(&[&series(1, series_extra), &series(2, series_extra)]);
    let (wb, _) = read(&embedded(&chart(&two, ch_group, &[])));
    let (back, _) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    back.sheets[0].charts[0].clone()
}

#[test]
fn xls_chart_without_chart3d_stays_flat() {
    let (ch, _) = read_chart(&[], &bar(0));
    assert_eq!(ch.kind, ChartKind::ColumnClustered);
    assert_eq!(ch.view_3d, None);
    let (ch, _) = read_chart(&[], &pie());
    assert_eq!(ch.kind, ChartKind::Pie);
    assert_eq!(ch.view_3d, None);
}

#[test]
fn xls_3d_pie_reads_its_view() {
    // Excel's default 3-D pie: rotation 0, elevation 15, perspective 30, thickness 100%.
    let (ch, _) = read_chart(&[], &cat(&[&pie(), &chart3d(0, 15, 30, 100, 100, 150, 0)]));
    assert_eq!(ch.kind, ChartKind::Pie);
    let v = view(&ch);
    assert_eq!(v.rot_y, Some(0));
    assert_eq!(v.rot_x, Some(15));
    assert_eq!(v.perspective, Some(30));
    assert_eq!(v.right_angle_axes, None, "pie has no axes");
    assert_eq!(v.h_percent, Some(100));
    assert_eq!(v.depth_percent, Some(100));
    assert_eq!(v.gap_depth, Some(150));
    assert_eq!(v.shape, None);
    assert!(!v.series_in_depth);
}

#[test]
fn xls_3d_clustered_column_reads_its_view() {
    // Right-angle axes (fPerspective 0), automatic height (f3DScaling 1), clustered.
    let flags = F_CLUSTER | F_3D_SCALING | F_NOT_PIE;
    let (ch, _) = read_chart(&[], &cat(&[&bar(0), &chart3d(20, 15, 30, 100, 100, 150, flags)]));
    assert_eq!(ch.kind, ChartKind::ColumnClustered);
    let v = view(&ch);
    assert_eq!(v.rot_y, Some(20));
    assert_eq!(v.rot_x, Some(15));
    assert_eq!(v.perspective, Some(30));
    assert_eq!(v.right_angle_axes, Some(true));
    assert_eq!(v.h_percent, None, "automatic height");
    assert_eq!(v.depth_percent, Some(100));
    assert_eq!(v.gap_depth, Some(150));
    assert!(!v.series_in_depth, "clustered");
}

#[test]
fn xls_3d_column_in_depth_with_perspective_and_fixed_height() {
    // Not clustered, perspective on, height 80% of the width, rotation 360 (= 0).
    let flags = F_PERSPECTIVE | F_NOT_PIE;
    let (ch, _) = read_chart(&[], &cat(&[&bar(0), &chart3d(360, -10, 45, 80, 200, 300, flags)]));
    assert_eq!(ch.kind, ChartKind::ColumnClustered);
    let v = view(&ch);
    assert_eq!(v.rot_y, Some(0));
    assert_eq!(v.rot_x, Some(-10));
    assert_eq!(v.perspective, Some(45));
    assert_eq!(v.right_angle_axes, Some(false));
    assert_eq!(v.h_percent, Some(80));
    assert_eq!(v.depth_percent, Some(200));
    assert_eq!(v.gap_depth, Some(300));
    assert!(v.series_in_depth);
    // Stacked columns never stand in depth.
    let (ch, _) = read_chart(&[], &cat(&[&bar(2), &chart3d(20, 15, 30, 100, 100, 150, flags)]));
    assert_eq!(ch.kind, ChartKind::ColumnStacked);
    assert!(!view(&ch).series_in_depth);
}

#[test]
fn xls_3d_line_and_area_series_in_depth() {
    let flags = F_3D_SCALING | F_NOT_PIE;
    let (ch, _) = read_chart(&[], &cat(&[&line(0), &chart3d(20, 15, 30, 100, 100, 150, flags)]));
    assert_eq!(ch.kind, ChartKind::Line);
    assert!(view(&ch).series_in_depth);
    let (ch, _) = read_chart(&[], &cat(&[&area(0), &chart3d(20, 15, 30, 100, 100, 150, flags)]));
    assert_eq!(ch.kind, ChartKind::Area);
    assert!(view(&ch).series_in_depth);
    let (ch, _) = read_chart(&[], &cat(&[&area(1), &chart3d(20, 15, 30, 100, 100, 150, flags)]));
    assert_eq!(ch.kind, ChartKind::AreaStacked);
    assert!(!view(&ch).series_in_depth);
}

#[test]
fn xls_3d_view_values_outside_the_drawingml_ranges_are_dropped() {
    // Elevation 95, perspective 250, height 600, depth 10, gap 600: each outside its range.
    let flags = F_PERSPECTIVE | F_NOT_PIE;
    let (ch, _) = read_chart(&[], &cat(&[&bar(0), &chart3d(400, 95, 250, 600, 10, 600, flags)]));
    let v = view(&ch);
    assert_eq!(v.rot_y, None);
    assert_eq!(v.rot_x, None);
    assert_eq!(v.perspective, None);
    assert_eq!(v.h_percent, None);
    assert_eq!(v.depth_percent, None);
    assert_eq!(v.gap_depth, None);
    // Height 4 is below 5.
    let (ch, _) = read_chart(&[], &cat(&[&bar(0), &chart3d(20, 15, 30, 4, 20, 0, flags)]));
    let v = view(&ch);
    assert_eq!(v.h_percent, None);
    assert_eq!(v.depth_percent, Some(20));
    assert_eq!(v.gap_depth, Some(0));
}

#[test]
fn xls_3d_bar_shapes_are_read() {
    let flags = F_CLUSTER | F_3D_SCALING | F_NOT_PIE;
    let group = cat(&[&bar(0), &chart3d(20, 15, 30, 100, 100, 150, flags)]);
    for (riser, taper, shape) in [(1u8, 0u8, "cylinder"), (1, 1, "cone"), (1, 2, "coneToMax"), (0, 1, "pyramid"), (0, 2, "pyramidToMax")] {
        let (ch, _) = read_chart(&bar_shape(riser, taper), &group);
        assert_eq!(view(&ch).shape.as_deref(), Some(shape), "riser {riser} taper {taper}");
    }
    let (ch, _) = read_chart(&bar_shape(0, 0), &group);
    assert!(matches!(view(&ch).shape.as_deref(), None | Some("box")), "box: {:?}", view(&ch).shape);
    // Without a Chart3d record the shape record is ignored (flat chart).
    let (ch, _) = read_chart(&bar_shape(1, 0), &bar(0));
    assert_eq!(ch.view_3d, None);
}

#[test]
fn xls_surface_seen_from_above_is_a_contour_chart() {
    // Excel prints a surface group with rotation 0 / elevation 90 as a contour chart.
    let top = chart3d(0, 90, 0, 48, 100, 150, F_PERSPECTIVE | F_3D_SCALING | F_NOT_PIE);
    let (ch, warnings) = read_chart(&[], &cat(&[&surf(true), &top]));
    assert_eq!(ch.kind, ChartKind::Contour);
    assert!(!warnings.iter().any(|w| w.contains("surface")), "{warnings:?}");
    assert_eq!(ch.series.len(), 2);
    let (ch, _) = read_chart(&[], &cat(&[&surf(false), &top]));
    assert_eq!(ch.kind, ChartKind::ContourWireframe);
    // No Chart3d at all: also a contour.
    let (ch, _) = read_chart(&[], &surf(true));
    assert_eq!(ch.kind, ChartKind::Contour);
}

#[test]
fn xls_surface_with_a_3d_view_is_a_3d_surface_chart() {
    let tilted = chart3d(20, 15, 30, 100, 100, 150, F_PERSPECTIVE | F_3D_SCALING | F_NOT_PIE);
    let (ch, warnings) = read_chart(&[], &cat(&[&surf(true), &tilted]));
    assert_eq!(ch.kind, ChartKind::Surface);
    assert!(!warnings.iter().any(|w| w.contains("surface")), "{warnings:?}");
    let v = view(&ch);
    assert_eq!((v.rot_y, v.rot_x, v.perspective), (Some(20), Some(15), Some(30)));
    let (ch, _) = read_chart(&[], &cat(&[&surf(false), &tilted]));
    assert_eq!(ch.kind, ChartKind::SurfaceWireframe);
}

#[test]
fn xls_3d_charts_survive_saving_as_xlsx() {
    let pie3d = roundtrip(&cat(&[&pie(), &chart3d(0, 30, 30, 100, 100, 150, 0)]), &[]);
    assert_eq!(pie3d.kind, ChartKind::Pie);
    assert_eq!(pie3d.view_3d.as_ref().and_then(|v| v.rot_x), Some(30));

    let col = roundtrip(&cat(&[&bar(0), &chart3d(20, 15, 30, 100, 100, 150, F_CLUSTER | F_3D_SCALING | F_NOT_PIE)]), &bar_shape(1, 0));
    assert_eq!(col.kind, ChartKind::ColumnClustered);
    let v = col.view_3d.expect("3-D column lost its view on save");
    assert_eq!((v.rot_y, v.rot_x, v.right_angle_axes), (Some(20), Some(15), Some(true)));
    assert_eq!(v.shape.as_deref(), Some("cylinder"));

    let contour = roundtrip(&cat(&[&surf(true), &chart3d(0, 90, 0, 48, 100, 150, F_PERSPECTIVE | F_3D_SCALING | F_NOT_PIE)]), &[]);
    assert_eq!(contour.kind, ChartKind::Contour);
}
