use super::{
    CellRef, EngineError, Json, LineInfo, RangeRef, Result, Session, bad, bool_param, col_param, data_target, edit, json, outline, parse_lines,
    str_param, target_sheet,
};

// ---------------------------------------------------------------- outline

fn outline_lines(s: &Session, p: &Json) -> Result<(bool, u32, u32)> {
    if let Some(r) = str_param(p, "rows").and_then(parse_lines) {
        return Ok((true, r.start.row, r.end.row));
    }
    if let Some(r) = str_param(p, "cols").and_then(parse_lines) {
        return Ok((false, r.start.col, r.end.col));
    }
    let r = s.doc()?.selection.current();
    match str_param(p, "by") {
        Some("rows") => Ok((true, r.start.row, r.end.row)),
        Some("cols" | "columns") => Ok((false, r.start.col, r.end.col)),
        _ if r.is_full_cols() && !r.is_full_rows() => Ok((false, r.start.col, r.end.col)),
        _ => Ok((true, r.start.row, r.end.row)),
    }
}

/// Outline commands change line visibility and grouping: a protected sheet must allow formatting that axis.
fn refuse_unless_outline_allowed(s: &Session, sheet: usize, rows: bool) -> Result<()> {
    if rows {
        crate::cmd::refuse_unless_allowed(s, sheet, "Formatting rows", |p| p.format_rows)
    } else {
        crate::cmd::refuse_unless_allowed(s, sheet, "Formatting columns", |p| p.format_columns)
    }
}

pub(super) fn group(s: &mut Session, p: &Json, on: bool) -> Result<Json> {
    let si = target_sheet(s, p)?;
    // The selection belongs to the active sheet, so another sheet needs its lines.
    if si != s.doc()?.wb.active_sheet() && p.get("rows").is_none() && p.get("cols").is_none() {
        return Err(bad(if on { "data.group" } else { "data.ungroup" }, "missing `rows` or `cols`: the selection is on the active sheet"));
    }
    let (rows, a, b) = outline_lines(s, p)?;
    refuse_unless_outline_allowed(s, si, rows)?;
    let b = b.min(a.saturating_add(1_048_575));
    if !on {
        // Nothing grouped in the lines: no change and no undo step, as Excel.
        let sh = s.doc()?.wb.sheet(si).ok_or(EngineError::NoDocument)?;
        let map = if rows { &sh.rows } else { &sh.cols };
        if !map.range(a..=b).any(|(_, e)| e.outline > 0) {
            return Ok(Json::Null);
        }
    }
    edit(s, |cx| {
        let sh = cx.sheet_mut(si)?;
        let before = outline::summary_before(sh, rows);
        let map = if rows { &mut sh.rows } else { &mut sh.cols };
        for i in a..=b {
            let e = map.entry(i).or_default();
            e.outline = if on { (e.outline + 1).min(outline::MAX_LEVEL) } else { e.outline.saturating_sub(1) };
            if !on && e.outline == 0 {
                e.hidden = false;
            }
        }
        // A line that is no longer the summary of a group has nothing left to collapse: a stale mark
        // would make the next group there start collapsed.
        if !on {
            let summaries: std::collections::BTreeSet<u32> =
                outline::groups_with(map, before).iter().filter(|g| g.has_summary()).map(|g| g.summary()).collect();
            let lo = a.saturating_sub(1);
            let hi = b.saturating_add(1);
            for (i, e) in map.range_mut(lo..=hi) {
                if e.collapsed && !summaries.contains(i) {
                    e.collapsed = false;
                }
            }
        }
        cx.structural = true; // ungrouping reveals hidden rows: SUBTOTAL(10x) depends on it
        Ok(Json::Null)
    })
}

/// Hide Detail / Show Detail: the innermost group (or the one at `level`) that holds the lines, or
/// failing that the one they are the summary of. Hiding marks the summary line collapsed (the
/// + button, saved to XLSX); showing keeps inner groups that were collapsed on their own collapsed.
pub(super) fn detail(s: &mut Session, p: &Json, hide: bool) -> Result<Json> {
    let (rows, a, b) = outline_lines(s, p)?;
    refuse_unless_outline_allowed(s, s.doc()?.wb.active_sheet(), rows)?;
    let want = p.get("level").and_then(Json::as_u64).map(|l| l.min(outline::MAX_LEVEL as u64) as u8);
    let (all, chosen) = {
        let d = s.doc()?;
        let sh = d.wb.sheet(d.wb.active_sheet()).ok_or(EngineError::NoDocument)?;
        let before = outline::summary_before(sh, rows);
        let all = outline::groups_with(if rows { &sh.rows } else { &sh.cols }, before);
        let level_ok = |g: &outline::OutlineGroup| want.is_none_or(|l| g.level == l);
        let pick = |hit: &dyn Fn(&outline::OutlineGroup) -> bool| -> Vec<outline::OutlineGroup> {
            let hits: Vec<_> = all.iter().filter(|g| level_ok(g) && hit(g)).copied().collect();
            let deepest = hits.iter().map(|g| g.level).max().unwrap_or(0);
            hits.into_iter().filter(|g| g.level == deepest).collect()
        };
        let mut chosen = pick(&|g| g.start <= b && g.end >= a);
        if chosen.is_empty() {
            chosen = pick(&|g| g.has_summary() && g.summary() >= a && g.summary() <= b);
        }
        (all, chosen)
    };
    // No group at the selection: no change and no undo step, as Excel.
    if chosen.is_empty() {
        return Ok(Json::Null);
    }
    edit(s, |cx| {
        let si = cx.sheet_index();
        let sh = cx.sheet_mut(si)?;
        let map = if rows { &mut sh.rows } else { &mut sh.cols };
        for g in chosen {
            // Inner groups collapsed on their own (their summary marked), before this one changes.
            let inner: Vec<outline::OutlineGroup> = all
                .iter()
                .filter(|o| o.level > g.level && o.start >= g.start && o.end <= g.end && o.has_summary() && o.summary() != g.summary())
                .filter(|o| map.get(&o.summary()).is_some_and(|e| e.collapsed))
                .copied()
                .collect();
            for i in g.start..=g.end {
                if let Some(e) = map.get_mut(&i) {
                    set_hidden(e, hide || inner.iter().any(|o| o.contains(i)));
                }
            }
            if !g.has_summary() {
                continue;
            }
            if hide {
                map.entry(g.summary()).or_default().collapsed = true;
            } else if let Some(e) = map.get_mut(&g.summary()) {
                e.collapsed = false;
            }
        }
        cx.structural = true;
        Ok(Json::Null)
    })
}

/// Hides or shows an outline line. A line shown with a zero size (files that hide columns as
/// `width="0" hidden="1"`) gets the default size back, as Unhide does; otherwise + would mark the
/// group expanded and leave it invisible (#1714).
fn set_hidden(e: &mut LineInfo, hidden: bool) {
    e.hidden = hidden;
    if !hidden && e.size == Some(0.0) {
        e.size = None;
    }
}

/// The outline's level buttons: show rows / columns down to outline level `n` (1 = only the
/// top-level summaries); deeper detail is hidden and its summary lines marked collapsed.
pub(super) fn show_levels(s: &mut Session, p: &Json) -> Result<Json> {
    let level = |k: &str| p.get(k).and_then(Json::as_u64).map(|n| n.clamp(1, outline::MAX_LEVEL as u64 + 1) as u8);
    let (rows, cols) = (level("rows"), level("cols"));
    if rows.is_none() && cols.is_none() {
        return Err(EngineError::BadParams {
            cmd: "data.showLevels".into(),
            msg: "give `rows` or `cols`: the outline level to show (1 = top-level summaries only)".into(),
        });
    }
    let active = s.doc()?.wb.active_sheet();
    for (n, is_rows) in [(rows, true), (cols, false)] {
        if n.is_some() {
            refuse_unless_outline_allowed(s, active, is_rows)?;
        }
    }
    edit(s, |cx| {
        let si = cx.sheet_index();
        let sh = cx.sheet_mut(si)?;
        let before = (outline::summary_before(sh, true), outline::summary_before(sh, false));
        for (map, n, before) in [(&mut sh.rows, rows, before.0), (&mut sh.cols, cols, before.1)] {
            let Some(n) = n else { continue };
            let groups = outline::groups_with(map, before);
            for e in map.values_mut().filter(|e| e.outline > 0) {
                set_hidden(e, e.outline >= n);
            }
            // Inner groups come first, so a summary line shared with the group around it ends up
            // as that outer group says.
            for g in groups.into_iter().filter(|g| g.has_summary()) {
                map.entry(g.summary()).or_default().collapsed = g.level >= n;
            }
        }
        cx.structural = true;
        Ok(Json::Null)
    })
}

/// Data ▸ Outline ▸ Settings: whether summary rows sit below their detail and summary columns
/// right of it. A changed direction moves each collapsed group's mark (+) to its new summary line.
/// Moves the collapsed marks of a line axis to the summary line on its new side (`on` is the new
/// setting, `was_before` the old one). A line that nested groups share keeps its mark on the outermost
/// group whose detail is all hidden, or the outermost when none is.
fn move_marks(map: &mut std::collections::BTreeMap<u32, LineInfo>, was_before: bool, on: bool) {
    let mut marked: Vec<outline::OutlineGroup> =
        outline::groups_with(map, was_before).into_iter().filter(|g| g.has_summary() && map.get(&g.summary()).is_some_and(|e| e.collapsed)).collect();
    // A mark on a line that nested groups share moves with the outermost of them whose
    // detail is all hidden, or with the outermost when none is.
    let mut owner: std::collections::BTreeMap<u32, (bool, u8)> = std::collections::BTreeMap::new();
    for g in &marked {
        let key = (!g.collapsed, g.level);
        let best = owner.entry(g.summary()).or_insert(key);
        *best = (*best).min(key);
    }
    marked.retain(|g| owner.get(&g.summary()) == Some(&(!g.collapsed, g.level)));
    for g in &marked {
        if let Some(e) = map.get_mut(&g.summary()) {
            e.collapsed = false;
        }
    }
    for g in marked {
        let g = outline::OutlineGroup { summary_before: !on, ..g };
        if g.has_summary() {
            map.entry(g.summary()).or_default().collapsed = true;
        }
    }
}

pub(super) fn outline_settings(s: &mut Session, p: &Json) -> Result<Json> {
    let si = target_sheet(s, p)?;
    edit(s, |cx| {
        let sh = cx.sheet_mut(si)?;
        for (rows, key) in [(true, "summaryBelow"), (false, "summaryRight")] {
            let Some(on) = bool_param(p, key) else { continue };
            let was_before = outline::summary_before(sh, rows);
            if rows {
                sh.summary_below = on;
            } else {
                sh.summary_right = on;
            }
            if was_before != on {
                continue;
            }
            move_marks(if rows { &mut sh.rows } else { &mut sh.cols }, was_before, on);
        }
        if let Some(on) = bool_param(p, "automaticStyles") {
            sh.outline_apply_styles = on;
        }
        Ok(json!({
            "summaryBelow": sh.summary_below,
            "summaryRight": sh.summary_right,
            "automaticStyles": sh.outline_apply_styles,
        }))
    })
}

pub(super) fn subtotal(s: &mut Session, p: &Json) -> Result<Json> {
    let (sheet, r) = data_target(s, p, "data.subtotal")?;
    let header = bool_param(p, "header").unwrap_or(true);
    let group_col = col_param(p.get("groupBy"), r.start.col).unwrap_or(r.start.col);
    let func = str_param(p, "function").unwrap_or("sum");
    let code = match func {
        "count" => 3,
        "average" => 1,
        "max" => 4,
        "min" => 5,
        "product" => 6,
        _ => 9,
    };
    let cols: Vec<u32> = p
        .get("columns")
        .and_then(Json::as_array)
        .map(|a| a.iter().filter_map(|c| col_param(Some(c), r.start.col)).collect())
        .unwrap_or_else(|| vec![r.end.col]);
    let label = match func {
        "count" => "Count",
        "average" => "Average",
        "max" => "Max",
        "min" => "Min",
        "product" => "Product",
        _ => "Total",
    };
    // Group boundaries (header in the first row).
    let d = s.doc()?;
    let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    // Like Excel, subtotals aren't supported in a table: refuse before anything changes.
    if sh.tables.iter().any(|t| t.range.intersects(&r)) {
        return Err(EngineError::Other(
            "Subtotals aren't available in a table. Convert the table to a range first (Table Design > Convert to Range).".into(),
        ));
    }
    let mut groups: Vec<(u32, u32, String)> = Vec::new();
    let first = r.start.row + u32::from(header);
    // A header with nothing under it has no data to subtotal: Excel refuses and changes nothing.
    if first > r.end.row {
        return Err(bad("data.subtotal", "there are no rows of data below the header row to subtotal; nothing was changed"));
    }
    let mut start = first;
    for row in first..=r.end.row + 1 {
        let cur = sh.value(CellRef::new(row, group_col)).display();
        let prev = sh.value(CellRef::new(start, group_col)).display();
        if row > r.end.row || cur != prev {
            groups.push((start, row - 1, prev));
            start = row;
        }
    }
    // The totals go below each group, so the outline puts summary rows below their detail (the
    // Subtotal dialog's "Summary below data"), in the same undo step.
    if !sh.summary_below {
        s.execute("data.outlineSettings", json!({"sheet": sheet, "summaryBelow": true}))?;
    }
    // Insert a total row after each group, bottom-up so indices stay valid.
    let mut inserted = 0;
    for (g0, g1, name) in groups.iter().rev() {
        s.execute("home.insertRows", json!({"sheet": sheet, "rows": format!("{}:{}", g1 + 2, g1 + 2)}))?;
        let row = g1 + 1;
        let lbl = CellRef::new(row, group_col).a1();
        s.execute("cell.set", json!({"sheet": sheet, "cell": lbl, "input": format!("{name} {label}")}))?;
        for c in &cols {
            let range = RangeRef::new(CellRef::new(*g0, *c), CellRef::new(*g1, *c)).a1();
            s.execute("cell.set", json!({"sheet": sheet, "cell": CellRef::new(row, *c).a1(), "input": format!("=SUBTOTAL({code},{range})")}))?;
        }
        // The total row took the formats of the row above when it was inserted; like Excel, only
        // its label is made bold, not the amounts.
        s.execute("home.bold", json!({"sheet": sheet, "range": lbl, "on": true}))?;
        s.execute("data.group", json!({"sheet": sheet, "rows": format!("{}:{}", g0 + 1, g1 + 1)}))?;
        inserted += 1;
    }
    let last = r.end.row + inserted + 1;
    let lbl = CellRef::new(last, group_col).a1();
    s.execute("home.insertRows", json!({"sheet": sheet, "rows": format!("{}:{}", last + 1, last + 1)}))?;
    s.execute("cell.set", json!({"sheet": sheet, "cell": lbl, "input": format!("Grand {label}")}))?;
    s.execute("home.bold", json!({"sheet": sheet, "range": lbl, "on": true}))?;
    // The grand total runs to the last group's last data row, not over its total row, as Excel
    // writes it: a value typed over that total then stays out of the grand total.
    let last_data = (r.end.row + inserted).saturating_sub(1).max(first);
    for c in &cols {
        let range = RangeRef::new(CellRef::new(first, *c), CellRef::new(last_data, *c)).a1();
        s.execute("cell.set", json!({"sheet": sheet, "cell": CellRef::new(last, *c).a1(), "input": format!("=SUBTOTAL({code},{range})")}))?;
    }
    // One outer group over every data and subtotal row, summarised by the grand total, as in
    // Excel: outline level 1 then shows only the grand total, and level 2 the subtotals.
    s.execute("data.group", json!({"sheet": sheet, "rows": format!("{}:{}", first + 1, last)}))?;
    Ok(json!({"groups": inserted}))
}

/// Most detail spans Auto Outline nests per axis (longest first): nesting compares each span with
/// the accepted ones, so a sheet of running totals must not make that quadratic in its formulas.
const AUTO_OUTLINE_MAX_SPANS: usize = 4096;

/// The detail spans a formula at `at` summarises: a same-sheet `X1:Y2` reference one line wide on
/// the formula's own column (rows) or row (columns) that ends just before it (summary below/right)
/// or starts just after it (summary above/left). Returns `(rows, start, end)` triples.
fn summary_spans(e: &gridcraft_formula::Expr, at: CellRef, sheet: &str, before: (bool, bool), out: &mut Vec<(bool, u32, u32)>) {
    use gridcraft_formula::{Expr, RefKind, SheetSel};
    e.walk(&mut |x| {
        let Expr::Ref(r) = x else { return };
        if !matches!(r.kind, RefKind::Range(..)) {
            return;
        }
        let same_sheet = match &r.sheet {
            SheetSel::Current => true,
            SheetSel::Named(n) => n.eq_ignore_ascii_case(sheet),
            SheetSel::Span(..) | SheetSel::Bang => false,
        };
        let rr = r.range();
        if !same_sheet || rr.is_single() {
            return;
        }
        if rr.start.col == rr.end.col && rr.start.col == at.col {
            let next = if before.0 { at.row.checked_add(1) == Some(rr.start.row) } else { rr.end.row.checked_add(1) == Some(at.row) };
            if next {
                out.push((true, rr.start.row, rr.end.row));
            }
        } else if rr.start.row == rr.end.row && rr.start.row == at.row {
            let next = if before.1 { at.col.checked_add(1) == Some(rr.start.col) } else { rr.end.col.checked_add(1) == Some(at.col) };
            if next {
                out.push((false, rr.start.col, rr.end.col));
            }
        }
    });
}

/// Nests detail spans: longest first, dropping any that partly overlaps an accepted one.
fn nest_spans(mut spans: Vec<(u32, u32)>) -> Vec<(u32, u32)> {
    spans.sort_unstable_by_key(|&(a, b)| (std::cmp::Reverse(b.saturating_sub(a)), a));
    spans.dedup();
    spans.truncate(AUTO_OUTLINE_MAX_SPANS);
    let mut kept: Vec<(u32, u32)> = Vec::new();
    for (a, b) in spans {
        let partial = kept.iter().any(|&(x, y)| a <= y && x <= b && !(x <= a && b <= y) && !(a <= x && y <= b));
        if !partial {
            kept.push((a, b));
        }
    }
    kept
}

/// Data ▸ Outline ▸ Group ▸ Auto Outline: groups the detail rows and columns that summary formulas
/// total, nested by span, in the sheet's outline direction. The outline of each axis it groups is
/// replaced within the outlined block (the whole sheet for a single-cell selection).
pub(super) fn auto_outline(s: &mut Session, p: &Json) -> Result<Json> {
    let si = target_sheet(s, p)?;
    let d = s.doc()?;
    let block = if str_param(p, "range").is_some() {
        Some(super::target_range(s, p)?)
    } else if si == d.wb.active_sheet() {
        Some(d.selection.current()).filter(|r| !r.is_single())
    } else {
        None
    };
    let sh = d.wb.sheet(si).ok_or(EngineError::NoDocument)?;
    let before = (outline::summary_before(sh, true), outline::summary_before(sh, false));
    let mut found = Vec::new();
    for (at, cell) in sh.cells.iter() {
        if block.is_some_and(|b| !b.contains(at)) {
            continue;
        }
        if let Some(e) = cell.formula.as_ref().and_then(|f| f.expr()) {
            summary_spans(&e, at, &sh.name, before, &mut found);
        }
    }
    let inside =
        |rows: bool, a: u32, b: u32| block.is_none_or(|r| if rows { r.start.row <= a && b <= r.end.row } else { r.start.col <= a && b <= r.end.col });
    let axis = |rows: bool| nest_spans(found.iter().filter(|&&(r, a, b)| r == rows && inside(r, a, b)).map(|&(_, a, b)| (a, b)).collect());
    let (row_spans, col_spans) = (axis(true), axis(false));
    if row_spans.is_empty() && col_spans.is_empty() {
        return Err(bad("data.autoOutline", "Cannot create an outline. No summary formulas refer to the rows or columns next to them."));
    }
    for (spans, rows) in [(&row_spans, true), (&col_spans, false)] {
        if !spans.is_empty() {
            refuse_unless_outline_allowed(s, si, rows)?;
        }
    }
    edit(s, |cx| {
        let sh = cx.sheet_mut(si)?;
        for (spans, rows) in [(row_spans, true), (col_spans, false)] {
            if spans.is_empty() {
                continue;
            }
            let lines = block.map_or((0, u32::MAX), |r| if rows { (r.start.row, r.end.row) } else { (r.start.col, r.end.col) });
            let map = if rows { &mut sh.rows } else { &mut sh.cols };
            for (_, e) in map.range_mut(lines.0..=lines.1) {
                e.outline = 0;
                e.collapsed = false;
            }
            // Each line's level is the number of spans holding it: a sweep over the span edges.
            let mut edges: std::collections::BTreeMap<u32, i64> = std::collections::BTreeMap::new();
            for &(a, b) in &spans {
                *edges.entry(a).or_default() += 1;
                if let Some(end) = b.checked_add(1) {
                    *edges.entry(end).or_default() -= 1;
                }
            }
            let mut depth = 0i64;
            let mut edges = edges.into_iter().peekable();
            while let Some((at, delta)) = edges.next() {
                depth += delta;
                let Some(next) = edges.peek().map(|&(n, _)| n) else { break };
                if depth > 0 {
                    let level = u8::try_from(depth).unwrap_or(u8::MAX).min(outline::MAX_LEVEL);
                    for i in at..next {
                        map.entry(i).or_default().outline = level;
                    }
                }
            }
        }
        cx.structural = true;
        Ok(Json::Null)
    })
}

/// Data ▸ Outline ▸ Ungroup ▸ Clear Outline: removes every outline level of the block's rows and of its
/// columns (the whole sheet for a single-cell selection), shows the detail those levels hid and drops
/// their collapsed marks. Lines hidden outside any group stay hidden. No outline is no error and no
/// undo step.
pub(super) fn clear_outline(s: &mut Session, p: &Json) -> Result<Json> {
    let si = target_sheet(s, p)?;
    let d = s.doc()?;
    let block = if str_param(p, "range").is_some() {
        Some(super::target_range(s, p)?)
    } else if si == d.wb.active_sheet() {
        Some(d.selection.current()).filter(|r| !r.is_single())
    } else {
        None
    };
    let lines = |rows: bool| block.map_or((0, u32::MAX), |r| if rows { (r.start.row, r.end.row) } else { (r.start.col, r.end.col) });
    let sh = d.wb.sheet(si).ok_or(EngineError::NoDocument)?;
    let touched = |rows: bool| {
        let (a, b) = lines(rows);
        let map = if rows { &sh.rows } else { &sh.cols };
        map.range(a..=b).any(|(_, e)| e.outline > 0 || e.collapsed)
    };
    let (do_rows, do_cols) = (touched(true), touched(false));
    for rows in [true, false] {
        refuse_unless_outline_allowed(s, si, rows)?;
    }
    if !do_rows && !do_cols {
        return Ok(json!({"rows": 0, "cols": 0}));
    }
    edit(s, |cx| {
        let sh = cx.sheet_mut(si)?;
        let before = (outline::summary_before(sh, true), outline::summary_before(sh, false));
        let (mut row_count, mut col_count) = (0u32, 0u32);
        for (map, wanted, rows, before, count) in
            [(&mut sh.rows, do_rows, true, before.0, &mut row_count), (&mut sh.cols, do_cols, false, before.1, &mut col_count)]
        {
            if !wanted {
                continue;
            }
            let (a, b) = lines(rows);
            for (_, e) in map.range_mut(a..=b) {
                if e.outline > 0 {
                    e.outline = 0;
                    set_hidden(e, false);
                    *count += 1;
                }
                e.collapsed = false;
            }
            // The summary line just outside the block keeps its mark only for a group that still exists.
            let summary = if before { a.checked_sub(1) } else { b.checked_add(1) };
            if let Some(i) = summary
                && map.get(&i).is_some_and(|e| e.collapsed)
                && !outline::groups_with(map, before).iter().any(|g| g.has_summary() && g.summary() == i)
                && let Some(e) = map.get_mut(&i)
            {
                e.collapsed = false;
            }
        }
        cx.structural = true;
        Ok(json!({"rows": row_count, "cols": col_count}))
    })
}
