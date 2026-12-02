//! DrawingML charts (`xl/charts/chartN.xml`): reading the common 2-D/3-D chart groups into the
//! model, and writing model charts (with cached series values) from scratch.

use std::fmt::Write as _;

use gridcraft_core::{CellRef, DateSystem, RangeRef, Value, category_levels};
use gridcraft_formula::{BinOp, Expr, Reference, SheetSel};
use gridcraft_model::{
    AxisCrosses, AxisScale, Chart, Chart3d, ChartKind, ChartLines, ChartScale, Color, DataPoint, DateAxis, DefinedName, DisplayUnit, DisplayUnits,
    ErrorAmount, ErrorBarDirection, ErrorBarSides, ErrorBars, LegendPos, LineDash, MarkerFormat, MarkerSymbol, OfPie, OfPieSplit, Series, TimeUnit,
    Trendline, TrendlineKind, TrendlineLabelFormat, Workbook,
};

use crate::drawing::{dml_color, srgb};
use crate::xml::{El, esc, esc_attr, num};

mod up_down;

// ---------------------------------------------------------------- reading

pub(crate) fn to_craft_el(e: &El) -> craft_xml::El {
    let mut out = craft_xml::El::new(e.name.as_str());
    out.attrs = e.attrs.clone();
    for c in &e.children {
        out.children.push(craft_xml::Node::El(to_craft_el(c)));
    }
    if !e.text.is_empty() {
        out.children.push(craft_xml::Node::Text(e.text.clone()));
    }
    out
}

fn group_kind(g: &El) -> Option<ChartKind> {
    let grouping = g.child_val("grouping").unwrap_or("standard");
    let stacked = grouping == "stacked";
    let pct = grouping == "percentStacked";
    Some(match g.name.as_str() {
        "barChart" | "bar3DChart" => {
            let bar = g.child_val("barDir") == Some("bar");
            match (bar, stacked, pct) {
                (false, true, _) => ChartKind::ColumnStacked,
                (false, _, true) => ChartKind::ColumnStacked100,
                (false, _, _) => ChartKind::ColumnClustered,
                (true, true, _) => ChartKind::BarStacked,
                (true, _, true) => ChartKind::BarStacked100,
                (true, _, _) => ChartKind::BarClustered,
            }
        }
        "lineChart" | "line3DChart" => {
            if stacked {
                ChartKind::LineStacked
            } else if pct {
                // A 100% stacked line group is marked when its first series is (see `ser_kind`).
                match g.kids("ser").next() {
                    Some(first) if g.name == "lineChart" => ser_kind(g, ChartKind::LineStacked100Markers, first),
                    None if g.name == "lineChart" && g.child_val("marker").is_none_or(|v| v == "1" || v == "true") => {
                        ChartKind::LineStacked100Markers
                    }
                    _ => ChartKind::LineStacked100,
                }
            } else if g.name == "line3DChart" {
                // A 3-D line is a ribbon: it has no markers.
                ChartKind::Line
            } else {
                let group_markers = g.child_val("marker").is_none_or(|v| v == "1" || v == "true");
                let all_none = g.kids("ser").all(|s| s.path(&["marker", "symbol"]).and_then(|m| m.attr("val")) == Some("none"));
                if !group_markers || (all_none && g.kids("ser").next().is_some()) { ChartKind::Line } else { ChartKind::LineMarkers }
            }
        }
        "pieChart" | "pie3DChart" => ChartKind::Pie,
        // §21.2.2.128: a missing `ofPieType` is a pie of pie.
        "ofPieChart" => {
            if g.child_val("ofPieType") == Some("bar") {
                ChartKind::BarOfPie
            } else {
                ChartKind::PieOfPie
            }
        }
        "doughnutChart" => ChartKind::Doughnut,
        "areaChart" | "area3DChart" => {
            if pct {
                ChartKind::AreaStacked100
            } else if stacked {
                ChartKind::AreaStacked
            } else {
                ChartKind::Area
            }
        }
        "scatterChart" => {
            let no_lines = g.kids("ser").all(|s| s.path(&["spPr", "ln"]).is_some_and(|l| l.child("noFill").is_some()));
            if g.child_val("scatterStyle") == Some("marker") || (no_lines && g.kids("ser").next().is_some()) {
                ChartKind::Scatter
            } else {
                ChartKind::ScatterLines
            }
        }
        "bubbleChart" => ChartKind::Bubble,
        // ST_RadarStyle: `standard` (lines only), `marker` or `filled`. With `marker` (or no
        // radarStyle) the series' `c:marker` decides: `symbol none` on every series is a plain radar.
        "radarChart" => match g.child_val("radarStyle") {
            Some("filled") => ChartKind::RadarFilled,
            Some("standard") => ChartKind::Radar,
            _ => {
                let all_none = g.kids("ser").all(|s| s.path(&["marker", "symbol"]).and_then(|m| m.attr("val")) == Some("none"));
                if all_none && g.kids("ser").next().is_some() { ChartKind::Radar } else { ChartKind::RadarMarkers }
            }
        },
        "stockChart" => ChartKind::Stock,
        // A missing `c:wireframe` means filled (CT_SurfaceChart, CT_Surface3DChart).
        "surface3DChart" if bool_val(g, "wireframe") => ChartKind::SurfaceWireframe,
        "surface3DChart" => ChartKind::Surface,
        "surfaceChart" if bool_val(g, "wireframe") => ChartKind::ContourWireframe,
        "surfaceChart" => ChartKind::Contour,
        _ => return None,
    })
}

/// Excel's file notation for "this workbook" in front of a workbook-scoped defined name.
const THIS_BOOK: &str = "[0]!";

/// A chart reference (`<c:f>`) read from a file → model text: drops a leading `=` and the
/// `[0]!` in front of workbook-scoped names (`[0]!Sales` → `Sales`), which the formula parser
/// would take for a structured reference. External books (`[1]Sheet1!$A$1`), quoted sheet
/// names and string literals are kept as they are.
pub(crate) fn chart_ref_from_file(text: &str) -> String {
    let t = text.trim();
    let t = t.strip_prefix('=').unwrap_or(t);
    let mut out = String::with_capacity(t.len());
    let mut quote: Option<char> = None;
    // The last character kept: `[0]!` only counts at the start or after an operator,
    // never inside a structured reference (`T[[0]]`) or a longer name.
    let mut prev: Option<char> = None;
    let mut i = 0;
    while let Some(c) = t.get(i..).and_then(|r| r.chars().next()) {
        let rest = t.get(i..).unwrap_or("");
        if quote.is_none()
            && rest.starts_with(THIS_BOOK)
            && prev.is_none_or(|p| !(p.is_alphanumeric() || "_.\\[]'\"!$#".contains(p)))
            && rest.get(THIS_BOOK.len()..).and_then(|n| n.chars().next()).is_some_and(|n| n.is_alphabetic() || n == '_' || n == '\\')
        {
            i += THIS_BOOK.len();
            continue;
        }
        match (c, quote) {
            ('"' | '\'', None) => quote = Some(c),
            (q, Some(open)) if q == open => quote = None,
            _ => {}
        }
        out.push(c);
        prev = Some(c);
        i += c.len_utf8();
    }
    out
}

/// Most points kept of a literal list in a file (hostile `ptCount` and `idx` are cut here).
const MAX_LITERAL: usize = 65_536;

/// An error bar amount's reference or literal. Literal points keep their `idx` and the list its
/// `ptCount`: a point the file leaves out becomes `""`, which reads back as no value and is
/// skipped again on save, so later points stay on their own index.
fn data_ref(e: Option<&El>) -> Option<String> {
    let e = e?;
    for k in ["numRef", "strRef", "multiLvlStrRef"] {
        if let Some(f) = e.child(k).and_then(|r| r.child("f")) {
            return Some(chart_ref_from_file(&f.text));
        }
    }
    for k in ["numLit", "strLit"] {
        if let Some(l) = e.child(k) {
            let mut pts: Vec<Option<String>> = Vec::new();
            for (pos, p) in l.kids("pt").enumerate() {
                let Some(v) = p.child("v") else { continue };
                let idx = p.attr("idx").and_then(|i| i.trim().parse::<usize>().ok()).unwrap_or(pos);
                if idx >= MAX_LITERAL {
                    continue;
                }
                if pts.len() <= idx {
                    pts.resize(idx + 1, None);
                }
                if let Some(slot) = pts.get_mut(idx) {
                    *slot = Some(if k == "numLit" { v.text.trim().to_string() } else { format!("\"{}\"", v.text.replace('"', "\"\"")) });
                }
            }
            let count = l.child_val("ptCount").and_then(|c| c.trim().parse::<usize>().ok()).unwrap_or(0).min(MAX_LITERAL);
            if pts.len() < count {
                pts.resize(count, None);
            }
            let pts: Vec<String> = pts.into_iter().map(|v| v.unwrap_or_else(|| "\"\"".into())).collect();
            return Some(format!("{{{}}}", pts.join(",")));
        }
    }
    None
}

/// A series' categories, values or bubble sizes: a reference, or literal points as an array
/// constant, read within the workbook's cached-point `budget`.
fn data_ref_within(e: Option<&El>, budget: &mut ChartReadBudget) -> Option<String> {
    let e = e?;
    for k in ["numRef", "strRef", "multiLvlStrRef"] {
        if let Some(f) = e.child(k).and_then(|r| r.child("f")) {
            return Some(chart_ref_from_file(&f.text));
        }
    }
    // Literal values become an array constant. Points keep their `idx` and the list its
    // `ptCount` (see [`cache_points`]): a number the file leaves out becomes `#N/A` and a text
    // `""`, which are skipped again on save, so later points stay on their own index.
    for k in ["numLit", "strLit"] {
        if let Some(l) = e.child(k) {
            return cache_points(l, l, budget).map(|p| literal(&p, k == "numLit"));
        }
    }
    None
}

const MAX_CHART_CACHED_POINTS: usize = 16_777_216;

pub(crate) struct ChartReadBudget {
    remaining: usize,
    pub(crate) exceeded: bool,
}

impl ChartReadBudget {
    pub(crate) fn new() -> Self {
        Self { remaining: MAX_CHART_CACHED_POINTS, exceeded: false }
    }
}

/// Excel's maximum worksheet row count bounds cache expansion while preserving declared trailing gaps.
const MAX_CACHED_POINTS: usize = gridcraft_core::MAX_ROWS as usize;

/// The points of a cache or literal (`c` holds `ptCount`, `pts` the `<c:pt>`s), by index; missing
/// points are `None`. Points without a valid `idx` (schema-invalid, but some writers omit it) go
/// in document order. A missing, unreadable or too small `ptCount` gives way to the points present.
///
/// The workbook-wide budget is checked before allocation. If the requested count would exceed the
/// remaining budget, all present points are retained when they fit; only trailing gaps are
/// clamped. If present points extend past the remaining budget, points beyond that boundary are
/// dropped as well, and the caller is warned.
fn cache_points<'a>(c: &El, pts: &'a El, budget: &mut ChartReadBudget) -> Option<Vec<Option<&'a str>>> {
    let at = |i: usize, p: &El| p.attr("idx").and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(i);
    let placed = || pts.kids("pt").enumerate().map(|(i, p)| (at(i, p), p)).filter(|(i, _)| *i < MAX_CACHED_POINTS);
    let highest = placed().map(|(i, _)| i + 1).max().unwrap_or(0);
    let requested =
        c.child_val("ptCount").and_then(|v| v.trim().parse::<usize>().ok()).map(|n| n.min(MAX_CACHED_POINTS).max(highest)).unwrap_or(highest);
    let count = if requested <= budget.remaining {
        requested
    } else {
        budget.exceeded = true;
        if highest <= budget.remaining { highest } else { budget.remaining }
    };
    budget.remaining = budget.remaining.saturating_sub(count);
    if count == 0 {
        return None;
    }
    let mut vals = vec![None; count];
    for (i, p) in placed() {
        if let (Some(slot), Some(v)) = (vals.get_mut(i), p.child("v")) {
            *slot = Some(v.text.as_str());
        }
    }
    Some(vals)
}

/// Points as an array constant. Missing points become `#N/A` (numbers) or `""` (text) so
/// positions line up.
fn literal<S: AsRef<str>>(points: &[Option<S>], numeric: bool) -> String {
    let items: Vec<String> = points
        .iter()
        .map(|v| match (v.as_ref().map(AsRef::as_ref), numeric) {
            (Some(t), true) => t.trim().parse::<f64>().ok().filter(|n| n.is_finite()).map_or_else(|| "#N/A".to_string(), num),
            (None, true) => "#N/A".to_string(),
            (Some(t), false) => format!("\"{}\"", t.replace('"', "\"\"")),
            (None, false) => "\"\"".to_string(),
        })
        .collect();
    format!("{{{}}}", items.join(","))
}

/// The points cached under a PivotChart series reference.
#[derive(Clone, Debug)]
struct CachedPoints {
    points: Vec<Option<String>>,
    numeric: bool,
    /// A `multiLvlStrRef` of more than one level: one column (or row) of cells per level, the
    /// innermost last. The cache holds the innermost level.
    multi_level: bool,
}

/// What a PivotChart series saved with its references, plotted when the referenced cells don't
/// hold it (see [`plot_cached`]).
#[derive(Clone, Debug, Default)]
pub(crate) struct PivotSeriesCache {
    name: Option<String>,
    categories: Option<CachedPoints>,
    values: Option<CachedPoints>,
    /// The values' `numCache` format code.
    number_format: Option<String>,
}

/// `numCache`, `strCache`, or the innermost level of a `multiLvlStrCache`, under `cat` or `val`.
fn cached_points(e: Option<&El>, budget: &mut ChartReadBudget) -> Option<CachedPoints> {
    let e = e?;
    let owned = |p: Vec<Option<&str>>| p.into_iter().map(|v| v.map(str::to_string)).collect();
    if let Some(c) = e.path(&["numRef", "numCache"]) {
        Some(CachedPoints { points: owned(cache_points(c, c, budget)?), numeric: true, multi_level: false })
    } else if let Some(c) = e.path(&["strRef", "strCache"]) {
        Some(CachedPoints { points: owned(cache_points(c, c, budget)?), numeric: false, multi_level: false })
    } else {
        let c = e.path(&["multiLvlStrRef", "multiLvlStrCache"])?;
        let multi_level = c.kids("lvl").nth(1).is_some();
        Some(CachedPoints { points: owned(cache_points(c, c.child("lvl")?, budget)?), numeric: false, multi_level })
    }
}

fn pivot_series_cache(s: &El, budget: &mut ChartReadBudget) -> PivotSeriesCache {
    PivotSeriesCache {
        name: s.path(&["tx", "strRef", "strCache", "pt", "v"]).map(|v| v.text.clone()),
        categories: cached_points(s.child("cat"), budget),
        values: cached_points(s.child("val"), budget),
        number_format: s
            .path(&["val", "numRef", "numCache", "formatCode"])
            .map(|c| c.text.trim())
            .filter(|c| !c.is_empty() && !c.eq_ignore_ascii_case("General"))
            .map(str::to_string),
    }
}

/// The references of a series formula: one area, or a union `(Sheet!$A$1:$A$3,Sheet!$A$5)`.
fn ref_areas<'e>(e: &'e Expr, out: &mut Vec<&'e Reference>) -> bool {
    match e {
        Expr::Ref(r) => {
            out.push(r);
            true
        }
        Expr::Paren(x) => ref_areas(x, out),
        Expr::Binary(BinOp::Union, a, b) => ref_areas(a, out) && ref_areas(b, out),
        _ => false,
    }
}

/// Whether a cell shows the cached point: numbers within rounding, text as is. A number cache
/// leaves out cells that hold no number.
fn point_matches(v: &Value, p: Option<&str>, numeric: bool) -> bool {
    match (v, p) {
        (Value::Number(n), Some(t)) => t.trim().parse::<f64>().is_ok_and(|c| c == *n || (c - n).abs() <= 1e-9 * c.abs().max(n.abs())),
        (Value::Number(_), None) => false,
        (_, None) => numeric || v.is_empty(),
        (_, Some(_)) if numeric => false,
        (Value::Text(s), Some(t)) => **s == *t,
        (Value::Bool(b), Some(t)) => t.eq_ignore_ascii_case(if *b { "TRUE" } else { "FALSE" }),
        (Value::Error(e), Some(t)) => e.as_str() == t,
        (Value::Empty, Some(t)) => t.is_empty(),
        (Value::Array(_), Some(_)) => false,
    }
}

/// Whether the cells a series formula refers to (on sheet `home` when unqualified) hold the
/// cached points, one cell per point. Of a multi-level block, the innermost level is compared.
fn live_matches(wb: &Workbook, home: usize, f: &str, p: &CachedPoints) -> bool {
    let Ok(e) = gridcraft_formula::parse(f) else { return false };
    let mut refs = Vec::new();
    if !ref_areas(&e, &mut refs) {
        return false;
    }
    let mut areas = Vec::with_capacity(refs.len());
    for r in refs {
        let si = match &r.sheet {
            SheetSel::Current => Some(home),
            SheetSel::Named(n) => wb.sheet_index(n),
            SheetSel::Span(..) | SheetSel::Bang => None,
        };
        let Some(sheet) = si.and_then(|i| wb.sheet(i)) else { return false };
        areas.push((sheet, r.range()));
    }
    let n = p.points.len();
    if p.multi_level {
        // The last column of a block with a row per point, or the last row of one with a
        // column per point.
        let [(sheet, r)] = areas[..] else { return false };
        let leaf = if r.height() as usize == n {
            RangeRef::new(CellRef::new(r.start.row, r.end.col), r.end)
        } else if r.width() as usize == n {
            RangeRef::new(CellRef::new(r.end.row, r.start.col), r.end)
        } else {
            return false;
        };
        areas = vec![(sheet, leaf)];
    }
    if areas.iter().try_fold(0u64, |t, (_, r)| t.checked_add(r.count())) != Some(n as u64) {
        return false;
    }
    areas.iter().flat_map(|(sheet, r)| r.iter().map(|c| sheet.value(c))).zip(&p.points).all(|(v, pt)| point_matches(&v, pt.as_deref(), p.numeric))
}

/// A PivotChart's `<c:f>` formulas only approximate its PivotTable: often just the table's corner
/// cell, or a block that takes in the grand total row. Excel draws the chart from the PivotTable,
/// and the cached points are what it shows. When the cells a series' categories or values refer
/// to (on sheet `si`) don't hold their cached points, the series plots the cached points (and its
/// cached name) instead; refreshing the PivotTable rebinds the chart to live cells. A live
/// multi-level category block keeps its reference and draws only its innermost level.
pub(crate) fn plot_cached(wb: &Workbook, si: usize, ch: &mut Chart, caches: &[PivotSeriesCache]) {
    for (ser, c) in ch.series.iter_mut().zip(caches) {
        let stale = |f: Option<&str>, p: &&CachedPoints| !f.is_some_and(|f| live_matches(wb, si, f, p));
        let categories = c.categories.as_ref().filter(|p| stale(ser.categories.as_deref(), p)).map(|p| literal(&p.points, p.numeric));
        let values = c.values.as_ref().filter(|p| stale(Some(&ser.values), p)).map(|p| literal(&p.points, p.numeric));
        let name_stale = c.name.as_ref().is_some_and(|name| {
            let cached = CachedPoints { points: vec![Some(name.clone())], numeric: false, multi_level: false };
            !ser.name.as_deref().is_some_and(|f| live_matches(wb, si, f, &cached))
        });
        if categories.is_none() && c.categories.as_ref().is_some_and(|p| p.multi_level) {
            ser.innermost_categories = true;
        }
        if categories.is_none() && values.is_none() && !name_stale {
            continue;
        }
        if categories.is_some() {
            ser.categories = categories;
        }
        if let Some(v) = values {
            ser.values = v;
            ser.number_format.clone_from(&c.number_format);
        }
        if name_stale && let Some(name) = &c.name {
            ser.name = Some(format!("\"{}\"", name.replace('"', "\"\"")));
        }
    }
}

/// [`plot_cached`] for the PivotCharts read from a workbook (by chart id), once every sheet's
/// cells are in.
pub(crate) fn plot_pivot_caches(wb: &mut Workbook, pending: &[(u32, Vec<PivotSeriesCache>)]) {
    for (id, caches) in pending {
        let at = wb.sheets.iter().enumerate().find_map(|(si, sh)| sh.charts.iter().position(|c| c.id == *id).map(|ci| (si, ci)));
        let Some((si, ci)) = at else { continue };
        let Some(mut ch) = wb.sheet(si).and_then(|sh| sh.charts.get(ci)).cloned() else { continue };
        plot_cached(wb, si, &mut ch, caches);
        if let Some(slot) = wb.sheet_mut(si).and_then(|sh| sh.charts.get_mut(ci)) {
            *slot = ch;
        }
    }
}

/// A series name the file stores as text (`<c:tx><c:v>`): quoted when it reads like a reference
/// or a name (`Q1!A1`, `Total`). [`settle_literal_names`] takes the quotes off again where the
/// workbook would read it as written anyway; saving writes the text without them.
fn literal_series_name(t: &str) -> String {
    let looks_like_ref = t.trim().starts_with('=') || t.contains('!') || matches!(gridcraft_formula::parse(t.trim()), Ok(Expr::Name(_)));
    if looks_like_ref { format!("\"{}\"", t.replace('"', "\"\"")) } else { t.to_string() }
}

/// Whether a chart on sheet `si` would read the series name `t` as a reference or a defined
/// name, rather than show it as written. Leans to "reference" for a name qualified with a
/// sheet the workbook has.
fn reads_as_reference(wb: &Workbook, si: usize, t: &str) -> bool {
    let t = t.trim();
    if t.starts_with('=') || is_defined_name(wb, si, t) {
        return true;
    }
    t.contains('!')
        && match gridcraft_formula::parse(t) {
            Ok(Expr::Ref(r)) => match &r.sheet {
                SheetSel::Named(n) => wb.sheet_index(n).is_some(),
                SheetSel::Span(..) => true,
                SheetSel::Current | SheetSel::Bang => false,
            },
            _ => false,
        }
}

/// Once a workbook's sheets and names are read: a text series name [`literal_series_name`]
/// quoted keeps its quotes only where the chart would otherwise read it as a reference or a
/// name (a label `Q1!A1` in a workbook with a sheet `Q1`), so it stays a label.
pub(crate) fn settle_literal_names(wb: &mut Workbook) {
    let unquoted = |t: &str| t.trim().strip_prefix('"').and_then(|q| q.strip_suffix('"')).map(|q| q.replace("\"\"", "\""));
    let mut changes: Vec<(usize, usize, usize, String)> = Vec::new();
    for (si, sh) in wb.sheets.iter().enumerate() {
        // A PivotChart's cached names stay quoted, as plotting them left them.
        for (ci, ch) in sh.charts.iter().enumerate().filter(|(_, ch)| ch.pivot.is_none()) {
            for (k, se) in ch.series.iter().enumerate() {
                if let Some(plain) = se.name.as_deref().and_then(unquoted)
                    && !reads_as_reference(wb, si, &plain)
                {
                    changes.push((si, ci, k, plain));
                }
            }
        }
    }
    for (si, ci, k, plain) in changes {
        if let Some(se) = wb.sheets.get_mut(si).and_then(|sh| std::sync::Arc::make_mut(sh).charts.get_mut(ci)).and_then(|ch| ch.series.get_mut(k)) {
            se.name = Some(plain);
        }
    }
    let mut sheets = (*wb.chart_sheets).clone();
    let mut any = false;
    for cs in sheets.iter_mut() {
        for se in cs.chart.series.iter_mut() {
            if let Some(plain) = se.name.as_deref().and_then(unquoted)
                && !(plain.trim().starts_with('=')
                    || plain.contains('!')
                    || wb.names.iter().any(|n| n.scope.is_none() && n.name.eq_ignore_ascii_case(plain.trim())))
            {
                se.name = Some(plain);
                any = true;
            }
        }
    }
    if any {
        wb.chart_sheets = std::sync::Arc::new(sheets);
    }
}

fn read_series(s: &El, budget: &mut ChartReadBudget) -> Series {
    let name = s.child("tx").and_then(|tx| {
        tx.path(&["strRef", "f"]).map(|f| chart_ref_from_file(&f.text)).or_else(|| tx.child("v").map(|v| literal_series_name(&v.text)))
    });
    let sp = s.child("spPr");
    let invert = bool_val(s, "invertIfNegative");
    let color = sp
        .and_then(|p| p.child("solidFill"))
        .and_then(dml_color)
        .or_else(|| sp.and_then(|p| p.path(&["ln", "solidFill"])).and_then(dml_color))
        .or_else(|| s.path(&["marker", "spPr", "solidFill"]).and_then(dml_color));
    Series {
        // ST_LineWidth: EMU, at most 20116800 (1584 pt).
        line_width: read_ln(s).1.map(|w| w.min(MAX_LINE_PT)),
        error_bars: read_series_error_bars(s),
        name,
        categories: data_ref_within(s.child("cat"), budget).or_else(|| data_ref_within(s.child("xVal"), budget)),
        values: data_ref_within(s.child("val"), budget).or_else(|| data_ref_within(s.child("yVal"), budget)).unwrap_or_default(),
        bubble_sizes: data_ref_within(s.child("bubbleSize"), budget),
        color,
        secondary: false,
        kind: None,
        quartiles: Default::default(),
        smooth: bool_val(s, "smooth"),
        trendlines: s.kids("trendline").filter_map(read_trendline).collect(),
        explosion: explosion_val(s).unwrap_or(0),
        bar_shape: s.child_val("shape").filter(|v| SHAPES.contains(v)).map(str::to_string),
        points: read_points(s, invert, series_point_count(s)),
        invert_if_negative: invert,
        invert_color: s
            .child("extLst")
            .into_iter()
            .flat_map(|l| l.kids("ext"))
            .find(|e| e.attr("uri").is_some_and(|u| u.eq_ignore_ascii_case(INVERT_EXT)))
            .and_then(|e| e.path(&["invertSolidFillFmt", "spPr", "solidFill"]))
            .and_then(dml_color),
        group_vary_colors: None,
        number_format: s
            .child("val")
            .or_else(|| s.child("yVal"))
            .filter(|v| v.child("numRef").is_none())
            .and_then(|v| v.path(&["numLit", "formatCode"]))
            .map(|c| c.text.trim())
            .filter(|c| !c.is_empty() && !c.eq_ignore_ascii_case("General"))
            .map(str::to_string),
        innermost_categories: false,
    }
}

/// The c14 extension holding the fill of inverted negative bars (`c14:invertSolidFillFmt`).
const INVERT_EXT: &str = "{6F2FDCE9-48DA-4B69-8628-5D25D57E5C99}";
/// Cap on point overrides kept per series (Excel writes one `c:dPt` per formatted point).
pub(crate) const MAX_POINT_FORMATS: usize = 4096;

const SYMBOLS: [(MarkerSymbol, &str); 11] = [
    (MarkerSymbol::Auto, "auto"),
    (MarkerSymbol::None, "none"),
    (MarkerSymbol::Circle, "circle"),
    (MarkerSymbol::Square, "square"),
    (MarkerSymbol::Diamond, "diamond"),
    (MarkerSymbol::Triangle, "triangle"),
    (MarkerSymbol::X, "x"),
    (MarkerSymbol::Star, "star"),
    (MarkerSymbol::Dot, "dot"),
    (MarkerSymbol::Dash, "dash"),
    (MarkerSymbol::Plus, "plus"),
];

/// Fill and line colours of an `spPr` (solid fills only).
fn sp_colors(sp: Option<&El>) -> (Option<Color>, Option<Color>) {
    (sp.and_then(|p| p.child("solidFill")).and_then(dml_color), sp.and_then(|p| p.path(&["ln", "solidFill"])).and_then(dml_color))
}

/// `<c:marker>` (ECMA-376 Part 1, 21.2.2.106); `None` when it sets nothing.
fn read_marker(m: &El) -> Option<MarkerFormat> {
    let symbol = m.child_val("symbol").and_then(|v| SYMBOLS.iter().find(|(_, n)| *n == v)).map(|(s, _)| *s).unwrap_or_default();
    let size = m.child("size").and_then(|c| c.attr_u32("val")).map(|v| v.clamp(2, 72) as u8);
    let (fill, line) = sp_colors(m.child("spPr"));
    let f = MarkerFormat { symbol, size, fill, line };
    (f != MarkerFormat::default()).then_some(f)
}

/// The point count of the series' cached data (`c:ptCount`), when the file has one.
fn series_point_count(s: &El) -> Option<u32> {
    ["val", "yVal", "cat", "xVal"].into_iter().find_map(|tag| {
        let data = s.child(tag)?;
        ["numRef", "strRef", "numLit", "strLit", "multiLvlStrRef"].into_iter().find_map(|kind| {
            let source = data.child(kind)?;
            let cache = source.child("numCache").or_else(|| source.child("strCache")).or_else(|| source.child("multiLvlStrCache")).unwrap_or(source);
            cache.child("ptCount")?.attr_u32("val")
        })
    })
}

/// The series' `<c:dPt>` overrides, sorted by index, one per index, capped. Points that set
/// nothing GridCraft models (Excel echoes the series' invertIfNegative into every bar point)
/// are dropped.
fn read_points(s: &El, series_invert: bool, point_count: Option<u32>) -> Vec<DataPoint> {
    // The cap counts distinct point indices, so repeated `dPt` entries for one index can't use it up.
    // The first entry for an index wins.
    let mut seen = std::collections::HashSet::new();
    let mut out: Vec<DataPoint> = Vec::new();
    for d in s.kids("dPt") {
        let Some(index) = d.child("idx").and_then(|i| i.attr_u32("val")) else { continue };
        if point_count.is_some_and(|n| index >= n) {
            continue;
        }
        let (fill, line) = sp_colors(d.child("spPr"));
        let p = DataPoint {
            index,
            fill,
            line,
            marker: d.child("marker").and_then(read_marker),
            explosion: explosion_val(d),
            invert_if_negative: d.child("invertIfNegative").map(|c| c.flag("val", true)).filter(|v| *v != series_invert),
        };
        if p == (DataPoint { index, ..Default::default() }) || seen.contains(&index) {
            continue;
        }
        if seen.len() >= MAX_POINT_FORMATS {
            break;
        }
        seen.insert(index);
        out.push(p);
    }
    out.sort_by_key(|p| p.index);
    out
}

/// `c:explosion` (ECMA-376 Part 1, 21.2.2.61): percent of the radius, clamped to the UI maximum.
fn explosion_val(e: &El) -> Option<u32> {
    let v = e.child_val("explosion")?.trim();
    // Digits beyond u32 still mean "very far out": clamp rather than drop.
    let n = v.parse::<u64>().ok().or_else(|| (!v.is_empty() && v.bytes().all(|b| b.is_ascii_digit())).then_some(u64::MAX))?;
    Some(u32::try_from(n.min(u64::from(Series::MAX_EXPLOSION))).unwrap_or(Series::MAX_EXPLOSION))
}

pub(crate) const DASHES: [(LineDash, &str); 11] = [
    (LineDash::Solid, "solid"),
    (LineDash::Dot, "dot"),
    (LineDash::Dash, "dash"),
    (LineDash::LgDash, "lgDash"),
    (LineDash::DashDot, "dashDot"),
    (LineDash::LgDashDot, "lgDashDot"),
    (LineDash::LgDashDotDot, "lgDashDotDot"),
    (LineDash::SysDash, "sysDash"),
    (LineDash::SysDot, "sysDot"),
    (LineDash::SysDashDot, "sysDashDot"),
    (LineDash::SysDashDotDot, "sysDashDotDot"),
];

const EMU_PER_PT: f64 = 12_700.0;

/// A `CT_Boolean` child (`val` defaults to true).
fn bool_val(e: &El, tag: &str) -> bool {
    e.child(tag).is_some_and(|c| c.flag("val", true))
}

fn f64_val(e: &El, tag: &str) -> Option<f64> {
    e.child(tag).and_then(|c| c.attr_f64("val"))
}

/// `<c:trendline>` (ECMA-376 Part 1, 21.2.2.211). Unknown types are dropped.
fn read_trendline(t: &El) -> Option<Trendline> {
    let kind = match t.child_val("trendlineType").unwrap_or("linear") {
        "linear" => TrendlineKind::Linear,
        "exp" => TrendlineKind::Exponential,
        "log" => TrendlineKind::Logarithmic,
        "power" => TrendlineKind::Power,
        "poly" => TrendlineKind::Polynomial(t.child_val("order").and_then(|v| v.trim().parse::<u8>().ok()).unwrap_or(2).clamp(2, 6)),
        "movingAvg" => TrendlineKind::MovingAverage(t.child_val("period").and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(2).clamp(2, 255)),
        _ => return None,
    };
    let (color, width, dash) = read_ln(t);
    Some(Trendline {
        kind,
        name: t.child("name").map(|n| n.text.clone()),
        forward: Trendline::clamp_forecast(f64_val(t, "forward").unwrap_or(0.0)),
        backward: Trendline::clamp_forecast(f64_val(t, "backward").unwrap_or(0.0)),
        intercept: f64_val(t, "intercept"),
        display_equation: bool_val(t, "dispEq"),
        display_r_squared: bool_val(t, "dispRSqr"),
        color,
        width,
        dash,
        label_format: t.path(&["trendlineLbl", "numFmt"]).and_then(|f| {
            let code = f.attr("formatCode")?;
            let source_linked = f.attr_bool("sourceLinked").unwrap_or(false);
            (source_linked || !code.eq_ignore_ascii_case("General")).then(|| TrendlineLabelFormat { code: code.to_string(), source_linked })
        }),
    })
}

/// Colour, width (points) and preset dash of an element's `c:spPr/a:ln`.
fn read_ln(e: &El) -> (Option<Color>, Option<f32>, Option<LineDash>) {
    let ln = e.path(&["spPr", "ln"]);
    (
        ln.and_then(|l| l.child("solidFill")).and_then(dml_color),
        ln.and_then(|l| l.attr_f64("w")).map(|w| (w / EMU_PER_PT) as f32).filter(|w| w.is_finite() && *w >= 0.0),
        ln.and_then(|l| l.child("prstDash")).and_then(|d| d.attr("val")).and_then(|v| DASHES.iter().find(|(_, n)| *n == v).map(|(d, _)| *d)),
    )
}

/// A series' `<c:errBars>`: at most one set per direction (the first wins); unknown value
/// types are dropped.
fn read_series_error_bars(s: &El) -> Vec<ErrorBars> {
    let mut out: Vec<ErrorBars> = Vec::new();
    for e in s.kids("errBars").filter_map(read_error_bars) {
        if !out.iter().any(|o| o.direction == e.direction) {
            out.push(e);
        }
    }
    out
}

/// `c:val` when a file leaves it out (ECMA-376 Part 1, 21.2.2.224: default 1).
const DEFAULT_ERR_VAL: f64 = 1.0;

/// `<c:errBars>` (ECMA-376 Part 1, 21.2.2.55).
fn read_error_bars(e: &El) -> Option<ErrorBars> {
    let val = f64_val(e, "val").filter(|v| v.is_finite()).unwrap_or(DEFAULT_ERR_VAL);
    let amount = match e.child_val("errValType").unwrap_or("fixedVal") {
        "fixedVal" => ErrorAmount::Fixed(val),
        "percentage" => ErrorAmount::Percentage(val),
        "stdDev" => ErrorAmount::StdDev(val),
        "stdErr" => ErrorAmount::StdErr,
        "cust" => ErrorAmount::Custom { plus: data_ref(e.child("plus")), minus: data_ref(e.child("minus")) },
        _ => return None,
    };
    let (color, width, dash) = read_ln(e);
    Some(ErrorBars {
        direction: if e.child_val("errDir") == Some("x") { ErrorBarDirection::X } else { ErrorBarDirection::Y },
        sides: match e.child_val("errBarType") {
            Some("plus") => ErrorBarSides::Plus,
            Some("minus") => ErrorBarSides::Minus,
            _ => ErrorBarSides::Both,
        },
        amount,
        no_end_cap: bool_val(e, "noEndCap"),
        color,
        width,
        dash,
    })
}

fn rich_title(t: &El) -> Option<String> {
    let tx = t.child("tx")?;
    if let Some(rich) = tx.child("rich") {
        let paras: Vec<String> =
            rich.kids("p").map(|p| p.kids("r").filter_map(|r| r.child("t")).map(|t| t.text.as_str()).collect::<String>()).collect();
        let s = paras.join("\n");
        return if s.is_empty() { None } else { Some(s) };
    }
    if let Some(sr) = tx.child("strRef") {
        if let Some(v) = sr.path(&["strCache", "pt", "v"]) {
            return Some(v.text.clone());
        }
        return sr.child("f").map(|f| f.text.trim().to_string());
    }
    None
}

/// The 3-D settings of a single `c:*3DChart` group: the chart's `c:view3D` (each value kept only
/// when present and inside its schema range), the group's `gapDepth` and `shape`, whether the
/// series stand in depth (a real third axis id with a `c:serAx`).
fn read_3d(chart: &El, plot: &El, g: &El) -> Option<Chart3d> {
    if !matches!(g.name.as_str(), "bar3DChart" | "line3DChart" | "area3DChart" | "pie3DChart") {
        return None;
    }
    let view = chart.child("view3D");
    let int = |tag: &str| view.and_then(|v| v.child_val(tag)).and_then(|v| v.trim().trim_end_matches('%').parse::<i64>().ok());
    let in_range = |tag: &str, lo: i64, hi: i64| int(tag).filter(|v| (lo..=hi).contains(v));
    let third_axis = axis_ids(g).get(2).is_some_and(|id| id.trim() != "0");
    let series_in_depth = match g.name.as_str() {
        "line3DChart" => true,
        "bar3DChart" | "area3DChart" => third_axis && plot.child("serAx").is_some() && g.child_val("grouping").is_none_or(|v| v == "standard"),
        _ => false,
    };
    Some(Chart3d {
        rot_x: in_range("rotX", -90, 90).and_then(|v| i16::try_from(v).ok()),
        h_percent: in_range("hPercent", 5, 500).and_then(|v| u16::try_from(v).ok()),
        rot_y: in_range("rotY", 0, 360).and_then(|v| u16::try_from(v).ok()),
        depth_percent: in_range("depthPercent", 20, 2000).and_then(|v| u16::try_from(v).ok()),
        right_angle_axes: view.and_then(|v| v.child("rAngAx")).map(|r| r.flag("val", true)),
        perspective: in_range("perspective", 0, 240).and_then(|v| u8::try_from(v).ok()),
        gap_depth: g.child_val("gapDepth").and_then(|v| v.trim().trim_end_matches('%').parse::<u16>().ok()).filter(|v| *v <= 500),
        shape: g.child_val("shape").filter(|v| SHAPES.contains(v)).map(str::to_string),
        series_in_depth,
    })
}

/// `ST_Shape` values.
const SHAPES: [&str; 6] = ["box", "cylinder", "cone", "coneToMax", "pyramid", "pyramidToMax"];

fn axis_ids(g: &El) -> Vec<String> {
    g.kids("axId").filter_map(|a| a.attr("val")).map(str::to_string).collect()
}

/// A chart group's `c:varyColors` (§21.2.2.227). An absent one is on (the CT_Boolean default;
/// Excel draws it so). `None` for stock and surface groups, whose schema has none.
fn group_vary_colors(g: &El) -> Option<bool> {
    let schema_has = !matches!(g.name.as_str(), "stockChart" | "surfaceChart" | "surface3DChart");
    schema_has.then(|| g.child("varyColors").is_none_or(|v| v.flag("val", true)))
}

#[cfg(test)]
thread_local! {
    /// Value axes visited while finding a chart's primary axis pair (tests check the lookup stays linear).
    pub(crate) static VAL_AXIS_VISITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The kind series `s` of group `g` (of kind `gk`) is drawn as: a line keeps its own markers
/// (`c:marker/c:symbol none` is a plain line) and a scatter its own lines (an `a:ln` without
/// fill is markers only); every other series is its group's kind.
fn ser_kind(g: &El, gk: ChartKind, s: &El) -> ChartKind {
    match gk {
        ChartKind::Line | ChartKind::LineMarkers if g.name == "lineChart" => {
            let group_markers = g.child_val("marker").is_none_or(|v| v == "1" || v == "true");
            let none = s.path(&["marker", "symbol"]).and_then(|m| m.attr("val")) == Some("none");
            if !group_markers || none { ChartKind::Line } else { ChartKind::LineMarkers }
        }
        ChartKind::LineStacked100 | ChartKind::LineStacked100Markers if g.name == "lineChart" => {
            let group_markers = g.child_val("marker").is_none_or(|v| v == "1" || v == "true");
            let none = s.path(&["marker", "symbol"]).and_then(|m| m.attr("val")) == Some("none");
            if !group_markers || none { ChartKind::LineStacked100 } else { ChartKind::LineStacked100Markers }
        }
        ChartKind::Scatter | ChartKind::ScatterLines => {
            let no_line = s.path(&["spPr", "ln"]).is_some_and(|l| l.child("noFill").is_some());
            if g.child_val("scatterStyle") == Some("marker") || no_line { ChartKind::Scatter } else { ChartKind::ScatterLines }
        }
        k => k,
    }
}

/// Whether an axis element is deleted (`c:delete`, a CT_Boolean whose absence means shown).
fn axis_deleted(a: &El) -> bool {
    a.child("delete").is_some_and(|d| d.flag("val", true))
}

/// The axis of one of `tags` for a chart: the one with id `id` when it is shown, else the first
/// shown axis of those tags, else the one with id `id`, else the first of those tags.
fn pick_axis<'a>(plot: &'a El, by_id: &std::collections::HashMap<&str, &'a El>, tags: &[&str], id: Option<&str>) -> Option<&'a El> {
    let own = id.and_then(|i| by_id.get(i).copied()).filter(|a| tags.contains(&a.name.as_str()));
    let of_tags = || plot.children.iter().filter(|a| tags.contains(&a.name.as_str()));
    own.filter(|a| !axis_deleted(a)).or_else(|| of_tags().find(|a| !axis_deleted(a))).or(own).or_else(|| of_tags().next())
}

/// Whether every kind is a pie or a doughnut (and there is one): a combination of such
/// groups has no axes, so each keeps its own group instead of the combo's columns.
fn is_round_only(kinds: &[ChartKind]) -> bool {
    !kinds.is_empty() && kinds.iter().all(|k| matches!(k, ChartKind::Pie | ChartKind::Doughnut))
}

/// The chart style (1-48, ECMA-376 Part 1, 21.2.2.196). Excel 2010 and later save it inside
/// markup compatibility (ECMA-376 Part 3): `mc:Choice` holds `c14:style` (the style plus 100)
/// and `mc:Fallback` the plain `c:style`. An out-of-range candidate gives way to the next one;
/// none gives Excel's default, 2.
fn chart_style(root: &El) -> u32 {
    let valid = |v: Option<u32>| v.filter(|s| (1..=48).contains(s));
    let val = |e: &El, path: &[&str]| e.path(path).and_then(|s| s.attr("val")).and_then(|v| v.trim().parse::<u32>().ok());
    valid(val(root, &["style"]))
        .or_else(|| root.kids("AlternateContent").find_map(|ac| valid(val(ac, &["Fallback", "style"]))))
        .or_else(|| root.kids("AlternateContent").find_map(|ac| valid(val(ac, &["Choice", "style"]).and_then(|v| v.checked_sub(100)))))
        .unwrap_or(2)
}

/// A chart part (see [`read_chart_with_budget`]).
#[cfg(test)]
pub fn read_chart(root: &El) -> Option<Chart> {
    let mut budget = ChartReadBudget::new();
    read_chart_with_budget(root, &mut budget).map(|(ch, _)| ch)
}

/// One series as read: its `c:order`, the series, its group's kind, the group's vary-colors flag
/// and its PivotChart cache.
type ReadSeries = (u64, Series, ChartKind, Option<bool>, Option<PivotSeriesCache>);

/// A chart part, with the cached points of each series when it is a PivotChart (empty
/// otherwise); `budget` bounds the cached points kept across the workbook.
pub(crate) fn read_chart_with_budget(root: &El, budget: &mut ChartReadBudget) -> Option<(Chart, Vec<PivotSeriesCache>)> {
    let chart = root.child("chart")?;
    let pivot = root.path(&["pivotSource", "name"]).map(|n| strip_book(n.text.trim()).to_string()).filter(|n| !n.is_empty());
    let plot = chart.child("plotArea")?;
    let all_groups: Vec<(&El, ChartKind)> = plot.children.iter().filter_map(|g| group_kind(g).map(|k| (g, k))).collect();
    let (_, empty_kind) = *all_groups.first()?;
    // Empty groups (another writer may leave one) count only when no group has series.
    let with_series: Vec<(&El, ChartKind)> = all_groups.iter().filter(|(g, _)| g.kids("ser").next().is_some()).copied().collect();
    let groups = if with_series.is_empty() { all_groups } else { with_series };
    let (first, first_kind) = *groups.first()?;
    // Every axis by id, built once; a value axis's side decides the primary pair.
    let mut by_id: std::collections::HashMap<&str, &El> = std::collections::HashMap::new();
    for a in &plot.children {
        if !matches!(a.name.as_str(), "catAx" | "valAx" | "dateAx" | "serAx") {
            continue;
        }
        if a.name == "valAx" {
            #[cfg(test)]
            VAL_AXIS_VISITS.with(|v| v.set(v.get() + 1));
        }
        if let Some(id) = a.child_val("axId") {
            by_id.entry(id).or_insert(a);
        }
    }
    // The primary pair: the group whose value axis (its second axis id) is on the left or bottom.
    let on_primary_side = |g: &El| {
        g.kids("axId")
            .nth(1)
            .and_then(|a| a.attr("val"))
            .and_then(|id| by_id.get(id))
            .is_some_and(|a| a.name == "valAx" && matches!(a.child_val("axPos"), Some("l") | Some("b")))
    };
    let (primary_g, primary_kind) = groups.iter().find(|(g, _)| on_primary_side(g)).copied().unwrap_or((first, first_kind));
    let primary_axes = axis_ids(primary_g);
    let mut read: Vec<ReadSeries> = vec![];
    for (g, k) in &groups {
        let vary = group_vary_colors(g);
        let ids = axis_ids(g);
        let secondary = !ids.is_empty() && ids != primary_axes;
        for s in g.kids("ser") {
            let mut ser = read_series(s, budget);
            ser.secondary = secondary;
            let pos = read.len() as u64;
            let order = s.child_val("order").and_then(|v| v.trim().parse::<u32>().ok()).map_or(u64::from(u32::MAX) + pos, u64::from);
            // A PivotChart's series keep their cached points, sorted with them below.
            let cache = pivot.is_some().then(|| pivot_series_cache(s, budget));
            read.push((order, ser, ser_kind(g, *k, s), vary, cache));
        }
    }
    read.sort_by_key(|(o, ..)| *o);
    let drawn: Vec<ChartKind> = read.iter().map(|(_, _, k, ..)| *k).collect();
    let varies: Vec<Option<bool>> = read.iter().map(|(_, _, _, v, _)| *v).collect();
    let mut caches = Vec::new();
    let series: Vec<Series> = read
        .into_iter()
        .map(|(_, s, _, _, cache)| {
            caches.extend(cache);
            s
        })
        .collect();
    let show_val = |e: &El| e.child("dLbls").is_some_and(|d| bool_val(d, "showVal"));
    let data_labels = groups.iter().any(|(g, _)| show_val(g) || g.kids("ser").any(show_val));
    let val_axes: Vec<&El> = plot.kids("valAx").collect();
    let ids: Vec<&str> = primary_axes.iter().map(String::as_str).collect();
    let scatter = matches!(primary_kind, ChartKind::Scatter | ChartKind::ScatterLines | ChartKind::Bubble);
    let (x_ax, y_ax) = if scatter {
        let pos = |sides: [&str; 2]| val_axes.iter().find(|a| a.child_val("axPos").is_some_and(|p| sides.contains(&p))).copied();
        let x = ids.first().and_then(|i| by_id.get(i).copied()).filter(|a| a.name == "valAx").or_else(|| pos(["b", "t"]));
        let y = ids.get(1).and_then(|i| by_id.get(i).copied()).filter(|a| a.name == "valAx").or_else(|| pos(["l", "r"]));
        (x, y)
    } else {
        (pick_axis(plot, &by_id, &["catAx", "dateAx"], ids.first().copied()), pick_axis(plot, &by_id, &["valAx"], ids.get(1).copied()))
    };
    let cat_ax = if scatter { None } else { x_ax };
    let legend = match chart.child("legend") {
        None => LegendPos::None,
        Some(l) => match l.child_val("legendPos").unwrap_or("r") {
            "b" => LegendPos::Bottom,
            "t" => LegendPos::Top,
            "l" => LegendPos::Left,
            _ => LegendPos::Right,
        },
    };
    let doughnut = plot.child("doughnutChart");
    let hole_size = doughnut.and_then(|g| g.child_val("holeSize")).and_then(|v| v.trim().parse::<u8>().ok()).unwrap_or(75).clamp(10, 90);
    let first_slice_angle =
        plot.child("pieChart").or(doughnut).and_then(|g| g.child_val("firstSliceAng")).and_then(|v| v.trim().parse::<u16>().ok()).unwrap_or(0) % 360;
    // The primary group of one of these kinds: no axis ids, or the primary axes.
    let primary_group = |names: &[&str], child: &str| {
        groups
            .iter()
            .find(|(g, _)| {
                names.contains(&g.name.as_str()) && {
                    let ids = axis_ids(g);
                    ids.is_empty() || ids == primary_axes
                }
            })
            .and_then(|(g, _)| g.child(child))
    };
    // CT_ChartLines: an optional spPr with the line; empty is the default line.
    let chart_lines = |e: &El| {
        let (color, width, dash) = read_ln(e);
        ChartLines { color, width, dash }
    };
    let mut ch = Chart {
        // Bars and lines are kept on the primary group only: they are drawn and written there.
        up_down_bars: primary_group(&["lineChart", "stockChart"], "upDownBars").map(up_down::read_up_down_bars),
        drop_lines: primary_group(&["lineChart", "areaChart", "stockChart"], "dropLines").map(chart_lines),
        hi_low_lines: primary_group(&["lineChart", "stockChart"], "hiLowLines").map(chart_lines),
        // CT_Boolean: an absent element, or one without `val`, means rounded (§21.2.2.156).
        rounded_corners: root.child("roundedCorners").is_none_or(|e| e.flag("val", true)),
        lang: root.child_val("lang").map(str::trim).filter(|l| !l.is_empty()).map(str::to_string),
        alt: String::new(),
        theme_override: None,
        hidden: false,
        no_print: false,
        unlocked: false,
        alt_title: String::new(),
        id: 0,
        kind: empty_kind,
        anchor: Default::default(),
        // No `<c:title>`: an automatic title (a lone series' name), unless the file deleted it.
        title: match chart.child("title") {
            Some(t) => rich_title(t),
            None if chart.child("autoTitleDeleted").is_some_and(|d| d.flag("val", true)) => Some(String::new()),
            None => None,
        },
        series,
        legend,
        data_labels,
        data_table: plot.child("dTable").map(|t| gridcraft_model::ChartDataTable {
            show_keys: bool_val(t, "showKeys"),
            horizontal_border: bool_val(t, "showHorzBorder"),
            vertical_border: bool_val(t, "showVertBorder"),
            outline: bool_val(t, "showOutline"),
        }),
        gridlines: val_axes.iter().any(|a| a.child("majorGridlines").is_some()),
        style: chart_style(root),
        hole_size,
        first_slice_angle,
        x_title: x_ax.and_then(|a| a.child("title")).and_then(rich_title),
        y_title: y_ax.and_then(|a| a.child("title")).and_then(rich_title),
        source: None,
        by_rows: false,
        pivot,
        of_pie: plot.child("ofPieChart").map(read_of_pie),
        scale: ChartScale {
            x: if scatter { x_ax.map(read_scale).unwrap_or_default() } else { AxisScale::default() },
            y: y_ax.map(read_scale).unwrap_or_default(),
            cat_crosses: if scatter { AxisCrosses::AutoZero } else { cat_ax.map(read_crosses).unwrap_or_default() },
            date_axis: if scatter { None } else { cat_ax.filter(|a| a.name == "dateAx").map(read_date_axis) },
            tick_label_skip: if scatter { None } else { plot.child("catAx").and_then(|a| read_skip(a, "tickLblSkip")) },
            tick_mark_skip: if scatter { None } else { plot.child("catAx").and_then(|a| read_skip(a, "tickMarkSkip")) },
            cat_reverse: !scatter
                && cat_ax.and_then(|a| a.child("scaling")).and_then(|sc| sc.child_val("orientation")).map(str::trim) == Some("maxMin"),
        },
        view_3d: if groups.len() == 1 { read_3d(chart, plot, first) } else { None },
        print_settings: root.child("printSettings").map(read_print_settings),
        // `c:plotVisOnly` (§21.2.2.143, a CT_Boolean: no `val` is true) off shows hidden cells.
        show_hidden_data: chart.child("plotVisOnly").is_some_and(|e| !e.flag("val", true)),
        // Only a value other than the kind's default is kept.
        vary_colors: group_vary_colors(first).filter(|v| *v != Chart::default_vary_colors(first_kind)),
    };
    ch.set_drawn_kinds(&drawn, empty_kind);
    // Pie and doughnut groups drawn over each other (no axes) keep their own kinds.
    if ch.kind == ChartKind::Combo && is_round_only(&drawn) {
        for (s, k) in ch.series.iter_mut().zip(&drawn) {
            s.kind = Some(*k);
        }
    }
    if ch.kind == ChartKind::Combo {
        // Every series of a combo chart keeps its group's varyColors.
        for (s, v) in ch.series.iter_mut().zip(varies) {
            s.group_vary_colors = v;
        }
    }
    Some((ch, caches))
}

/// A chart's `c:printSettings` (§21.2.2.149). Damaged values are dropped, never an error.
fn read_print_settings(ps: &El) -> gridcraft_model::ChartPrintSettings {
    let header_footer = ps.child("headerFooter").map(|h| {
        let text = |name: &str| h.child(name).map(|e| e.text.clone());
        gridcraft_model::ChartHeaderFooter {
            align_with_margins: h.attr_bool("alignWithMargins"),
            different_odd_even: h.attr_bool("differentOddEven"),
            different_first: h.attr_bool("differentFirst"),
            odd_header: text("oddHeader"),
            odd_footer: text("oddFooter"),
            even_header: text("evenHeader"),
            even_footer: text("evenFooter"),
            first_header: text("firstHeader"),
            first_footer: text("firstFooter"),
        }
    });
    // All six margins are required (§21.2.2.133); any missing or damaged one leaves them unknown.
    let margins = ps
        .child("pageMargins")
        .and_then(|m| Some([m.attr_f64("l")?, m.attr_f64("r")?, m.attr_f64("t")?, m.attr_f64("b")?, m.attr_f64("header")?, m.attr_f64("footer")?]));
    let page_setup = ps.child("pageSetup").map(|p| {
        let int = |k: &str| p.attr(k).and_then(|v| v.trim().parse::<i32>().ok());
        gridcraft_model::ChartPageSetup {
            paper_size: p.attr_u32("paperSize"),
            paper_height: p.attr("paperHeight").map(str::to_string),
            paper_width: p.attr("paperWidth").map(str::to_string),
            first_page_number: p.attr_u32("firstPageNumber"),
            orientation: p.attr("orientation").map(str::trim).filter(|o| matches!(*o, "default" | "portrait" | "landscape")).map(str::to_string),
            black_and_white: p.attr_bool("blackAndWhite"),
            draft: p.attr_bool("draft"),
            use_first_page_number: p.attr_bool("useFirstPageNumber"),
            horizontal_dpi: int("horizontalDpi"),
            vertical_dpi: int("verticalDpi"),
            copies: p.attr_u32("copies"),
        }
    });
    gridcraft_model::ChartPrintSettings { header_footer, margins, page_setup }
}

/// Puts `c:printSettings` just before the closing `</c:chartSpace>`: it follows `c:chart`
/// (CT_ChartSpace order, §21.2.2.29). Nothing is written for a chart that had none.
fn insert_print_settings(s: &mut String, ps: Option<&gridcraft_model::ChartPrintSettings>) {
    const CLOSE: &str = "</c:chartSpace>";
    if let Some(ps) = ps
        && let Some(body) = s.strip_suffix(CLOSE)
    {
        let len = body.len();
        s.truncate(len);
        write_print_settings(s, ps);
        s.push_str(CLOSE);
    }
}

/// A margin as Excel writes it: 15 significant digits when they give the value back, else 17
/// (so `0.7` stays `0.7` and `0.75000000000000033` stays as read).
fn margin_num(n: f64) -> String {
    for digits in [15usize, 17] {
        let e = format!("{:.*e}", digits - 1, n);
        if (digits == 17 || e.parse::<f64>().ok() == Some(n))
            && let Some(plain) = plain_decimal(&e)
        {
            return plain;
        }
    }
    crate::xml::num(n)
}

/// `d.ddde±x` as a plain decimal without trailing zeros; `None` for very large or small exponents.
fn plain_decimal(e: &str) -> Option<String> {
    let (mant, exp) = e.split_once('e')?;
    let exp: i32 = exp.parse().ok()?;
    if !(-20..=20).contains(&exp) {
        return None;
    }
    let neg = mant.starts_with('-');
    let digits: Vec<char> = mant.chars().filter(char::is_ascii_digit).collect();
    let (mut int, mut frac) = (String::new(), String::new());
    if exp >= 0 {
        let split = usize::try_from(exp).ok()?.saturating_add(1);
        for (i, d) in digits.iter().enumerate() {
            if i < split { int.push(*d) } else { frac.push(*d) }
        }
        while int.len() < split {
            int.push('0');
        }
    } else {
        int.push('0');
        frac.extend(std::iter::repeat_n('0', usize::try_from(-exp - 1).ok()?));
        frac.extend(digits.iter());
    }
    let frac = frac.trim_end_matches('0');
    let mut out = String::new();
    if neg && (int.chars().any(|c| c != '0') || !frac.is_empty()) {
        out.push('-');
    }
    out.push_str(&int);
    if !frac.is_empty() {
        out.push('.');
        out.push_str(frac);
    }
    Some(out)
}

/// Writes `c:printSettings` (§21.2.2.149) in schema order: headerFooter, pageMargins, pageSetup.
fn write_print_settings(s: &mut String, ps: &gridcraft_model::ChartPrintSettings) {
    let b = |v: bool| if v { "1" } else { "0" };
    s.push_str("<c:printSettings>");
    if let Some(h) = &ps.header_footer {
        s.push_str("<c:headerFooter");
        for (k, v) in [("alignWithMargins", h.align_with_margins), ("differentOddEven", h.different_odd_even), ("differentFirst", h.different_first)]
        {
            if let Some(v) = v {
                let _ = write!(s, " {k}=\"{}\"", b(v));
            }
        }
        let texts = [
            ("oddHeader", &h.odd_header),
            ("oddFooter", &h.odd_footer),
            ("evenHeader", &h.even_header),
            ("evenFooter", &h.even_footer),
            ("firstHeader", &h.first_header),
            ("firstFooter", &h.first_footer),
        ];
        if texts.iter().all(|(_, t)| t.is_none()) {
            s.push_str("/>");
        } else {
            s.push('>');
            for (k, t) in texts {
                if let Some(t) = t {
                    let _ = write!(s, "<c:{k}>");
                    crate::xml::push_esc(s, t);
                    let _ = write!(s, "</c:{k}>");
                }
            }
            s.push_str("</c:headerFooter>");
        }
    }
    if let Some([l, r, t, bm, h, f]) = ps.margins {
        let n = margin_num;
        let _ = write!(s, "<c:pageMargins b=\"{}\" l=\"{}\" r=\"{}\" t=\"{}\" header=\"{}\" footer=\"{}\"/>", n(bm), n(l), n(r), n(t), n(h), n(f));
    }
    if let Some(p) = &ps.page_setup {
        s.push_str("<c:pageSetup");
        if let Some(v) = p.paper_size {
            let _ = write!(s, " paperSize=\"{v}\"");
        }
        for (k, v) in [("paperHeight", &p.paper_height), ("paperWidth", &p.paper_width)] {
            if let Some(v) = v {
                let _ = write!(s, " {k}=\"{}\"", crate::xml::esc_attr(v));
            }
        }
        if let Some(v) = p.first_page_number {
            let _ = write!(s, " firstPageNumber=\"{v}\"");
        }
        if let Some(v) = &p.orientation {
            let _ = write!(s, " orientation=\"{}\"", crate::xml::esc_attr(v));
        }
        for (k, v) in [("blackAndWhite", p.black_and_white), ("draft", p.draft), ("useFirstPageNumber", p.use_first_page_number)] {
            if let Some(v) = v {
                let _ = write!(s, " {k}=\"{}\"", b(v));
            }
        }
        for (k, v) in [("horizontalDpi", p.horizontal_dpi), ("verticalDpi", p.vertical_dpi)] {
            if let Some(v) = v {
                let _ = write!(s, " {k}=\"{v}\"");
            }
        }
        if let Some(v) = p.copies {
            let _ = write!(s, " copies=\"{v}\"");
        }
        s.push_str("/>");
    }
    s.push_str("</c:printSettings>");
}

/// The values `c:tickLblSkip` / `c:tickMarkSkip` may take (ST_Skip is >= 1; Excel's dialog stops at 31999).
const SKIP_RANGE: std::ops::RangeInclusive<u32> = 1..=31999;

/// A category axis's label or tick-mark interval; `None` when absent or outside [`SKIP_RANGE`].
fn read_skip(ax: &El, tag: &str) -> Option<u32> {
    ax.child_val(tag).and_then(|v| v.trim().parse::<u32>().ok()).filter(|v| SKIP_RANGE.contains(v))
}

/// Most points a custom split keeps (a hostile file could list millions).
const MAX_CUSTOM_SPLIT: usize = 4096;

/// The second plot of a `c:ofPieChart` (§21.2.2.126): gap width, split, second plot size and
/// series lines. Values outside the schema's ranges are clamped; a split without a usable
/// `splitPos` is automatic.
fn read_of_pie(g: &El) -> OfPie {
    let int = |name: &str| g.child_val(name).and_then(|v| v.trim().parse::<u32>().ok());
    let pos = g.child_val("splitPos").and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite());
    let split = match (g.child_val("splitType"), pos) {
        (Some("cust"), _) => OfPieSplit::Custom(
            g.child("custSplit")
                .map(|c| c.kids("secondPiePt").filter_map(|p| p.attr("val")?.trim().parse::<u32>().ok()).take(MAX_CUSTOM_SPLIT).collect())
                .unwrap_or_default(),
        ),
        (Some("pos"), Some(v)) => OfPieSplit::Position(v),
        (Some("val"), Some(v)) => OfPieSplit::Value(v),
        (Some("percent"), Some(v)) => OfPieSplit::Percent(v),
        _ => OfPieSplit::Auto,
    };
    OfPie {
        gap_width: int("gapWidth").unwrap_or(100).min(500) as u16,
        split,
        second_size: int("secondPieSize").unwrap_or(75).clamp(5, 200) as u16,
        series_lines: g.child("serLines").is_some(),
    }
}

/// A value axis's bounds, units, log base and orientation. Values that aren't finite, a log base
/// outside 2..=1000 and a minimum not below the maximum are dropped (left automatic).
fn read_scale(ax: &El) -> AxisScale {
    let num = |e: Option<&El>| e.and_then(|e| e.attr("val")).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite());
    let scaling = ax.child("scaling");
    let mut s = AxisScale {
        min: num(scaling.and_then(|x| x.child("min"))),
        max: num(scaling.and_then(|x| x.child("max"))),
        major_unit: num(ax.child("majorUnit")).filter(|u| *u > 0.0),
        minor_unit: num(ax.child("minorUnit")).filter(|u| *u > 0.0),
        log_base: num(scaling.and_then(|x| x.child("logBase"))).filter(|b| (2.0..=1000.0).contains(b)),
        reverse: scaling.and_then(|x| x.child_val("orientation")) == Some("maxMin"),
        display_units: ax.child("dispUnits").and_then(read_display_units),
        crosses: read_crosses(ax),
    };
    if let (Some(lo), Some(hi)) = (s.min, s.max)
        && lo >= hi
    {
        s.min = None;
        s.max = None;
    }
    s
}

/// A `c:dateAx`'s options (CT_DateAx, §21.2.2): values that aren't finite, units not above zero
/// and unknown time units are dropped; a minimum not below the maximum drops both.
fn read_date_axis(ax: &El) -> DateAxis {
    let num = |e: Option<&El>| e.and_then(|e| e.attr("val")).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite());
    let unit = |tag: &str| ax.child_val(tag).and_then(TimeUnit::from_token);
    let scaling = ax.child("scaling");
    let mut d = DateAxis {
        auto: bool_val(ax, "auto"),
        base_time_unit: unit("baseTimeUnit"),
        major_unit: num(ax.child("majorUnit")).filter(|u| *u > 0.0),
        major_time_unit: unit("majorTimeUnit"),
        minor_unit: num(ax.child("minorUnit")).filter(|u| *u > 0.0),
        minor_time_unit: unit("minorTimeUnit"),
        min: num(scaling.and_then(|x| x.child("min"))),
        max: num(scaling.and_then(|x| x.child("max"))),
        axis_ids: None,
    };
    let id = |tag: &str| ax.child_val(tag).and_then(|v| v.trim().parse::<u32>().ok()).filter(|v| *v != 0);
    if let (Some(a), Some(b)) = (id("axId"), id("crossAx"))
        && a != b
    {
        d.axis_ids = Some((a, b));
    }
    if let (Some(lo), Some(hi)) = (d.min, d.max)
        && lo >= hi
    {
        d.min = None;
        d.max = None;
    }
    d
}

/// Where an axis element crosses its `c:crossAx` (§21.2.2 `crosses` / `crossesAt`), in that
/// axis's units. A crossing that isn't a finite number is automatic.
fn read_crosses(ax: &El) -> AxisCrosses {
    if let Some(v) = ax.child("crossesAt").and_then(|e| e.attr("val")) {
        return v.trim().parse::<f64>().ok().filter(|v| v.is_finite()).map_or(AxisCrosses::AutoZero, AxisCrosses::At);
    }
    match ax.child_val("crosses") {
        Some("min") => AxisCrosses::Min,
        Some("max") => AxisCrosses::Max,
        _ => AxisCrosses::AutoZero,
    }
}

/// `c:dispUnits` (CT_DispUnits): a built-in unit (attribute default `thousands`) or a custom one
/// (dropped unless finite and positive); `c:dispUnitsLbl` shows the label.
fn read_display_units(d: &El) -> Option<DisplayUnits> {
    let unit = if let Some(b) = d.child("builtInUnit") {
        let name = b.attr("val").unwrap_or("thousands");
        DisplayUnit::BUILT_IN.iter().find(|(_, n)| *n == name).map(|(u, _)| *u)?
    } else {
        let f = d.child_val("custUnit")?.trim().parse::<f64>().ok().filter(|f| f.is_finite() && *f > 0.0)?;
        DisplayUnit::Custom(f)
    };
    Some(DisplayUnits { unit, show_label: d.child("dispUnitsLbl").is_some() })
}

// ---------------------------------------------------------------- writing

#[derive(Clone, Copy, PartialEq)]
enum G {
    Bar {
        bar: bool,
        grouping: &'static str,
        /// Written inside `c:bar3DChart`: series may carry their own `c:shape`.
        three_d: bool,
    },
    Line {
        /// `standard`, `stacked` or `percentStacked`.
        grouping: &'static str,
        markers: bool,
    },
    Pie,
    /// `c:ofPieChart`: bar of pie when `bar`, else pie of pie.
    OfPie {
        bar: bool,
    },
    Doughnut,
    Area {
        grouping: &'static str,
    },
    Scatter {
        lines: bool,
    },
    Bubble,
    Radar {
        filled: bool,
        markers: bool,
    },
    Stock,
    /// `c:surface3DChart` (`three_d`) or `c:surfaceChart` (contour).
    Surface {
        three_d: bool,
        wireframe: bool,
    },
}

fn group_for(k: ChartKind) -> G {
    match k {
        ChartKind::ColumnStacked => G::Bar { bar: false, grouping: "stacked", three_d: false },
        ChartKind::ColumnStacked100 => G::Bar { bar: false, grouping: "percentStacked", three_d: false },
        ChartKind::BarClustered => G::Bar { bar: true, grouping: "clustered", three_d: false },
        ChartKind::BarStacked => G::Bar { bar: true, grouping: "stacked", three_d: false },
        ChartKind::BarStacked100 => G::Bar { bar: true, grouping: "percentStacked", three_d: false },
        ChartKind::Line => G::Line { grouping: "standard", markers: false },
        ChartKind::LineMarkers => G::Line { grouping: "standard", markers: true },
        ChartKind::LineStacked => G::Line { grouping: "stacked", markers: false },
        ChartKind::LineStacked100 => G::Line { grouping: "percentStacked", markers: false },
        ChartKind::LineStacked100Markers => G::Line { grouping: "percentStacked", markers: true },
        ChartKind::Pie => G::Pie,
        ChartKind::PieOfPie => G::OfPie { bar: false },
        ChartKind::BarOfPie => G::OfPie { bar: true },
        ChartKind::Doughnut => G::Doughnut,
        ChartKind::Area => G::Area { grouping: "standard" },
        ChartKind::AreaStacked => G::Area { grouping: "stacked" },
        ChartKind::AreaStacked100 => G::Area { grouping: "percentStacked" },
        ChartKind::Scatter => G::Scatter { lines: false },
        ChartKind::ScatterLines => G::Scatter { lines: true },
        ChartKind::Bubble => G::Bubble,
        ChartKind::Radar => G::Radar { filled: false, markers: false },
        ChartKind::RadarMarkers => G::Radar { filled: false, markers: true },
        ChartKind::RadarFilled => G::Radar { filled: true, markers: false },
        ChartKind::Stock => G::Stock,
        ChartKind::Surface => G::Surface { three_d: true, wireframe: false },
        ChartKind::SurfaceWireframe => G::Surface { three_d: true, wireframe: true },
        ChartKind::Contour => G::Surface { three_d: false, wireframe: false },
        ChartKind::ContourWireframe => G::Surface { three_d: false, wireframe: true },
        // Combo charts start from clustered columns; chartex kinds have their own part.
        _ => G::Bar { bar: false, grouping: "clustered", three_d: false },
    }
}

const MAX_CACHE: u64 = 100_000;

/// The sheet and range a same-workbook reference (`Sheet1!$B$2:$B$9`) names.
fn ref_target(wb: &Workbook, sheet_idx: usize, f: &str) -> Option<(usize, RangeRef)> {
    let e = gridcraft_formula::parse(f).ok()?;
    let Expr::Ref(r) = e else { return None };
    let si = match &r.sheet {
        SheetSel::Current => sheet_idx,
        SheetSel::Named(n) => wb.sheet_index(n)?,
        SheetSel::Span(..) | SheetSel::Bang => return None,
    };
    Some((si, r.range()))
}

/// Names followed inside names (and `OFFSET` bases) before a series reference counts as
/// unresolvable, so that `A -> B -> A` ends.
const MAX_NAME_DEPTH: u32 = 8;

/// The sheet and range a series reference stands for: a plain reference, a defined name whose
/// formula is one (`Sheet1!$B$2:$B$9`), a name of a name (`Base`, `'My Sheet'!Base`), or
/// `OFFSET(ref_or_name, rows, cols[, height, width])` with literal numbers. `None` when that
/// takes a calculation (Excel recalculates such a name on open), the name is undefined or
/// the chain is too deep.
fn series_target(wb: &Workbook, sheet_idx: usize, f: &str) -> Option<(usize, RangeRef)> {
    let e = gridcraft_formula::parse(f.trim().trim_start_matches('=')).ok()?;
    expr_target(wb, sheet_idx, &e, 0)
}

fn expr_target(wb: &Workbook, sheet_idx: usize, e: &Expr, depth: u32) -> Option<(usize, RangeRef)> {
    if depth > MAX_NAME_DEPTH {
        return None;
    }
    match e {
        Expr::Paren(inner) => expr_target(wb, sheet_idx, inner, depth + 1),
        Expr::Ref(r) => {
            let si = match &r.sheet {
                SheetSel::Current => sheet_idx,
                SheetSel::Named(n) => wb.sheet_index(n)?,
                SheetSel::Span(..) | SheetSel::Bang => return None,
            };
            Some((si, r.range()))
        }
        Expr::Name(n) => {
            let (at, bare) = match n.rsplit_once('!') {
                Some((s, bare)) => (wb.sheet_index(s)?, bare),
                None => (sheet_idx, n.as_str()),
            };
            let def = wb.name(bare, at)?;
            let body = gridcraft_formula::parse(def.formula.trim().trim_start_matches('=')).ok()?;
            expr_target(wb, def.scope.unwrap_or(at), &body, depth + 1)
        }
        Expr::Call(fun, args) if fun == "OFFSET" && (3..=5).contains(&args.len()) => {
            let (si, base) = expr_target(wb, sheet_idx, args.first()?, depth + 1)?;
            // A literal whole number, or the default when the argument is left out.
            let lit = |i: usize, default: i64| -> Option<i64> {
                let n = match args.get(i) {
                    None | Some(Expr::Missing) => return Some(default),
                    Some(Expr::Number(n)) => *n,
                    Some(Expr::Unary(gridcraft_formula::UnOp::Neg, b)) => match b.as_ref() {
                        Expr::Number(n) => -n,
                        _ => return None,
                    },
                    Some(_) => return None,
                };
                (n.is_finite() && n.abs() < 1e9).then_some(n.trunc() as i64)
            };
            let (rows, cols) = (lit(1, 0)?, lit(2, 0)?);
            let (h, w) = (lit(3, i64::from(base.height()))?, lit(4, i64::from(base.width()))?);
            if h < 1 || w < 1 {
                return None;
            }
            let start = base.start.offset(rows, cols)?;
            let end = start.offset(h - 1, w - 1)?;
            Some((si, RangeRef::new(start, end)))
        }
        _ => None,
    }
}

/// Values of a same-workbook reference (`Sheet1!$B$2:$B$9`), row-major.
pub(crate) fn ref_values(wb: &Workbook, sheet_idx: usize, f: &str) -> Option<Vec<Value>> {
    range_values(wb, ref_target(wb, sheet_idx, f)?).map(|(v, _)| v)
}

/// Values of the cells a series reference stands for (names followed, [`series_target`]),
/// row-major, with the number format of the first cell for `<c:formatCode>`.
fn series_values(wb: &Workbook, sheet_idx: usize, f: &str) -> Option<(Vec<Value>, String)> {
    range_values(wb, series_target(wb, sheet_idx, f)?)
}

/// Values of `range` on sheet `si` and the number format code of its first cell.
fn range_values(wb: &Workbook, (si, mut range): (usize, RangeRef)) -> Option<(Vec<Value>, String)> {
    let sheet = wb.sheet(si)?;
    // Whole columns/rows: cut the far end at the used range. The start stays put, so point indices keep matching the reference.
    if let Some(u) = sheet.used_range() {
        if range.is_full_cols() {
            range.end.row = range.end.row.min(u.end.row.max(range.start.row));
        }
        if range.is_full_rows() {
            range.end.col = range.end.col.min(u.end.col.max(range.start.col));
        }
    }
    if range.count() > MAX_CACHE {
        return None;
    }
    let code = &wb.styles.get(sheet.style_id(range.start)).num_fmt.0;
    let code = if code.trim().is_empty() { "General".to_string() } else { code.to_string() };
    Some((range.iter().map(|c| sheet.value(c)).collect(), code))
}

fn is_ref(f: &str) -> bool {
    matches!(gridcraft_formula::parse(f), Ok(Expr::Ref(_)))
}

/// A chart reference that is a name: its sheet when qualified (`Sheet1!Sales`), the bare
/// name, and the definition formulas would find from sheet `si` (none when undefined). `None`
/// when it isn't a name, or names a sheet the workbook doesn't have.
fn chart_name<'a>(wb: &'a Workbook, si: usize, f: &str) -> Option<(Option<usize>, String, Option<&'a DefinedName>)> {
    let Ok(Expr::Name(n)) = gridcraft_formula::parse(f.trim()) else { return None };
    // The parser has already unquoted the sheet (`'Bob''s'!Name` → `Bob's!Name`, #2012): split
    // at the last `!` (`'a!b'!Name`) and keep the name as is (`' Sales '` keeps its spaces).
    match n.rsplit_once('!') {
        Some((s, bare)) => {
            let i = wb.sheet_index(s)?;
            Some((Some(i), bare.to_string(), wb.name(bare, i)))
        }
        None => {
            let def = wb.name(&n, si);
            Some((None, n, def))
        }
    }
}

/// A chart reference for `<c:f>`. Excel needs a name qualified there: with a bare `Name` it
/// draws the whole chart blank, with no repair prompt (observed in Excel for Windows,
/// Microsoft 365). A workbook-scoped name is written `[0]!Name`, as Excel writes it, a
/// sheet-scoped one `Sheet!Name`; an undefined name gets `[0]!`, as the file it came from had.
fn chart_ref_to_file(wb: &Workbook, si: usize, f: &str) -> String {
    let on_sheet = |i: usize, n: &str| wb.sheet(i).map(|sh| format!("{}!{n}", gridcraft_formula::quote_sheet(&sh.name)));
    match chart_name(wb, si, f) {
        Some((Some(i), n, _)) => on_sheet(i, &n).unwrap_or_else(|| crate::fmla::text_to_file(f)),
        Some((None, n, def)) => def.and_then(|d| d.scope).and_then(|i| on_sheet(i, &n)).unwrap_or_else(|| format!("{THIS_BOOK}{n}")),
        None => crate::fmla::text_to_file(f),
    }
}

/// A series name that refers to a defined name (as opposed to literal text that parses as one).
fn is_defined_name(wb: &Workbook, si: usize, f: &str) -> bool {
    chart_name(wb, si, f).is_some_and(|(_, _, d)| d.is_some())
}

/// The items of an array constant (`{1,"a";#N/A,2}`), row-major; nothing for anything else.
fn array_items(f: &str) -> Vec<Expr> {
    match gridcraft_formula::parse(f) {
        Ok(Expr::Array(rows)) => rows.into_iter().flatten().collect(),
        _ => Vec::new(),
    }
}

/// `fmt` is the format code saved with literal values (`numLit`); references save their cells'.
fn num_data(tag: &str, f: Option<&str>, fmt: Option<&str>, wb: &Workbook, si: usize) -> String {
    let f = f.unwrap_or("").trim();
    if f.is_empty() {
        return format!("<c:{tag}><c:numLit><c:ptCount val=\"0\"/></c:numLit></c:{tag}>");
    }
    if f.starts_with('{') {
        let items = array_items(f);
        let fmt = esc(fmt.unwrap_or("General"));
        let mut s = format!("<c:{tag}><c:numLit><c:formatCode>{fmt}</c:formatCode><c:ptCount val=\"{}\"/>", items.len());
        for (i, e) in items.iter().enumerate() {
            let n = match e {
                Expr::Number(n) => Some(*n),
                Expr::Unary(gridcraft_formula::UnOp::Neg, x) => match **x {
                    Expr::Number(n) => Some(-n),
                    _ => None,
                },
                _ => None,
            };
            // Anything else (`#N/A`, text) is a gap: its index is left out.
            if let Some(n) = n {
                let _ = write!(s, "<c:pt idx=\"{i}\"><c:v>{}</c:v></c:pt>", num(n));
            }
        }
        let _ = write!(s, "</c:numLit></c:{tag}>");
        return s;
    }
    let mut s = format!("<c:{tag}><c:numRef><c:f>{}</c:f>", esc(&chart_ref_to_file(wb, si, f)));
    if let Some((vals, code)) = series_values(wb, si, f) {
        let _ = write!(s, "<c:numCache><c:formatCode>{}</c:formatCode><c:ptCount val=\"{}\"/>", esc(&code), vals.len());
        for (i, v) in vals.iter().enumerate() {
            if let Value::Number(n) = v {
                let _ = write!(s, "<c:pt idx=\"{i}\"><c:v>{}</c:v></c:pt>", num(*n));
            }
        }
        s.push_str("</c:numCache>");
    }
    let _ = write!(s, "</c:numRef></c:{tag}>");
    s
}

/// Splits the inside of an array constant on `,` and `;` outside double quotes; inside quotes `""` is a literal quote.
/// Unquoted items are trimmed; quoted ones keep the text between the quotes and drop the spaces around them.
fn split_array_items(inner: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut in_quote = false;
    let mut chars = inner.chars().peekable();
    let finish = |cur: &mut String, quoted: &mut bool| {
        let text = std::mem::take(cur);
        let item = if *quoted { text } else { text.trim().to_string() };
        *quoted = false;
        item
    };
    while let Some(c) = chars.next() {
        match c {
            '"' if in_quote && chars.peek() == Some(&'"') => {
                cur.push('"');
                chars.next();
            }
            '"' => {
                if !quoted && cur.trim().is_empty() {
                    cur.clear();
                }
                in_quote = !in_quote;
                quoted = true;
            }
            ',' | ';' if !in_quote => items.push(finish(&mut cur, &mut quoted)),
            c if quoted && !in_quote && c.is_whitespace() => {}
            _ => cur.push(c),
        }
    }
    items.push(finish(&mut cur, &mut quoted));
    items
}

/// The text of a literal series name: a quoted formula literal (`"Sales ""East"""`) without its
/// quotes and with `""` read as `"`; bare text as is.
pub(crate) fn literal_text(n: &str) -> std::borrow::Cow<'_, str> {
    match n.trim().strip_prefix('"').and_then(|t| t.strip_suffix('"')) {
        Some(t) => t.replace("\"\"", "\"").into(),
        None => n.into(),
    }
}

fn str_data(tag: &str, f: &str, wb: &Workbook, si: usize) -> String {
    let f = f.trim();
    if f.starts_with('{') {
        let vals = split_array_items(f.trim_matches(|c| c == '{' || c == '}'));
        let mut s = format!("<c:{tag}><c:strLit><c:ptCount val=\"{}\"/>", vals.len());
        for (i, v) in vals.iter().enumerate() {
            let _ = write!(s, "<c:pt idx=\"{i}\"><c:v>{}</c:v></c:pt>", esc(v));
        }
        let _ = write!(s, "</c:strLit></c:{tag}>");
        return s;
    }
    let mut s = format!("<c:{tag}><c:strRef><c:f>{}</c:f>", esc(&chart_ref_to_file(wb, si, f)));
    if let Some((vals, _)) = series_values(wb, si, f) {
        let _ = write!(s, "<c:strCache><c:ptCount val=\"{}\"/>", vals.len());
        for (i, v) in vals.iter().enumerate() {
            if !v.is_empty() {
                let _ = write!(s, "<c:pt idx=\"{i}\"><c:v>{}</c:v></c:pt>", esc(&v.display()));
            }
        }
        s.push_str("</c:strCache>");
    }
    let _ = write!(s, "</c:strRef></c:{tag}>");
    s
}

/// `<c:cat>` of a series: a string reference, or a multi-level one (`multiLvlStrRef`) when the
/// category range has more columns than a column of values (or more rows than a row of values:
/// year beside month). Its cache lists the innermost level first, then each outer level with
/// only the cells that start a group, as Excel writes it.
/// Categories whose cells all hold numbers (dates included) are a number reference
/// (`numRef`/`numCache`), as Excel writes them; any text makes them a string reference.
fn cat_data(f: &str, values: &str, wb: &Workbook, si: usize) -> String {
    if let Some(s) = multi_level_cat(f.trim(), values, wb, si) {
        return s;
    }
    let numeric = series_values(wb, si, f).is_some_and(|(vals, _)| {
        vals.iter().any(|v| matches!(v, Value::Number(_))) && vals.iter().all(|v| v.is_empty() || matches!(v, Value::Number(_)))
    });
    if numeric { num_data("cat", Some(f), None, wb, si) } else { str_data("cat", f, wb, si) }
}

fn multi_level_cat(f: &str, values: &str, wb: &Workbook, si: usize) -> Option<String> {
    let (sheet, range) = series_target(wb, si, f)?;
    let value_range = series_target(wb, si, values).map(|(_, r)| r);
    let levels = category_levels(&range, value_range.as_ref())?;
    if range.count() > MAX_CACHE {
        return None;
    }
    let sheet = wb.sheet(sheet)?;
    let (w, h) = (range.width() as usize, range.height() as usize);
    let text = |row: usize, col: usize| -> String {
        let v = range.start.offset(row as i64, col as i64).map(|c| sheet.value(c));
        v.filter(|v| !v.is_empty()).map(|v| v.display()).unwrap_or_default()
    };
    // The innermost level (nearest the values), then the outer ones.
    let (n, lvls): (usize, Vec<Vec<String>>) = if levels.by_columns {
        (h, (0..=levels.outer as usize).filter_map(|k| (w - 1).checked_sub(k)).map(|c| (0..h).map(|r| text(r, c)).collect()).collect())
    } else {
        (w, (0..=levels.outer as usize).filter_map(|k| (h - 1).checked_sub(k)).map(|r| (0..w).map(|c| text(r, c)).collect()).collect())
    };
    let mut s = format!("<c:cat><c:multiLvlStrRef><c:f>{}</c:f><c:multiLvlStrCache><c:ptCount val=\"{n}\"/>", esc(&chart_ref_to_file(wb, si, f)));
    for lvl in &lvls {
        s.push_str("<c:lvl>");
        for (i, v) in lvl.iter().enumerate() {
            if !v.is_empty() {
                let _ = write!(s, "<c:pt idx=\"{i}\"><c:v>{}</c:v></c:pt>", esc(v));
            }
        }
        s.push_str("</c:lvl>");
    }
    s.push_str("</c:multiLvlStrCache></c:multiLvlStrRef></c:cat>");
    Some(s)
}

/// The widest line DrawingML allows (ST_LineWidth, 20116800 EMU), in points.
const MAX_LINE_PT: f32 = 1584.0;

fn series_xml(s: &Series, idx: usize, g: G, wb: &Workbook, si: usize) -> String {
    let mut x = format!("<c:ser><c:idx val=\"{idx}\"/><c:order val=\"{idx}\"/>");
    if let Some(n) = &s.name {
        if is_ref(n) || is_defined_name(wb, si, n) {
            x.push_str(&str_data("tx", n, wb, si));
        } else {
            let _ = write!(x, "<c:tx><c:v>{}</c:v></c:tx>", esc(&literal_text(n)));
        }
    }
    let color = s.color.as_ref().and_then(|c: &Color| srgb(c, &wb.theme));
    // A filled radar series is a shape: its colour is the fill, like an area series.
    let line_like = matches!(g, G::Line { .. } | G::Radar { filled: false, .. } | G::Scatter { lines: true });
    // The series' own line width, else Excel's 2.25 pt.
    let ln_w = s.line_width.filter(|w| w.is_finite() && *w >= 0.0).map_or(28575, |w| (f64::from(w.min(MAX_LINE_PT)) * EMU_PER_PT).round() as i64);
    match (&color, line_like) {
        (Some(c), true) => {
            let _ = write!(x, "<c:spPr><a:ln w=\"{ln_w}\" cap=\"rnd\"><a:solidFill>{c}</a:solidFill><a:round/></a:ln></c:spPr>");
        }
        (None, true) if s.line_width.is_some() => {
            let _ = write!(x, "<c:spPr><a:ln w=\"{ln_w}\" cap=\"rnd\"><a:round/></a:ln></c:spPr>");
        }
        (Some(c), false) if g == (G::Scatter { lines: false }) => {
            let _ = write!(
                x,
                "<c:spPr><a:ln w=\"19050\"><a:noFill/></a:ln></c:spPr><c:marker><c:symbol val=\"circle\"/><c:size val=\"5\"/><c:spPr><a:solidFill>{c}</a:solidFill></c:spPr></c:marker>"
            );
        }
        (Some(c), false) => {
            let _ = write!(x, "<c:spPr><a:solidFill>{c}</a:solidFill></c:spPr>");
        }
        (None, _) if g == (G::Scatter { lines: false }) || g == G::Stock => x.push_str("<c:spPr><a:ln w=\"19050\"><a:noFill/></a:ln></c:spPr>"),
        _ => {}
    }
    match g {
        G::Bar { .. } | G::Bubble => {
            let _ = write!(x, "<c:invertIfNegative val=\"{}\"/>", s.invert_if_negative as u8);
        }
        G::Line { markers: false, .. } | G::Radar { filled: false, markers: false } | G::Scatter { lines: true } | G::Stock => {
            x.push_str("<c:marker><c:symbol val=\"none\"/></c:marker>")
        }
        _ => {}
    }
    // CT_PieSer: the series explosion comes before its dPt.
    if matches!(g, G::Pie | G::Doughnut) {
        let e = s.explosion.min(Series::MAX_EXPLOSION);
        if e > 0 {
            let _ = write!(x, "<c:explosion val=\"{e}\"/>");
        }
    }
    // Point overrides follow the series' spPr/invertIfNegative/marker/explosion and come before
    // dLbls and trendlines in every series type that has them. CT_SurfaceSer (§21.2.2.193) has
    // no dPt: writing one there makes Excel repair the file and drop the chart.
    if !matches!(g, G::Surface { .. }) {
        for p in s.points.iter().take(MAX_POINT_FORMATS) {
            x.push_str(&dpt_xml(p, g, s.invert_if_negative, wb));
        }
    }
    // Trendlines sit between dLbls and the data in CT_LineSer, CT_BarSer, CT_AreaSer,
    // CT_ScatterSer and CT_BubbleSer; pie, radar and surface series have none.
    if !matches!(g, G::Pie | G::OfPie { .. } | G::Doughnut | G::Radar { .. } | G::Surface { .. }) {
        for t in &s.trendlines {
            x.push_str(&trendline_xml(t, wb));
        }
        x.push_str(&series_error_bars_xml(s, g, wb, si));
    }
    match g {
        G::Scatter { .. } | G::Bubble => {
            if let Some(c) = &s.categories {
                x.push_str(&num_data("xVal", Some(c), None, wb, si));
            }
            x.push_str(&num_data("yVal", Some(&s.values), s.number_format.as_deref(), wb, si));
            if g == G::Bubble {
                x.push_str(&num_data("bubbleSize", s.bubble_sizes.as_deref().or(Some(&s.values)), None, wb, si));
                x.push_str("<c:bubble3D val=\"0\"/>");
            } else {
                let _ = write!(x, "<c:smooth val=\"{}\"/>", s.smooth as u8);
            }
        }
        _ => {
            if let Some(c) = &s.categories {
                x.push_str(&cat_data(c, &s.values, wb, si));
            }
            x.push_str(&num_data("val", Some(&s.values), s.number_format.as_deref(), wb, si));
            if matches!(g, G::Line { .. }) {
                let _ = write!(x, "<c:smooth val=\"{}\"/>", s.smooth as u8);
            }
        }
    }
    // CT_BarSer: `c:shape` follows `c:val`; only a 3-D bar group has one (Excel writes none flat).
    if let G::Bar { three_d: true, .. } = g
        && let Some(shape) = s.bar_shape.as_deref().filter(|v| SHAPES.contains(v))
    {
        let _ = write!(x, "<c:shape val=\"{shape}\"/>");
    }
    // Excel keeps the fill of inverted bars in a c14 extension, and only reads it when the
    // series has a fill of its own (white otherwise).
    if matches!(g, G::Bar { .. })
        && s.invert_if_negative
        && let Some(c) = s.color.as_ref().and_then(|_| srgb(&s.invert_color.unwrap_or(Color::Rgb(0xFF_FF_FF)), &wb.theme))
    {
        let _ = write!(
            x,
            "<c:extLst><c:ext uri=\"{INVERT_EXT}\" xmlns:c14=\"http://schemas.microsoft.com/office/drawing/2007/8/2/chart\"><c14:invertSolidFillFmt><c14:spPr><a:solidFill>{c}</a:solidFill></c14:spPr></c14:invertSolidFillFmt></c:ext></c:extLst>"
        );
    }
    x.push_str("</c:ser>");
    x
}

/// `<c:marker>` with children in schema order: symbol, size, spPr.
fn marker_xml(m: &MarkerFormat, wb: &Workbook) -> String {
    let mut x = String::from("<c:marker>");
    if let Some((_, n)) = SYMBOLS.iter().find(|(k, _)| *k == m.symbol).filter(|(k, _)| *k != MarkerSymbol::Auto) {
        let _ = write!(x, "<c:symbol val=\"{n}\"/>");
    }
    if let Some(sz) = m.size {
        let _ = write!(x, "<c:size val=\"{}\"/>", sz.clamp(2, 72));
    }
    let fill = m.fill.as_ref().and_then(|c| srgb(c, &wb.theme));
    let line = m.line.as_ref().and_then(|c| srgb(c, &wb.theme));
    if fill.is_some() || line.is_some() {
        x.push_str("<c:spPr>");
        if let Some(c) = fill {
            let _ = write!(x, "<a:solidFill>{c}</a:solidFill>");
        }
        if let Some(c) = line {
            let _ = write!(x, "<a:ln w=\"9525\"><a:solidFill>{c}</a:solidFill></a:ln>");
        }
        x.push_str("</c:spPr>");
    }
    x.push_str("</c:marker>");
    x
}

/// `<c:dPt>` with children in schema order: idx, invertIfNegative, marker, bubble3D,
/// explosion, spPr. Each series type gets only the children it allows.
fn dpt_xml(p: &DataPoint, g: G, series_invert: bool, wb: &Workbook) -> String {
    let mut x = format!("<c:dPt><c:idx val=\"{}\"/>", p.index);
    let line_like = matches!(g, G::Line { .. } | G::Scatter { .. } | G::Radar { .. } | G::Stock);
    if matches!(g, G::Bar { .. } | G::Bubble) {
        let _ = write!(x, "<c:invertIfNegative val=\"{}\"/>", p.invert_if_negative.unwrap_or(series_invert) as u8);
    }
    if line_like && let Some(m) = &p.marker {
        x.push_str(&marker_xml(m, wb));
    }
    x.push_str("<c:bubble3D val=\"0\"/>");
    if matches!(g, G::Pie | G::Doughnut | G::OfPie { .. })
        && let Some(e) = p.explosion
    {
        let _ = write!(x, "<c:explosion val=\"{}\"/>", e.min(Series::MAX_EXPLOSION));
    }
    // A line point's fill draws nothing in Excel but is kept, so a series written into another
    // group (combo charts) keeps it.
    let fill = p.fill.as_ref().and_then(|c| srgb(c, &wb.theme));
    let line = p.line.as_ref().and_then(|c| srgb(c, &wb.theme));
    if fill.is_some() || line.is_some() {
        x.push_str("<c:spPr>");
        if let Some(c) = fill {
            let _ = write!(x, "<a:solidFill>{c}</a:solidFill>");
        }
        if let Some(c) = line {
            // A line series' segment keeps the width GridCraft writes for the series.
            if line_like {
                let _ = write!(x, "<a:ln w=\"28575\" cap=\"rnd\"><a:solidFill>{c}</a:solidFill><a:round/></a:ln>");
            } else {
                let _ = write!(x, "<a:ln><a:solidFill>{c}</a:solidFill></a:ln>");
            }
        }
        x.push_str("</c:spPr>");
    }
    x.push_str("</c:dPt>");
    x
}

/// `<c:trendline>` with children in schema order: name, spPr, trendlineType, order, period,
/// forward, backward, intercept, dispRSqr, dispEq, trendlineLbl.
fn trendline_xml(t: &Trendline, wb: &Workbook) -> String {
    let mut x = String::from("<c:trendline>");
    if let Some(n) = &t.name {
        let _ = write!(x, "<c:name>{}</c:name>", esc(n));
    }
    let color = t.color.as_ref().and_then(|c| srgb(c, &wb.theme));
    if color.is_some() || t.width.is_some() || t.dash.is_some() {
        x.push_str("<c:spPr><a:ln");
        if let Some(w) = t.width.filter(|w| w.is_finite()) {
            // ST_LineWidth: 0..=20116800 EMU.
            let _ = write!(x, " w=\"{}\"", (f64::from(w) * EMU_PER_PT).round().clamp(0.0, 20_116_800.0) as i64);
        }
        x.push_str(" cap=\"rnd\">");
        if let Some(c) = &color {
            let _ = write!(x, "<a:solidFill>{c}</a:solidFill>");
        }
        if let Some(d) = t.dash.and_then(|d| DASHES.iter().find(|(k, _)| *k == d)) {
            let _ = write!(x, "<a:prstDash val=\"{}\"/>", d.1);
        }
        x.push_str("</a:ln></c:spPr>");
    }
    let ty = match t.kind {
        TrendlineKind::Linear => "linear",
        TrendlineKind::Exponential => "exp",
        TrendlineKind::Logarithmic => "log",
        TrendlineKind::Polynomial(_) => "poly",
        TrendlineKind::Power => "power",
        TrendlineKind::MovingAverage(_) => "movingAvg",
    };
    let _ = write!(x, "<c:trendlineType val=\"{ty}\"/>");
    match t.kind {
        TrendlineKind::Polynomial(o) => {
            let _ = write!(x, "<c:order val=\"{}\"/>", o.clamp(2, 6));
        }
        TrendlineKind::MovingAverage(p) => {
            let _ = write!(x, "<c:period val=\"{}\"/>", p.clamp(2, 255));
        }
        _ => {}
    }
    for (tag, v) in [("forward", t.forward), ("backward", t.backward)] {
        if v.is_finite() && v > 0.0 {
            let _ = write!(x, "<c:{tag} val=\"{}\"/>", num(v));
        }
    }
    if let Some(i) = t.intercept.filter(|i| i.is_finite()) {
        let _ = write!(x, "<c:intercept val=\"{}\"/>", num(i));
    }
    let _ = write!(x, "<c:dispRSqr val=\"{}\"/><c:dispEq val=\"{}\"/>", t.display_r_squared as u8, t.display_equation as u8);
    if t.display_r_squared || t.display_equation || t.label_format.is_some() {
        let (code, linked) = t.label_format.as_ref().map_or(("General", false), |f| (f.code.as_str(), f.source_linked));
        let _ = write!(x, "<c:trendlineLbl><c:numFmt formatCode=\"{}\" sourceLinked=\"{}\"/></c:trendlineLbl>", esc_attr(code), u8::from(linked));
    }
    x.push_str("</c:trendline>");
    x
}

/// DrawingML scheme colour names by `Color::Theme` index.
const SCHEME_NAMES: [&str; 12] = ["bg1", "tx1", "bg2", "tx2", "accent1", "accent2", "accent3", "accent4", "accent5", "accent6", "hlink", "folHlink"];

/// `<c:spPr><a:ln>` with the given colour, width and dash; empty when all are automatic. A
/// plain theme colour keeps its scheme name, so a later theme change still reaches the line.
fn ln_xml(color: Option<&Color>, width: Option<f32>, dash: Option<LineDash>, wb: &Workbook) -> String {
    let color = color.and_then(|c| match c {
        Color::Theme(i, 0) => SCHEME_NAMES.get(usize::from(*i)).map(|n| format!("<a:schemeClr val=\"{n}\"/>")),
        _ => srgb(c, &wb.theme),
    });
    let width = width.filter(|w| w.is_finite());
    if color.is_none() && width.is_none() && dash.is_none() {
        return String::new();
    }
    let mut x = String::from("<c:spPr><a:ln");
    if let Some(w) = width {
        // ST_LineWidth: 0..=20116800 EMU.
        let _ = write!(x, " w=\"{}\"", (f64::from(w) * EMU_PER_PT).round().clamp(0.0, 20_116_800.0) as i64);
    }
    x.push_str(" cap=\"rnd\">");
    if let Some(c) = &color {
        let _ = write!(x, "<a:solidFill>{c}</a:solidFill>");
    }
    if let Some(d) = dash.and_then(|d| DASHES.iter().find(|(k, _)| *k == d)) {
        let _ = write!(x, "<a:prstDash val=\"{}\"/>", d.1);
    }
    x.push_str("</a:ln></c:spPr>");
    x
}

/// The series' error bars as its chart group allows them: CT_BarSer and CT_LineSer (also
/// stock) hold one set, in Y; CT_AreaSer, CT_ScatterSer and CT_BubbleSer one per direction.
fn series_error_bars_xml(s: &Series, g: G, wb: &Workbook, si: usize) -> String {
    let two = matches!(g, G::Area { .. } | G::Scatter { .. } | G::Bubble);
    let mut x = String::new();
    let mut seen: Vec<ErrorBarDirection> = Vec::new();
    for e in &s.error_bars {
        if seen.contains(&e.direction) || (!two && (e.direction == ErrorBarDirection::X || !seen.is_empty())) {
            continue;
        }
        if let ErrorAmount::Custom { plus, minus } = &e.amount
            && !plus.iter().chain(minus).any(|f| custom_amount_ok(f))
        {
            continue;
        }
        seen.push(e.direction);
        x.push_str(&error_bars_xml(e, matches!(g, G::Bar { .. }), wb, si));
    }
    x
}

/// Whether a custom error amount can be written: a reference, a defined name or an array
/// constant.
fn custom_amount_ok(f: &str) -> bool {
    let f = f.trim();
    (f.starts_with('{') && f.ends_with('}')) || matches!(gridcraft_formula::parse(f), Ok(Expr::Ref(_) | Expr::Name(_)))
}

/// `<c:errBars>` with children in schema order: errDir, errBarType, errValType, noEndCap,
/// plus, minus, val, spPr. Column and bar series leave errDir out, as Excel writes them.
fn error_bars_xml(e: &ErrorBars, bar: bool, wb: &Workbook, si: usize) -> String {
    let dir = match (bar, e.direction) {
        (true, _) => "",
        (false, ErrorBarDirection::X) => "<c:errDir val=\"x\"/>",
        (false, ErrorBarDirection::Y) => "<c:errDir val=\"y\"/>",
    };
    let sides = match e.sides {
        ErrorBarSides::Both => "both",
        ErrorBarSides::Plus => "plus",
        ErrorBarSides::Minus => "minus",
    };
    let (ty, val) = match &e.amount {
        ErrorAmount::Fixed(v) => ("fixedVal", Some(*v)),
        ErrorAmount::Percentage(v) => ("percentage", Some(*v)),
        ErrorAmount::StdDev(v) => ("stdDev", Some(*v)),
        ErrorAmount::StdErr => ("stdErr", None),
        ErrorAmount::Custom { .. } => ("cust", None),
    };
    let mut x =
        format!("<c:errBars>{dir}<c:errBarType val=\"{sides}\"/><c:errValType val=\"{ty}\"/><c:noEndCap val=\"{}\"/>", u8::from(e.no_end_cap));
    if let ErrorAmount::Custom { plus, minus } = &e.amount {
        for (tag, f) in [("plus", plus), ("minus", minus)] {
            if let Some(f) = f.as_deref().filter(|f| custom_amount_ok(f)) {
                x.push_str(&num_data(tag, Some(f), None, wb, si));
            }
        }
    }
    if let Some(v) = val.filter(|v| v.is_finite()) {
        let _ = write!(x, "<c:val val=\"{}\"/>", num(v));
    }
    x.push_str(&ln_xml(e.color.as_ref(), e.width, e.dash, wb));
    x.push_str("</c:errBars>");
    x
}

fn dlbls(show: bool) -> String {
    format!(
        "<c:dLbls><c:showLegendKey val=\"0\"/><c:showVal val=\"{}\"/><c:showCatName val=\"0\"/><c:showSerName val=\"0\"/><c:showPercent val=\"0\"/><c:showBubbleSize val=\"0\"/></c:dLbls>",
        show as u8
    )
}

/// A series to write: its index in the chart, the series, and the kind it is drawn as.
type Ser<'a> = (usize, &'a Series, ChartKind);

/// How a series of kind `k` is written in group `g`: a line keeps its own markers, a scatter its
/// own lines and a radar its own markers; otherwise as the group.
fn ser_g(g: G, k: ChartKind) -> G {
    match (g, group_for(k)) {
        (G::Line { grouping, .. }, G::Line { markers, .. }) => G::Line { grouping, markers },
        (G::Scatter { .. }, G::Scatter { lines }) => G::Scatter { lines },
        (G::Radar { filled: false, .. }, G::Radar { filled: false, markers }) => G::Radar { filled: false, markers },
        _ => g,
    }
}

/// The group's series, each written as its own kind within the group.
fn sers_xml(g: G, series: &[Ser<'_>], wb: &Workbook, si: usize) -> String {
    series.iter().map(|(i, s, k)| series_xml(s, *i, ser_g(g, *k), wb, si)).collect()
}

/// `CT_ChartLines` (`c:dropLines`, `c:hiLowLines`): the line's spPr, or empty for the default line.
fn chart_lines_xml(tag: &str, l: &ChartLines, wb: &Workbook) -> String {
    let ln = ln_xml(l.color.as_ref(), l.width, l.dash, wb);
    if ln.is_empty() { format!("<c:{tag}/>") } else { format!("<c:{tag}>{ln}</c:{tag}>") }
}

/// One chart group; `vary` is its varyColors. An empty group still says what it draws (a line
/// group without markers, a markers-only scatter or radar), so it is read back as that kind.
fn group_xml(g: G, series: &[Ser<'_>], ch: &Chart, axes: (u32, u32), vary: bool, wb: &Workbook, si: usize) -> String {
    let sers = sers_xml(g, series, wb, si);
    let empty = series.is_empty();
    let dl = dlbls(ch.data_labels);
    let vary = vary as u8;
    let ax = format!("<c:axId val=\"{}\"/><c:axId val=\"{}\"/>", axes.0, axes.1);
    // Drop lines, high-low lines and up/down bars belong to the primary group (a secondary one
    // is on axes 3 and 4); each kind writes the ones its schema has.
    let primary = axes != (3, 4);
    let drop = ch.drop_lines.filter(|_| primary).map(|l| chart_lines_xml("dropLines", &l, wb)).unwrap_or_default();
    let hilo = ch.hi_low_lines.filter(|_| primary).map(|l| chart_lines_xml("hiLowLines", &l, wb)).unwrap_or_default();
    match g {
        G::Bar { bar, grouping, .. } => {
            let overlap = if grouping == "clustered" { String::new() } else { "<c:overlap val=\"100\"/>".into() };
            format!(
                "<c:barChart><c:barDir val=\"{}\"/><c:grouping val=\"{grouping}\"/><c:varyColors val=\"{vary}\"/>{sers}{dl}<c:gapWidth val=\"150\"/>{overlap}{ax}</c:barChart>",
                if bar { "bar" } else { "col" }
            )
        }
        G::Line { grouping, markers } => {
            // CT_LineChart: ..., dLbls, dropLines, hiLowLines, upDownBars, marker, ...; up/down
            // bars belong to the primary line group (the secondary one is on axes 3 and 4).
            let bars = ch.up_down_bars.filter(|_| primary).map(|u| up_down::up_down_bars_xml(&u, wb)).unwrap_or_default();
            format!(
                "<c:lineChart><c:grouping val=\"{grouping}\"/><c:varyColors val=\"{vary}\"/>{sers}{dl}{drop}{hilo}{bars}<c:marker val=\"{}\"/>{ax}</c:lineChart>",
                u8::from(!empty || markers)
            )
        }
        G::Pie => {
            format!("<c:pieChart><c:varyColors val=\"{vary}\"/>{sers}{dl}<c:firstSliceAng val=\"{}\"/></c:pieChart>", ch.first_slice_angle % 360)
        }
        G::OfPie { bar } => of_pie_xml(bar, vary, &sers, &dl, &ch.of_pie.clone().unwrap_or_default()),
        G::Doughnut => {
            format!(
                "<c:doughnutChart><c:varyColors val=\"{vary}\"/>{sers}{dl}<c:firstSliceAng val=\"{}\"/><c:holeSize val=\"{}\"/></c:doughnutChart>",
                ch.first_slice_angle % 360,
                ch.hole_size.clamp(10, 90)
            )
        }
        G::Area { grouping } => {
            format!("<c:areaChart><c:grouping val=\"{grouping}\"/><c:varyColors val=\"{vary}\"/>{sers}{dl}{drop}{ax}</c:areaChart>")
        }
        G::Scatter { lines } => {
            let style = if empty && !lines { "marker" } else { "lineMarker" };
            format!("<c:scatterChart><c:scatterStyle val=\"{style}\"/><c:varyColors val=\"{vary}\"/>{sers}{dl}{ax}</c:scatterChart>")
        }
        G::Bubble => {
            format!(
                "<c:bubbleChart><c:varyColors val=\"{vary}\"/>{sers}{dl}<c:bubbleScale val=\"100\"/><c:showNegBubbles val=\"0\"/>{ax}</c:bubbleChart>"
            )
        }
        G::Radar { filled, markers } => format!(
            "<c:radarChart><c:radarStyle val=\"{}\"/><c:varyColors val=\"{vary}\"/>{sers}{dl}{ax}</c:radarChart>",
            if filled {
                "filled"
            } else if empty && !markers {
                "standard"
            } else {
                "marker"
            }
        ),
        G::Stock => {
            let bars = ch.up_down_bars.filter(|_| primary).map(|u| up_down::up_down_bars_xml(&u, wb)).unwrap_or_default();
            format!("<c:stockChart>{sers}{dl}{drop}{hilo}{bars}{ax}</c:stockChart>")
        }
        // CT_SurfaceChart / CT_Surface3DChart: wireframe, ser*, bandFmts?, then the category,
        // value and series axis ids; no varyColors and no data labels.
        G::Surface { three_d, wireframe } => {
            let tag = if three_d { "surface3DChart" } else { "surfaceChart" };
            format!("<c:{tag}><c:wireframe val=\"{}\"/>{sers}{ax}<c:axId val=\"{SER_AX}\"/></c:{tag}>", wireframe as u8)
        }
    }
}

/// The group a combo chart's series drawn as `k` is written in (on category axes): lines,
/// columns and areas keep their grouping, axis-less and value-axis kinds are clustered columns.
fn combo_group(k: ChartKind) -> G {
    match group_for(k) {
        G::Line { grouping, .. } => G::Line { grouping, markers: false },
        G::Radar { filled: false, .. } => G::Radar { filled: false, markers: false },
        G::Bar { grouping, .. } => G::Bar { bar: false, grouping, three_d: false },
        g @ (G::Area { .. } | G::Radar { .. }) => g,
        _ => G::Bar { bar: false, grouping: "clustered", three_d: false },
    }
}

/// The series (depth) axis id of a surface chart; the category and value axes are 1 and 2.
const SER_AX: u32 = 5;

/// `c:view3D` as Excel writes it for each surface type: rotX, rotY, rAngAx, perspective.
fn surface_view_xml(three_d: bool) -> String {
    let (rx, ry, persp) = if three_d { (15, 20, 30) } else { (90, 0, 0) };
    format!("<c:view3D><c:rotX val=\"{rx}\"/><c:rotY val=\"{ry}\"/><c:rAngAx val=\"0\"/><c:perspective val=\"{persp}\"/></c:view3D>")
}

/// CT_SerAx: the depth axis of a surface chart, one tick per series.
fn ser_axis_xml() -> String {
    format!(
        "<c:serAx><c:axId val=\"{SER_AX}\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling><c:delete val=\"0\"/><c:axPos val=\"b\"/><c:majorTickMark val=\"out\"/><c:minorTickMark val=\"none\"/><c:tickLblPos val=\"nextTo\"/><c:crossAx val=\"2\"/><c:crosses val=\"autoZero\"/></c:serAx>"
    )
}

/// `c:ofPieChart` in CT_OfPieChart order: ofPieType, varyColors, ser*, dLbls, gapWidth,
/// splitType, splitPos, custSplit, secondPieSize, serLines. The split is written only when it
/// isn't automatic.
fn of_pie_xml(bar: bool, vary: u8, sers: &str, dl: &str, o: &OfPie) -> String {
    let mut x = format!(
        "<c:ofPieChart><c:ofPieType val=\"{}\"/><c:varyColors val=\"{vary}\"/>{sers}{dl}<c:gapWidth val=\"{}\"/>",
        if bar { "bar" } else { "pie" },
        o.gap_width.min(500)
    );
    let at = |x: &mut String, ty: &str, v: f64| {
        let v = if v.is_finite() { v } else { 0.0 };
        let _ = write!(x, "<c:splitType val=\"{ty}\"/><c:splitPos val=\"{}\"/>", num(v));
    };
    match &o.split {
        OfPieSplit::Auto => {}
        OfPieSplit::Position(v) => at(&mut x, "pos", *v),
        OfPieSplit::Value(v) => at(&mut x, "val", *v),
        OfPieSplit::Percent(v) => at(&mut x, "percent", *v),
        OfPieSplit::Custom(pts) => {
            x.push_str("<c:splitType val=\"cust\"/><c:custSplit>");
            for p in pts.iter().take(MAX_CUSTOM_SPLIT) {
                let _ = write!(x, "<c:secondPiePt val=\"{p}\"/>");
            }
            x.push_str("</c:custSplit>");
        }
    }
    let _ = write!(x, "<c:secondPieSize val=\"{}\"/>", o.second_size.clamp(5, 200));
    if o.series_lines {
        x.push_str("<c:serLines/>");
    }
    x.push_str("</c:ofPieChart>");
    x
}

/// Whether a chart of group `g` with 3-D settings `v` has its series in depth (a series axis).
/// A 3-D line always has one; columns, bars and areas only in standard grouping.
fn in_depth(g: G, v: &Chart3d) -> bool {
    match g {
        G::Line { .. } => true,
        G::Bar { grouping, .. } => v.series_in_depth && grouping == "clustered",
        G::Area { grouping } => v.series_in_depth && grouping == "standard",
        _ => false,
    }
}

/// A 3-D group (`c:bar3DChart`, `c:line3DChart`, `c:area3DChart`, `c:pie3DChart`) with its children
/// in schema order; `None` for groups that have no 3-D form here. A third axis id of `0` means
/// "no series axis"; the series axis is id 3.
fn group_3d_xml(g: G, v: &Chart3d, series: &[Ser<'_>], ch: &Chart, vary: bool, wb: &Workbook, si: usize) -> Option<String> {
    let vary = vary as u8;
    let g = match g {
        G::Bar { bar, grouping, .. } => G::Bar { bar, grouping, three_d: true },
        other => other,
    };
    let sers = sers_xml(g, series, wb, si);
    let dl = dlbls(ch.data_labels);
    let depth = in_depth(g, v);
    let ax = format!("<c:axId val=\"1\"/><c:axId val=\"2\"/><c:axId val=\"{}\"/>", if depth { 3 } else { 0 });
    let gap_depth = v.gap_depth.filter(|d| *d <= 500).map(|d| format!("<c:gapDepth val=\"{d}\"/>")).unwrap_or_default();
    Some(match g {
        G::Bar { bar, grouping, .. } => {
            let shape = v.shape.as_deref().filter(|s| SHAPES.contains(s)).map(|s| format!("<c:shape val=\"{s}\"/>")).unwrap_or_default();
            format!(
                "<c:bar3DChart><c:barDir val=\"{}\"/><c:grouping val=\"{}\"/><c:varyColors val=\"{vary}\"/>{sers}{dl}<c:gapWidth val=\"150\"/>{gap_depth}{shape}{ax}</c:bar3DChart>",
                if bar { "bar" } else { "col" },
                if depth { "standard" } else { grouping }
            )
        }
        G::Line { grouping, .. } => {
            format!("<c:line3DChart><c:grouping val=\"{grouping}\"/><c:varyColors val=\"{vary}\"/>{sers}{dl}{gap_depth}{ax}</c:line3DChart>")
        }
        G::Area { grouping } => {
            format!("<c:area3DChart><c:grouping val=\"{grouping}\"/><c:varyColors val=\"{vary}\"/>{sers}{dl}{gap_depth}{ax}</c:area3DChart>")
        }
        G::Pie => format!("<c:pie3DChart><c:varyColors val=\"{vary}\"/>{sers}{dl}</c:pie3DChart>"),
        _ => return None,
    })
}

/// `c:view3D` with exactly the values the chart has, in schema order (rotX, hPercent, rotY,
/// depthPercent, rAngAx, perspective), then a floor and walls without thickness.
fn view_3d_xml(v: &Chart3d) -> String {
    let mut s = String::from("<c:view3D>");
    if let Some(x) = v.rot_x.filter(|x| (-90..=90).contains(x)) {
        let _ = write!(s, "<c:rotX val=\"{x}\"/>");
    }
    if let Some(h) = v.h_percent.filter(|h| (5..=500).contains(h)) {
        let _ = write!(s, "<c:hPercent val=\"{h}\"/>");
    }
    if let Some(y) = v.rot_y.filter(|y| *y <= 360) {
        let _ = write!(s, "<c:rotY val=\"{y}\"/>");
    }
    if let Some(d) = v.depth_percent.filter(|d| (20..=2000).contains(d)) {
        let _ = write!(s, "<c:depthPercent val=\"{d}\"/>");
    }
    if let Some(r) = v.right_angle_axes {
        let _ = write!(s, "<c:rAngAx val=\"{}\"/>", r as u8);
    }
    if let Some(p) = v.perspective.filter(|p| *p <= 240) {
        let _ = write!(s, "<c:perspective val=\"{p}\"/>");
    }
    s.push_str("</c:view3D>");
    for wall in ["floor", "sideWall", "backWall"] {
        let _ = write!(s, "<c:{wall}><c:thickness val=\"0\"/></c:{wall}>");
    }
    s
}

/// The series axis of a chart whose series stand in depth: id 3, crossing the value axis (id 2).
const SER_AX_3D: &str = "<c:serAx><c:axId val=\"3\"/><c:scaling><c:orientation val=\"minMax\"/></c:scaling><c:delete val=\"0\"/><c:axPos val=\"b\"/><c:majorTickMark val=\"out\"/><c:minorTickMark val=\"none\"/><c:tickLblPos val=\"nextTo\"/><c:crossAx val=\"2\"/><c:crosses val=\"autoZero\"/></c:serAx>";

fn title_xml(t: &str) -> String {
    let mut s = String::from("<c:title><c:tx><c:rich><a:bodyPr/><a:lstStyle/>");
    for line in t.split('\n') {
        let _ = write!(s, "<a:p><a:pPr><a:defRPr/></a:pPr><a:r><a:t>{}</a:t></a:r></a:p>", esc(line));
    }
    s.push_str("</c:rich></c:tx><c:overlay val=\"0\"/></c:title>");
    s
}

struct Ax<'a> {
    cat: bool,
    id: u32,
    cross: u32,
    pos: &'a str,
    delete: bool,
    grid: bool,
    title: Option<&'a str>,
    crosses_max: bool,
    /// Where this axis crosses `cross` (a category axis's; a value axis uses `scale.crosses`).
    crosses: AxisCrosses,
    scale: AxisScale,
    /// `c:crossBetween val="midCat"` (surface charts) instead of `between`.
    mid_cat: bool,
    /// A category axis written as `c:dateAx` with these options.
    date: Option<DateAxis>,
    /// A category axis's label and tick-mark intervals (`c:tickLblSkip`, `c:tickMarkSkip`).
    skips: (Option<u32>, Option<u32>),
}

fn axis_xml(a: &Ax<'_>) -> String {
    let date = a.date.filter(|_| a.cat);
    let scaling = match date {
        Some(d) => {
            // The bounds of a date axis are date serials, written like a value axis's.
            let (min, max) = match (d.min, d.max) {
                (Some(lo), Some(hi)) if lo >= hi => (None, None),
                b => b,
            };
            let sc = AxisScale { min, max, log_base: None, ..a.scale };
            scaling_xml(&sc, false)
        }
        None => scaling_xml(&a.scale, a.cat),
    };
    let mut s = format!(
        "<c:{0}><c:axId val=\"{1}\"/><c:scaling>{4}</c:scaling><c:delete val=\"{2}\"/><c:axPos val=\"{3}\"/>",
        if date.is_some() {
            "dateAx"
        } else if a.cat {
            "catAx"
        } else {
            "valAx"
        },
        a.id,
        a.delete as u8,
        a.pos,
        scaling,
    );
    if a.grid {
        s.push_str("<c:majorGridlines/>");
    }
    if let Some(t) = a.title {
        s.push_str(&title_xml(t));
    }
    let _ = write!(
        s,
        "<c:numFmt formatCode=\"General\" sourceLinked=\"1\"/><c:majorTickMark val=\"out\"/><c:minorTickMark val=\"none\"/><c:tickLblPos val=\"nextTo\"/><c:crossAx val=\"{}\"/>",
        a.cross,
    );
    // Exactly one of crosses / crossesAt; a secondary axis always crosses at the maximum.
    let crosses = if a.cat { a.crosses } else { a.scale.crosses };
    match crosses {
        _ if a.crosses_max => s.push_str("<c:crosses val=\"max\"/>"),
        AxisCrosses::At(v) if v.is_finite() => {
            let _ = write!(s, "<c:crossesAt val=\"{}\"/>", crate::xml::num(v));
        }
        AxisCrosses::Min => s.push_str("<c:crosses val=\"min\"/>"),
        AxisCrosses::Max => s.push_str("<c:crosses val=\"max\"/>"),
        AxisCrosses::AutoZero | AxisCrosses::At(_) => s.push_str("<c:crosses val=\"autoZero\"/>"),
    }
    if let Some(d) = date {
        // CT_DateAx has no lblAlgn / noMultiLvlLbl.
        let _ = write!(s, "<c:auto val=\"{}\"/><c:lblOffset val=\"100\"/>", d.auto as u8);
        let unit = |s: &mut String, tag: &str, u: Option<TimeUnit>| {
            if let Some(u) = u {
                let _ = write!(s, "<c:{tag} val=\"{}\"/>", u.token());
            }
        };
        let num = |s: &mut String, tag: &str, v: Option<f64>| {
            if let Some(v) = v.filter(|v| v.is_finite() && *v > 0.0) {
                let _ = write!(s, "<c:{tag} val=\"{}\"/>", crate::xml::num(v));
            }
        };
        unit(&mut s, "baseTimeUnit", d.base_time_unit);
        num(&mut s, "majorUnit", d.major_unit);
        unit(&mut s, "majorTimeUnit", d.major_time_unit);
        num(&mut s, "minorUnit", d.minor_unit);
        unit(&mut s, "minorTimeUnit", d.minor_time_unit);
        s.push_str("</c:dateAx>");
    } else if a.cat {
        s.push_str("<c:auto val=\"1\"/><c:lblAlgn val=\"ctr\"/><c:lblOffset val=\"100\"/>");
        // Schema order (CT_CatAx): lblOffset, tickLblSkip, tickMarkSkip, noMultiLvlLbl.
        for (tag, v) in [("tickLblSkip", a.skips.0), ("tickMarkSkip", a.skips.1)] {
            if let Some(v) = v.filter(|v| SKIP_RANGE.contains(v)) {
                let _ = write!(s, "<c:{tag} val=\"{v}\"/>");
            }
        }
        s.push_str("<c:noMultiLvlLbl val=\"0\"/></c:catAx>");
    } else {
        let _ = write!(s, "<c:crossBetween val=\"{}\"/>", if a.mid_cat { "midCat" } else { "between" });
        // Schema order: crossBetween, majorUnit, minorUnit.
        for (tag, v) in [("majorUnit", a.scale.major_unit), ("minorUnit", a.scale.minor_unit)] {
            if let Some(v) = v.filter(|v| v.is_finite() && *v > 0.0) {
                let _ = write!(s, "<c:{tag} val=\"{}\"/>", crate::xml::num(v));
            }
        }
        if let Some(d) = &a.scale.display_units {
            s.push_str(&display_units_xml(d));
        }
        s.push_str("</c:valAx>");
    }
    s
}

/// `c:dispUnits` (after `c:minorUnit` in CT_ValAx); empty for an unusable custom unit.
fn display_units_xml(d: &DisplayUnits) -> String {
    let unit = match d.unit {
        DisplayUnit::Custom(f) if f.is_finite() && f > 0.0 => format!("<c:custUnit val=\"{}\"/>", crate::xml::num(f)),
        DisplayUnit::Custom(_) => return String::new(),
        u => match DisplayUnit::BUILT_IN.iter().find(|(b, _)| *b == u) {
            Some((_, name)) => format!("<c:builtInUnit val=\"{name}\"/>"),
            None => return String::new(),
        },
    };
    format!("<c:dispUnits>{unit}{}</c:dispUnits>", if d.show_label { "<c:dispUnitsLbl/>" } else { "" })
}

/// `c:scaling`'s children in schema order: logBase, orientation, max, min. A category axis
/// keeps only its orientation.
fn scaling_xml(sc: &AxisScale, cat: bool) -> String {
    let mut s = String::new();
    let finite = |v: Option<f64>| v.filter(|v| v.is_finite());
    if !cat && let Some(b) = finite(sc.log_base).filter(|b| (2.0..=1000.0).contains(b)) {
        let _ = write!(s, "<c:logBase val=\"{}\"/>", crate::xml::num(b));
    }
    let _ = write!(s, "<c:orientation val=\"{}\"/>", if sc.reverse { "maxMin" } else { "minMax" });
    if !cat {
        for (tag, v) in [("max", finite(sc.max)), ("min", finite(sc.min))] {
            if let Some(v) = v {
                let _ = write!(s, "<c:{tag} val=\"{}\"/>", crate::xml::num(v));
            }
        }
    }
    s
}

/// A PivotChart link without the workbook in brackets: `[Book.xlsx]Sheet2!PT` → `Sheet2!PT`.
fn strip_book(link: &str) -> &str {
    link.strip_prefix('[').and_then(|r| r.split_once(']')).map_or(link, |(_, rest)| rest)
}

/// The XML declaration, `<c:chartSpace>` and its leading children in CT_ChartSpace order
/// (§21.2.2.29): `c:date1904` from the workbook's date system, `c:lang`, `c:roundedCorners`.
fn chart_space_head(wb: &Workbook, ch: &Chart) -> String {
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<c:chartSpace xmlns:c=\"http://schemas.openxmlformats.org/drawingml/2006/chart\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">",
    );
    let d1904 = u8::from(wb.date_system == DateSystem::D1904);
    let _ = write!(s, "<c:date1904 val=\"{d1904}\"/>");
    if let Some(lang) = ch.lang.as_deref().map(str::trim).filter(|l| !l.is_empty()) {
        let _ = write!(s, "<c:lang val=\"{}\"/>", esc(lang));
    }
    let _ = write!(s, "<c:roundedCorners val=\"{}\"/>", u8::from(ch.rounded_corners));
    s
}

/// Chart part XML for a model chart on sheet `si`.
/// The plot groups of a single-kind chart. Secondary-axis series of a 2-D axis chart go to a
/// second group of the same kind on axes 3/4 (then the kind is returned as the secondary group);
/// otherwise every series is in one group (`c:*3DChart` when `three_d` writes one).
fn single_kind_groups_xml(
    g: G,
    three_d: Option<&Chart3d>,
    all: &[Ser<'_>],
    ch: &Chart,
    axes: (u32, u32),
    wb: &Workbook,
    si: usize,
) -> (String, Option<G>) {
    let axis_g = matches!(g, G::Bar { three_d: false, .. } | G::Line { .. } | G::Area { .. });
    let sec: Vec<Ser<'_>> = all.iter().filter(|(_, x, _)| x.secondary).copied().collect();
    if three_d.is_none() && axis_g && !sec.is_empty() && sec.len() < all.len() {
        let prim: Vec<Ser<'_>> = all.iter().filter(|(_, x, _)| !x.secondary).copied().collect();
        let mut s = group_xml(g, &prim, ch, axes, ch.vary_colors_on(), wb, si);
        s.push_str(&group_xml(g, &sec, ch, (3, 4), false, wb, si));
        return (s, Some(g));
    }
    let x = three_d.and_then(|v| group_3d_xml(g, v, all, ch, ch.vary_colors_on(), wb, si));
    (x.unwrap_or_else(|| group_xml(g, all, ch, axes, ch.vary_colors_on(), wb, si)), None)
}

/// The plot groups of a combo chart (drawn on category axes): one group per drawn type on each
/// pair of axes, primary groups first; with the first secondary group, if any.
fn combo_groups_xml(all: &[Ser<'_>], ch: &Chart, (p1, p2): (u32, u32), wb: &Workbook, si: usize) -> (String, Option<G>) {
    let mut s = String::new();
    let mut secondary = None;
    // A combo is drawn on category axes: one group per drawn type on each pair of axes,
    // primary groups first. Secondary series without primary ones are drawn on the primary axes.
    let any_primary = all.iter().any(|(_, x, _)| !x.secondary);
    let mut groups: Vec<(bool, G, Vec<Ser<'_>>)> = Vec::new();
    let mut stock: [Vec<Ser<'_>>; 2] = [Vec::new(), Vec::new()];
    for &(i, x, k) in all {
        let sec = x.secondary && any_primary;
        if k == ChartKind::Stock {
            if let Some(v) = stock.get_mut(usize::from(sec)) {
                v.push((i, x, k));
            }
            continue;
        }
        let g = combo_group(k);
        match groups.iter_mut().find(|(s, gg, _)| *s == sec && std::mem::discriminant(gg) == std::mem::discriminant(&g)) {
            Some((_, _, v)) => v.push((i, x, k)),
            None => groups.push((sec, g, vec![(i, x, k)])),
        }
    }
    // A stock group holds 3 or 4 series; fewer or more are lines, joining the line group on
    // their axes in its grouping (after the other groups are formed), else a line group.
    for (sec, st) in [false, true].into_iter().zip(stock) {
        if st.is_empty() {
            continue;
        }
        if (3..=4).contains(&st.len()) {
            groups.push((sec, G::Stock, st));
            continue;
        }
        match groups.iter_mut().find(|(s, g, _)| *s == sec && matches!(g, G::Line { .. })) {
            Some((_, _, v)) => {
                v.extend(st);
                v.sort_by_key(|(i, ..)| *i);
            }
            None => groups.push((sec, G::Line { grouping: "standard", markers: false }, st)),
        }
    }
    if groups.is_empty() {
        groups.push((false, G::Bar { bar: false, grouping: "clustered", three_d: false }, Vec::new()));
    }
    groups.sort_by_key(|(sec, ..)| *sec);
    // Each group writes the varyColors it was read with. Without one, the chart's setting
    // goes to the first group written; the others keep their default, so a combo's
    // single-series group doesn't start varying its colours.
    let mut vary = ch.vary_colors_on();
    for (sec, g, group) in &groups {
        let v = std::mem::take(&mut vary);
        let own = group.first().and_then(|(_, x, _)| x.group_vary_colors);
        let axes = if *sec { (3, 4) } else { (p1, p2) };
        s.push_str(&group_xml(*g, group, ch, axes, own.unwrap_or(v), wb, si));
        if *sec && secondary.is_none() {
            secondary = Some(*g);
        }
    }
    (s, secondary)
}

/// The plot groups of a combo chart whose series are all pies and doughnuts: one group per
/// kind in the order the series first use it, without axes.
fn round_groups_xml(ch: &Chart, wb: &Workbook, si: usize) -> String {
    let mut groups: Vec<(G, Vec<Ser<'_>>)> = Vec::new();
    for (i, x) in ch.series.iter().enumerate() {
        let k = x.kind.unwrap_or(ChartKind::Pie);
        let g = group_for(k);
        match groups.iter_mut().find(|(gg, _)| std::mem::discriminant(gg) == std::mem::discriminant(&g)) {
            Some((_, v)) => v.push((i, x, k)),
            None => groups.push((g, vec![(i, x, k)])),
        }
    }
    let vary = ch.vary_colors_on();
    groups
        .iter()
        .map(|(g, group)| {
            let own = group.first().and_then(|(_, x, _)| x.group_vary_colors);
            group_xml(*g, group, ch, (1, 2), own.unwrap_or(vary), wb, si)
        })
        .collect()
}

pub fn write_chart(wb: &Workbook, si: usize, ch: &Chart, book_name: &str) -> String {
    let mut s = chart_space_head(wb, ch);
    if (1..=48).contains(&ch.style) {
        let _ = write!(s, "<c:style val=\"{}\"/>", ch.style);
    }
    // A PivotChart names its PivotTable behind the workbook in brackets (`[Book.xlsx]Sheet2!PivotTable1`);
    // without the brackets Excel shows an ordinary chart.
    if let Some(link) = ch.pivot.as_deref().map(str::trim).filter(|l| !l.is_empty()) {
        let link = strip_book(link);
        let _ = write!(s, "<c:pivotSource><c:name>[{}]{}</c:name><c:fmtId val=\"0\"/></c:pivotSource>", esc(book_name), esc(link));
    }
    s.push_str("<c:chart>");
    match &ch.title {
        Some(t) if !t.is_empty() => {
            s.push_str(&title_xml(t));
            s.push_str("<c:autoTitleDeleted val=\"0\"/>");
        }
        // `None` is the automatic title; an empty title is one that was turned off.
        Some(_) => s.push_str("<c:autoTitleDeleted val=\"1\"/>"),
        None => s.push_str("<c:autoTitleDeleted val=\"0\"/>"),
    }
    // `c:view3D` sits in `c:chart` before `c:plotArea` (CT_Chart).
    let surface = match group_for(ch.kind) {
        G::Surface { three_d, .. } if ch.kind != ChartKind::Combo => Some(three_d),
        _ => None,
    };
    if let Some(three_d) = surface {
        s.push_str(&surface_view_xml(three_d));
    }
    // A 3-D chart: one 3-D group of a kind that has a 3-D form (combo charts stay flat).
    let three_d = ch
        .view_3d
        .as_ref()
        .filter(|_| ch.kind != ChartKind::Combo)
        .filter(|_| matches!(group_for(ch.kind), G::Bar { .. } | G::Line { .. } | G::Area { .. } | G::Pie));
    if let Some(v) = three_d {
        s.push_str(&view_3d_xml(v));
    }
    // The primary category/value axis ids: a date axis keeps the file's, unless they would clash
    // with the ids written for the secondary (3, 4) or series axes (3-D and surface charts keep 1, 2).
    let (p1, p2) = ch
        .scale
        .date_axis
        .and_then(|d| d.axis_ids)
        .filter(|_| three_d.is_none() && surface.is_none())
        .filter(|(a, b)| a != b && ![0, 3, 4, SER_AX].contains(a) && ![0, 3, 4, SER_AX].contains(b))
        .unwrap_or((1, 2));
    s.push_str("<c:plotArea><c:layout/>");
    let kinds = ch.series_kinds();
    let all: Vec<Ser<'_>> = ch.series.iter().enumerate().zip(kinds).map(|((i, x), k)| (i, x, k)).collect();
    let own: Vec<ChartKind> = ch.series.iter().filter_map(|x| x.kind).collect();
    let round_combo = ch.kind == ChartKind::Combo && own.len() == ch.series.len() && is_round_only(&own);
    let (primary_g, (groups, secondary)) = if round_combo {
        (G::Pie, (round_groups_xml(ch, wb, si), None))
    } else if ch.kind == ChartKind::Combo {
        (G::Bar { bar: false, grouping: "clustered", three_d: false }, combo_groups_xml(&all, ch, (p1, p2), wb, si))
    } else {
        let g = match group_for(ch.kind) {
            // A stock chart has 3 or 4 series (high-low-close, open-high-low-close).
            G::Stock if !(3..=4).contains(&ch.series.len()) => G::Line { grouping: "standard", markers: false },
            g => g,
        };
        (g, single_kind_groups_xml(g, three_d, &all, ch, (p1, p2), wb, si))
    };
    s.push_str(&groups);
    match primary_g {
        G::Pie | G::OfPie { .. } | G::Doughnut => {}
        G::Scatter { .. } | G::Bubble => {
            s.push_str(&axis_xml(&Ax {
                cat: false,
                id: 1,
                cross: 2,
                pos: "b",
                delete: false,
                grid: false,
                title: ch.x_title.as_deref(),
                crosses_max: false,
                crosses: AxisCrosses::AutoZero,
                scale: ch.scale.x,
                mid_cat: false,
                date: None,
                skips: (None, None),
            }));
            s.push_str(&axis_xml(&Ax {
                cat: false,
                id: 2,
                cross: 1,
                pos: "l",
                delete: false,
                grid: ch.gridlines,
                title: ch.y_title.as_deref(),
                crosses_max: false,
                crosses: AxisCrosses::AutoZero,
                scale: ch.scale.y,
                mid_cat: false,
                date: None,
                skips: (None, None),
            }));
        }
        G::Bar { bar: true, .. } => {
            s.push_str(&axis_xml(&Ax {
                cat: true,
                id: p1,
                cross: p2,
                pos: "l",
                delete: false,
                grid: false,
                title: ch.x_title.as_deref(),
                crosses_max: false,
                crosses: ch.scale.cat_crosses,
                scale: AxisScale { reverse: ch.scale.cat_reverse, ..AxisScale::default() },
                mid_cat: false,
                date: ch.scale.date_axis,
                skips: (ch.scale.tick_label_skip, ch.scale.tick_mark_skip),
            }));
            s.push_str(&axis_xml(&Ax {
                cat: false,
                id: p2,
                cross: p1,
                pos: "b",
                delete: false,
                grid: ch.gridlines,
                title: ch.y_title.as_deref(),
                crosses_max: false,
                crosses: AxisCrosses::AutoZero,
                scale: ch.scale.y,
                mid_cat: false,
                date: None,
                skips: (None, None),
            }));
        }
        _ => {
            s.push_str(&axis_xml(&Ax {
                cat: true,
                id: p1,
                cross: p2,
                pos: "b",
                delete: false,
                grid: false,
                title: ch.x_title.as_deref(),
                crosses_max: false,
                crosses: ch.scale.cat_crosses,
                scale: AxisScale { reverse: ch.scale.cat_reverse, ..AxisScale::default() },
                mid_cat: false,
                date: ch.scale.date_axis,
                skips: (ch.scale.tick_label_skip, ch.scale.tick_mark_skip),
            }));
            s.push_str(&axis_xml(&Ax {
                cat: false,
                id: p2,
                cross: p1,
                pos: "l",
                delete: false,
                grid: ch.gridlines,
                title: ch.y_title.as_deref(),
                crosses_max: false,
                crosses: AxisCrosses::AutoZero,
                scale: ch.scale.y,
                mid_cat: surface.is_some(),
                date: None,
                skips: (None, None),
            }));
            if surface.is_some() {
                s.push_str(&ser_axis_xml());
            }
        }
    }
    if three_d.is_some_and(|v| in_depth(primary_g, v)) {
        s.push_str(SER_AX_3D);
    }
    if secondary.is_some() {
        s.push_str(&axis_xml(&Ax {
            cat: true,
            id: 3,
            cross: 4,
            pos: "b",
            delete: true,
            grid: false,
            title: None,
            crosses_max: false,
            crosses: AxisCrosses::AutoZero,
            scale: AxisScale::default(),
            mid_cat: false,
            date: None,
            skips: (None, None),
        }));
        s.push_str(&axis_xml(&Ax {
            cat: false,
            id: 4,
            cross: 3,
            pos: "r",
            delete: false,
            grid: false,
            title: None,
            crosses_max: true,
            crosses: AxisCrosses::AutoZero,
            scale: AxisScale::default(),
            mid_cat: false,
            date: None,
            skips: (None, None),
        }));
    }
    if let Some(t) = &ch.data_table {
        let _ = write!(
            s,
            "<c:dTable><c:showHorzBorder val=\"{}\"/><c:showVertBorder val=\"{}\"/><c:showOutline val=\"{}\"/><c:showKeys val=\"{}\"/></c:dTable>",
            u8::from(t.horizontal_border),
            u8::from(t.vertical_border),
            u8::from(t.outline),
            u8::from(t.show_keys)
        );
    }
    s.push_str("</c:plotArea>");
    let pos = match ch.legend {
        LegendPos::None => None,
        LegendPos::Bottom => Some("b"),
        LegendPos::Top => Some("t"),
        LegendPos::Left => Some("l"),
        LegendPos::Right => Some("r"),
    };
    if let Some(p) = pos {
        let _ = write!(s, "<c:legend><c:legendPos val=\"{p}\"/><c:overlay val=\"0\"/></c:legend>");
    }
    let _ = write!(s, "<c:plotVisOnly val=\"{}\"/>", u8::from(!ch.show_hidden_data));
    s.push_str("<c:dispBlanksAs val=\"gap\"/></c:chart></c:chartSpace>");
    insert_print_settings(&mut s, ch.print_settings.as_ref());
    s
}

#[cfg(test)]
mod margin_num_tests {
    use super::margin_num;

    #[test]
    fn margins_use_fifteen_digits_when_exact_else_seventeen() {
        for (n, s) in [
            (0.7, "0.7"),
            (0.75, "0.75"),
            (1.0, "1"),
            (0.0, "0"),
            (0.750_000_000_000_000_3, "0.75000000000000033"),
            (0.000_5, "0.0005"),
            (-0.25, "-0.25"),
            (12.5, "12.5"),
        ] {
            assert_eq!(margin_num(n), s);
            assert_eq!(margin_num(n).parse::<f64>().ok(), Some(n));
        }
        assert_eq!(margin_num(1e300).parse::<f64>().ok(), Some(1e300));
    }
}
