//! GridCraft charts (layer L3, toolkit-free).
//!
//! - [`resolve`] pulls series names, categories and values out of a workbook,
//! - [`render`] lays a chart out into a list of drawing primitives ([`Prim`]) that any UI
//!   toolkit (or the built-in [`rasterize`]) can paint,
//! - [`render_sparkline`] draws in-cell sparklines,
//! - [`rasterize`] turns primitives into RGBA pixels for PNG export and tests.
//!
//! The look (palette, greys, spacing) is GridCraft's own design.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod axis;
mod errbars;
mod points;
mod raster;
mod render;
mod resolve;
mod sparkline;
mod trend;

#[cfg(test)]
mod sparkline_group_tests;
#[cfg(test)]
mod sparkline_style_tests;
#[cfg(test)]
mod tests;

pub use gridcraft_model::{
    Chart, ChartKind, ErrorAmount, ErrorBarDirection, ErrorBarSides, ErrorBars, LegendPos, MarkerSymbol, SparklineKind, Trendline, TrendlineKind,
};
use serde::{Deserialize, Serialize};

pub use axis::{Scale, format_number, nice_scale, radar_scale, value_axis_scale, with_fixed};
pub use errbars::{ErrorSpan, error_spans, supports_error_bars};
pub use raster::rasterize;
pub use render::{ChartLabels, Swatch, legend_entries, legend_entries_with, render, render_with_labels, supports_trendline};
pub use resolve::{default_palette, has_volatile_series, resolve, series_color, series_name_is_reference, series_plot_kind};
pub use sparkline::{SparklineGroupLimits, SparklineStyle, render_sparkline, render_sparkline_styled, sparkline_style};

/// Straight (non-premultiplied) RGBA colour.
pub type Rgba = [u8; 4];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum VAlign {
    #[default]
    Top,
    Middle,
    Bottom,
}

/// A drawing primitive in chart coordinates (origin top-left, y down, units = points/pixels).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Prim {
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        fill: Option<Rgba>,
        stroke: Option<(Rgba, f32)>,
        radius: f32,
    },
    Line {
        pts: Vec<[f32; 2]>,
        color: Rgba,
        width: f32,
        dash: bool,
    },
    Polygon {
        pts: Vec<[f32; 2]>,
        fill: Rgba,
        stroke: Option<(Rgba, f32)>,
    },
    /// Pie/doughnut sector: centre, radii, angles in radians (0 = 12 o'clock, clockwise).
    Wedge {
        cx: f32,
        cy: f32,
        r_outer: f32,
        r_inner: f32,
        a0: f32,
        a1: f32,
        fill: Rgba,
        stroke: Option<(Rgba, f32)>,
    },
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
        fill: Option<Rgba>,
        stroke: Option<(Rgba, f32)>,
    },
    /// Text anchored at `(x, y)` per `align`/`valign`, rotated by `rotation` radians about the anchor.
    Text {
        x: f32,
        y: f32,
        text: String,
        size: f32,
        color: Rgba,
        bold: bool,
        align: HAlign,
        valign: VAlign,
        rotation: f32,
    },
}

/// Measures text width (the UI passes real font metrics; tests use a fixed-width approximation).
pub trait Measure {
    fn text_width(&self, text: &str, size: f32, bold: bool) -> f32;
}

/// Fixed-width approximation: `0.55 × size` per character (bold 10% wider).
#[derive(Clone, Copy, Debug, Default)]
pub struct ApproxMeasure;

impl Measure for ApproxMeasure {
    fn text_width(&self, text: &str, size: f32, bold: bool) -> f32 {
        let n = text.chars().count() as f32;
        n * 0.55 * size * if bold { 1.1 } else { 1.0 }
    }
}

/// Resolved data: series names, categories and values pulled from the workbook.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChartData {
    pub categories: Vec<String>,
    /// Outer levels of a multi-level category axis (a category range two columns wide beside a
    /// column of values: year beside month), nearest the labels first. One entry per category,
    /// non-empty where a group starts: `["2023", "", "", "2024", "", ""]`.
    #[serde(default)]
    pub category_levels: Vec<Vec<String>>,
    pub series: Vec<SeriesData>,
    /// Workbook-theme colours for the points of pie-like charts, repeating (point `j` uses entry `j % len`); empty uses the default theme.
    #[serde(default)]
    pub palette: Vec<Rgba>,
    /// Points take the palette colours one by one (vary colors by point, as Excel draws it:
    /// pie-like charts, or the only series of a bar, line, scatter or bubble chart).
    #[serde(default)]
    pub vary_colors: bool,
    /// The legend lists the points of the only series instead of the series (vary colors by
    /// point, or points with their own format).
    #[serde(default)]
    pub legend_by_point: bool,
    /// A line chart's up/down bars, drawn behind the lines from the first line series on the
    /// primary axis to the last one; `None` draws none.
    #[serde(default)]
    pub up_down_bars: Option<UpDownBarsData>,
    /// Drop lines of a line or area chart: from each point on the primary axis down to the
    /// category axis; `None` draws none.
    #[serde(default)]
    pub drop_lines: Option<ChartLineLook>,
    /// High-low lines of a line or stock chart: in each category, from the highest to the lowest
    /// value of the line series on the primary axis; `None` draws none.
    #[serde(default)]
    pub hi_low_lines: Option<ChartLineLook>,
}

/// Drop lines or high-low lines resolved against the theme.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChartLineLook {
    pub color: Rgba,
    /// Width in points.
    pub width: f32,
    pub dash: bool,
}

/// Up/down bars resolved against the theme.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct UpDownBarsData {
    /// Space between bars as a percentage of a bar's width (0..=500).
    pub gap_width: u16,
    /// Bars where the last series is higher than the first.
    pub up: BarLook,
    /// Bars where the last series is lower than the first.
    pub down: BarLook,
}

/// The look of one kind of up/down bar.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BarLook {
    pub fill: Rgba,
    /// Outline colour and width in points; `None` draws none.
    pub stroke: Option<(Rgba, f32)>,
    pub shadow: Option<ShadowLook>,
}

/// An inner shadow: lengths in points, direction in degrees clockwise from the positive x axis,
/// the colour's alpha its opacity.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShadowLook {
    pub blur: f32,
    pub distance: f32,
    pub direction: f32,
    pub color: Rgba,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeriesData {
    pub name: String,
    pub values: Vec<Option<f64>>,
    /// Numeric X values (scatter, bubble).
    pub x: Option<Vec<Option<f64>>>,
    /// Bubble sizes.
    pub sizes: Option<Vec<Option<f64>>>,
    pub color: Rgba,
    /// The kind this series is drawn as. `resolve` sets it from `Chart::series_kind`. `render`
    /// reads it for every series of a vertical cartesian or scatter chart, so a hand-built
    /// `ChartData` sets it too (`SeriesData::default()` gives `ColumnClustered`).
    pub kind: ChartKind,
    /// Plotted against the secondary (right) value axis.
    pub secondary: bool,
    /// Draw line segments as a smoothed (spline) curve.
    pub smooth: bool,
    /// Trendlines to fit and draw over this series.
    pub trendlines: Vec<TrendlineData>,
    /// Error bars to draw on this series.
    #[serde(default)]
    pub error_bars: Vec<ErrorBarData>,
    /// Number format code of the source values ("General" by default).
    pub number_format: String,
    /// Format Data Point overrides, sorted by index.
    #[serde(default)]
    pub points: Vec<PointStyle>,
    /// Negative bars are drawn in `invert_color` (white when `None`).
    #[serde(default)]
    pub invert_if_negative: bool,
    /// Fill of inverted negative bars; only set when the series has a fill of its own.
    #[serde(default)]
    pub invert_color: Option<Rgba>,
    /// `color` was set on the series (not taken from the palette): it wins over vary colors.
    #[serde(default)]
    pub explicit_color: bool,
    /// Width in points of the series line; `None` = the kind's default.
    #[serde(default)]
    pub line_width: Option<f32>,
}

/// One point's own look (Format Data Point), resolved against the theme. `None` follows the
/// series.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PointStyle {
    pub index: usize,
    pub fill: Option<Rgba>,
    /// Bar or slice border; the segment ending at this point on a line.
    pub line: Option<Rgba>,
    pub marker_symbol: MarkerSymbol,
    /// Marker size in points.
    pub marker_size: Option<f32>,
    pub marker_fill: Option<Rgba>,
    pub marker_line: Option<Rgba>,
    /// Pie slices: how far the slice is pulled out, as a fraction of the radius.
    pub explosion: f32,
    pub invert_if_negative: Option<bool>,
}

/// A trendline to draw: the model settings with the line colour resolved against the theme.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrendlineData {
    pub spec: Trendline,
    pub color: Rgba,
}

/// Error bars to draw: the model settings, the line colour resolved against the theme, and the
/// evaluated plus/minus amounts of custom error bars (empty for the other amount types).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ErrorBarData {
    pub spec: ErrorBars,
    pub color: Rgba,
    pub plus: Vec<Option<f64>>,
    pub minus: Vec<Option<f64>>,
}

impl Default for SeriesData {
    fn default() -> Self {
        SeriesData {
            name: String::new(),
            values: vec![],
            x: None,
            sizes: None,
            color: [0x15, 0x60, 0x82, 0xFF],
            kind: ChartKind::ColumnClustered,
            secondary: false,
            smooth: false,
            trendlines: vec![],
            error_bars: Vec::new(),
            number_format: "General".into(),
            points: vec![],
            invert_if_negative: false,
            invert_color: None,
            explicit_color: false,
            line_width: None,
        }
    }
}
