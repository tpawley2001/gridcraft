use super::sort::sort_key;
use super::{
    AutoFilter, CellRef, EngineError, FilterCriterion, Json, Ordering, RangeRef, Result, Session, Sheet, Value, Workbook, bad, bool_param, col_param,
    data_target, edit, json,
};
use crate::selection::region_beside_tables;
use gridcraft_model::{DateGroup, DateGrouping, Table};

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
    let af = match &sh.autofilter {
        Some(a) => a.clone(),
        None => {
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
    let hide = failing_rows(wb, sh, &af);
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
        .flat_map(|af| failing_rows(wb, sh, &af))
        .filter_map(|(row, h)| h.then_some(row))
        .collect()
}

/// Each data row of `af` with whether it fails a criterion.
fn failing_rows(wb: &Workbook, sh: &Sheet, af: &AutoFilter) -> Vec<(u32, bool)> {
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
                    let k = if *percent { ((nums.len() as f64) * (*count as f64) / 100.0).ceil() as usize } else { *count as usize };
                    let k = k.clamp(1, nums.len().max(1));
                    nums.get(k - 1).copied()
                }
                _ => None,
            };
            col_stats.insert(i, (thr, avg));
        }
    }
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
                    let x = custom_ok(&v, &text, &a.0, &a.1);
                    match b {
                        Some(b) => {
                            let y = custom_ok(&v, &text, &b.0, &b.1);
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
                FilterCriterion::FillColor(col) => wb.styles.get(sh.style_id(c)).fill.fg == *col,
                FilterCriterion::FontColor(col) => wb.styles.get(sh.style_id(c)).font.color == *col,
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
                // Icons and dynamic date filters are not evaluated here: the row keeps its current visibility.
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
