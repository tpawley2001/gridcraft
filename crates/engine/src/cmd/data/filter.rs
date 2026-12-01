use super::sort::sort_key;
use super::{
    AutoFilter, CellRef, EngineError, FilterCriterion, Json, Ordering, RangeRef, Result, Session, Sheet, Value, Workbook, bad, bool_param, col_param,
    data_target, edit, json,
};
use crate::cf::CfCache;
use crate::cmd::format::color_param;
use crate::selection::{current_region, current_region_outside_tables};
use gridcraft_model::{Color, DateGroup, DateGrouping, PatternType, Style, Table, Theme};
use std::collections::{HashMap, HashSet};

// ---------------------------------------------------------------- filter

/// Toggles an AutoFilter on the active table or worksheet selection.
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
        // An explicit range over part of the table is refused, as when installing a filter on it.
        if p.get("range").is_some()
            && let Some(sh) = s.doc()?.wb.sheet(sheet)
            && let Some(t) = sh.tables.iter().find(|t| t.name == name)
            && t.range.intersects(&r)
            && !(t.header_row
                && t.range.start.row == r.start.row
                && t.range.contains(r.start)
                && t.range.contains(r.end)
                && r.start.col == t.range.start.col
                && r.end.col == t.range.end.col
                && t.data_range().is_none_or(|data| r.end.row >= data.end.row))
        {
            return Err(bad("data.filter", "a filter range can't overlap a table; filter inside the table instead"));
        }
        return edit(s, |cx| {
            let sh = cx.sheet_mut(sheet)?;
            let Some(ti) = sh.tables.iter().position(|t| t.name == name) else { return Ok(Json::Null) };
            if sh.tables.get(ti).is_some_and(|t| !t.filter_button) {
                if let Some(t) = sh.tables.get_mut(ti) {
                    t.filter_button = true;
                }
                return Ok(Json::Null);
            }
            remove_table_filter(&mut cx.wb, sheet, ti);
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

/// Removes a table's filter: hides its buttons, drops its own criteria and the sheet AutoFilter
/// over it, and reveals the rows that filter hid, except those another filter on the sheet still
/// hides. Data › Filter on a table and turning its Header Row off both do this.
pub(crate) fn remove_table_filter(wb: &mut Workbook, sheet: usize, ti: usize) {
    let Some(sh) = wb.sheet(sheet) else { return };
    let Some(t) = sh.tables.get(ti) else { return };
    let tr = t.range;
    // The filters that go: the table's own criteria and the sheet AutoFilter over it (its live
    // filter). Only the rows their criteria hide come back; a row hidden by hand stays hidden.
    let mut filters = Vec::new();
    if !t.filter.is_empty() {
        filters.push((table_filter_range(t), t.filter.clone()));
    }
    let live = sh.autofilter.as_ref().filter(|af| af.range.intersects(&tr));
    if let Some(af) = live.filter(|af| !af.criteria.is_empty()) {
        filters.push((af.range, af.criteria.clone()));
    }
    let mut reveal = HashSet::new();
    for (range, criteria) in &filters {
        let prepared = PreparedFilter::new(wb, sheet, sh, *range, criteria);
        reveal.extend(
            (prepared.range.start.row.saturating_add(1)..=prepared.range.end.row)
                .filter(|row| sh.is_row_hidden(*row) && !prepared.row_passes(wb, sh, *row, false)),
        );
    }
    // A row another filter on the sheet still hides stays hidden.
    let still = hidden_by_other_filters(wb, sheet, tr);
    let Some(sh) = wb.sheet_mut(sheet) else { return };
    if sh.autofilter.as_ref().is_some_and(|af| af.range.intersects(&tr)) {
        sh.autofilter = None;
    }
    if let Some(t) = sh.tables.get_mut(ti) {
        t.filter_button = false;
        t.filter.clear();
    }
    for r in reveal.into_iter().filter(|r| !still.contains(r)) {
        if let Some(info) = sh.rows.get_mut(&r) {
            info.hidden = false;
        }
    }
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
        r = current_region_outside_tables(sh, d.selection.active);
    }
    // A selected header row filters the data below it (#201).
    if !explicit && r.height() == 1 && sh.table_at(r.start).is_none() {
        let below = current_region_outside_tables(sh, r.start).end.row;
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

/// Applies, updates, or clears an AutoFilter criterion on a column.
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
        let mut values: Vec<String> = vals.iter().map(crate::cmd::edit::json_to_input).collect();
        let identities: Vec<String> = p
            .get("identities")
            .and_then(Json::as_array)
            .map(|arr| arr.iter().filter_map(Json::as_str).map(str::to_string).collect())
            .unwrap_or_default();
        // Callers such as programmatic `data.filterBy` pass `values` without `blanks`;
        // since whitespace-only text belongs to the dropdown's `(Blanks)` group, include blanks
        // automatically unless the caller explicitly passed `blanks`.
        let blanks = bool_param(p, "blanks").unwrap_or_else(|| values.iter().any(|v| v.trim().is_empty()));
        values.retain(|v| !v.trim().is_empty());
        Some(FilterCriterion::Values { values, blanks, identities })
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

/// Character-wise Unicode lowercase key matching `gridcraft_core::compare_text`'s final tie-breaker
/// (avoiding `str::to_lowercase`'s context-sensitive Greek final sigma).
fn filter_case_key(s: &str) -> String {
    s.chars().flat_map(char::to_lowercase).collect()
}

/// Does a value pass a custom comparison (`>`, `=*abc*`, `<>x`…)?
fn custom_ok(v: &Value, text: &str, op: &str, crit: &str) -> bool {
    let num = gridcraft_core::parse::parse_number_text(crit);
    let cmp = match (v.as_f64(), num) {
        (Some(a), Some(b)) => a.partial_cmp(&b),
        // A numeric ordering comparison only matches numbers; blanks and text never do.
        (None, Some(_)) if matches!(op, "<" | "<=" | ">" | ">=") => None,
        _ => {
            let (lhs, rhs) = if matches!(op, "=" | "<>") { (text.trim(), crit.trim()) } else { (text, crit) };
            Some(gridcraft_core::compare_text(lhs, rhs))
        }
    };
    let wild = || crate::cmd::edit::wildcard(&text.trim().to_lowercase(), &crit.trim().to_lowercase());
    // With no wildcard, `~~` still stands for one `~`; compare against the unescaped text.
    let equal = || {
        if crit.contains("~~") {
            gridcraft_core::compare_text(text.trim(), &unescape_tildes(crit.trim())) == Ordering::Equal
        } else {
            cmp == Some(Ordering::Equal)
        }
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

/// Whether a `Values` criterion includes blank and whitespace-only cells, including legacy saved criteria.
fn values_include_blanks(values: &[String], blanks: bool) -> bool {
    blanks || values.iter().any(|x| x.trim().is_empty())
}

/// Percent-encodes arbitrary text into ASCII `[A-Za-z0-9_.-%]` so composite checklist identity
/// tokens never collide on `:` delimiters and serialize cleanly inside XML attributes.
fn pct_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.') {
            out.push(b as char);
        } else {
            let _ = std::fmt::Write::write_fmt(&mut out, format_args!("%{b:02X}"));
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

/// Decodes `pct_encode` output; `None` when it is not valid UTF-8.
fn pct_decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            out.push(u8::from_str_radix(s.get(i + 1..i + 3)?, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Splits a stored identity remainder `<kind>:<val>:<eff>[:<tail>]` into its base key and tail, re-folding the
/// value parts with the Unicode case key. Identities saved with ASCII-only folding (#2912) then compare equal to
/// the current base of every row the dropdown groups under that entry; already-folded identities are unchanged.
fn normalized_identity_base(rest: &str) -> Option<(String, Option<&str>)> {
    let fold = |enc: &str| pct_decode(enc).map_or_else(|| enc.to_string(), |t| pct_encode(&filter_case_key(&t)));
    let mut parts = rest.splitn(4, ':');
    let (kind, val, eff) = (parts.next()?, parts.next()?, parts.next()?);
    Some((format!("{kind}:{}:{}", fold(val), fold(eff)), parts.next()))
}

/// Format-independent, mode-independent `<kind>:<encoded_value>` key of a non-blank cell.
fn typed_value_token(v: &Value) -> String {
    let fold = filter_case_key;
    let (kind, norm) = match v {
        Value::Number(n) => {
            let s = if *n == 0.0 { "0".to_string() } else { fold(v.display().trim()) };
            ("n", s)
        }
        Value::Text(t) => ("t", fold(t.trim())),
        Value::Bool(b) => ("b", if *b { "true".to_string() } else { "false".to_string() }),
        _ => ("e", fold(v.display().trim())),
    };
    format!("{kind}:{}", pct_encode(&norm))
}

/// Non-hidden formula text of `c` (independent of whether `sh.show_formulas` is currently enabled).
fn visible_formula_text<'a>(wb: &Workbook, sh: &'a Sheet, c: CellRef) -> Option<&'a str> {
    let f = sh.cell(c).and_then(|x| x.formula.as_ref())?;
    (!crate::display::formula_hidden(wb, sh, c)).then_some(f.text.as_str())
}

/// Mode-independent `<kind>:<val>:<eff_disp>` base key of a non-blank cell.
///
/// Cells with distinct non-empty formatted displays (`42` vs `42.00`) stay distinct, whereas a cell
/// whose custom format displays only whitespace falls back to its underlying value (`42`), keeping
/// General `42` stable if later formatted as spaces.
fn cell_base_token(wb: &Workbook, sh: &Sheet, c: CellRef, v: &Value) -> String {
    let typed = typed_value_token(v);
    let vtext = crate::display::value_text_as(wb, v, wb.styles.get(sh.style_id(c)).num_fmt.as_str());
    let eff = filter_case_key(if vtext.trim().is_empty() { v.display() } else { vtext }.trim());
    format!("{typed}:{}", pct_encode(&eff))
}

/// Slicer tile text for `c`: formatted value display (mode-independent of Show Formulas),
/// falling back to the underlying value display only when a non-blank cell's formatted display is empty/whitespace.
pub(crate) fn slicer_tile_text(wb: &Workbook, sh: &Sheet, c: CellRef) -> Option<String> {
    let v = sh.value(c);
    if filter_dropdown_blank(&v) {
        return None;
    }
    let vtext = crate::display::value_text_as(wb, &v, wb.styles.get(sh.style_id(c)).num_fmt.as_str());
    let tile = if vtext.trim().is_empty() { v.display().trim().to_string() } else { vtext.trim().to_string() };
    (!tile.is_empty()).then_some(tile)
}

/// Encodes a slicer tile's display key as an identity token (`s:<encoded_tile>`).
pub(crate) fn slicer_identity_token(tile: &str) -> String {
    format!("s:{}", pct_encode(&tile.trim().to_lowercase()))
}

/// Canonical checklist identity for `c`: `"d:<base>"` when formulas and constants share a value
/// group, `"f:<base>:<formula>"` / `"c:<base>"` when formulas are distinguished, or `"w:<base>:<ws>"`
/// when disambiguating whitespace-formatted cells.
fn cell_identity_token(wb: &Workbook, sh: &Sheet, c: CellRef, v: &Value, shown: &str, split_formulas: bool, split_fmtws: bool) -> String {
    let base = cell_base_token(wb, sh, c, v);
    if split_fmtws && shown.trim().is_empty() {
        return format!("w:{base}:{}", pct_encode(&shown.to_ascii_lowercase()));
    }
    if !split_formulas {
        return format!("d:{base}");
    }
    match visible_formula_text(wb, sh, c) {
        Some(ft) => format!("f:{base}:{}", pct_encode(&ft.trim().to_ascii_lowercase())),
        None => format!("c:{base}"),
    }
}

/// Whether stored checklist identity `id` distinguishes formula vs constant rows for `base`.
fn id_splits_base(id: &str, base: &str) -> bool {
    let stored = |rest| normalized_identity_base(rest).filter(|(b, _)| b == base);
    id.strip_prefix("c:").and_then(stored).is_some_and(|(_, tail)| tail.is_none())
        || id.strip_prefix("f:").and_then(stored).is_some_and(|(_, tail)| tail.is_some())
}

/// Checks whether a non-blank cell matches any primary stored identity (`d:`, `c:`, `f:`, `w:`, `s:`).
fn row_matches_primary_identities(wb: &Workbook, sh: &Sheet, c: CellRef, v: &Value, identities: &[String]) -> bool {
    let base = cell_base_token(wb, sh, c, v);
    // Stored bases are re-folded, so identities saved with ASCII-only folding match every row of their merged entry.
    let stored = |rest| normalized_identity_base(rest).filter(|(b, _)| *b == base).map(|(_, tail)| tail);
    let mut formula_enc: Option<Option<String>> = None;
    let mut slicer_enc: Option<Option<String>> = None;
    identities.iter().any(|id| {
        if let Some(rest) = id.strip_prefix("d:") {
            stored(rest) == Some(None)
        } else if let Some(rest) = id.strip_prefix("c:") {
            if stored(rest) != Some(None) {
                return false;
            }
            formula_enc.get_or_insert_with(|| visible_formula_text(wb, sh, c).map(|ft| pct_encode(&ft.trim().to_ascii_lowercase()))).is_none()
        } else if let Some(rest) = id.strip_prefix("f:") {
            let Some(Some(tail)) = stored(rest) else {
                return false;
            };
            formula_enc.get_or_insert_with(|| visible_formula_text(wb, sh, c).map(|ft| pct_encode(&ft.trim().to_ascii_lowercase()))).as_deref()
                == Some(tail)
        } else if let Some(rest) = id.strip_prefix("w:") {
            let Some(Some(tail)) = stored(rest) else {
                return false;
            };
            let shown = crate::display::value_text_as(wb, v, wb.styles.get(sh.style_id(c)).num_fmt.as_str());
            shown.trim().is_empty() && pct_encode(&shown.to_ascii_lowercase()) == tail
        } else if let Some(rest) = id.strip_prefix("s:") {
            slicer_enc.get_or_insert_with(|| slicer_tile_text(wb, sh, c).map(|t| pct_encode(&t.to_lowercase()))).as_deref() == Some(rest)
        } else {
            false
        }
    })
}

/// Precomputed per-criterion stats, blank flags, and lowercased value sets for evaluating a filter over rows.
struct PreparedFilter<'a> {
    range: RangeRef,
    criteria: &'a [(u32, FilterCriterion)],
    criterion_blanks: Vec<bool>,
    criterion_values: HashMap<usize, HashSet<String>>,
    col_stats: HashMap<usize, (Option<f64>, f64)>,
    /// The sheet the filter is on, for the conditional formats colour criteria read.
    sheet: usize,
    /// The days each period filter covers as of today.
    periods_today: HashMap<String, (f64, f64)>,
    /// Conditional-format looks, shared by the colour criteria of every row.
    cf: std::cell::RefCell<CfCache>,
}

impl<'a> PreparedFilter<'a> {
    /// Precomputes blank flags, value lookup sets, Top10 thresholds, and column averages once before evaluating rows.
    fn new(wb: &Workbook, sheet: usize, sh: &Sheet, af_range: RangeRef, criteria: &'a [(u32, FilterCriterion)]) -> Self {
        let range = RangeRef::new(af_range.start, CellRef::new(af_range.end.row.min(gridcraft_core::MAX_ROWS - 1), af_range.end.col));
        let criterion_blanks = criteria
            .iter()
            .map(|(_, c)| match c {
                FilterCriterion::Values { values, blanks, .. } => values_include_blanks(values, *blanks),
                _ => false,
            })
            .collect();
        let criterion_values = criteria
            .iter()
            .enumerate()
            .filter_map(|(i, (_, c))| match c {
                FilterCriterion::Values { values, .. } => Some((i, values.iter().map(|v| filter_case_key(v.trim())).collect())),
                _ => None,
            })
            .collect();
        let mut col_stats = HashMap::new();
        for (i, (off, c)) in criteria.iter().enumerate() {
            if matches!(c, FilterCriterion::Top10 { .. } | FilterCriterion::AboveAverage(_)) {
                let Some(col) = range.start.col.checked_add(*off) else {
                    continue;
                };
                let mut nums: Vec<f64> =
                    (range.start.row.saturating_add(1)..=range.end.row).filter_map(|row| sh.value(CellRef::new(row, col)).as_f64()).collect();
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
        let today = gridcraft_core::date::serial_in_system(wb.date_system, gridcraft_calc::now_serial());
        let periods_today = criteria
            .iter()
            .filter_map(|(_, c)| match c {
                FilterCriterion::DynamicDate { kind, .. } => date_period(kind, wb.date_system, today).map(|p| (kind.clone(), p)),
                _ => None,
            })
            .collect();
        Self { range, criteria, criterion_blanks, criterion_values, col_stats, sheet, periods_today, cf: std::cell::RefCell::new(CfCache::new()) }
    }

    /// Evaluates a single criterion `(i, off, crit)` on `row`.
    #[allow(clippy::too_many_arguments)]
    fn criterion_matches(
        &self,
        wb: &Workbook,
        sh: &Sheet,
        row: u32,
        i: usize,
        off: u32,
        crit: &FilterCriterion,
        pre_migration: bool,
        icon_uses_hidden: bool,
    ) -> bool {
        let Some(col) = self.range.start.col.checked_add(off) else {
            return true;
        };
        let c = CellRef::new(row, col);
        let v = sh.value(c);
        let text = crate::display::cell_text(wb, sh, c);
        match crit {
            FilterCriterion::Values { values, blanks, identities } => {
                let matches_non_blank = || {
                    let shown = crate::display::value_text_as(wb, &v, wb.styles.get(sh.style_id(c)).num_fmt.as_str());
                    if identities
                        .iter()
                        .filter_map(|id| id.strip_prefix("fmtws:"))
                        .any(|ws_enc| shown.trim().is_empty() && pct_encode(&shown.to_ascii_lowercase()) == ws_enc)
                    {
                        return true;
                    }
                    let has_primary = identities.iter().any(|id| !id.starts_with("fmtws:"));
                    if has_primary {
                        row_matches_primary_identities(wb, sh, c, &v, identities)
                    } else {
                        self.criterion_values
                            .get(&i)
                            .is_some_and(|set| set.contains(&filter_case_key(text.trim())) || set.contains(&filter_case_key(v.display().trim())))
                    }
                };
                if pre_migration {
                    if filter_blank(&v) {
                        *blanks
                    } else if filter_dropdown_blank(&v) {
                        *blanks || values.iter().any(|x| x.eq_ignore_ascii_case(&text))
                    } else {
                        matches_non_blank()
                    }
                } else if filter_dropdown_blank(&v) {
                    self.criterion_blanks[i]
                } else {
                    matches_non_blank()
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
            FilterCriterion::Top10 { bottom, .. } => match (v.as_f64(), self.col_stats.get(&i)) {
                (Some(n), Some((thr, _))) => {
                    let thr = thr.unwrap_or(n);
                    if *bottom { n <= thr } else { n >= thr }
                }
                _ => false,
            },
            FilterCriterion::AboveAverage(above) => match (v.as_f64(), self.col_stats.get(&i)) {
                (Some(n), Some((_, avg))) => {
                    if *above {
                        n > *avg
                    } else {
                        n < *avg
                    }
                }
                _ => false,
            },
            FilterCriterion::FillColor(col) => same_color(&shown_colors(wb, self.sheet, sh, c, &mut self.cf.borrow_mut()).0, col, &wb.theme),
            FilterCriterion::FontColor(col) => same_color(&shown_colors(wb, self.sheet, sh, c, &mut self.cf.borrow_mut()).1, col, &wb.theme),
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
            FilterCriterion::DynamicDate { kind, val: Some(_), max_val: Some(_), .. } if self.periods_today.contains_key(kind.as_str()) => {
                match (v.as_f64(), self.periods_today.get(kind.as_str())) {
                    (Some(n), Some((start, end))) if matches!(v, Value::Number(_)) => n >= *start && n < *end,
                    _ => false,
                }
            }
            // Icons and other dynamic date filters are retained from files but not evaluated here:
            // the row keeps its current visibility.
            FilterCriterion::Icon { .. } | FilterCriterion::DynamicDate { .. } => !icon_uses_hidden || !sh.is_row_hidden(row),
        }
    }

    /// Whether `row` passes all criteria of this filter (rows outside `range` are unaffected).
    fn row_passes(&self, wb: &Workbook, sh: &Sheet, row: u32, pre_migration: bool) -> bool {
        if self.criteria.is_empty() || row <= self.range.start.row || row > self.range.end.row {
            return true;
        }
        self.criteria.iter().enumerate().all(|(i, (off, crit))| self.criterion_matches(wb, sh, row, i, *off, crit, pre_migration, true))
    }

    /// Whether `row` passes every active criterion except `excluded_offset`.
    fn row_matches_other_columns(&self, wb: &Workbook, sh: &Sheet, row: u32, excluded_offset: u32) -> bool {
        self.criteria
            .iter()
            .enumerate()
            .all(|(i, (off, crit))| *off == excluded_offset || self.criterion_matches(wb, sh, row, i, *off, crit, false, false))
    }
}

/// Collects all active filter ranges and criteria on `sh` (sheet AutoFilter plus table AutoFilters).
fn collect_sheet_filters(sh: &Sheet) -> Vec<(RangeRef, Vec<(u32, FilterCriterion)>)> {
    let mut out = Vec::new();
    if let Some(af) = &sh.autofilter
        && !af.criteria.is_empty()
    {
        out.push((af.range, af.criteria.clone()));
    }
    for t in &sh.tables {
        // A table without a header row has no filter of its own.
        if !t.filter.is_empty() && t.header_row {
            out.push((table_filter_range(t), t.filter.clone()));
        }
    }
    out
}

/// Migrates legacy saved value criteria that listed whitespace-only strings into `blanks: true`
/// on load, revealing only rows that were excluded by the legacy blank rule and are not excluded
/// by any other filter on the sheet (preserving manually hidden rows).
pub(crate) fn migrate_loaded_autofilters(wb: &mut Workbook) {
    let migrate_list = |criteria: &mut [(u32, FilterCriterion)]| -> bool {
        let mut changed = false;
        for (_, crit) in criteria {
            if let FilterCriterion::Values { values, blanks, identities } = crit
                && values.iter().any(|v| v.trim().is_empty())
            {
                for v in values.iter().filter(|v| v.trim().is_empty()) {
                    let tok = format!("fmtws:{}", pct_encode(&v.to_ascii_lowercase()));
                    if !identities.contains(&tok) {
                        identities.push(tok);
                    }
                }
                *blanks = true;
                values.retain(|v| !v.trim().is_empty());
                changed = true;
            }
        }
        changed
    };
    for si in 0..wb.sheets.len() {
        let Some(before_filters) = wb.sheet(si).map(collect_sheet_filters) else { continue };
        let mut any_changed = false;
        if let Some(sh) = wb.sheet_mut(si) {
            if let Some(af) = sh.autofilter.as_mut() {
                any_changed |= migrate_list(&mut af.criteria);
            }
            for t in &mut sh.tables {
                any_changed |= migrate_list(&mut t.filter);
            }
        }
        if !any_changed {
            continue;
        }
        let unhide: Vec<u32> = if let Some(sh) = wb.sheet(si) {
            let after_specs = collect_sheet_filters(sh);
            let old_prepared: Vec<_> = before_filters.iter().map(|(r, c)| PreparedFilter::new(wb, si, sh, *r, c)).collect();
            let new_prepared: Vec<_> = after_specs.iter().map(|(r, c)| PreparedFilter::new(wb, si, sh, *r, c)).collect();
            sh.rows
                .iter()
                .filter(|(_, info)| info.hidden)
                .map(|(&row, _)| row)
                .filter(|&row| {
                    let old_pass = old_prepared.iter().all(|f| f.row_passes(wb, sh, row, true));
                    let new_pass = new_prepared.iter().all(|f| f.row_passes(wb, sh, row, false));
                    !old_pass && new_pass
                })
                .collect()
        } else {
            Vec::new()
        };
        if !unhide.is_empty()
            && let Some(shm) = wb.sheet_mut(si)
        {
            for row in unhide {
                if let Some(info) = shm.rows.get_mut(&row) {
                    info.hidden = false;
                }
            }
        }
    }
}

/// The filter's "(Blanks)" group: truly empty cells and zero-length text such as a `=""` result.
fn filter_blank(v: &Value) -> bool {
    v.is_empty() || matches!(v, Value::Text(t) if t.is_empty())
}

/// Excel AutoFilter's (Blanks) selection also matches whitespace-only text.
/// Do not use this for detecting genuinely empty cells elsewhere.
pub(crate) fn filter_dropdown_blank(v: &Value) -> bool {
    filter_blank(v) || matches!(v, Value::Text(t) if t.trim().is_empty())
}

/// Excel grows an AutoFilter range when a value is entered in the row right below it, in one of its columns (#2342).
/// A table's own filter is left to the table, and a row typed after a blank row does not count.
/// A formula counts before it is calculated: this runs inside the edit, ahead of the recalc.
pub(crate) fn grow_autofilter(sh: &mut Sheet, at: CellRef) {
    // The AutoFilter checks come first: they are cheap, and most sheets have none.
    let Some(af) = sh.autofilter.as_ref() else { return };
    let r = af.range;
    if r.end.row.checked_add(1) != Some(at.row)
        || at.col < r.start.col
        || at.col > r.end.col
        || sh.tables.iter().any(|t| t.range == r || t.filter_range() == Some(r))
    {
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
    let Some(af) = wb.sheet(sheet).and_then(|sh| sh.autofilter.clone()) else { return };
    apply_criteria_range(wb, sheet, af.range, &af.criteria);
}

/// Evaluates `criteria` over `af_range` on `sheet` and updates row visibility. A row another
/// filter on the sheet still hides stays hidden.
fn apply_criteria_range(wb: &mut Workbook, sheet: usize, af_range: RangeRef, criteria: &[(u32, FilterCriterion)]) {
    let hide: Vec<(u32, bool)> = if let Some(sh) = wb.sheet(sheet) {
        let prepared = PreparedFilter::new(wb, sheet, sh, af_range, criteria);
        (prepared.range.start.row.saturating_add(1)..=prepared.range.end.row).map(|row| (row, !prepared.row_passes(wb, sh, row, false))).collect()
    } else {
        return;
    };
    let still = hidden_by_other_filters(wb, sheet, af_range);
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
fn hidden_by_other_filters(wb: &Workbook, sheet: usize, except: RangeRef) -> HashSet<u32> {
    let Some(sh) = wb.sheet(sheet) else { return HashSet::new() };
    collect_sheet_filters(sh)
        .into_iter()
        .filter(|(range, _)| !range.intersects(&except))
        .flat_map(|(range, criteria)| {
            let prepared = PreparedFilter::new(wb, sheet, sh, range, &criteria);
            (prepared.range.start.row.saturating_add(1)..=prepared.range.end.row)
                .filter(|row| !prepared.row_passes(wb, sh, *row, false))
                .collect::<Vec<u32>>()
        })
        .collect()
}

/// Clears all active AutoFilter criteria on the active worksheet.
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

/// Re-evaluates existing AutoFilter criteria against current cell values.
pub(super) fn reapply(s: &mut Session, _: &Json) -> Result<Json> {
    let sheet = s.doc()?.wb.active_sheet();
    crate::cmd::refuse_unless_allowed(s, sheet, "Filtering", |p| p.autofilter)?;
    edit(s, |cx| {
        apply_filter(&mut cx.wb, sheet);
        cx.structural = true;
        Ok(Json::Null)
    })
}

/// One entry in a column's AutoFilter value checklist: its distinct display `label`, the raw
/// criterion `value` (`None` for the `(Blanks)` toggle), its canonical checklist `identity`, and
/// whether it is `checked`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterChoice {
    pub label: String,
    pub value: Option<String>,
    pub identity: Option<String>,
    pub checked: bool,
}

/// Builds the `data.filterBy` parameters from the AutoFilter dropdown's `(choice, checked)` state.
pub fn filter_choices_params(col: &str, active_checks: &[(&FilterChoice, bool)]) -> Json {
    if active_checks.iter().all(|(_, on)| *on) {
        return json!({"column": col, "clear": true});
    }
    let blanks = active_checks.iter().any(|(c, on)| *on && c.value.is_none());
    let vals: Vec<String> = active_checks.iter().filter(|(_, on)| *on).filter_map(|(c, _)| c.value.clone()).collect();
    let ids: Vec<String> = active_checks.iter().filter(|(_, on)| *on).filter_map(|(c, _)| c.identity.clone()).collect();
    json!({"column": col, "values": vals, "identities": ids, "blanks": blanks})
}

/// Builds the `data.filterBy` parameters for filtering `col` by the selected cell `c` ("Filter by Selected Cell's Value").
pub fn filter_by_cell_params(wb: &Workbook, sh: &Sheet, c: CellRef, col: &str) -> Json {
    let v = sh.value(c);
    if filter_dropdown_blank(&v) {
        return json!({"column": col, "values": [], "blanks": true});
    }
    let t = crate::display::cell_text(wb, sh, c);
    let has_visible_formula = sh.show_formulas && visible_formula_text(wb, sh, c).is_some();
    let raw = if has_visible_formula || t.trim().is_empty() { v.display().trim().to_string() } else { t.trim().to_string() };
    let id = cell_identity_token(wb, sh, c, &v, &t, sh.show_formulas, false);
    json!({"column": col, "values": [raw], "identities": [id], "blanks": false})
}

/// Escapes literal text whose trimmed form is `(Blanks)` or `'...(Blanks)...'` by wrapping one
/// outer pair of single quotes, keeping `(Blanks)`, `'(Blanks)'`, and `''(Blanks)''` distinct.
fn escape_reserved_blanks_label(trimmed: &str) -> String {
    let mut inner = trimmed;
    while inner.len() >= 2 && inner.starts_with('\'') && inner.ends_with('\'') {
        inner = &inner[1..inner.len() - 1];
    }
    if inner.eq_ignore_ascii_case("(Blanks)") { format!("'{trimmed}'") } else { trimmed.to_string() }
}

/// Distinct checklist entries from rows matching the other columns' criteria.
/// The current criterion only determines checkboxes, so its unchecked alternatives stay available.
pub fn filter_choices(wb: &Workbook, sheet: usize, col: u32) -> Vec<FilterChoice> {
    column_filter_choices(wb, sheet, col, true)
}

/// Applies edited eligible checklist choices to the whole column's checkbox state, retaining choices hidden by other filters.
pub fn filter_choices_selection(wb: &Workbook, sheet: usize, col: u32, choices: &[FilterChoice]) -> Vec<FilterChoice> {
    let mut edited: std::collections::BTreeMap<Option<String>, bool> = std::collections::BTreeMap::new();
    for c in choices {
        *edited.entry(c.identity.clone()).or_insert(false) |= c.checked;
    }
    let mut selection = column_filter_choices(wb, sheet, col, false);
    for c in &mut selection {
        if let Some(&checked) = edited.get(&c.identity) {
            c.checked = checked;
        }
    }
    selection
}

/// Applies edited eligible label choices to the whole column's checkbox state, retaining choices hidden by other filters.
pub fn filter_selection(wb: &Workbook, sheet: usize, col: u32, choices: &[(String, bool)]) -> Vec<(String, bool)> {
    let mut edited = std::collections::BTreeMap::new();
    for (value, on) in choices {
        *edited.entry(filter_case_key(value)).or_insert(false) |= *on;
    }
    let mut selection: Vec<(String, bool)> = column_filter_choices(wb, sheet, col, false).into_iter().map(|c| (c.label, c.checked)).collect();
    for (value, on) in &mut selection {
        if let Some(checked) = edited.get(&filter_case_key(value)) {
            *on = *checked;
        }
    }
    selection
}

fn column_filter_choices(wb: &Workbook, sheet: usize, col: u32, eligible_only: bool) -> Vec<FilterChoice> {
    let Some(sh) = wb.sheet(sheet) else { return vec![] };
    let Some(af) = &sh.autofilter else { return vec![] };
    if col < af.range.start.col || col > af.range.end.col {
        return vec![];
    }
    let off = col - af.range.start.col;
    let selected = af.criteria.iter().enumerate().find(|(_, (o, _))| *o == off);
    let selected_identities = match selected {
        Some((_, (_, FilterCriterion::Values { identities, .. }))) if !identities.is_empty() => Some(identities.as_slice()),
        _ => None,
    };
    let prepared = PreparedFilter::new(wb, sheet, sh, af.range, &af.criteria);
    type ChoiceBucket = ((u8, i64, String), FilterChoice, (String, &'static str));
    let mut seen: std::collections::BTreeMap<Option<String>, ChoiceBucket> = std::collections::BTreeMap::new();
    // Imported end rows cannot add choices beyond the grid either.
    for row in
        af.range.start.row.saturating_add(1)..=af.range.end.row.min(af.range.start.row.saturating_add(1_000_000)).min(gridcraft_core::MAX_ROWS - 1)
    {
        if eligible_only && !prepared.row_matches_other_columns(wb, sh, row, off) {
            continue;
        }
        let c = CellRef::new(row, col);
        let v = sh.value(c);
        let blank = filter_dropdown_blank(&v);
        let t = if blank { "(Blanks)".to_string() } else { crate::display::cell_text(wb, sh, c) };
        let on = selected.is_none_or(|(i, (crit_off, crit))| prepared.criterion_matches(wb, sh, row, i, *crit_off, crit, false, false));
        if blank {
            seen.entry(None).and_modify(|(_, entry, _)| entry.checked |= on).or_insert((
                sort_key(&Value::Empty),
                FilterChoice { label: t, value: None, identity: None, checked: on },
                (String::new(), ""),
            ));
            continue;
        }
        let base = cell_base_token(wb, sh, c, &v);
        let split_formulas = sh.show_formulas || selected_identities.is_some_and(|ids| ids.iter().any(|id| id_splits_base(id, &base)));
        let split_fmtws = true;
        let shown = crate::display::value_text_as(wb, &v, wb.styles.get(sh.style_id(c)).num_fmt.as_str());
        let id = cell_identity_token(wb, sh, c, &v, &shown, split_formulas, split_fmtws);
        let val_trimmed = v.display().trim().to_string();
        let formula_src = visible_formula_text(wb, sh, c);
        let has_visible_formula = sh.show_formulas && formula_src.is_some();
        let trimmed = t.trim();
        let disp_empty = trimmed.is_empty();
        let base_label = if disp_empty { escape_reserved_blanks_label(&val_trimmed) } else { escape_reserved_blanks_label(trimmed) };
        let raw_value = Some(if has_visible_formula || disp_empty { val_trimmed.clone() } else { trimmed.to_string() });
        let sort = if matches!(v, Value::Text(_)) { (1, 0, base_label.to_ascii_lowercase()) } else { sort_key(&v) };
        let kind_label = match v {
            Value::Number(_) => "number",
            Value::Text(_) => "text",
            Value::Bool(_) => "boolean",
            _ => "error",
        };
        let qualifier = if has_visible_formula {
            format!("result: {val_trimmed}")
        } else if split_formulas && let Some(ft) = formula_src {
            format!("formula: ={ft}")
        } else if disp_empty {
            "formatted blank".to_string()
        } else if !val_trimmed.eq_ignore_ascii_case(base_label.trim()) {
            format!("value: {val_trimmed}")
        } else {
            kind_label.to_string()
        };
        seen.entry(Some(id.clone())).and_modify(|(_, entry, _)| entry.checked |= on).or_insert((
            sort,
            FilterChoice { label: base_label, value: raw_value, identity: Some(id), checked: on },
            (qualifier, kind_label),
        ));
    }
    let mut values: Vec<_> = seen.into_iter().collect();
    values.sort_by(|(id_a, (sort_a, choice_a, _)), (id_b, (sort_b, choice_b, _))| {
        sort_a
            .0
            .cmp(&sort_b.0)
            .then(sort_a.1.cmp(&sort_b.1))
            .then_with(|| gridcraft_core::compare_text(&sort_a.2, &sort_b.2))
            .then_with(|| gridcraft_core::compare_text(&choice_a.label, &choice_b.label))
            .then_with(|| id_a.cmp(id_b))
    });
    let mut label_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (_, (_, choice, _)) in &values {
        *label_counts.entry(choice.label.clone()).or_insert(0) += 1;
    }
    let mut qualified: Vec<(FilterChoice, &'static str)> = values
        .into_iter()
        .map(|(_, (_, mut choice, (qualifier, kind_label)))| {
            if label_counts.get(&choice.label).copied().unwrap_or(0) > 1 && !qualifier.is_empty() {
                choice.label = format!("{} ({qualifier})", choice.label);
            }
            (choice, kind_label)
        })
        .collect();
    let mut qualified_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for (choice, _) in &qualified {
        *qualified_counts.entry(choice.label.clone()).or_insert(0) += 1;
    }
    for (choice, kind_label) in &mut qualified {
        if qualified_counts.get(&choice.label).copied().unwrap_or(0) > 1 && !kind_label.is_empty() {
            if let Some(stem) = choice.label.strip_suffix(')') {
                choice.label = format!("{stem}, {kind_label})");
            } else {
                choice.label = format!("{} ({kind_label})", choice.label);
            }
        }
    }
    qualified.into_iter().map(|(choice, _)| choice).collect()
}

/// Distinct display values of a filter column (for the dropdown list).
pub fn filter_values(wb: &Workbook, sheet: usize, col: u32) -> Vec<(String, bool)> {
    filter_choices(wb, sheet, col).into_iter().map(|c| (c.label, c.checked)).collect()
}

#[cfg(test)]
mod unicode_filter_tests {
    use super::*;

    fn is_hidden(s: &Session, row: u32) -> bool {
        s.doc().unwrap().wb.active().unwrap().rows.get(&row).is_some_and(|info| info.hidden)
    }

    /// Unicode-equivalent labels stay visible and checked in value-list filters.
    #[test]
    fn unicode_value_filter_keeps_rows_and_dropdown_in_sync() {
        let mut s = Session::new();
        s.new_workbook();

        s.execute(
            "range.setValues",
            json!({
                "range": "A1",
                "values": [
                    ["Name"],
                    ["ÁRBOL"],
                    ["árbol"],
                    ["ÉCOLE"],
                    ["école"],
                    ["Pino"]
                ]
            }),
        )
        .unwrap();

        s.execute("data.filter", json!({"range": "A1:A6"})).unwrap();

        s.execute("data.filterBy", json!({"column": "A", "values": ["árbol"]})).unwrap();

        // Both uppercase and lowercase forms must match.
        for row in [1, 2] {
            assert!(!is_hidden(&s, row), "row {row} must remain visible");
        }
        for row in [3, 4, 5] {
            assert!(is_hidden(&s, row), "row {row} must be hidden");
        }

        // Case variants share one dropdown entry (as in Excel), and it shows as selected.
        let options = filter_values(&s.doc().unwrap().wb, 0, 0);
        assert_eq!(options.len(), 3, "{options:?}");
        for (label, expected) in [("ÁRBOL", true), ("ÉCOLE", false), ("Pino", false)] {
            let selected = options.iter().find(|(text, _)| text == label).map(|(_, on)| *on);

            assert_eq!(selected, Some(expected), "{label}: {options:?}");
        }

        // Another accented word uses the same comparison.
        s.execute("data.filterBy", json!({"column": "A", "values": ["école"]})).unwrap();

        for row in [1, 2, 5] {
            assert!(is_hidden(&s, row), "row {row} must be hidden");
        }
        for row in [3, 4] {
            assert!(!is_hidden(&s, row), "row {row} must remain visible");
        }

        // Custom filters and value-list filters must agree.
        s.execute(
            "data.filterBy",
            json!({
                "column": "A",
                "custom": {"op": "=", "value": "árbol"}
            }),
        )
        .unwrap();

        for row in [1, 2] {
            assert!(!is_hidden(&s, row));
        }
        for row in [3, 4, 5] {
            assert!(is_hidden(&s, row));
        }
    }

    /// Numeric values and the special Blanks group keep their existing behavior.
    #[test]
    fn unicode_value_filter_preserves_numbers_and_blanks() {
        let mut s = Session::new();
        s.new_workbook();

        s.execute(
            "range.setValues",
            json!({
                "range": "A1",
                "values": [
                    ["Value"],
                    [42],
                    [""],
                    ["Other"]
                ]
            }),
        )
        .unwrap();

        s.execute("data.filter", json!({"range": "A1:A4"})).unwrap();

        s.execute(
            "data.filterBy",
            json!({
                "column": "A",
                "values": ["42"],
                "blanks": true
            }),
        )
        .unwrap();

        assert!(!is_hidden(&s, 1), "numeric value must match");
        assert!(!is_hidden(&s, 2), "blank must remain visible");
        assert!(is_hidden(&s, 3), "unselected text must be hidden");

        let options = filter_values(&s.doc().unwrap().wb, 0, 0);

        for (label, expected) in [("42", true), ("(Blanks)", true), ("Other", false)] {
            let selected = options.iter().find(|(text, _)| text == label).map(|(_, on)| *on);

            assert_eq!(selected, Some(expected), "{label}");
        }
    }

    /// Value keys use character-wise lowercase just like `compare_text`: `"ΟΣ"` matches `"οσ"`
    /// while remaining distinct from final-sigma `"ος"`.
    #[test]
    fn unicode_value_filter_matches_greek_sigma_consistently_with_compare_text() {
        let mut s = Session::new();
        s.new_workbook();
        s.execute("range.setValues", json!({"range": "A1", "values": [["Name"], ["ΟΣ"], ["οσ"], ["ος"]]})).unwrap();
        s.execute("data.filter", json!({"range": "A1:A4"})).unwrap();

        s.execute("data.filterBy", json!({"column": "A", "values": ["ΟΣ"]})).unwrap();
        assert!(!is_hidden(&s, 1), "ΟΣ must remain visible");
        assert!(!is_hidden(&s, 2), "οσ must match ΟΣ under compare_text");
        assert!(is_hidden(&s, 3), "final-sigma ος is distinct under compare_text");

        // `ΟΣ`/`οσ` share one entry; final-sigma `ος` stays separate.
        let options = filter_values(&s.doc().unwrap().wb, 0, 0);
        assert_eq!(options.len(), 2, "{options:?}");
        for (label, expected) in [("ΟΣ", true), ("ος", false)] {
            let selected = options.iter().find(|(text, _)| text == label).map(|(_, on)| *on);
            assert_eq!(selected, Some(expected), "{label}: {options:?}");
        }
    }

    /// `filter_selection` keeps comparator-distinct labels (`"ΟΣ"` vs `"ος"`) separate when
    /// round-tripping an unchanged selection.
    #[test]
    fn filter_selection_keeps_greek_final_sigma_distinct() {
        let mut s = Session::new();
        s.new_workbook();
        s.execute("range.setValues", json!({"range": "A1", "values": [["Name"], ["ΟΣ"], ["ος"]]})).unwrap();
        s.execute("data.filter", json!({"range": "A1:A3"})).unwrap();
        s.execute("data.filterBy", json!({"column": "A", "values": ["ΟΣ"]})).unwrap();

        let choices = filter_values(&s.doc().unwrap().wb, 0, 0);
        let merged = filter_selection(&s.doc().unwrap().wb, 0, 0, &choices);
        assert_eq!(merged.iter().find(|(t, _)| t == "ΟΣ").map(|(_, on)| *on), Some(true), "{merged:?}");
        assert_eq!(merged.iter().find(|(t, _)| t == "ος").map(|(_, on)| *on), Some(false), "{merged:?}");

        let values: Vec<String> = merged.into_iter().filter_map(|(v, on)| on.then_some(v)).collect();
        s.execute("data.filterBy", json!({"column": "A", "values": values})).unwrap();
        assert!(!is_hidden(&s, 1), "ΟΣ stays visible after unchanged apply");
        assert!(is_hidden(&s, 2), "ος stays excluded after unchanged apply");
    }

    /// A checklist identity saved with ASCII-only folding (`Ä` as `d:t:%C3%84:%C3%84`) still matches its row,
    /// and the dropdown still shows that entry as checked.
    #[test]
    fn legacy_ascii_folded_identity_keeps_matching_its_row() {
        use gridcraft_core::{CellRef, RangeRef};
        use gridcraft_model::AutoFilter;
        let mut s = Session::new();
        s.new_workbook();
        s.execute("range.setValues", json!({"range": "A1", "values": [["Name"], ["Ä"], ["Other"]]})).unwrap();
        let sh = std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().wb).sheet_mut(0).unwrap();
        sh.autofilter = Some(AutoFilter {
            range: RangeRef::new(CellRef::new(0, 0), CellRef::new(2, 0)),
            criteria: vec![(0, FilterCriterion::Values { values: vec!["Ä".into()], blanks: false, identities: vec!["d:t:%C3%84:%C3%84".into()] })],
            hidden_buttons: vec![],
        });
        s.execute("data.reapply", json!({})).unwrap();
        assert!(!is_hidden(&s, 1), "legacy identity must keep its row visible");
        assert!(is_hidden(&s, 2));
        let options = filter_values(&s.doc().unwrap().wb, 0, 0);
        assert_eq!(options.iter().find(|(t, _)| t == "Ä").map(|(_, on)| *on), Some(true), "{options:?}");
        assert_eq!(options.iter().find(|(t, _)| t == "Other").map(|(_, on)| *on), Some(false), "{options:?}");
    }

    /// A legacy identity for one case variant selects every row of the merged entry, as reapplying the unchanged checklist does.
    #[test]
    fn legacy_ascii_folded_identity_matches_all_case_variants_of_its_entry() {
        use gridcraft_core::{CellRef, RangeRef};
        use gridcraft_model::AutoFilter;
        let mut s = Session::new();
        s.new_workbook();
        s.execute("range.setValues", json!({"range": "A1", "values": [["Name"], ["Ä"], ["ä"], ["Other"]]})).unwrap();
        let sh = std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().wb).sheet_mut(0).unwrap();
        sh.autofilter = Some(AutoFilter {
            range: RangeRef::new(CellRef::new(0, 0), CellRef::new(3, 0)),
            criteria: vec![(0, FilterCriterion::Values { values: vec!["Ä".into()], blanks: false, identities: vec!["d:t:%C3%84:%C3%84".into()] })],
            hidden_buttons: vec![],
        });
        s.execute("data.reapply", json!({})).unwrap();
        assert!(!is_hidden(&s, 1) && !is_hidden(&s, 2), "both case variants share the checked entry");
        assert!(is_hidden(&s, 3));
        let choices = filter_choices(&s.doc().unwrap().wb, 0, 0);
        assert_eq!(choices.len(), 2, "{choices:?}");
        let again: Vec<String> = choices.iter().filter(|c| c.checked).filter_map(|c| c.identity.clone()).collect();
        let sh = std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().wb).sheet_mut(0).unwrap();
        sh.autofilter.as_mut().unwrap().criteria = vec![(0, FilterCriterion::Values { values: vec!["Ä".into()], blanks: false, identities: again })];
        s.execute("data.reapply", json!({})).unwrap();
        assert!(!is_hidden(&s, 1) && !is_hidden(&s, 2) && is_hidden(&s, 3), "reapplying the unchanged checklist keeps the same rows");
    }
}
