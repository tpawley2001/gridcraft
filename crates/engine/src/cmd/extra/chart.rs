use super::{
    CellRef, Chart, Color, EngineError, Json, LegendPos, RangeRef, Result, Session, Trendline, TrendlineKind, bad, bool_param, cell_param_on, edit,
    f64_param, json, split_sheet, str_param, u32_param,
};
use gridcraft_model::{ChartKind, ErrorAmount, ErrorBarDirection, ErrorBarSides, ErrorBars};
use gridcraft_model::{DataPoint, MarkerFormat, MarkerSymbol};

fn find_chart(s: &Session, p: &Json) -> Result<(usize, usize)> {
    let d = s.doc()?;
    let si = d.wb.active_sheet();
    let sh = d.wb.sheet(si).ok_or(EngineError::NoDocument)?;
    let idx = match u32_param(p, "chart") {
        Some(id) => sh.charts.iter().position(|c| c.id == id),
        None => sh.charts.len().checked_sub(1),
    };
    idx.map(|i| (si, i)).ok_or_else(|| bad("chart", "no chart on this sheet"))
}

fn with_chart(s: &mut Session, p: &Json, f: impl FnOnce(&mut Chart) -> Result<()>) -> Result<Json> {
    let (si, ci) = find_chart(s, p)?;
    edit(s, |cx| {
        let c = cx.sheet_mut(si)?.charts.get_mut(ci).ok_or_else(|| bad("chart", "no such chart"))?;
        f(c)?;
        Ok(json!({"chart": c.id}))
    })
}

pub(super) fn add_element(s: &mut Session, p: &Json) -> Result<Json> {
    let el = str_param(p, "element").unwrap_or("title").to_string();
    let on = bool_param(p, "on").unwrap_or(true);
    let pos = str_param(p, "position").map(str::to_string);
    with_chart(s, p, |c| {
        match el.as_str() {
            "title" => c.title = if on { c.title.clone().filter(|t| !t.is_empty()).or(Some("Chart Title".into())) } else { Some(String::new()) },
            "legend" => {
                c.legend = if !on {
                    LegendPos::None
                } else {
                    match pos.as_deref() {
                        Some("top") => LegendPos::Top,
                        Some("left") => LegendPos::Left,
                        Some("right") => LegendPos::Right,
                        _ => LegendPos::Bottom,
                    }
                }
            }
            "dataLabels" => c.data_labels = on,
            "dataTable" => crate::cmd::insert::update_data_table(c, p, Some(on))?,
            "gridlines" => c.gridlines = on,
            "axisTitles" => {
                c.x_title = on.then(|| c.x_title.clone().unwrap_or_else(|| "Axis Title".into()));
                c.y_title = on.then(|| c.y_title.clone().unwrap_or_else(|| "Axis Title".into()));
            }
            "smooth" => {
                for s in &mut c.series {
                    s.smooth = on;
                }
            }
            "errorBars" => add_error_bars(c, p, on)?,
            "trendline" => {
                let only = u32_param(p, "series").map(|i| i as usize);
                if only.is_some_and(|i| i >= c.series.len()) {
                    return Err(bad("chart.addElement", "no such series"));
                }
                let targets: Vec<usize> = (0..c.series.len()).filter(|i| only.is_none_or(|o| o == *i)).collect();
                if !on {
                    for i in targets {
                        if let Some(se) = c.series.get_mut(i) {
                            se.trendlines.clear();
                        }
                    }
                    return Ok(());
                }
                let t = trendline_param(p)?;
                // Every series' kind in one pass: a combo series' kind looks back for its group's
                // first series, so asking per series is quadratic in a chart with many.
                let kinds = c.series_kinds();
                let eligible: Vec<usize> =
                    targets.into_iter().filter(|i| kinds.get(*i).is_some_and(|k| gridcraft_chart::supports_trendline(*k))).collect();
                if eligible.is_empty() {
                    return Err(bad("chart.addElement", "trendlines need a 2-D column, bar, line, area, scatter or bubble series"));
                }
                for i in eligible {
                    if let Some(se) = c.series.get_mut(i) {
                        se.trendlines.push(t.clone());
                    }
                }
            }
            other => return Err(bad("chart.addElement", format!("unknown element `{other}`"))),
        }
        Ok(())
    })
}

/// `chart.addElement` `errorBars`: adds (or replaces, per direction) or removes error bars on
/// one series or all that can show them (Excel's Add Chart Element ▸ Error Bars and the Format
/// Error Bars options).
fn add_error_bars(c: &mut Chart, p: &Json, on: bool) -> Result<()> {
    let only = match p.get("series").filter(|v| !v.is_null()) {
        None => None,
        Some(v) => {
            Some(v.as_u64().and_then(|i| usize::try_from(i).ok()).ok_or_else(|| bad("chart.addElement", "`series` must be a non-negative integer"))?)
        }
    };
    if only.is_some_and(|i| i >= c.series.len()) {
        return Err(bad("chart.addElement", "no such series"));
    }
    let targets: Vec<usize> = (0..c.series.len()).filter(|i| only.is_none_or(|o| o == *i)).collect();
    if !on {
        for i in targets {
            if let Some(se) = c.series.get_mut(i) {
                se.error_bars.clear();
            }
        }
        return Ok(());
    }
    let e = error_bars_param(p)?;
    let eligible: Vec<usize> = targets
        .into_iter()
        .filter(|i| {
            let k = gridcraft_chart::series_plot_kind(c, *i);
            gridcraft_chart::supports_error_bars(k)
                && (e.direction == ErrorBarDirection::Y || matches!(k, ChartKind::Scatter | ChartKind::ScatterLines | ChartKind::Bubble))
        })
        .collect();
    if eligible.is_empty() {
        return Err(bad(
            "chart.addElement",
            if e.direction == ErrorBarDirection::X {
                "X error bars need a scatter or bubble series"
            } else {
                "error bars need a 2-D column, bar, line, area, scatter or bubble series"
            },
        ));
    }
    for i in eligible {
        if let Some(se) = c.series.get_mut(i) {
            se.error_bars.retain(|o| o.direction != e.direction);
            se.error_bars.push(e.clone());
        }
    }
    Ok(())
}

/// Longest reference or array text accepted for custom error amounts.
const MAX_ERROR_REF: usize = 8192;

/// A text option of `chart.addElement` errorBars: `default` when absent or null, an error when present and not text.
fn word<'a>(p: &'a Json, k: &str, default: &'static str) -> Result<&'a str> {
    match p.get(k).filter(|v| !v.is_null()) {
        None => Ok(default),
        Some(v) => v.as_str().ok_or_else(|| bad("chart.addElement", format!("`{k}` must be text"))),
    }
}

/// The error bars described by `chart.addElement`'s errorBars parameters. Defaults follow
/// Excel's menu: Standard Error; Percentage is 5%, Standard Deviation 1, Fixed Value 1.
fn error_bars_param(p: &Json) -> Result<ErrorBars> {
    // A key that is absent or null takes its default; one that is present but unusable is an error.
    let given = |k: &str| p.get(k).filter(|v| !v.is_null());
    let value = |default: f64| -> Result<f64> {
        match given("value") {
            None => Ok(default),
            Some(v) => v
                .as_f64()
                .filter(|v| v.is_finite() && *v >= 0.0)
                .ok_or_else(|| bad("chart.addElement", "`value` must be a finite number that is not negative")),
        }
    };
    let amount = match word(p, "type", "standardError")? {
        "standardError" => ErrorAmount::StdErr,
        "percentage" => ErrorAmount::Percentage(value(5.0)?),
        "standardDeviation" => ErrorAmount::StdDev(value(1.0)?),
        "fixed" => ErrorAmount::Fixed(value(1.0)?),
        "custom" => {
            let r = |k: &str| -> Result<Option<String>> {
                match word(p, k, "")?.trim() {
                    "" => Ok(None),
                    t if t.len() > MAX_ERROR_REF => Err(bad("chart.addElement", format!("`{k}` is too long"))),
                    t => {
                        let t = t.strip_prefix('=').unwrap_or(t).trim();
                        match gridcraft_formula::parse(t) {
                            Ok(gridcraft_formula::Expr::Ref(_) | gridcraft_formula::Expr::Name(_)) => Ok(Some(t.to_string())),
                            // One row: the file keeps a flat list.
                            Ok(gridcraft_formula::Expr::Array(rows)) if rows.len() == 1 => Ok(Some(t.to_string())),
                            _ => Err(bad("chart.addElement", format!("`{k}` must be a reference, a name or a one-row array constant"))),
                        }
                    }
                }
            };
            let (plus, minus) = (r("plus")?, r("minus")?);
            if plus.is_none() && minus.is_none() {
                return Err(bad("chart.addElement", "custom error bars need `plus` or `minus`"));
            }
            ErrorAmount::Custom { plus, minus }
        }
        other => return Err(bad("chart.addElement", format!("unknown error bar type `{other}`"))),
    };
    let direction = match word(p, "direction", "y")? {
        "y" => ErrorBarDirection::Y,
        "x" => ErrorBarDirection::X,
        other => return Err(bad("chart.addElement", format!("unknown error bar direction `{other}`"))),
    };
    let sides = match word(p, "display", "both")? {
        "both" => ErrorBarSides::Both,
        "plus" => ErrorBarSides::Plus,
        "minus" => ErrorBarSides::Minus,
        other => return Err(bad("chart.addElement", format!("unknown error bar display `{other}`"))),
    };
    let no_end_cap = match word(p, "endStyle", "cap")? {
        "cap" => false,
        "noCap" => true,
        other => return Err(bad("chart.addElement", format!("unknown error bar end style `{other}`"))),
    };
    let color = match given("color") {
        None => None,
        Some(v) => Some(crate::cmd::format::color_param(Some(v)).ok_or_else(|| bad("chart.addElement", "`color` is not a colour"))?),
    };
    let width = match given("width") {
        None => None,
        Some(v) => Some(
            v.as_f64().filter(|w| w.is_finite() && *w > 0.0).ok_or_else(|| bad("chart.addElement", "`width` must be a positive number"))?.min(100.0)
                as f32,
        ),
    };
    Ok(ErrorBars { direction, sides, amount, no_end_cap, color: color.filter(|c| *c != Color::Auto), width, dash: None })
}

/// The trendline described by `chart.addElement`'s trendline parameters (Excel's Add Chart
/// Element ▸ Trendline choices, plus the Format Trendline options).
fn trendline_param(p: &Json) -> Result<Trendline> {
    let num = |k: &str| Trendline::clamp_forecast(f64_param(p, k).unwrap_or(0.0));
    let mut t = Trendline {
        forward: num("forward"),
        backward: num("backward"),
        display_equation: bool_param(p, "displayEquation").unwrap_or(false),
        display_r_squared: bool_param(p, "displayRSquared").unwrap_or(false),
        ..Trendline::default()
    };
    t.kind = match str_param(p, "type").unwrap_or("linear") {
        "linear" => TrendlineKind::Linear,
        // Excel's Linear Forecast: a linear trendline projected two periods ahead.
        "linearForecast" => {
            if t.forward == 0.0 {
                t.forward = 2.0;
            }
            TrendlineKind::Linear
        }
        "exponential" => TrendlineKind::Exponential,
        "logarithmic" => TrendlineKind::Logarithmic,
        "power" => TrendlineKind::Power,
        "polynomial" => TrendlineKind::Polynomial(u32_param(p, "order").unwrap_or(2).clamp(2, 6) as u8),
        "movingAverage" => TrendlineKind::MovingAverage(u32_param(p, "period").unwrap_or(2).clamp(2, 255)),
        other => return Err(bad("chart.addElement", format!("unknown trendline type `{other}`"))),
    };
    Ok(t)
}

pub(super) fn quick_layout(s: &mut Session, p: &Json) -> Result<Json> {
    let n = u32_param(p, "layout").unwrap_or(1);
    with_chart(s, p, |c| {
        let (legend, labels, grid, axes) = match n {
            2 => (LegendPos::Top, true, false, false),
            3 => (LegendPos::Bottom, false, true, false),
            4 => (LegendPos::Bottom, true, false, false),
            5 => (LegendPos::None, false, true, true),
            6 => (LegendPos::Right, false, true, true),
            _ => (LegendPos::Right, false, true, false),
        };
        c.legend = legend;
        c.data_labels = labels;
        c.gridlines = grid;
        if axes {
            c.x_title.get_or_insert_with(|| "Axis Title".into());
            c.y_title.get_or_insert_with(|| "Axis Title".into());
        } else {
            c.x_title = None;
            c.y_title = None;
        }
        Ok(())
    })
}

pub(super) fn change_colors(s: &mut Session, p: &Json) -> Result<Json> {
    let explicit: Option<Vec<Color>> =
        p.get("colors").and_then(Json::as_array).map(|a| a.iter().filter_map(|c| c.as_str().and_then(Color::from_hex)).collect());
    let palette = str_param(p, "palette").unwrap_or("colorful").to_string();
    with_chart(s, p, |c| {
        for (i, se) in c.series.iter_mut().enumerate() {
            se.color = match &explicit {
                Some(cols) if !cols.is_empty() => cols.get(i % cols.len()).copied(),
                _ => match palette.as_str() {
                    "monochrome" => Some(Color::Theme(4, (-400 + (i as i16 * 200)).clamp(-800, 800))),
                    p if p.starts_with("accent") => {
                        let k: u8 = p.trim_start_matches("accent").parse().unwrap_or(1);
                        Some(Color::Theme(3 + k.clamp(1, 6), (-500 + i as i16 * 250).clamp(-800, 800)))
                    }
                    _ => None,
                },
            };
        }
        Ok(())
    })
}

pub(super) fn select_data(s: &mut Session, p: &Json) -> Result<Json> {
    let d = s.doc()?;
    // A new data range rebuilds the series, as in Excel's Select Data › Chart data range.
    let rebuilt = match str_param(p, "range") {
        Some(range) => {
            let range = range.trim_start_matches('=');
            let (sheet_name, body) = split_sheet(range);
            let src_si = match sheet_name {
                Some(n) => d.wb.sheet_index(&n).ok_or_else(|| bad("chart.selectData", "no such sheet"))?,
                None => d.wb.active_sheet(),
            };
            let r = RangeRef::parse(body).ok_or_else(|| bad("chart.selectData", "not a range"))?;
            if r.count() > 1_000_000 {
                return Err(bad("chart.selectData", "range too large for a chart"));
            }
            let src = d.wb.sheet(src_si).ok_or(EngineError::NoDocument)?;
            let by_rows = bool_param(p, "byRows").unwrap_or(r.width() > r.height() + 1);
            let series = crate::cmd::insert::series_from_range(src, r, by_rows);
            Some((series, format!("{}!{}", gridcraft_formula::quote_sheet(&src.name), r.a1()), by_rows))
        }
        None => None,
    };
    // Horizontal (Category) Axis Labels › Edit: one labels range for every series ("" clears).
    let categories = match str_param(p, "categories") {
        None => None,
        Some(t) if t.trim().trim_start_matches('=').is_empty() => Some(None),
        Some(t) => {
            let t = t.trim().trim_start_matches('=');
            let (sheet_name, body) = split_sheet(t);
            let si = match sheet_name {
                Some(n) => d.wb.sheet_index(&n).ok_or_else(|| bad("chart.selectData", "no such sheet"))?,
                None => d.wb.active_sheet(),
            };
            let r = RangeRef::parse(body).ok_or_else(|| bad("chart.selectData", "`categories` is not a range"))?;
            let name = d.wb.sheet(si).map(|sh| sh.name.clone()).ok_or(EngineError::NoDocument)?;
            let abs = |c: CellRef| format!("${}${}", gridcraft_core::col_to_letters(c.col), c.row + 1);
            Some(Some(format!("{}!{}:{}", gridcraft_formula::quote_sheet(&name), abs(r.start), abs(r.end))))
        }
    };
    let mut remove: Vec<usize> = p
        .get("removeSeries")
        .and_then(Json::as_array)
        .map(|a| a.iter().filter_map(Json::as_u64).filter_map(|i| usize::try_from(i).ok()).collect())
        .unwrap_or_default();
    remove.sort_unstable();
    remove.dedup();
    // Hidden and Empty Cells › Show data in hidden rows and columns (`c:plotVisOnly` off).
    let show_hidden = bool_param(p, "showHiddenData");
    if rebuilt.is_none() && categories.is_none() && remove.is_empty() && show_hidden.is_none() {
        return Err(bad("chart.selectData", "missing `range`, `categories`, `removeSeries` or `showHiddenData`"));
    }
    with_chart(s, p, move |c| {
        if show_hidden == Some(true) && is_chartex_kind(c.kind) {
            return Err(bad("chart.selectData", "`showHiddenData` is unsupported for this chart type"));
        }
        if let Some(v) = show_hidden {
            c.show_hidden_data = v;
        }
        if let Some((series, source, by_rows)) = rebuilt {
            c.series = series;
            crate::cmd::insert::scatter_x_from_first(c.kind, &mut c.series);
            c.source = Some(source);
            c.by_rows = by_rows;
        }
        for i in remove.iter().rev() {
            if *i < c.series.len() && c.series.len() > 1 {
                c.series.remove(*i);
            }
        }
        if let Some(cats) = categories {
            for se in &mut c.series {
                se.categories = cats.clone();
            }
        }
        Ok(())
    })
}

/// Kinds saved as a chartex part (histogram, waterfall, funnel, treemap, sunburst, box & whisker),
/// which have no Hidden and Empty Cells options.
fn is_chartex_kind(k: ChartKind) -> bool {
    matches!(k, ChartKind::Histogram | ChartKind::Waterfall | ChartKind::Funnel | ChartKind::Treemap | ChartKind::Sunburst | ChartKind::BoxWhisker)
}

/// Points the chart's series at another block of cells on their sheet, keeping each series'
/// formatting, as dragging a corner of the selected chart's values outline does (#4389).
pub(super) fn set_values_range(s: &mut Session, p: &Json) -> Result<Json> {
    use crate::chart_data::{ValuesError, chart_data, with_values};
    let text = str_param(p, "range").ok_or_else(|| bad("chart.setValuesRange", "missing `range`"))?;
    let (si, ci) = find_chart(s, p)?;
    let d = s.doc()?;
    let chart = d.wb.sheet(si).and_then(|sh| sh.charts.get(ci)).ok_or_else(|| bad("chart", "no such chart"))?;
    let Some(data) = chart_data(&d.wb, si, chart) else {
        return Err(bad("chart.setValuesRange", "the chart's series are not one block of cells"));
    };
    let (sheet_name, body) = split_sheet(text.trim().trim_start_matches('='));
    if let Some(n) = sheet_name
        && d.wb.sheet_index(&n) != Some(data.sheet)
    {
        return Err(bad("chart.setValuesRange", "the range must be on the sheet the chart's data is on"));
    }
    let to = RangeRef::parse(body).ok_or_else(|| bad("chart.setValuesRange", "not a range"))?;
    let new = with_values(&d.wb, si, chart, to).map_err(|e| match e {
        ValuesError::NotABlock => bad("chart.setValuesRange", "the chart's series are not one block of cells"),
        ValuesError::TooLarge => bad("chart.setValuesRange", "range too large for a chart"),
    })?;
    let values = format!("{}!{}", gridcraft_formula::quote_sheet(d.wb.sheet(data.sheet).map_or("", |sh| sh.name.as_str())), to.a1());
    with_chart(s, p, move |c| {
        c.series = new.series;
        c.source = new.source;
        c.by_rows = new.by_rows;
        Ok(())
    })
    .map(|r| json!({"chart": r["chart"], "values": values}))
}

pub(super) fn move_chart(s: &mut Session, p: &Json) -> Result<Json> {
    let (si, ci) = find_chart(s, p)?;
    let target = match p.get("sheet").and_then(Json::as_str) {
        Some(n) => Some(s.doc()?.wb.sheet_index(n).ok_or_else(|| bad("chart.move", "no such sheet"))?),
        None => None,
    };
    let at = cell_param_on(s, p, "at", target.unwrap_or(si))?;
    edit(s, |cx| {
        let mut chart = cx.sheet_mut(si)?.charts.remove(ci);
        let moved_cell = at.is_some_and(|cell| cell != chart.anchor.cell);
        if let Some(a) = at {
            chart.anchor.cell = a;
        }
        let dest = target.unwrap_or(si);
        if dest != si || moved_cell {
            chart.anchor.hidden_end = None;
        }
        cx.sheet_mut(dest)?.charts.push(chart);
        Ok(Json::Null)
    })
}

/// Highest point index Format Data Point accepts (a worksheet's row count).
const MAX_POINT_INDEX: u64 = 1_048_575;

fn marker_symbol(name: &str) -> Option<MarkerSymbol> {
    Some(match name.trim().to_ascii_lowercase().as_str() {
        "auto" | "automatic" => MarkerSymbol::Auto,
        "none" => MarkerSymbol::None,
        "circle" => MarkerSymbol::Circle,
        "square" => MarkerSymbol::Square,
        "diamond" => MarkerSymbol::Diamond,
        "triangle" => MarkerSymbol::Triangle,
        "x" => MarkerSymbol::X,
        "star" => MarkerSymbol::Star,
        "dot" => MarkerSymbol::Dot,
        "dash" => MarkerSymbol::Dash,
        "plus" => MarkerSymbol::Plus,
        _ => return None,
    })
}

/// Format Selection on a series (`series`) or one of its points (`point`, Format Data Point).
pub(super) fn format_series(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "chart.formatSelection";
    let idx = u32_param(p, "series").unwrap_or(0) as usize;
    let hex = |k: &str| -> Option<Option<Color>> { p.get(k).map(|v| v.as_str().and_then(Color::from_hex)) };
    let color = hex("color");
    let vary = bool_param(p, "varyColors");
    let invert = bool_param(p, "invertIfNegative");
    let invert_color = hex("invertColor");
    let point = match p.get("point") {
        None | Some(Json::Null) => None,
        Some(v) => match v.as_u64() {
            Some(i) if i <= MAX_POINT_INDEX => Some(i as u32),
            _ => return Err(bad(CMD, "`point` must be a point index (0-based)")),
        },
    };
    let marker = match str_param(p, "marker") {
        None => None,
        Some(m) => Some(marker_symbol(m).ok_or_else(|| bad(CMD, "unknown `marker` symbol"))?),
    };
    let marker_size = u32_param(p, "markerSize").map(|v| v.clamp(2, 72) as u8);
    let marker_color = hex("markerColor");
    let marker_line = hex("markerLine");
    let line = hex("line");
    let explosion = u32_param(p, "explosion").map(|v| v.min(400));
    let reset = bool_param(p, "reset").unwrap_or(false);
    with_chart(s, p, |c| {
        // Surface and contour series have no points of their own (CT_SurfaceSer has no dPt).
        let surface = |k: ChartKind| matches!(k, ChartKind::Surface | ChartKind::SurfaceWireframe | ChartKind::Contour | ChartKind::ContourWireframe);
        if point.is_some() && c.series.get(idx).is_some_and(|se| surface(se.kind.unwrap_or(c.kind))) {
            return Err(bad(CMD, "surface and contour charts have no Format Data Point"));
        }
        if let Some(v) = vary {
            c.vary_colors = Some(v);
            // A chart-level setting replaces the per-group flags read from a combo chart.
            for se in &mut c.series {
                se.group_vary_colors = None;
            }
        }
        let Some(se) = c.series.get_mut(idx) else { return Ok(()) };
        let Some(pi) = point else {
            // Format Data Series. With nothing else set, the call sets (or resets) the fill.
            if color.is_some() || (vary.is_none() && invert.is_none() && invert_color.is_none()) {
                se.color = color.flatten();
            }
            if let Some(v) = invert {
                se.invert_if_negative = v;
            }
            if let Some(v) = invert_color {
                se.invert_color = v;
            }
            return Ok(());
        };
        let any = color.is_some()
            || line.is_some()
            || marker.is_some()
            || marker_size.is_some()
            || marker_color.is_some()
            || marker_line.is_some()
            || explosion.is_some()
            || invert.is_some();
        // `invertColor` is a series setting, so it applies even when a point is named.
        if let Some(v) = invert_color {
            se.invert_color = v;
        }
        let series_level = vary.is_some() || invert_color.is_some();
        if reset || (!any && !series_level) {
            // Reset to Match Style.
            se.points.retain(|x| x.index != pi);
            return Ok(());
        }
        if !any {
            // Only chart-wide or series-level settings were given: leave the point as it is.
            return Ok(());
        }
        // A slice closed while the whole series is pulled out keeps its own 0.
        let series_explosion = se.explosion;
        let Some(dp) = se.point_mut(pi) else { return Ok(()) };
        if let Some(v) = color {
            dp.fill = v;
        }
        if let Some(v) = line {
            dp.line = v;
        }
        if let Some(v) = explosion {
            dp.explosion = (v > 0 || series_explosion > 0).then_some(v);
        }
        if let Some(v) = invert {
            dp.invert_if_negative = Some(v);
        }
        if marker.is_some() || marker_size.is_some() || marker_color.is_some() || marker_line.is_some() {
            let m = dp.marker.get_or_insert_with(MarkerFormat::default);
            if let Some(v) = marker {
                m.symbol = v;
            }
            if let Some(v) = marker_size {
                m.size = Some(v);
            }
            if let Some(v) = marker_color {
                m.fill = v;
            }
            if let Some(v) = marker_line {
                m.line = v;
            }
        }
        let empty = DataPoint { index: pi, ..Default::default() };
        se.points.retain(|x| *x != empty);
        Ok(())
    })
}
