use super::sort::sort_key;
use super::{
    AutoFilter, CellRef, EngineError, FilterCriterion, Json, Ordering, RangeRef, Result, Session, Sheet, Value, Workbook, bad, bool_param, col_param,
    data_target, edit, json,
};
use crate::cf::CfCache;
use crate::cmd::format::color_param;
use crate::selection::{current_region, region_beside_tables};
use gridcraft_model::{Color, DateGroup, DateGrouping, PatternType, Style, Table, Theme};

// ---------------------------------------------------------------- filter

pub(super) fn toggle_filter(s: &mut Session, p: &Json) -> Result<Json> {
    let (sheet, r) = data_target(s, p, "data.filter")?;
    crate::cmd::refuse_unless_allowed(s, sheet, "Filtering", |p| p.autofilter)?;
    let explicit = p.get("range").is_some() && !r.is_single();
    // An explicit range is a table's own filter or lies beside every table.
    let named = match s.doc()?.wb.sheet(sheet) {
        Some(sh) if explicit => table_for_range(sh, r)?,
        _ => None,
    };
    // The active cell belongs to the active sheet: on another sheet the table is the one at `range`.
    let at = if sheet == s.doc()?.wb.active_sheet() { s.doc()?.selection.active } else { r.start };
    let has = s.doc()?.wb.sheet(sheet).is_some_and(|sh| sh.autofilter.is_some());
    let in_table = match s.doc()?.wb.sheet(sheet) {
        Some(sh) if explicit => named.and_then(|i| sh.tables.get(i)).map(|t| t.name.clone()),
        Some(sh) => sh.table_at(at).map(|t| t.name.clone()),
        None => None,
    };
    if let Some(name) = in_table {
        return edit(s, |cx| {
            let sh = cx.sheet_mut(sheet)?;
            let Some(t) = sh.tables.iter_mut().find(|t| t.name == name) else { return Ok(Json::Null) };
            if !t.filter_button {
                t.filter_button = true;
                return Ok(Json::Null);
            }
            t.filter_button = false;
            let (tr, own) = (t.range, std::mem::take(&mut t.filter));
            let span = t.data_range();
            // The sheet AutoFilter over this table is the table's live filter: it goes too.
            let live = sh.autofilter.take_if(|af| af.range.intersects(&tr));
            let filtered = !own.is_empty() || live.is_some_and(|af| !af.criteria.is_empty());
            // Reveal the rows this filter hid, except those another filter on the sheet still hides.
            let reveal: Vec<u32> = match span {
                Some(d) if filtered => sh.rows.range(d.start.row..=d.end.row).filter(|(_, info)| info.hidden).map(|(r, _)| *r).collect(),
                _ => Vec::new(),
            };
            let still = hidden_by_other_filters(&cx.wb, sheet, tr);
            if let Some(sh) = cx.wb.sheet_mut(sheet) {
                for r in reveal.into_iter().filter(|r| !still.contains(r)) {
                    if let Some(info) = sh.rows.get_mut(&r) {
                        info.hidden = false;
                    }
                }
            }
            cx.structural = true;
            Ok(Json::Null)
        });
    }
    if has {
        return edit(s, |cx| {
            let sh = cx.sheet_mut(sheet)?;
            // Reveal only rows the filter hid; rows hidden by hand or by a collapsed group stay hidden.
            let filtered: Vec<u32> = sh.rows.keys().copied().filter(|r| sh.is_row_filtered(*r)).collect();
            sh.autofilter = None;
            for r in filtered {
                if let Some(info) = sh.rows.get_mut(&r) {
                    info.hidden = false;
                }
            }
            cx.structural = true;
            Ok(json!({"filter": false}))
        });
    }
    install_filter(s, p)
}

/// The range a table's own filter covers: its header row and data rows.
fn table_filter_range(t: &Table) -> RangeRef {
    match t.data_range() {
        Some(d) if t.header_row => RangeRef::new(t.range.start, d.end),
        _ => t.header_range().unwrap_or(t.range),
    }
}

/// The table whose own filter `r` is, if any: rows of a table across all its columns. A file
/// can't hold a sheet AutoFilter over part of a table, so any other overlap is refused.
fn table_for_range(sh: &Sheet, r: RangeRef) -> Result<Option<usize>> {
    let Some((i, t)) = sh.tables.iter().enumerate().find(|(_, t)| t.range.intersects(&r)) else { return Ok(None) };
    if t.header_row && t.range.contains_range(&r) && r.start.col == t.range.start.col && r.end.col == t.range.end.col {
        return Ok(Some(i));
    }
    Err(bad(
        "data.filter",
        format!("{} covers part of table {}: filter the table itself ({}) or a range beside it", r.a1(), t.name, table_filter_range(t).a1()),
    ))
}

/// Turn a sheet AutoFilter on over `p.range`, or over the data range of the selection. Over a
/// table it is the table's own filter, and takes over the criteria the table already holds.
fn install_filter(s: &mut Session, p: &Json) -> Result<Json> {
    let (sheet, mut r) = data_target(s, p, "data.filter")?;
    let explicit = p.get("range").is_some();
    let d = s.doc()?;
    let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    if !explicit && d.selection.current().is_single() && sh.table_at(d.selection.active).is_none() {
        // Like Excel, a filter started beside a table stops short of it.
        r = region_beside_tables(sh, d.selection.active);
    }
    // A selected header row filters the data below it (#201).
    if !explicit && r.height() == 1 && sh.table_at(r.start).is_none() {
        let below = region_beside_tables(sh, r.start).end.row;
        if below > r.end.row {
            r = RangeRef::new(r.start, CellRef::new(below, r.end.col));
        }
    }
    let table = table_for_range(sh, r)?;
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        let af = match table.and_then(|i| sh.tables.get_mut(i)) {
            Some(t) => {
                t.filter_button = true;
                // Both ranges start at the table's first column, so the column offsets carry over.
                AutoFilter { range: table_filter_range(t), criteria: std::mem::take(&mut t.filter), hidden_buttons: vec![] }
            }
            None => AutoFilter { range: r, criteria: vec![], hidden_buttons: vec![] },
        };
        let range = af.range;
        sh.autofilter = Some(af);
        Ok(json!({"filter": true, "range": range.a1()}))
    })
}

pub(super) fn filter_by(s: &mut Session, p: &Json) -> Result<Json> {
    let sheet = s.doc()?.wb.active_sheet();
    crate::cmd::refuse_unless_allowed(s, sheet, "Filtering", |p| p.autofilter)?;
    let Some(sh) = s.doc()?.wb.sheet(sheet) else { return Err(EngineError::NoDocument) };
    // Without a filter yet, a table's filter is the table: the one at the active cell, else the
    // sheet's only one. The active cell's region would be wrong when it sits outside the table
    // (a report's title above it), and the column would then be "outside the filter range".
    // The only table is that filter when the column asked for is one of its columns and the active
    // cell is a title on its own (a one-row region). A data region of its own beside the table, or
    // a title block that runs into the table, keeps to the region beside the table, as before.
    let active = s.doc()?.selection.active;
    let region = current_region(sh, active);
    let sole = if sh.tables.len() == 1 { sh.tables.first() } else { None }.filter(|t| {
        let in_table = col_param(p.get("column"), t.range.start.col).is_some_and(|c| c >= t.range.start.col && c <= t.range.end.col);
        in_table && region.height() < 2
    });
    // The table's own filter (header and data rows) takes over the criteria the table holds.
    let table_range = sh.table_at(active).or(sole).filter(|t| t.header_row).map(|t| table_filter_range(t).a1());
    let af = match (&sh.autofilter, table_range) {
        (Some(a), _) => a.clone(),
        (None, Some(r)) => {
            install_filter(s, &json!({"range": r}))?;
            s.doc()?.wb.sheet(sheet).and_then(|sh| sh.autofilter.clone()).ok_or_else(|| EngineError::Other("no filter".into()))?
        }
        (None, None) => {
            install_filter(s, &json!({}))?;
            s.doc()?.wb.sheet(sheet).and_then(|sh| sh.autofilter.clone()).ok_or_else(|| EngineError::Other("no filter".into()))?
        }
    };
    let col = match col_param(p.get("column"), af.range.start.col) {
        Some(c) => c,
        // A number too large to be a column is outside the filter range, not a missing parameter.
        None if p.get("column").is_some_and(|v| v.as_u64().is_some()) => return Err(bad("data.filterBy", "column outside the filter range")),
        None => return Err(bad("data.filterBy", "missing `column`")),
    };
    if col < af.range.start.col || col > af.range.end.col {
        return Err(bad("data.filterBy", "column outside the filter range"));
    }
    let off = col - af.range.start.col;
    let crit = if bool_param(p, "clear").unwrap_or(false) {
        None
    } else if let Some(vals) = p.get("values").and_then(Json::as_array) {
        Some(FilterCriterion::Values {
            values: vals.iter().map(crate::cmd::edit::json_to_input).collect(),
            blanks: bool_param(p, "blanks").unwrap_or(false),
        })
    } else if let Some(c) = p.get("custom") {
        let a =
            (c.get("op").and_then(Json::as_str).unwrap_or("=").to_string(), c.get("value").map(crate::cmd::edit::json_to_input).unwrap_or_default());
        let b =
            c.get("op2").and_then(Json::as_str).map(|o| (o.to_string(), c.get("value2").map(crate::cmd::edit::json_to_input).unwrap_or_default()));
        Some(FilterCriterion::Custom { a, b, and: c.get("and").and_then(Json::as_bool).unwrap_or(true) })
    } else if let Some(period) = p.get("period").and_then(Json::as_str) {
        // Date Filters › This Month and the like: the period's days as of today.
        let sys = s.doc()?.wb.date_system;
        let today = gridcraft_core::date::serial_in_system(sys, gridcraft_calc::now_serial());
        let (start, end) = date_period(period, sys, today).ok_or_else(|| bad("data.filterBy", format!("unknown period `{period}`")))?;
        // Kept as Excel's dynamic filter (ECMA-376 Part 1 §18.3.2.5), so a saved file shows the
        // same period and Reapply moves it on with the date; `val` / `maxVal` hold today's days.
        Some(FilterCriterion::DynamicDate { kind: period.to_string(), val: Some(start), max_val: Some(end), val_iso: None, max_val_iso: None })
    } else if let Some(c) = p.get("fillColor") {
        Some(FilterCriterion::FillColor(color_param(Some(c)).ok_or_else(|| bad("data.filterBy", "invalid `fillColor`"))?))
    } else if let Some(c) = p.get("fontColor") {
        Some(FilterCriterion::FontColor(color_param(Some(c)).ok_or_else(|| bad("data.filterBy", "invalid `fontColor`"))?))
    } else if let Some(t) = p.get("top") {
        Some(FilterCriterion::Top10 {
            bottom: t.get("bottom").and_then(Json::as_bool).unwrap_or(false),
            percent: t.get("percent").and_then(Json::as_bool).unwrap_or(false),
            count: t.get("count").and_then(Json::as_u64).unwrap_or(10) as u32,
        })
    } else {
        bool_param(p, "aboveAverage").map(FilterCriterion::AboveAverage)
    };
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        if let Some(a) = sh.autofilter.as_mut() {
            a.criteria.retain(|(o, _)| *o != off);
            if let Some(c) = crit.clone() {
                a.criteria.push((off, c));
            }
        }
        apply_filter(&mut cx.wb, sheet);
        cx.structural = true;
        Ok(Json::Null)
    })?;
    let hidden = s.doc()?.wb.sheet(sheet).map(|sh| sh.rows.values().filter(|r| r.hidden).count()).unwrap_or(0);
    Ok(json!({"hiddenRows": hidden}))
}

/// Does a value-list entry match a cell's text? Case-insensitive for every script
/// (not only ASCII) and accent-sensitive, like the custom `=` comparison.
fn matches_filter_value(a: &str, b: &str) -> bool {
    gridcraft_core::compare_text(a, b) == Ordering::Equal
}

/// Does this format show `n` as a calendar date (with or without a time)? A time of day (`hh:mm`)
/// or a duration (`[h]:mm`) is not one: it is filtered by its exact value, as a number.
fn shows_calendar_date(num_fmt: &str, n: f64) -> bool {
    crate::display::number_format(num_fmt).date_shape(n).is_some_and(|(date, _)| date)
}

/// A whole-day value (a date without a time) compared with a cell shown as a date compares the
/// cell's day: 31 March at 14:24 equals 31 March and is on or before it, also when the criterion
/// has a second condition or came from a file. `None` leaves the comparison exact: a value with
/// a time, a number that isn't shown as a date, or anything not a number.
fn by_day(v: &Value, crit: &str, shown_as_date: impl Fn() -> bool) -> Option<Value> {
    let n = v.as_f64().filter(|n| n.is_finite())?;
    let day = gridcraft_core::parse::parse_number_text(crit).filter(|d| d.is_finite() && d.fract() == 0.0)?;
    (matches!(v, Value::Number(_)) && day >= 0.0 && shown_as_date()).then(|| Value::Number(n.floor()))
}

/// Does a value pass a custom comparison (`>`, `=*abc*`, `<>x`…)?
fn custom_ok(v: &Value, text: &str, op: &str, crit: &str) -> bool {
    let num = gridcraft_core::parse::parse_number_text(crit);
    let cmp = match (v.as_f64(), num) {
        (Some(a), Some(b)) => a.partial_cmp(&b),
        // A numeric ordering comparison only matches numbers; blanks and text never do.
        (None, Some(_)) if matches!(op, "<" | "<=" | ">" | ">=") => None,
        _ => Some(gridcraft_core::compare_text(text, crit)),
    };
    let wild = || crate::cmd::edit::wildcard(&text.to_lowercase(), &crit.to_lowercase());
    // With no wildcard, `~~` still stands for one `~`; compare against the unescaped text.
    let equal = || {
        if crit.contains("~~") { gridcraft_core::compare_text(text, &unescape_tildes(crit)) == Ordering::Equal } else { cmp == Some(Ordering::Equal) }
    };
    match op {
        "=" => {
            if crit.contains(['*', '?']) {
                wild()
            } else {
                equal()
            }
        }
        "<>" => {
            if crit.contains(['*', '?']) {
                !wild()
            } else {
                !equal()
            }
        }
        ">" => cmp == Some(Ordering::Greater),
        "<" => cmp == Some(Ordering::Less),
        ">=" => matches!(cmp, Some(Ordering::Greater | Ordering::Equal)),
        "<=" => matches!(cmp, Some(Ordering::Less | Ordering::Equal)),
        "beginsWith" => text.to_lowercase().starts_with(&crit.to_lowercase()),
        "endsWith" => text.to_lowercase().ends_with(&crit.to_lowercase()),
        "contains" => text.to_lowercase().contains(&crit.to_lowercase()),
        "notContains" => !text.to_lowercase().contains(&crit.to_lowercase()),
        _ => true,
    }
}

/// `~` escapes a following `*`, `?` or `~`; before any other character it is kept as itself.
fn unescape_tildes(crit: &str) -> String {
    let mut out = String::with_capacity(crit.len());
    let mut chars = crit.chars().peekable();
    while let Some(c) = chars.next() {
        match chars.peek() {
            Some(&n) if c == '~' && matches!(n, '*' | '?' | '~') => {
                out.push(n);
                chars.next();
            }
            _ => out.push(c),
        }
    }
    out
}

/// The periods Date Filters offers, as `data.filterBy`'s `period` names them.
pub const DATE_PERIODS: &[&str] = &[
    "tomorrow",
    "today",
    "yesterday",
    "nextWeek",
    "thisWeek",
    "lastWeek",
    "nextMonth",
    "thisMonth",
    "lastMonth",
    "nextQuarter",
    "thisQuarter",
    "lastQuarter",
    "nextYear",
    "thisYear",
    "lastYear",
    "yearToDate",
];

/// The serials `[start, end)` a date period covers as of `today` (a serial in `sys`): weeks start
/// on Sunday, quarters in January, April, July and October; Year to Date runs to the end of today.
/// `None` for an unknown period or one outside the date system's range.
pub fn date_period(period: &str, sys: gridcraft_core::DateSystem, today: f64) -> Option<(f64, f64)> {
    use gridcraft_core::date::{datetime_from_serial, serial_from_ymd};
    let t = today.floor();
    let dt = datetime_from_serial(sys, t)?;
    let (y, m) = (i64::from(dt.year), i64::from(dt.month));
    let ymd = |y: i64, m: i64| serial_from_ymd(sys, y, m, 1);
    let week = t - f64::from(dt.weekday);
    let q = (m - 1) / 3 * 3 + 1;
    Some(match period {
        "tomorrow" => (t + 1.0, t + 2.0),
        "today" => (t, t + 1.0),
        "yesterday" => (t - 1.0, t),
        "nextWeek" => (week + 7.0, week + 14.0),
        "thisWeek" => (week, week + 7.0),
        "lastWeek" => (week - 7.0, week),
        "nextMonth" => (ymd(y, m + 1)?, ymd(y, m + 2)?),
        "thisMonth" => (ymd(y, m)?, ymd(y, m + 1)?),
        "lastMonth" => (ymd(y, m - 1)?, ymd(y, m)?),
        "nextQuarter" => (ymd(y, q + 3)?, ymd(y, q + 6)?),
        "thisQuarter" => (ymd(y, q)?, ymd(y, q + 3)?),
        "lastQuarter" => (ymd(y, q - 3)?, ymd(y, q)?),
        "nextYear" => (ymd(y + 1, 1)?, ymd(y + 2, 1)?),
        "thisYear" => (ymd(y, 1)?, ymd(y + 1, 1)?),
        "lastYear" => (ymd(y - 1, 1)?, ymd(y, 1)?),
        "yearToDate" => (ymd(y, 1)?, t + 1.0),
        _ => return None,
    })
}

/// The colour a cell's fill shows: `Auto` (no fill) unless it has a pattern.
pub(super) fn fill_color(st: &Style) -> Color {
    if st.fill.pattern == PatternType::None { Color::Auto } else { st.fill.fg }
}

/// The fill and font colour cell `c` shows, as the grid paints it: its own, under a conditional
/// format's fill and font colour where a rule sets them, and a colour scale's fill over both
/// (Filter and Sort by Color, and the colours the filter menu lists).
pub(super) fn shown_colors(wb: &Workbook, sheet: usize, sh: &Sheet, c: CellRef, cf: &mut CfCache) -> (Color, Color) {
    let st = wb.styles.get(sh.style_id(c));
    let (mut fill, mut font) = (fill_color(st), st.font.color);
    if let Some(look) = cf.look(wb, sheet, c) {
        if let Some(rule) = &look.style {
            if rule.fill.pattern != PatternType::None {
                fill = rule.fill.fg;
            }
            if rule.font.color != Color::Auto {
                font = rule.font.color;
            }
        }
        if let Some([r, g, b]) = look.scale_fill {
            fill = Color::rgb(r, g, b);
        }
    }
    (fill, font)
}

/// Two colours look the same: equal, or the same RGB once theme colours are resolved, so a
/// theme accent and the RGB it stands for match (filter and sort by colour).
pub(super) fn same_color(a: &Color, b: &Color, theme: &Theme) -> bool {
    a == b || a.resolve(theme).is_some_and(|x| b.resolve(theme) == Some(x))
}

/// What a column of the autofilter holds, for the filter menu: the kind of data (which decides
/// the sort labels and the Number / Text / Date Filters submenu), its header text, whether it is
/// filtered, and the cell and font colours its data cells use (Sort / Filter by Color).
#[derive(Clone, Debug, PartialEq)]
pub struct FilterColumn {
    pub kind: FilterKind,
    pub header: String,
    pub filtered: bool,
    pub fills: Vec<Color>,
    pub fonts: Vec<Color>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterKind {
    Number,
    Text,
    Date,
}

/// At most this many distinct colours are listed per kind; a column painted in more is unusual
/// and the menu stays short.
const MAX_FILTER_COLORS: usize = 32;

/// Describes column `col` of the active autofilter on `sheet` (see [`FilterColumn`]); `None`
/// without an autofilter or for a column outside it. Text wins when a column holds more text
/// than numbers; numbers shown as dates make it a date column when they are most of its numbers.
pub fn filter_column(wb: &Workbook, sheet: usize, col: u32) -> Option<FilterColumn> {
    let sh = wb.sheet(sheet)?;
    let af = sh.autofilter.as_ref()?;
    if col < af.range.start.col || col > af.range.end.col {
        return None;
    }
    let off = col - af.range.start.col;
    let (mut numbers, mut dates, mut texts) = (0usize, 0usize, 0usize);
    let (mut fills, mut fonts): (Vec<Color>, Vec<Color>) = (vec![], vec![]);
    let add = |list: &mut Vec<Color>, c: Color| {
        if list.len() < MAX_FILTER_COLORS && !list.iter().any(|x| same_color(x, &c, &wb.theme)) {
            list.push(c);
        }
    };
    let last = af.range.end.row.min(af.range.start.row.saturating_add(1_000_000)).min(gridcraft_core::MAX_ROWS - 1);
    let mut cf = CfCache::new();
    for row in af.range.start.row + 1..=last {
        let c = CellRef::new(row, col);
        let st = wb.styles.get(sh.style_id(c));
        let (fill, font) = shown_colors(wb, sheet, sh, c, &mut cf);
        add(&mut fills, fill);
        add(&mut fonts, font);
        match sh.value(c) {
            Value::Number(n) => {
                numbers += 1;
                if shows_calendar_date(st.num_fmt.as_str(), n) {
                    dates += 1;
                }
            }
            Value::Text(t) if !t.is_empty() => texts += 1,
            _ => {}
        }
    }
    let kind = if texts > numbers || numbers == 0 {
        FilterKind::Text
    } else if dates * 2 > numbers {
        FilterKind::Date
    } else {
        FilterKind::Number
    };
    let header = crate::display::cell_text(wb, sh, CellRef::new(af.range.start.row, col));
    let filtered = af.criteria.iter().any(|(o, _)| *o == off);
    Some(FilterColumn { kind, header, filtered, fills, fonts })
}

/// The filter's "(Blanks)" group: truly empty cells and zero-length text such as a `=""` result.
fn filter_blank(v: &Value) -> bool {
    v.is_empty() || matches!(v, Value::Text(t) if t.is_empty())
}

/// Excel grows an AutoFilter range when a value is entered in the row right below it, in one of its columns (#2342).
/// A table's own filter is left to the table, and a row typed after a blank row does not count.
/// A formula counts before it is calculated: this runs inside the edit, ahead of the recalc.
pub(crate) fn grow_autofilter(sh: &mut Sheet, at: CellRef) {
    // The AutoFilter checks come first: they are cheap, and most sheets have none.
    let Some(af) = sh.autofilter.as_ref() else { return };
    let r = af.range;
    if r.end.row.checked_add(1) != Some(at.row) || at.col < r.start.col || at.col > r.end.col || sh.tables.iter().any(|t| t.range == r) {
        return;
    }
    if !sh.cells.get(at).is_some_and(|c| !filter_blank(&c.value) || c.formula.is_some()) {
        return;
    }
    let grown = RangeRef::new(r.start, CellRef::new(at.row, r.end.col));
    if let Some(af) = sh.autofilter.as_mut() {
        af.range = grown;
    }
}

/// Whether a date/time falls in a date-group tick: every field down to the group's level matches.
fn date_group_ok(g: &DateGroup, dt: &gridcraft_core::date::DateTime) -> bool {
    let depth = match g.grouping {
        DateGrouping::Year => 1,
        DateGrouping::Month => 2,
        DateGrouping::Day => 3,
        DateGrouping::Hour => 4,
        DateGrouping::Minute => 5,
        DateGrouping::Second => 6,
    };
    let parts = [g.month, g.day, g.hour, g.minute, g.second];
    let actual = [dt.month, dt.day, dt.hour, dt.minute, dt.second];
    dt.year == i32::from(g.year) && parts.iter().zip(actual).take(depth - 1).all(|(want, got)| want.is_some_and(|w| u32::from(w) == got))
}

/// Hides rows of the autofilter range that fail any criterion. A row another filter on the
/// sheet (a table's own) still hides stays hidden.
pub(crate) fn apply_filter(wb: &mut Workbook, sheet: usize) {
    let Some(sh) = wb.sheet(sheet) else { return };
    let Some(af) = sh.autofilter.clone() else { return };
    let hide = failing_rows(wb, sheet, sh, &af);
    let still = hidden_by_other_filters(wb, sheet, af.range);
    let Some(shm) = wb.sheet_mut(sheet) else { return };
    for (row, h) in hide {
        if h {
            shm.rows.entry(row).or_default().hidden = true;
        } else if !still.contains(&row)
            && let Some(e) = shm.rows.get_mut(&row)
        {
            e.hidden = false;
        }
    }
}

/// The rows the filters on `sheet` other than the one over `except` hide: the sheet AutoFilter's
/// and each table's own.
fn hidden_by_other_filters(wb: &Workbook, sheet: usize, except: RangeRef) -> std::collections::HashSet<u32> {
    let Some(sh) = wb.sheet(sheet) else { return Default::default() };
    let tables = sh.tables.iter().filter(|t| !t.filter.is_empty()).map(|t| AutoFilter {
        range: table_filter_range(t),
        criteria: t.filter.clone(),
        hidden_buttons: vec![],
    });
    sh.autofilter
        .iter()
        .cloned()
        .chain(tables)
        .filter(|af| !af.criteria.is_empty() && !af.range.intersects(&except))
        .flat_map(|af| failing_rows(wb, sheet, sh, &af))
        .filter_map(|(row, h)| h.then_some(row))
        .collect()
}

/// Each data row of `af` with whether it fails a criterion.
fn failing_rows(wb: &Workbook, sheet: usize, sh: &Sheet, af: &AutoFilter) -> Vec<(u32, bool)> {
    // An imported range can name rows past the grid; none of those exist to hide.
    let r = RangeRef::new(af.range.start, CellRef::new(af.range.end.row.min(gridcraft_core::MAX_ROWS - 1), af.range.end.col));
    let mut hide = Vec::new();
    // Precompute per-criterion top10 threshold and average once, not per row.
    let mut col_stats: std::collections::HashMap<usize, (Option<f64>, f64)> = std::collections::HashMap::new();
    for (i, (off, c)) in af.criteria.iter().enumerate() {
        if matches!(c, FilterCriterion::Top10 { .. } | FilterCriterion::AboveAverage(_)) {
            let col = r.start.col + off;
            let mut nums: Vec<f64> = (r.start.row + 1..=r.end.row).filter_map(|row| sh.value(CellRef::new(row, col)).as_f64()).collect();
            let avg = if nums.is_empty() { 0.0 } else { nums.iter().sum::<f64>() / nums.len() as f64 };
            let thr = match c {
                FilterCriterion::Top10 { bottom, percent, count } => {
                    nums.sort_by(|a, b| if *bottom { a.partial_cmp(b) } else { b.partial_cmp(a) }.unwrap_or(Ordering::Equal));
                    let k = if *percent { ((nums.len() as f64) * (*count as f64) / 100.0).floor() as usize } else { *count as usize };
                    let k = k.clamp(1, nums.len().max(1));
                    nums.get(k - 1).copied()
                }
                _ => None,
            };
            col_stats.insert(i, (thr, avg));
        }
    }
    // The days each period filter covers as of today.
    let today = gridcraft_core::date::serial_in_system(wb.date_system, gridcraft_calc::now_serial());
    let periods_today: std::collections::HashMap<&str, (f64, f64)> = af
        .criteria
        .iter()
        .filter_map(|(_, c)| match c {
            FilterCriterion::DynamicDate { kind, .. } => date_period(kind, wb.date_system, today).map(|p| (kind.as_str(), p)),
            _ => None,
        })
        .collect();
    let mut cf = CfCache::new();
    for row in r.start.row + 1..=r.end.row {
        let mut visible = true;
        for (i, (off, crit)) in af.criteria.iter().enumerate() {
            let c = CellRef::new(row, r.start.col + off);
            let v = sh.value(c);
            let text = crate::display::cell_text(wb, sh, c);
            let ok = match crit {
                FilterCriterion::Values { values, blanks } => {
                    if filter_blank(&v) {
                        *blanks
                    } else {
                        values.iter().any(|x| matches_filter_value(x, &text) || matches_filter_value(x, &v.display()))
                    }
                }
                FilterCriterion::Custom { a, b, and } => {
                    let shown_as_date = || v.as_f64().is_some_and(|n| shows_calendar_date(wb.styles.get(sh.style_id(c)).num_fmt.as_str(), n));
                    let ok = |op: &str, crit: &str| match by_day(&v, crit, shown_as_date) {
                        Some(day) => custom_ok(&day, &text, op, crit),
                        None => custom_ok(&v, &text, op, crit),
                    };
                    let x = ok(&a.0, &a.1);
                    match b {
                        Some(b) => {
                            let y = ok(&b.0, &b.1);
                            if *and { x && y } else { x || y }
                        }
                        None => x,
                    }
                }
                FilterCriterion::Top10 { bottom, .. } => match (v.as_f64(), col_stats.get(&i)) {
                    (Some(n), Some((thr, _))) => {
                        let thr = thr.unwrap_or(n);
                        if *bottom { n <= thr } else { n >= thr }
                    }
                    _ => false,
                },
                FilterCriterion::AboveAverage(above) => match (v.as_f64(), col_stats.get(&i)) {
                    (Some(n), Some((_, avg))) => {
                        if *above {
                            n > *avg
                        } else {
                            n < *avg
                        }
                    }
                    _ => false,
                },
                FilterCriterion::FillColor(col) => same_color(&shown_colors(wb, sheet, sh, c, &mut cf).0, col, &wb.theme),
                FilterCriterion::FontColor(col) => same_color(&shown_colors(wb, sheet, sh, c, &mut cf).1, col, &wb.theme),
                FilterCriterion::DateGroups { values, blanks, groups } => {
                    if filter_blank(&v) {
                        *blanks
                    } else {
                        values.iter().any(|x| matches_filter_value(x, &text) || matches_filter_value(x, &v.display()))
                            || match v {
                                Value::Number(n) => gridcraft_core::date::datetime_from_serial(wb.date_system, n)
                                    .is_some_and(|dt| groups.iter().any(|g| date_group_ok(g, &dt))),
                                _ => false,
                            }
                    }
                }
                // A period filter set here (it carries its days) is evaluated as of today, as
                // Excel's Reapply does.
                FilterCriterion::DynamicDate { kind, val: Some(_), max_val: Some(_), .. } if periods_today.contains_key(kind.as_str()) => {
                    match (v.as_f64(), periods_today.get(kind.as_str())) {
                        (Some(n), Some((start, end))) if matches!(v, Value::Number(_)) => n >= *start && n < *end,
                        _ => false,
                    }
                }
                // Icons and other dynamic date filters are not evaluated here: the row keeps its current visibility.
                FilterCriterion::Icon { .. } | FilterCriterion::DynamicDate { .. } => !sh.is_row_hidden(row),
            };
            if !ok {
                visible = false;
                break;
            }
        }
        hide.push((row, !visible));
    }
    hide
}

pub(super) fn clear_filter(s: &mut Session, _: &Json) -> Result<Json> {
    let sheet = s.doc()?.wb.active_sheet();
    crate::cmd::refuse_unless_allowed(s, sheet, "Filtering", |p| p.autofilter)?;
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        if let Some(a) = sh.autofilter.as_mut() {
            a.criteria.clear();
        }
        apply_filter(&mut cx.wb, sheet);
        cx.structural = true;
        Ok(Json::Null)
    })
}

pub(super) fn reapply(s: &mut Session, _: &Json) -> Result<Json> {
    let sheet = s.doc()?.wb.active_sheet();
    crate::cmd::refuse_unless_allowed(s, sheet, "Filtering", |p| p.autofilter)?;
    edit(s, |cx| {
        apply_filter(&mut cx.wb, sheet);
        cx.structural = true;
        Ok(Json::Null)
    })
}

/// Distinct display values of a filter column (for the dropdown list).
pub fn filter_values(wb: &Workbook, sheet: usize, col: u32) -> Vec<(String, bool)> {
    let Some(sh) = wb.sheet(sheet) else { return vec![] };
    let Some(af) = &sh.autofilter else { return vec![] };
    let off = col.saturating_sub(af.range.start.col);
    let selected: Option<&FilterCriterion> = af.criteria.iter().find(|(o, _)| *o == off).map(|(_, c)| c);
    let mut seen = std::collections::BTreeMap::new();
    for row in af.range.start.row + 1..=af.range.end.row.min(af.range.start.row + 1_000_000) {
        let c = CellRef::new(row, col);
        let v = sh.value(c);
        let blank = filter_blank(&v);
        let t = if blank { "(Blanks)".to_string() } else { crate::display::cell_text(wb, sh, c) };
        let on = match selected {
            Some(FilterCriterion::Values { values, blanks }) => {
                if blank {
                    *blanks
                } else {
                    values.iter().any(|x| matches_filter_value(x, &t))
                }
            }
            _ => true,
        };
        let key = if blank { sort_key(&Value::Empty) } else { sort_key(&v) };
        seen.entry((key, t)).or_insert(on);
    }
    let mut values: Vec<_> = seen.into_iter().collect();
    values.sort_by(|((a, ta), _), ((b, tb), _)| {
        a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then_with(|| gridcraft_core::compare_text(&a.2, &b.2)).then_with(|| ta.cmp(tb))
    });
    values.into_iter().map(|((_, t), on)| (t, on)).collect()
}
