use super::{
    Axis, Cell, CellRef, Edit, EngineError, Formula, Json, MAX_ROWS, RangeRef, Result, Session, Sheet, Style, Table, TableColumn, TotalsFn, bad,
    block, bool_param, edit, json, rewrite, shift_cell_features, str_param, target_range, target_sheet, with,
};

#[cfg(test)]
pub(super) fn compiled() -> bool {
    true
}

// ---------------------------------------------------------------- tables

pub(super) fn insert_table(s: &mut Session, p: &Json) -> Result<Json> {
    let r = block(s, p)?;
    let sheet = target_sheet(s, p)?;
    let d = s.doc()?;
    if d.wb.sheet(sheet).is_some_and(|sh| sh.tables.iter().any(|t| t.range.intersects(&r))) {
        return Err(EngineError::Other("A table can't overlap another table.".into()));
    }
    let arrays = |sh: &gridcraft_model::Sheet| {
        sh.cells.iter().any(|(_, x)| x.formula.as_ref().and_then(|f| f.array).is_some_and(|a| !a.is_single() && a.intersects(&r)))
    };
    if d.wb.sheet(sheet).is_some_and(arrays) {
        return Err(EngineError::Other("Multi-cell array formulas aren't allowed in tables.".into()));
    }
    if r.count() > 50_000_000 {
        return Err(bad("insert.table", "range too large"));
    }
    let header = bool_param(p, "header").unwrap_or_else(|| {
        let sh = d.wb.sheet(sheet);
        sh.is_some_and(|sh| (r.start.col..=r.end.col).all(|c| sh.value(CellRef::new(r.start.row, c)).is_text()) && r.height() > 1)
    });
    let name = str_param(p, "name")
        .map(str::to_string)
        .unwrap_or_else(|| (1..).map(|n| format!("Table{n}")).find(|n| d.wb.table(n).is_none()).unwrap_or_else(|| "Table".into()));
    if !valid_table_name(&name) {
        return Err(EngineError::Other("The name that you entered is not valid.".into()));
    }
    if d.wb.table(&name).is_some() || d.wb.names.iter().any(|n| n.name.eq_ignore_ascii_case(&name)) {
        return Err(EngineError::Other("The name entered already exists. Enter a unique name.".into()));
    }
    // Without a header row, the data moves down a row to make room for one: never a table with it.
    let moves_a_table = |sh: &gridcraft_model::Sheet| {
        sh.tables.iter().any(|t| t.range.end.row >= r.start.row && t.range.start.col <= r.end.col && t.range.end.col >= r.start.col)
    };
    if !header && d.wb.sheet(sheet).is_some_and(moves_a_table) {
        return Err(EngineError::Other("This operation isn't allowed: it would shift cells in a table on your worksheet.".into()));
    }
    let style = str_param(p, "style").unwrap_or("TableStyleMedium2").to_string();
    let id = d.wb.next_object_id();
    edit(s, |cx| {
        // Without a header row, insert one with generic names.
        let r = if header {
            r
        } else {
            let sh = cx.sheet_mut(sheet)?;
            // The header row pushes the data down one row: never off the end of the sheet.
            let last = RangeRef::new(CellRef::new(MAX_ROWS - 1, r.start.col), CellRef::new(MAX_ROWS - 1, r.end.col));
            if sh.cells.iter_range(last).any(|(_, x)| x.has_content()) {
                return Err(EngineError::Other("To prevent possible loss of data, cells can't be pushed off the end of the worksheet.".into()));
            }
            sh.cells.shift_rows_in_cols(r.start.col, r.end.col, r.start.row, 1);
            // Like Insert Cells > Shift down: move merges, conditional formats, notes, links and pictures, and re-point every formula
            // reference (on any sheet) at the cells that moved.
            let e = Edit::InsertCells { axis: Axis::Rows, range: RangeRef::new(r.start, CellRef::new(r.start.row, r.end.col)) };
            shift_cell_features(sh, &e);
            let name = sh.name.clone();
            rewrite(cx, &name, &e)?;
            let sh = cx.sheet_mut(sheet)?;
            for (i, c) in (r.start.col..=r.end.col).enumerate() {
                sh.set_value(CellRef::new(r.start.row, c), gridcraft_core::Value::text(format!("Column{}", i + 1)));
            }
            cx.structural = true;
            RangeRef::new(r.start, CellRef::new((r.end.row + 1).min(MAX_ROWS - 1), r.end.col))
        };
        let sh = cx.sheet_mut(sheet)?;
        // As in Excel, the table unmerges the merged cells it covers: a table can't hold them.
        let merged = sh.merges.len();
        sh.merges.retain(|m| !m.intersects(&r));
        if sh.merges.len() != merged {
            cx.structural = true;
        }
        let sh = cx.sheet_mut(sheet)?;
        let mut names: Vec<String> = Vec::new();
        // Lower-case names taken, and the next suffix for each header, so that thousands of equal
        // headers don't take cubic time.
        let mut taken = std::collections::HashSet::new();
        let mut next_suffix = std::collections::HashMap::new();
        for c in r.start.col..=r.end.col {
            let mut n = sh.value(CellRef::new(r.start.row, c)).display();
            if n.is_empty() {
                n = format!("Column{}", c - r.start.col + 1);
            }
            let base = n.clone();
            let key = base.to_ascii_lowercase();
            let mut k = next_suffix.get(&key).copied().unwrap_or(2);
            while taken.contains(&n.to_ascii_lowercase()) {
                n = format!("{base}{k}");
                k += 1;
            }
            next_suffix.insert(key, k);
            taken.insert(n.to_ascii_lowercase());
            // Headers are text.
            sh.set_value(CellRef::new(r.start.row, c), gridcraft_core::Value::text(n.as_str()));
            names.push(n);
        }
        sh.tables.push(Table {
            query_table: None,
            id,
            name: name.clone(),
            range: r,
            header_row: true,
            totals_row: false,
            columns: names
                .into_iter()
                .map(|n| TableColumn {
                    query_field_id: None,
                    name: n,
                    totals: TotalsFn::None,
                    totals_label: None,
                    formula: None,
                    unique_name: None,
                    xml: None,
                    header_row_dxf: None,
                    data_dxf: None,
                    totals_row_dxf: None,
                    header_row_cell_style: None,
                    data_cell_style: None,
                    totals_row_cell_style: None,
                })
                .collect(),
            style,
            banded_rows: true,
            banded_cols: false,
            first_col: false,
            last_col: false,
            filter_button: true,
            filter: vec![],
            table_type: None,
            connection_id: None,
            header_row_dxf: None,
            data_dxf: None,
            totals_row_dxf: None,
            header_row_cell_style: None,
            data_cell_style: None,
            totals_row_cell_style: None,
            header_row_border_dxf: None,
            table_border_dxf: None,
            totals_row_border_dxf: None,
            sort: None,
            comment: None,
            insert_row: None,
            insert_row_shift: None,
            published: None,
            alt_text: None,
            alt_text_summary: None,
        });
        cx.structural = true;
        Ok(json!({"table": name, "range": r.a1()}))
    })
}

/// Format as Table inside a table restyles that table, as in Excel; elsewhere it makes a new one.
pub(super) fn format_as_table(s: &mut Session, p: &Json) -> Result<Json> {
    // Without a range, the active area decides (as in insert_table), not the first one.
    let r = if p.get("range").is_some() { target_range(s, p)? } else { s.doc()?.selection.current() };
    let sheet = target_sheet(s, p)?;
    let inside = s.doc()?.wb.sheet(sheet).and_then(|sh| sh.tables.iter().find(|t| t.range.contains_range(&r))).map(|t| (t.name.clone(), t.range));
    match inside {
        Some((table, range)) => {
            table_style(s, &with(p, "table", json!(table)))?;
            Ok(json!({"table": table, "range": range.a1()}))
        }
        None => insert_table(s, p),
    }
}

fn find_table(s: &Session, p: &Json) -> Result<(usize, usize)> {
    let d = s.doc()?;
    if let Some(n) = str_param(p, "table") {
        return d.wb.table(n).ok_or_else(|| bad("table", format!("no table named `{n}`")));
    }
    let sheet = d.wb.active_sheet();
    let sh = d.wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    let ti = sh
        .tables
        .iter()
        .position(|t| t.range.contains(d.selection.active))
        .ok_or_else(|| EngineError::Disabled("table".into(), "select a cell in a table".into()))?;
    Ok((sheet, ti))
}

pub(super) fn table_flag(s: &mut Session, p: &Json, which: &str) -> Result<Json> {
    let (si, ti) = find_table(s, p)?;
    let on = bool_param(p, "on");
    edit(s, |cx| {
        let sh = cx.sheet_mut(si)?;
        if which == "totals" {
            total_row_room(sh, ti, on)?;
        }
        let Some(t) = sh.tables.get_mut(ti) else { return Ok(Json::Null) };
        match which {
            "totals" => {
                let v = on.unwrap_or(!t.totals_row);
                if v != t.totals_row {
                    if v && t.range.end.row.saturating_add(1) >= MAX_ROWS {
                        return Err(EngineError::Other("There's no room below the table for the total row.".into()));
                    }
                    t.totals_row = v;
                    if v {
                        t.range.end.row += 1;
                        // A first column that kept its own label or function from before keeps it, as Excel.
                        if let Some(first) = t.columns.first_mut()
                            && first.totals == TotalsFn::None
                            && first.totals_label.is_none()
                        {
                            first.totals_label = Some("Total".into());
                        }
                        if t.columns.len() > 1
                            && let Some(last) = t.columns.last_mut()
                            && last.totals == TotalsFn::None
                        {
                            last.totals = TotalsFn::Sum;
                        }
                    } else {
                        let row = t.range.end.row;
                        t.range.end.row = t.range.end.row.saturating_sub(1);
                        let (c0, c1) = (t.range.start.col, t.range.end.col);
                        for c in c0..=c1 {
                            sh.remove_cell(CellRef::new(row, c));
                        }
                    }
                    write_totals(sh, ti);
                    cx.structural = true;
                }
            }
            "bandedRows" => t.banded_rows = on.unwrap_or(!t.banded_rows),
            "bandedCols" => t.banded_cols = on.unwrap_or(!t.banded_cols),
            "firstCol" => t.first_col = on.unwrap_or(!t.first_col),
            "lastCol" => t.last_col = on.unwrap_or(!t.last_col),
            _ => {}
        }
        Ok(Json::Null)
    })
}

/// Header Row, as Excel: turning it off drops the header row from the table (the range starts one
/// row lower and the header cells are cleared), removes the filter, and keeps the column names in
/// the table definition. Turning it back on restores the row, writes those names into it and shows
/// the filter buttons again; when the row above is taken (or the table starts in row 1) a row's
/// worth of cells is inserted for the header instead of refusing.
pub(super) fn table_header(s: &mut Session, p: &Json, on: Option<bool>) -> Result<Json> {
    let (si, ti) = find_table(s, p)?;
    edit(s, |cx| {
        let Some(t) = cx.wb.sheet(si).and_then(|sh| sh.tables.get(ti)) else { return Ok(Json::Null) };
        let want = on.unwrap_or(!t.header_row);
        if want == t.header_row {
            return Ok(Json::Null);
        }
        let c0 = t.range.start.col;
        let c1 = t.range.end.col;
        if want {
            let start = t.range.start.row;
            let names: Vec<String> = t.columns.iter().map(|c| c.name.clone()).collect();
            // The row above can take the header when it exists, holds nothing in the table's
            // columns and doesn't belong to another table.
            let free_above = start.checked_sub(1).is_some_and(|row| {
                cx.wb.sheet(si).is_some_and(|sh| {
                    (c0..=c1).all(|c| {
                        !sh.tables.iter().enumerate().any(|(i, o)| i != ti && o.range.contains(CellRef::new(row, c)))
                            && sh.cell(CellRef::new(row, c)).is_none_or(|x| x.formula.is_none() && x.value.is_empty())
                    })
                })
            });
            if free_above {
                let new_start = start.saturating_sub(1);
                let Some(t) = cx.wb.sheet_mut(si).and_then(|sh| sh.tables.get_mut(ti)) else { return Ok(Json::Null) };
                t.range.start.row = new_start;
                t.header_row = true;
                t.filter_button = true;
                let Some(sh) = cx.wb.sheet_mut(si) else { return Ok(Json::Null) };
                for (i, name) in names.iter().enumerate() {
                    sh.set_value(CellRef::new(new_start, c0 + i as u32), gridcraft_core::Value::text(name.as_str()));
                }
            } else {
                // Excel inserts a row's worth of cells over the table's columns and shifts the
                // table down, keeping whatever sits above it (a value typed in A1 stays in A1).
                let e = Edit::InsertCells { axis: Axis::Rows, range: RangeRef::new(CellRef::new(start, c0), CellRef::new(start, c1)) };
                let name = {
                    let sh = cx.wb.sheet(si).ok_or(EngineError::NoDocument)?;
                    crate::cmd::sheet::check_table_shift(sh, &e)?;
                    let bottom = RangeRef::new(CellRef::new(MAX_ROWS - 1, c0), CellRef::new(MAX_ROWS - 1, c1));
                    if sh.cells.iter_range(bottom).any(|(_, x)| x.formula.is_some() || !x.value.is_empty()) {
                        return Err(EngineError::Other(
                            "To prevent possible loss of data, Excel cannot shift nonblank cells off of the worksheet.".into(),
                        ));
                    }
                    sh.name.clone()
                };
                let sh = cx.sheet_mut(si)?;
                sh.cells.shift_rows_in_cols(c0, c1, start, 1);
                shift_cell_features(sh, &e);
                rewrite(cx, &name, &e)?;
                let Some(t) = cx.wb.sheet_mut(si).and_then(|sh| sh.tables.get_mut(ti)) else { return Ok(Json::Null) };
                t.range.start.row = start;
                t.header_row = true;
                t.filter_button = true;
                let Some(sh) = cx.wb.sheet_mut(si) else { return Ok(Json::Null) };
                for (i, name) in names.iter().enumerate() {
                    sh.set_value(CellRef::new(start, c0 + i as u32), gridcraft_core::Value::text(name.as_str()));
                }
            }
        } else {
            let old_start = t.range.start.row;
            let data_end = t.range.end.row.saturating_sub(t.totals_row as u32);
            if data_end <= old_start {
                return Err(EngineError::Other("A table without data rows needs its header row.".into()));
            }
            crate::cmd::data::remove_table_filter(&mut cx.wb, si, ti);
            let Some(t) = cx.wb.sheet_mut(si).and_then(|sh| sh.tables.get_mut(ti)) else { return Ok(Json::Null) };
            t.range.start.row = old_start + 1;
            t.header_row = false;
            t.filter_button = false;
            let Some(sh) = cx.wb.sheet_mut(si) else { return Ok(Json::Null) };
            for c in c0..=c1 {
                sh.remove_cell(CellRef::new(old_start, c));
            }
            // The contextual tab follows an active cell: keep it inside the table when the header
            // row it was in just disappeared. `cx.sel` belongs to the active sheet, so a table on
            // another sheet must not move it.
            if cx.wb.active_sheet() == si && cx.sel.active.row == old_start && (c0..=c1).contains(&cx.sel.active.col) {
                let at = CellRef::new(old_start + 1, cx.sel.active.col);
                *cx.sel = crate::selection::Selection { active: at, anchor: at, ranges: vec![RangeRef::new(at, at)] };
            }
        }
        cx.structural = true;
        Ok(Json::Null)
    })
}

/// Filter Button: shows or hides the header dropdowns, as the Table Design box does. Hiding them
/// keeps the criteria and the hidden rows; Data › Filter removes the filter. It needs a header row.
pub(super) fn table_filter_button(s: &mut Session, p: &Json, on: Option<bool>) -> Result<Json> {
    let (si, ti) = find_table(s, p)?;
    edit(s, |cx| {
        let want = on.unwrap_or(!cx.wb.sheet(si).and_then(|sh| sh.tables.get(ti)).is_some_and(|t| t.filter_button));
        set_table_filter_button(cx, si, ti, want)?;
        Ok(Json::Null)
    })
}

/// Applies Filter Button for the Table Design checkbox: it only shows or hides the header
/// dropdowns. The criteria and the rows they hide stay as they are; removing the filter is
/// Data › Filter (`toggle_filter`), which also reveals the rows.
fn set_table_filter_button(cx: &mut crate::cmd::Ctx, si: usize, ti: usize, want: bool) -> Result<()> {
    let Some((header, current)) = cx.wb.sheet(si).and_then(|sh| sh.tables.get(ti)).map(|t| (t.header_row, t.filter_button)) else {
        return Ok(());
    };
    if want && !header {
        return Err(EngineError::Disabled("table.filterButton".into(), "turn Header Row on first".into()));
    }
    if want == current {
        return Ok(());
    }
    let Some(sh) = cx.wb.sheet_mut(si) else { return Ok(()) };
    let af = sh.autofilter.clone();
    if let Some(t) = sh.tables.get_mut(ti) {
        t.filter_button = want;
        // With the arrows hidden the sheet AutoFilter over the table is no longer saved as the
        // table's filter, so its criteria are kept on the table itself (column by column), where
        // they are written with every button hidden.
        if !want && let Some(af) = af.filter(|a| Some(a.range) == t.filter_range()) {
            for (off, c) in af.criteria {
                t.filter.retain(|(o, _)| *o != off);
                t.filter.push((off, c));
            }
            t.filter.sort_by_key(|(o, _)| *o);
        }
    }
    cx.structural = true;
    Ok(())
}

/// Turning the Total Row on takes over the row below the table; refuses (changing nothing) when that row holds a
/// value or formula within the table's columns, or belongs to another table, so nothing is overwritten.
fn total_row_room(sh: &Sheet, ti: usize, on: Option<bool>) -> Result<()> {
    let Some(t) = sh.tables.get(ti) else { return Ok(()) };
    if t.totals_row || !on.unwrap_or(true) {
        return Ok(());
    }
    let Some(row) = t.range.end.row.checked_add(1).filter(|r| *r < MAX_ROWS) else {
        return Err(EngineError::Other("There's no room below the table for the total row.".into()));
    };
    let (c0, c1) = (t.range.start.col, t.range.end.col);
    let occupied = (c0..=c1)
        .any(|c| sh.cell(CellRef::new(row, c)).is_some_and(|cell| cell.formula.is_some() || !matches!(cell.value, gridcraft_core::Value::Empty)));
    if occupied {
        return Err(EngineError::Other(
            "The row below the table isn't empty, so the total row can't be added. Move or clear those cells first.".into(),
        ));
    }
    let other = sh
        .tables
        .iter()
        .enumerate()
        .any(|(i, o)| i != ti && o.range.start.row <= row && row <= o.range.end.row && o.range.start.col <= c1 && c0 <= o.range.end.col);
    if other {
        return Err(EngineError::Other("Another table is directly below this table, so the total row can't be added.".into()));
    }
    Ok(())
}

/// Writes the totals row cells (labels, SUBTOTAL formulas, and custom totals as their own formula).
fn write_totals(sh: &mut Sheet, ti: usize) {
    let Some(t) = sh.tables.get(ti).cloned() else { return };
    if !t.totals_row {
        return;
    }
    let row = t.range.end.row;
    for (i, col) in t.columns.iter().enumerate() {
        let c = CellRef::new(row, t.range.start.col + i as u32);
        if let Some(code) = col.totals.subtotal_code() {
            let f = format!("=SUBTOTAL({code},{})", crate::tables::column_ref(&t.name, &col.name));
            sh.set_cell(
                c,
                Cell { formula: Some(std::sync::Arc::new(Formula::new(&f))), value: gridcraft_core::Value::Empty, style: sh.style_id(c), py: None },
            );
        } else if col.totals == TotalsFn::Custom
            && let Some(text) = col.totals_label.as_deref().map(|l| l.trim_start_matches('=')).filter(|l| !l.trim().is_empty())
        {
            let f = format!("={text}");
            sh.set_cell(
                c,
                Cell { formula: Some(std::sync::Arc::new(Formula::new(&f))), value: gridcraft_core::Value::Empty, style: sh.style_id(c), py: None },
            );
        } else if let Some(l) = &col.totals_label {
            sh.set_value(c, gridcraft_core::Value::text(l.as_str()));
        } else {
            sh.remove_cell(c);
        }
    }
}

pub(super) fn table_total_fn(s: &mut Session, p: &Json) -> Result<Json> {
    let (si, ti) = find_table(s, p)?;
    let col = str_param(p, "column").ok_or_else(|| bad("table.totalFunction", "missing `column`"))?.to_string();
    let f = match str_param(p, "function").unwrap_or("sum") {
        "average" => TotalsFn::Average,
        "count" => TotalsFn::Count,
        "countNums" => TotalsFn::CountNums,
        "max" => TotalsFn::Max,
        "min" => TotalsFn::Min,
        "stdDev" => TotalsFn::StdDev,
        "var" => TotalsFn::Var,
        "none" => TotalsFn::None,
        _ => TotalsFn::Sum,
    };
    edit(s, |cx| {
        let sh = cx.sheet_mut(si)?;
        if let Some(t) = sh.tables.get_mut(ti)
            && let Some(i) = t.column_index(&col)
            && let Some(c) = t.columns.get_mut(i)
        {
            c.totals = f;
        }
        write_totals(sh, ti);
        cx.structural = true;
        Ok(Json::Null)
    })
}

pub(super) fn table_style(s: &mut Session, p: &Json) -> Result<Json> {
    let (si, ti) = find_table(s, p)?;
    let style = str_param(p, "style").unwrap_or("TableStyleMedium2").to_string();
    edit(s, |cx| {
        if let Some(t) = cx.sheet_mut(si)?.tables.get_mut(ti) {
            t.style = style.clone();
        }
        Ok(Json::Null)
    })
}

/// Table names follow the Microsoft name rules, as the xlsx writer does: letters, digits, `_` and `.`,
/// starting with a letter, `_` or `\`, and at most 255 characters. Anything else (a hyphen, say) would
/// read as an operator inside a structured reference, and the writer would rename the table on save.
fn valid_table_name(name: &str) -> bool {
    name.chars().count() <= 255
        && name.starts_with(|c: char| c.is_alphabetic() || c == '_' || c == '\\')
        && CellRef::parse(name).is_none()
        && !crate::cmd::formulas::is_r1c1(name)
        && !crate::cmd::formulas::is_bool_word(name)
        && name.chars().enumerate().all(|(i, c)| c.is_alphanumeric() || c == '_' || c == '.' || (i == 0 && c == '\\'))
}

pub(super) fn table_rename(s: &mut Session, p: &Json) -> Result<Json> {
    let (si, ti) = find_table(s, p)?;
    let name = str_param(p, "name").ok_or_else(|| bad("table.rename", "missing `name`"))?.to_string();
    if !valid_table_name(&name) {
        return Err(EngineError::Other("The name that you entered is not valid.".into()));
    }
    let wb = &s.doc()?.wb;
    if wb.table(&name).is_some_and(|x| x != (si, ti)) || wb.names.iter().any(|n| n.name.eq_ignore_ascii_case(&name)) {
        return Err(EngineError::Other("The name entered already exists. Enter a unique name.".into()));
    }
    edit(s, |cx| {
        let old = cx.wb.sheet(si).and_then(|sh| sh.tables.get(ti)).map(|t| t.name.clone()).unwrap_or_default();
        if let Some(t) = cx.sheet_mut(si)?.tables.get_mut(ti) {
            t.name = name.clone();
        }
        // Every reference to the table follows the rename. A bare name that is also a defined
        // name where it is held resolves to the defined name, so it is not the table; in a
        // workbook name, that is a workbook-level defined name.
        let shadowed: Vec<bool> = (0..cx.wb.sheets.len()).map(|i| cx.wb.name(&old, i).is_some()).collect();
        let shadowed_in_book = cx.wb.names.iter().any(|n| n.scope.is_none() && n.name.eq_ignore_ascii_case(&old));
        let sheet_of: std::collections::HashMap<String, usize> =
            cx.wb.sheets.iter().enumerate().map(|(i, s)| (s.name.to_ascii_lowercase(), i)).collect();
        // A LET or LAMBDA local named like the table is not the table, so its own occurrences are
        // left alone; structured references are never locals. A bare reference inside the scope of
        // a local named like the new name would be captured by it: the rename is refused.
        let captured = std::cell::Cell::new(false);
        let r = crate::cmd::formulas::NameRename { old: &old, new: &name, sheet: None, tables: true, captured: &captured };
        let rename = |sheet: Option<usize>, e: gridcraft_formula::Expr| {
            let shadow = sheet.map_or(shadowed_in_book, |i| shadowed.get(i).copied().unwrap_or(false));
            crate::cmd::formulas::rename_free_name(e, &r, !shadow, &mut Vec::new(), 0)
        };
        cx.wb.rewrite_references(&|host, e| rename(host.sheet, e));
        // A bare PivotTable source binds to a table before a defined name (`pivot::resolve_source`),
        // so a defined name with the old name doesn't shadow it: it follows the rename regardless.
        for i in 0..cx.wb.sheets.len() {
            let names_old = |src: &str| src.trim().trim_start_matches('=').trim().eq_ignore_ascii_case(&old);
            if !cx.wb.sheet(i).is_some_and(|sh| sh.pivots.iter().any(|pt| names_old(&pt.source))) {
                continue;
            }
            for pt in &mut cx.sheet_mut(i)?.pivots {
                if names_old(&pt.source) {
                    pt.source = name.clone();
                }
            }
        }
        crate::cmd::edit::rewrite_python_refs(&mut cx.wb, &|host, e| rename(sheet_of.get(&host.to_ascii_lowercase()).copied(), e))?;
        // Calculated-column formulas too, so later edits of the column still match them.
        crate::calc_column::rewrite_masters(&mut cx.wb, |_, _, e| Some(crate::cmd::formulas::rename_free_name(e, &r, false, &mut Vec::new(), 0)));
        if captured.get() {
            return Err(EngineError::Other(format!(
                "The table can't be renamed to {name}: a LET or LAMBDA in a formula that uses it already has a local name {name}."
            )));
        }
        cx.structural = true;
        Ok(Json::Null)
    })
}

pub(super) fn table_convert(s: &mut Session, p: &Json) -> Result<Json> {
    let (si, ti) = find_table(s, p)?;
    edit(s, |cx| {
        let Some(t) = cx.wb.sheet(si).and_then(|sh| sh.tables.get(ti)).cloned() else { return Ok(Json::Null) };
        // Structured references to the table become ordinary cell references, as in Excel.
        let rewrites = plain_table_refs(&cx.wb, si, &t);
        let rewrites: Vec<_> = rewrites.into_iter().map(|(i, c, e)| (i, c, Formula::from_expr(e))).collect();
        // Qualified references are longer than structured ones. Text past the parser's limit would
        // not parse after saving and reopening, leaving a formula that never recalculates.
        if rewrites.iter().any(|(_, _, f)| f.text.chars().count() > gridcraft_formula::MAX_FORMULA_LEN) {
            return Err(EngineError::Other(format!(
                "Converting to a range would make a formula longer than {} characters.",
                gridcraft_formula::MAX_FORMULA_LEN
            )));
        }
        // Defined names too, through the same resolution, so no name names a table that is gone.
        let names = plain_name_refs(&cx.wb, si, &t);
        if names.iter().any(|(_, f)| f.chars().count() > gridcraft_formula::MAX_FORMULA_LEN) {
            return Err(EngineError::Other(format!(
                "Converting to a range would make a defined name longer than {} characters.",
                gridcraft_formula::MAX_FORMULA_LEN
            )));
        }
        for (k, f) in names {
            if let Some(n) = cx.wb.names.get_mut(k) {
                n.formula = f;
            }
        }
        for (i, c, f) in rewrites {
            if let Some(cell) = cx.wb.sheet_mut(i).and_then(|sh| sh.cells.get_mut(c)) {
                // Keep a legacy array's entered range, a dynamic-array mark and a legacy mark.
                let (array, dynamic, legacy) = cell.formula.as_ref().map_or((None, false, false), |old| (old.array, old.dynamic, old.legacy));
                cell.formula = Some(std::sync::Arc::new(Formula { array, dynamic, legacy, ..f }));
            }
        }
        // Apply the table look as plain formatting, then drop the table.
        let wb = &mut cx.wb;
        let looks: Vec<(CellRef, Style)> = t.range.iter().map(|c| (c, crate::tables::table_cell_style(wb, si, &t, c))).collect();
        for (c, st) in looks {
            let id = wb.styles.intern(st);
            if let Some(sh) = wb.sheet_mut(si) {
                sh.set_style(c, id);
            }
        }
        if let Some(sh) = wb.sheet_mut(si) {
            sh.tables.remove(ti);
        }
        cx.structural = true;
        Ok(Json::Null)
    })
}

/// Every formula that refers to table `t` on sheet `si`, rewritten with ordinary references to the
/// cells it reads: absolute, except that a this-row reference keeps a relative row.
fn plain_table_refs(wb: &gridcraft_model::Workbook, si: usize, t: &Table) -> Vec<(usize, CellRef, gridcraft_formula::Expr)> {
    let mut out = Vec::new();
    for (i, sh) in wb.sheets.iter().enumerate() {
        for (c, x) in sh.cells.iter() {
            let Some(e) = x.formula.as_ref().and_then(|f| f.expr()) else { continue };
            if let Some(ne) = plain_expr(wb, si, t, PlainHost::Cell(i, c), e) {
                out.push((i, c, ne));
            }
        }
    }
    out
}

/// Every defined name whose formula refers to table `t` on sheet `si`, by index into `wb.names`,
/// with its new text: absolute references qualified with the table's sheet, so the name reads
/// the same cells wherever it is used.
fn plain_name_refs(wb: &gridcraft_model::Workbook, si: usize, t: &Table) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (k, n) in wb.names.iter().enumerate() {
        let body = n.formula.trim_start_matches('=');
        let Ok(e) = gridcraft_formula::parse_name(body) else { continue };
        if let Some(ne) = plain_expr(wb, si, t, PlainHost::Name(n.scope), e) {
            let text = gridcraft_formula::print(&ne);
            out.push((k, if n.formula.starts_with('=') { format!("={text}") } else { text }));
        }
    }
    out
}

/// Where a formula being rewritten by [`plain_expr`] is held.
#[derive(Clone, Copy)]
enum PlainHost {
    /// A cell formula on a sheet.
    Cell(usize, CellRef),
    /// A defined name, with its scope (`None` = workbook).
    Name(Option<usize>),
}

/// `e` with every reference to table `t` on sheet `si` replaced by an ordinary reference to the
/// cells it resolves to, or `None` when `e` doesn't refer to the table. In a cell, references are
/// sheet-qualified only off the table's sheet; in a defined name, always. A this-row reference
/// keeps a relative row.
fn plain_expr(wb: &gridcraft_model::Workbook, si: usize, t: &Table, host: PlainHost, e: gridcraft_formula::Expr) -> Option<gridcraft_formula::Expr> {
    use gridcraft_formula::{Expr, RefKind, Reference, SheetSel, StructItem};
    // A defined name holds no position; `at` only matters to a this-row reference.
    let (from, at, in_name) = match host {
        PlainHost::Cell(i, c) => (i, c, false),
        PlainHost::Name(scope) => (scope.unwrap_or(si), CellRef { row: 0, col: 0 }, true),
    };
    let plain = |a: gridcraft_calc::Area, relative_row: bool| {
        let sheet = match wb.sheet(a.sheet) {
            Some(sh) if in_name || a.sheet != from => SheetSel::Named(sh.name.clone()),
            _ => SheetSel::Current,
        };
        let end = |c: CellRef| gridcraft_formula::Anchor { row: c.row, col: c.col, row_abs: !relative_row, col_abs: true };
        let kind = if a.range.is_single() { RefKind::Cell(end(a.range.start)) } else { RefKind::Range(end(a.range.start), end(a.range.end)) };
        Expr::Ref(Reference { sheet, kind })
    };
    let mut hit = false;
    let ne = map_scoped(e, &mut Vec::new(), &mut |x, bound| match x {
        // A name can't hold an unqualified reference: it has no table around it.
        Expr::Struct(st) if st.table.eq_ignore_ascii_case(&t.name) || (!in_name && st.table.is_empty() && from == si && t.range.contains(at)) => {
            hit = true;
            match gridcraft_calc::eval::resolve_struct(wb, from, at, &st) {
                Ok(a) => plain(a, st.specifiers.contains(&StructItem::ThisRow)),
                Err(e) => Expr::Error(e),
            }
        }
        // A name an enclosing LET or LAMBDA binds is that local variable, not the table.
        Expr::Name(n) if !bound.iter().any(|b| gridcraft_formula::same_name(b, &n)) && names_table(wb, from, &n, &t.name) => {
            hit = true;
            match t.data_range() {
                Some(range) => plain(gridcraft_calc::Area { three_d: false, zero_blanks: false, sheet: si, range }, false),
                None => Expr::Error(gridcraft_core::CellError::Ref),
            }
        }
        o => o,
    });
    hit.then_some(ne)
}

/// Rewrites every node of `e` with `f`, bottom-up, and tells `f` which names an enclosing `LET` or
/// `LAMBDA` binds: such a name is a local variable, not a reference to the table of the same name.
fn map_scoped(
    e: gridcraft_formula::Expr,
    bound: &mut Vec<String>,
    f: &mut dyn FnMut(gridcraft_formula::Expr, &[String]) -> gridcraft_formula::Expr,
) -> gridcraft_formula::Expr {
    use gridcraft_formula::Expr;
    // A long operator chain nests one `Binary` per operator, thousands deep, so the left spine is
    // followed in a loop and only real nesting recurses, which the parser bounds.
    let mut spine = Vec::new();
    let mut node = e;
    while let Expr::Binary(op, a, b) = node {
        spine.push((op, b));
        node = *a;
    }
    let e = match node {
        Expr::Array(rows) => Expr::Array(rows.into_iter().map(|r| r.into_iter().map(|e| map_scoped(e, bound, f)).collect()).collect()),
        Expr::Unary(op, e) => Expr::Unary(op, Box::new(map_scoped(*e, bound, f))),
        Expr::Paren(e) => Expr::Paren(Box::new(map_scoped(*e, bound, f))),
        Expr::Invoke(callee, args) => {
            Expr::Invoke(Box::new(map_scoped(*callee, bound, f)), args.into_iter().map(|a| map_scoped(a, bound, f)).collect())
        }
        // A LET's declarations are not references, and a value sees only the bindings before it:
        // in `LET(x, x, x)` the first value is the outer `x`.
        Expr::Call(name, args) if name == "LET" && args.len() >= 3 && !args.len().is_multiple_of(2) => {
            let mut out = Vec::with_capacity(args.len());
            let outer = bound.len();
            let mut it = args.into_iter();
            while let Some(first) = it.next() {
                let Some(value) = it.next() else {
                    // The last argument is the body, with every binding in scope.
                    out.push(map_scoped(first, bound, f));
                    break;
                };
                let value = map_scoped(value, bound, f);
                if let Expr::Name(x) = &first {
                    bound.push(x.clone());
                }
                out.push(first);
                out.push(value);
            }
            bound.truncate(outer);
            Expr::Call(name, out)
        }
        // A LAMBDA's parameters, every argument but its body, are in scope in the body.
        Expr::Call(name, args) if name == "LAMBDA" && !args.is_empty() => {
            let mut args = args;
            let body = args.pop().unwrap_or(Expr::Missing);
            let outer = bound.len();
            let mut out = Vec::with_capacity(args.len() + 1);
            for p in args {
                if let Expr::Name(x) = &p {
                    bound.push(x.clone());
                }
                out.push(p);
            }
            out.push(map_scoped(body, bound, f));
            bound.truncate(outer);
            Expr::Call(name, out)
        }
        Expr::Call(name, args) => Expr::Call(name, args.into_iter().map(|a| map_scoped(a, bound, f)).collect()),
        other => other,
    };
    // Rebuild the chain innermost first, so every parent sees its rewritten children.
    let mut e = f(e, bound);
    while let Some((op, b)) = spine.pop() {
        let b = map_scoped(*b, bound, f);
        e = f(Expr::Binary(op, Box::new(e), Box::new(b)), bound);
    }
    e
}

/// Whether the name `n`, used on sheet `from`, denotes the table `table`. A sheet-qualified
/// `Sheet1!Orders` is split at its last `!` as the calculator does. A defined name of the same
/// name in scope wins over the table, so it is not the table.
fn names_table(wb: &gridcraft_model::Workbook, from: usize, n: &str, table: &str) -> bool {
    let (scope, bare) = match n.rsplit_once('!') {
        Some((s, b)) => match wb.sheet_index(s) {
            Some(i) => (i, b),
            None => return false,
        },
        None => (from, n),
    };
    bare.eq_ignore_ascii_case(table) && wb.name(bare, scope).is_none()
}

#[cfg(test)]
mod convert_to_range_tests;
