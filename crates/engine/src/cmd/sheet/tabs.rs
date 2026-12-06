use super::{
    Arc, CellRef, Ctx, EngineError, Json, Result, Session, Sheet, Visibility, bad, bool_param, edit, json, mark_changed_name_spans, ok,
    spans_changed, str_param, target_sheet,
};

/// New Sheet (the + button beside the tabs): a sheet right after the active one, as Insert Sheet
/// does with no `before`. Only `name` is taken.
pub(super) fn add_sheet(s: &mut Session, p: &Json) -> Result<Json> {
    insert_sheet(s, &json!({"name": p.get("name").cloned().unwrap_or(Json::Null)}))
}

pub(super) fn insert_sheet(s: &mut Session, p: &Json) -> Result<Json> {
    if s.doc()?.wb.protected_structure {
        return Err(EngineError::Other("The workbook is protected and cannot be changed.".into()));
    }
    let name = match str_param(p, "name") {
        Some(n) => n.to_string(),
        None => s.doc()?.wb.next_sheet_name(),
    };
    s.doc()?.wb.check_sheet_name(&name, None).map_err(EngineError::Other)?;
    let d = s.doc_mut()?;
    let before = p.get("before").and_then(Json::as_u64).map(|v| v as usize);
    let idx = edit_doc(d, |cx| {
        // Excel inserts before the active sheet; the "+" button appends after it.
        let at = before.unwrap_or(cx.wb.active_sheet() + 1).min(cx.wb.sheets.len());
        cx.wb.sheets.insert(at, Arc::new(Sheet::new(name.clone())));
        // Names scoped to later sheets shift.
        for n in cx.wb.names.iter_mut() {
            if let Some(sc) = n.scope.as_mut()
                && *sc >= at
            {
                *sc += 1;
            }
        }
        cx.wb.set_active_sheet(at);
        *cx.sel = crate::Selection::default();
        cx.structural = true;
        Ok(at)
    })?;
    d.sheet_selections.insert(idx.min(d.sheet_selections.len()), crate::Selection::default());
    Ok(json!({"index": idx, "name": name}))
}

fn edit_doc<R>(d: &mut crate::DocState, f: impl FnOnce(&mut Ctx) -> Result<R>) -> Result<R> {
    crate::cmd::commit(d, f)
}

pub(super) fn delete_sheet(s: &mut Session, p: &Json) -> Result<Json> {
    let i = target_sheet(s, p)?;
    let d = s.doc()?;
    if d.wb.protected_structure {
        return Err(EngineError::Other("The workbook is protected and cannot be changed.".into()));
    }
    // A hidden sheet beside the last visible one can go; the last visible sheet can't.
    if !d.wb.sheets.iter().enumerate().any(|(j, s)| j != i && s.visibility == Visibility::Visible) {
        return Err(EngineError::Other("A workbook must contain at least one visible worksheet.".into()));
    }
    let name = d.wb.sheet(i).map(|s| s.name.clone()).unwrap_or_default();
    let order: Vec<String> = d.wb.sheets.iter().map(|s| s.name.clone()).collect();
    let d = s.doc_mut()?;
    edit_doc(d, |cx| {
        // The active sheet stays the same sheet; if it is the one deleted, the nearest visible
        // sheet after it takes over, else the nearest before it.
        let active = cx.wb.active_sheet();
        let keep = if active == i { cx.wb.next_visible_sheet(i, 1).or_else(|| cx.wb.next_visible_sheet(i, -1)) } else { Some(active) };
        let tables = super::table_refs::table_names(cx.wb.sheet(i));
        cx.wb.sheets.remove(i);
        let new_order: Vec<String> = cx.wb.sheets.iter().map(|s| s.name.clone()).collect();
        // Formulas whose references or 3-D spans change lose their value and are calculated
        // again; the rewrite below changes their text.
        for si in 0..cx.wb.sheets.len() {
            let hits: Vec<CellRef> = cx
                .wb
                .sheets
                .get(si)
                .map(|s| {
                    s.cells
                        .iter()
                        .filter_map(|(c, x)| {
                            let f = x.formula.as_ref()?;
                            f.with_expr(|e| {
                                spans_changed(e, &order, &new_order) || gridcraft_formula::adjust::delete_sheet(e.clone(), &name, &order) != *e
                            })
                            .filter(|hit| *hit)
                            .map(|_| c)
                        })
                        .collect()
                })
                .unwrap_or_default();
            if hits.is_empty() {
                continue;
            }
            let Some(sh) = cx.wb.sheet_mut(si) else { continue };
            for c in hits {
                if let Some(cell) = sh.cells.get_mut(c) {
                    super::edit::forget_value(cell);
                    cx.changed.push((si, c));
                }
            }
        }
        // Objects' references Workbook::rewrite_references doesn't visit.
        crate::cmd::edit::rewrite_cell_links(&mut cx.wb, |_, e| gridcraft_formula::adjust::delete_sheet(e, &name, &order));
        cx.wb.names.retain(|n| n.scope != Some(i));
        // Every reference into the deleted sheet becomes #REF!.
        cx.wb.rewrite_references(&|_, e| gridcraft_formula::adjust::delete_sheet(e, &name, &order));
        crate::cmd::edit::rewrite_python_refs(&mut cx.wb, &|_, e| gridcraft_formula::adjust::delete_sheet(e, &name, &order))?;
        for n in cx.wb.names.iter_mut() {
            if let Some(sc) = n.scope.as_mut()
                && *sc > i
            {
                *sc -= 1;
            }
        }
        mark_changed_name_spans(cx, &order, &new_order);
        // Structured references to the deleted sheet's tables become #REF! too.
        super::table_refs::break_removed_table_refs(cx, &super::table_refs::Removed { tables, columns: Vec::new() });
        let last = cx.wb.sheets.len().saturating_sub(1);
        let to = match keep {
            Some(k) if k > i => k - 1,
            Some(k) => k,
            None => active,
        };
        cx.wb.set_active_sheet(to.min(last));
        *cx.sel = crate::Selection::default();
        cx.structural = true;
        Ok(())
    })?;
    if i < d.sheet_selections.len() {
        d.sheet_selections.remove(i);
    }
    ok()
}

pub(super) fn rename_sheet(s: &mut Session, p: &Json) -> Result<Json> {
    if s.doc()?.wb.protected_structure {
        return Err(EngineError::Other("The workbook is protected and cannot be changed.".into()));
    }
    let i = target_sheet(s, p)?;
    let Some(name) = str_param(p, "name").map(|n| n.trim().to_string()) else { return Err(bad("sheet.rename", "missing `name`")) };
    s.doc()?.wb.check_sheet_name(&name, Some(i)).map_err(EngineError::Other)?;
    edit(s, |cx| {
        let old = cx.wb.sheet(i).map(|s| s.name.clone()).unwrap_or_default();
        cx.sheet_mut(i)?.name = name.clone();
        // Every reference the workbook holds follows the sheet.
        cx.wb.rewrite_references(&|_, e| gridcraft_formula::adjust::rename_sheet(e, &old, &name));
        // A PivotChart follows its PivotTable's sheet. Only a sheet holding such a chart is
        // copied, so the others stay shared with undo snapshots.
        let on_old = |link: Option<&str>| link.and_then(crate::pivot::parse_chart_link).is_some_and(|(sheet, _)| sheet.eq_ignore_ascii_case(&old));
        for si in 0..cx.wb.sheets.len() {
            if !cx.wb.sheets.get(si).is_some_and(|sh| sh.charts.iter().any(|ch| on_old(ch.pivot.as_deref()))) {
                continue;
            }
            let Some(sh) = cx.wb.sheet_mut(si) else { continue };
            for ch in sh.charts.iter_mut() {
                if let Some((sheet, pivot)) = ch.pivot.as_deref().and_then(crate::pivot::parse_chart_link)
                    && sheet.eq_ignore_ascii_case(&old)
                {
                    ch.pivot = Some(crate::pivot::chart_link(&name, &pivot));
                }
            }
        }
        // Objects' references Workbook::rewrite_references doesn't visit.
        crate::cmd::edit::rewrite_cell_links(&mut cx.wb, |_, e| gridcraft_formula::adjust::rename_sheet(e, &old, &name));
        // Names read the same cells, under the sheet's new name.
        for n in &cx.wb.names {
            if gridcraft_formula::parse_name(&n.formula).is_ok() {
                cx.moved_names.push(n.name.to_lowercase());
            }
        }
        crate::cmd::edit::rewrite_python_refs(&mut cx.wb, &|_, e| gridcraft_formula::adjust::rename_sheet(e, &old, &name))?;
        cx.structural = true;
        Ok(Json::Null)
    })
}

/// `e` with references to each copied table (`(old, new)` in `renames`) naming its copy. A LET or
/// LAMBDA local named like a table is left alone.
fn retable(renames: &[(String, String)], e: gridcraft_formula::Expr) -> gridcraft_formula::Expr {
    let captured = std::cell::Cell::new(false);
    renames.iter().fold(e, |e, (old, new)| {
        let r = crate::cmd::formulas::NameRename { old, new, sheet: None, tables: true, captured: &captured };
        crate::cmd::formulas::rename_free_name(e, &r, true, &mut Vec::new(), 0)
    })
}

/// Formula text (with or without its `=`) with [`retable`] applied; text that doesn't parse or
/// names no copied table is kept as written.
fn retable_text(renames: &[(String, String)], t: &mut String) {
    let Ok(e) = gridcraft_formula::parse(t.trim_start_matches('=')) else { return };
    let before = gridcraft_formula::print(&e);
    let after = gridcraft_formula::print(&retable(renames, e));
    if after != before {
        *t = if t.starts_with('=') { format!("={after}") } else { after };
    }
}

/// Gives the tables of `sh`, a copy of a sheet of `wb`, new workbook-unique names, and points the
/// copy's formulas (cells, calculated columns, custom totals) at them. Returns `(old, new)` names.
fn copy_tables(wb: &gridcraft_model::Workbook, sh: &mut gridcraft_model::Sheet) -> Vec<(String, String)> {
    let renames = copied_table_names(wb, &sh.tables);
    if renames.is_empty() {
        return renames;
    }
    for (t, (_, new)) in sh.tables.iter_mut().zip(&renames) {
        t.name = new.clone();
    }
    let keys: Vec<(CellRef, Arc<gridcraft_model::Formula>)> = sh.cells.iter().filter_map(|(c, x)| x.formula.clone().map(|f| (c, f))).collect();
    for (c, f) in keys {
        let changed = f.with_expr(|e| Some(retable(&renames, e.clone())).filter(|ne| ne != e));
        if let Some(Some(ne)) = changed
            && let Some(cell) = sh.cells.get_mut(c)
        {
            cell.formula = Some(Arc::new(f.rewritten(ne)));
        }
    }
    for col in sh.tables.iter_mut().flat_map(|t| t.columns.iter_mut()) {
        if let Some(t) = col.formula.as_mut() {
            retable_text(&renames, t);
        }
        if col.totals == gridcraft_model::TotalsFn::Custom
            && let Some(t) = col.totals_label.as_mut()
        {
            retable_text(&renames, t);
        }
    }
    renames
}

/// `(old, new)` names for the copies of `tables`: each old name followed by the smallest integer
/// from 2 that makes a name no table or defined name of `wb` (nor an earlier copy) has, ignoring
/// case, shortening the old name when the suffix would pass the 255-character limit.
fn copied_table_names(wb: &gridcraft_model::Workbook, tables: &[gridcraft_model::Table]) -> Vec<(String, String)> {
    const MAX_LEN: usize = 255;
    let mut taken: std::collections::HashSet<String> = wb
        .sheets
        .iter()
        .flat_map(|sh| sh.tables.iter().map(|t| t.name.to_lowercase()))
        .chain(wb.names.iter().map(|n| n.name.to_lowercase()))
        .collect();
    tables
        .iter()
        .map(|t| {
            let new = (2u64..)
                .map(|k| {
                    let suffix = k.to_string();
                    let keep = MAX_LEN.saturating_sub(suffix.len());
                    let stem: String = t.name.chars().take(keep).collect();
                    format!("{stem}{suffix}")
                })
                .find(|n| !taken.contains(&n.to_lowercase()))
                .unwrap_or_else(|| t.name.clone());
            taken.insert(new.to_lowercase());
            (t.name.clone(), new)
        })
        .collect()
}

pub(super) fn move_sheet(s: &mut Session, p: &Json) -> Result<Json> {
    // To another open workbook or a new one (the dialog's To book).
    if let Some(target) = p.get("targetWorkbook").filter(|v| !v.is_null())
        && let Some(done) = crate::sheet_transfer::run(s, p, target)?
    {
        return Ok(done);
    }
    if s.doc()?.wb.protected_structure {
        return Err(EngineError::Other("The workbook is protected and cannot be changed.".into()));
    }
    let i = target_sheet(s, p)?;
    let copy = bool_param(p, "copy").unwrap_or(false);
    let to = p.get("to").and_then(Json::as_u64).map(|v| v as usize).ok_or_else(|| bad("sheet.move", "missing `to`"))?;
    let old_order: Vec<String> = s.doc()?.wb.sheets.iter().map(|sh| sh.name.clone()).collect();
    edit(s, |cx| {
        let n = cx.wb.sheets.len();
        let Some(src) = cx.wb.sheets.get(i).cloned() else { return Err(bad("sheet.move", "no such sheet")) };
        // A visible sheet moved or copied becomes active; a hidden one leaves the active sheet as it is.
        let hidden = src.visibility != Visibility::Visible;
        let active = cx.wb.active_sheet();
        if copy {
            let mut sh = (*src).clone();
            // The copy is a sheet of its own, not the one it was copied from.
            sh.uid = gridcraft_model::SheetUid::fresh();
            let base = sh.name.clone();
            // `Name (2)`: the name is shortened so the suffix fits in Excel's 31 UTF-16 units.
            let name = (2..)
                .map(|k| gridcraft_model::sheet_name_with_suffix(&base, &format!(" ({k})")))
                .find(|nm| cx.wb.sheet_index(nm).is_none())
                .unwrap_or(base.clone());
            sh.name = name;
            // References naming the copied sheet point at the copy, as in Excel; `=A1` already does.
            let keys: Vec<(CellRef, Arc<gridcraft_model::Formula>)> =
                sh.cells.iter().filter_map(|(c, x)| x.formula.clone().map(|f| (c, f))).collect();
            for (c, f) in keys {
                let changed = f.with_expr(|e| Some(gridcraft_formula::adjust::retarget_self_refs(e.clone(), &base, &sh.name)).filter(|ne| ne != e));
                if let Some(Some(ne)) = changed
                    && let Some(cell) = sh.cells.get_mut(c)
                {
                    cell.formula = Some(Arc::new(f.rewritten(ne)));
                }
            }
            // A copied sheet's charts plot the copy's own data, as Excel's do (its formulas keep
            // what they name).
            // Text that names no other sheet is kept as written (a leading `=` included).
            let copy = sh.name.clone();
            let fix = |t: &mut String| {
                let Ok(e) = gridcraft_formula::parse(t.trim_start_matches('=')) else { return };
                let before = gridcraft_formula::print(&e);
                let after = gridcraft_formula::print(&gridcraft_formula::adjust::rename_sheet(e, &base, &copy));
                if after != before {
                    *t = if t.starts_with('=') { format!("={after}") } else { after };
                }
            };
            for ch in &mut sh.charts {
                for se in &mut ch.series {
                    fix(&mut se.values);
                    for t in [&mut se.categories, &mut se.name, &mut se.bubble_sizes].into_iter().flatten() {
                        fix(t);
                    }
                }
                if let Some(t) = ch.source.as_mut() {
                    fix(t);
                }
            }
            // The copy keeps its tables under new workbook-unique names, and its own formulas
            // read them, as in Excel; formulas elsewhere keep reading the original tables.
            let renames = copy_tables(&cx.wb, &mut sh);
            sh.code_name = None; // Excel gives the copy a new VBA code name
            sh.preserved = None; // kept file content (form controls, OLE objects…) stays with the original
            // Object ids are unique across the workbook (selection and the `{kind, id}` commands
            // rely on it), so the copied objects get fresh ones (free ones, even when a file used
            // the largest id).
            let count = sh.charts.len() + sh.images.len() + sh.shapes.len() + sh.slicers.len() + sh.controls.len() + sh.tables.len();
            let ids = cx.wb.free_object_ids(count);
            if ids.len() < count {
                return Err(bad("sheet.move", "no free object ids are left for the copied objects"));
            }
            let mut ids = ids.into_iter();
            let mut fresh = || ids.next().unwrap_or(u32::MAX);
            sh.charts.iter_mut().for_each(|o| o.id = fresh());
            sh.images.iter_mut().for_each(|o| o.id = fresh());
            sh.shapes.iter_mut().for_each(|o| o.id = fresh());
            sh.slicers.iter_mut().for_each(|o| o.id = fresh());
            sh.controls.iter_mut().for_each(|o| o.id = fresh());
            sh.tables.iter_mut().for_each(|o| o.id = fresh());
            let at = to.min(n);
            // The copy gets its own copies of the sheet's names, referring to the copy.
            let copies: Vec<gridcraft_model::DefinedName> = cx
                .wb
                .names
                .iter()
                .filter(|nm| nm.scope == Some(i))
                .map(|nm| {
                    let formula = gridcraft_formula::parse_name(&nm.formula)
                        .map(|e| gridcraft_formula::print(&retable(&renames, gridcraft_formula::adjust::rename_sheet(e, &base, &sh.name))))
                        .unwrap_or_else(|_| nm.formula.clone());
                    gridcraft_model::DefinedName { scope: Some(at), formula, ..nm.clone() }
                })
                .collect();
            for nm in cx.wb.names.iter_mut() {
                if let Some(sc) = nm.scope.as_mut()
                    && *sc >= at
                {
                    *sc += 1;
                }
            }
            cx.wb.names.extend(copies);
            cx.wb.sheets.insert(at, Arc::new(sh));
            cx.wb.set_active_sheet(if !hidden {
                at
            } else if active >= at {
                active + 1
            } else {
                active
            });
        } else {
            let sh = cx.wb.sheets.remove(i);
            let at = to.min(n - 1);
            cx.wb.sheets.insert(at, sh);
            cx.wb.set_active_sheet(match active {
                _ if !hidden => at,
                x if x == i => at,
                x if i < x && x <= at => x - 1,
                x if at <= x && x < i => x + 1,
                x => x,
            });
            // Sheet-level names follow their sheet.
            for nm in cx.wb.names.iter_mut() {
                if let Some(sc) = nm.scope.as_mut() {
                    *sc = match *sc {
                        x if x == i => at,
                        x if i < x && x <= at => x - 1,
                        x if at <= x && x < i => x + 1,
                        x => x,
                    };
                }
            }
        }
        let new_order: Vec<String> = cx.wb.sheets.iter().map(|sh| sh.name.clone()).collect();
        // A 3-D span whose end sheet moved past its other end shrinks (a copy moves no existing sheet).
        let moved = (!copy).then(|| old_order.get(i).cloned()).flatten();
        let ends = |e: &gridcraft_formula::Expr| match &moved {
            Some(m) => gridcraft_formula::adjust::move_sheet_ends(e.clone(), m, &old_order, &new_order),
            None => e.clone(),
        };
        for si in 0..cx.wb.sheets.len() {
            let keys: Vec<(CellRef, Arc<gridcraft_model::Formula>)> =
                cx.wb.sheets.get(si).map(|sh| sh.cells.iter().filter_map(|(c, x)| x.formula.clone().map(|f| (c, f))).collect()).unwrap_or_default();
            let Some(sh) = cx.wb.sheet_mut(si) else { continue };
            for (c, f) in keys {
                let changed = f.with_expr(|e| {
                    let ne = if moved.is_some() { Some(ends(e)).filter(|ne| ne != e) } else { None };
                    let reads_changed = ne.is_some() || spans_changed(e, &old_order, &new_order);
                    (reads_changed, ne)
                });
                if let Some((true, ne)) = changed
                    && let Some(cell) = sh.cells.get_mut(c)
                {
                    super::edit::forget_value(cell);
                    cx.changed.push((si, c));
                    if let Some(ne) = ne {
                        cell.formula = Some(Arc::new(f.rewritten(ne)));
                    }
                }
            }
        }
        mark_changed_name_spans(cx, &old_order, &new_order);
        if moved.is_some() {
            for n in cx.wb.names.iter_mut() {
                if let Ok(e) = gridcraft_formula::parse_name(&n.formula) {
                    let ne = ends(&e);
                    if ne != e {
                        n.formula = gridcraft_formula::print(&ne);
                        cx.changed_names.push(n.name.to_lowercase());
                    }
                }
            }
        }
        cx.structural = true;
        Ok(Json::Null)
    })
}

pub(super) fn tab_color(s: &mut Session, p: &Json) -> Result<Json> {
    let i = target_sheet(s, p)?;
    let c = crate::cmd::format::color_param(p.get("color"));
    edit(s, |cx| {
        cx.sheet_mut(i)?.tab_color = c.filter(|c| *c != gridcraft_model::Color::Auto);
        Ok(Json::Null)
    })
}

pub(super) fn hide_sheet(s: &mut Session, p: &Json) -> Result<Json> {
    if s.doc()?.wb.protected_structure {
        return Err(EngineError::Other("The workbook is protected and cannot be changed.".into()));
    }
    let i = target_sheet(s, p)?;
    if s.doc()?.wb.sheets.iter().filter(|s| s.visibility == Visibility::Visible).count() <= 1 {
        return Err(EngineError::Other("A workbook must contain at least one visible worksheet.".into()));
    }
    edit(s, |cx| {
        cx.sheet_mut(i)?.visibility = Visibility::Hidden;
        // The nearest visible sheet after it takes over, else the one before it.
        if cx.wb.active_sheet() == i
            && let Some(to) = cx.wb.visible_sheet_from(i)
        {
            cx.wb.set_active_sheet(to);
        }
        Ok(Json::Null)
    })
}

pub(super) fn unhide_sheet(s: &mut Session, p: &Json) -> Result<Json> {
    if s.doc()?.wb.protected_structure {
        return Err(EngineError::Other("The workbook is protected and cannot be changed.".into()));
    }
    if let Some(list) = p.get("sheets") {
        // Several sheets at once (the dialog's multi-selection): all are checked before any
        // changes, and they unhide in one edit, so one undo step brings them all back.
        let names = list.as_array().ok_or_else(|| crate::cmd::bad("sheets", "expected a list of sheet names"))?;
        let mut targets = Vec::with_capacity(names.len());
        for v in names {
            targets.push(target_sheet(s, &json!({"sheet": v}))?);
        }
        let Some(&first) = targets.first() else { return Err(crate::cmd::bad("sheets", "no sheet to unhide")) };
        return edit(s, |cx| {
            for &i in &targets {
                cx.sheet_mut(i)?.visibility = Visibility::Visible;
            }
            cx.wb.set_active_sheet(first);
            Ok(Json::Null)
        });
    }
    if p.get("sheet").is_none() {
        // Very Hidden sheets are left out, as in Excel: only code can unhide them.
        let hidden: Vec<String> = s.doc()?.wb.sheets.iter().filter(|s| s.visibility == Visibility::Hidden).map(|s| s.name.clone()).collect();
        if hidden.is_empty() {
            return Err(EngineError::Other("No sheets are hidden.".into()));
        }
        s.ui_requests.push(crate::UiRequest::Dialog("unhideSheet".into(), json!({"sheets": hidden})));
        return ok();
    }
    let i = target_sheet(s, p)?;
    edit(s, |cx| {
        cx.sheet_mut(i)?.visibility = Visibility::Visible;
        cx.wb.set_active_sheet(i);
        Ok(Json::Null)
    })
}

pub(super) fn activate(s: &mut Session, p: &Json) -> Result<Json> {
    let i = target_sheet(s, p)?;
    let d = s.doc_mut()?;
    d.wb.worksheet_activated.set();
    d.wb_switch_sheet(i);
    Ok(json!({"sheet": i, "name": d.wb.active().map(|s| s.name.clone())}))
}

pub(super) fn step_sheet(s: &mut Session, dir: isize) -> Result<Json> {
    let d = s.doc()?;
    // No visible sheet in this direction: keep the current sheet and its selection.
    if let Some(next) = d.wb.next_visible_sheet(d.wb.active_sheet(), dir) {
        let d = s.doc_mut()?;
        d.wb.worksheet_activated.set();
        d.wb_switch_sheet(next);
    }
    ok()
}

/// `sheet.groupNext` / `sheet.groupPrevious` (Ctrl+Shift+Page Down / Page Up): moves to the next
/// visible sheet that way and groups the run of visible sheets from the anchor to it, as Shift+click
/// on a tab does. The anchor is the active sheet with no group, else the grouped sheet at the far
/// end from the active one, so the opposite key shrinks the run back. No visible sheet that way:
/// nothing changes.
pub(super) fn extend_sheet_group(s: &mut Session, dir: isize) -> Result<Json> {
    let d = s.doc()?;
    let active = d.wb.active_sheet();
    let Some(next) = d.wb.next_visible_sheet(active, dir) else {
        return Ok(json!({"grouped": d.grouped}));
    };
    let lo = d.grouped.iter().copied().min();
    let hi = d.grouped.iter().copied().max();
    let anchor = match (lo, hi) {
        (Some(lo), Some(hi)) if active == hi => lo,
        (_, Some(hi)) => hi,
        _ => active,
    };
    let (from, to) = (anchor.min(next), anchor.max(next));
    let run: Vec<usize> = (from..=to).filter(|i| d.wb.sheet(*i).is_some_and(|sh| sh.visibility == Visibility::Visible)).collect();
    let d = s.doc_mut()?;
    d.wb.worksheet_activated.set();
    d.wb_switch_sheet(next);
    d.grouped = if run.len() > 1 { run } else { vec![] };
    Ok(json!({"grouped": d.grouped}))
}
