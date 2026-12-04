use super::{
    CellRef, EngineError, Json, Result, Session, SheetViewMode, VIEWS_KEY, WATCH_KEY, Workbook, bad, bool_param, edit, json, ok, split_sheet,
    stash_get, stash_map, str_param, target_sheet, u32_param,
};

/// Switches a sheet's view, each view at its own zoom (see `Sheet::switch_view`). Like zoom, the view is saved with the file but is not an edit: it
/// neither records an undo step nor marks a clean workbook as changed. Page Break Preview also
/// turns on the sheet's page breaks, which Normal view then keeps showing (as in Excel).
pub(super) fn set_view(s: &mut Session, p: &Json, mode: SheetViewMode) -> Result<Json> {
    let si = target_sheet(s, p)?;
    let d = s.doc_mut()?;
    let dirty = d.is_dirty();
    let wb = std::sync::Arc::make_mut(&mut d.wb);
    let mut zoom = None;
    if let Some(sh) = wb.sheet_mut(si) {
        sh.switch_view(mode);
        zoom = Some(sh.zoom);
        if mode == SheetViewMode::PageBreakPreview {
            sh.show_page_breaks = true;
        }
    }
    if !dirty {
        d.saved = d.wb.clone();
    }
    Ok(json!({"view": mode.as_str(), "zoom": zoom}))
}

pub(super) fn ruler(s: &mut Session, p: &Json) -> Result<Json> {
    let on = bool_param(p, "on").unwrap_or(s.hide_ruler);
    s.hide_ruler = !on;
    Ok(json!({"on": on}))
}

/// The Watch Window list isn't an edit (Excel doesn't undo it): undo and redo keep the current
/// list when they swap in another snapshot of the workbook.
pub(crate) fn keep_watch_list(from: &Workbook, to: &mut std::sync::Arc<Workbook>) {
    use crate::cmd::stash;
    if stash::get(from, WATCH_KEY) == stash::get(to, WATCH_KEY) {
        return;
    }
    // The names that hold the list: its hidden `_gc_watch_<k>` chunks or a legacy `_sc_watch`.
    let holds_watch = |n: &gridcraft_model::DefinedName| {
        n.scope.is_none()
            && stash::item_key(&n.name).as_deref() == Some(WATCH_KEY)
            && (n.hidden || n.name.get(..4).is_some_and(|p| p.eq_ignore_ascii_case("_sc_")))
    };
    let wb = std::sync::Arc::make_mut(to);
    stash::remove(wb, WATCH_KEY);
    wb.names.extend(from.names.iter().filter(|n| holds_watch(n)).cloned());
}

/// Show page breaks is a view setting: keep it on each surviving sheet across undo and redo.
/// Sheet identities persist through renames and moves; a restored sheet with no current identity
/// keeps its own snapshot value. A kept setting does not make a saved workbook dirty.
pub(crate) fn keep_page_breaks(d: &mut crate::DocState, from: &Workbook) {
    let changed: Vec<_> =
        d.wb.sheets
            .iter()
            .enumerate()
            .filter_map(|(i, sh)| {
                let on = from.sheets.iter().find(|f| f.uid.get() == sh.uid.get()).map_or(sh.show_page_breaks, |f| f.show_page_breaks);
                (sh.show_page_breaks != on).then_some((i, on))
            })
            .collect();
    if changed.is_empty() {
        return;
    }
    let dirty = d.is_dirty();
    let wb = std::sync::Arc::make_mut(&mut d.wb);
    // Only the sheets that differ are copied (`sheet_mut` unshares the sheet).
    for (i, on) in changed {
        if let Some(sh) = wb.sheet_mut(i) {
            sh.show_page_breaks = on;
        }
    }
    if !dirty {
        d.saved = d.wb.clone();
    }
}

/// Normal, Page Layout and Page Break Preview belong to the window, not to the edits: Excel doesn't
/// undo a switch between them, and `set_view` is no undo step. So undo and redo keep each sheet's
/// current view, and the zooms that go with it (each view has its own), when they swap in another
/// snapshot of the workbook. A view kept this way doesn't make a saved workbook dirty.
pub(crate) fn keep_view_modes(d: &mut crate::DocState, now: &Workbook) {
    // Sheets have no stable id. A name missing from `now` is a rename being undone or redone, which
    // keeps the sheet count and position: the sheet is the one at the same index, under a name the
    // restored snapshot doesn't have.
    let renamed = |i: usize| {
        (now.sheets.len() == d.wb.sheets.len()).then(|| now.sheets.get(i)).flatten().filter(|sh| !d.wb.sheets.iter().any(|s| s.name == sh.name))
    };
    type ViewState = (SheetViewMode, u16, Option<u16>, Option<u16>, Option<u16>);
    let state = |sh: &gridcraft_model::Sheet| -> ViewState { (sh.view, sh.zoom, sh.zoom_normal, sh.zoom_page_break, sh.zoom_page_layout) };
    let current = |i: usize, name: &str| now.sheets.iter().find(|sh| sh.name == name).or_else(|| renamed(i)).map(|sh| state(sh));
    let changed: Vec<(usize, ViewState)> =
        d.wb.sheets.iter().enumerate().filter_map(|(i, sh)| current(i, &sh.name).filter(|v| *v != state(sh)).map(|v| (i, v))).collect();
    if changed.is_empty() {
        return;
    }
    let dirty = d.is_dirty();
    let wb = std::sync::Arc::make_mut(&mut d.wb);
    for (i, v) in changed {
        if let Some(sh) = wb.sheet_mut(i) {
            (sh.view, sh.zoom, sh.zoom_normal, sh.zoom_page_break, sh.zoom_page_layout) = v;
        }
    }
    if !dirty {
        d.saved = d.wb.clone();
    }
}

pub(super) fn custom_views(s: &mut Session, p: &Json) -> Result<Json> {
    let d = s.doc()?;
    let mut views = stash_map(&d.wb, VIEWS_KEY);
    if let Some(name) = str_param(p, "save") {
        let sh = d.wb.active().ok_or(EngineError::NoDocument)?;
        views[name] = json!({"sheet": d.wb.active_sheet(), "selection": d.selection.a1(), "zoom": sh.zoom, "freeze": sh.freeze});
        let v = views.clone();
        edit(s, |cx| {
            crate::cmd::stash::set_json(&mut cx.wb, VIEWS_KEY, &v)?;
            Ok(())
        })?;
    } else if let Some(name) = str_param(p, "show") {
        let v = views.get(name).cloned().ok_or_else(|| bad("view.customViews", "no such view"))?;
        if let Some(si) = v["sheet"].as_u64() {
            s.execute("sheet.activate", json!({"sheet": si}))?;
        }
        if let Some(sel) = v["selection"].as_str() {
            s.execute("selection.set", json!({"range": sel}))?;
        }
        if let Some(z) = v["zoom"].as_u64() {
            s.execute("view.zoom", json!({"percent": z}))?;
        }
        if let Some(f) = v.get("freeze") {
            let freeze = match (f[0].as_u64(), f[1].as_u64()) {
                (Some(r), Some(c)) => u32::try_from(r).ok().zip(u32::try_from(c).ok()),
                _ => None,
            };
            edit(s, |cx| {
                let si = cx.sheet_index();
                let sh = cx.sheet_mut(si)?;
                sh.freeze = freeze;
                // Panes frozen or unfrozen in the app are a plain freeze.
                sh.freeze_was_split = false;
                sh.view_top_left_frozen = None;
                if freeze.is_some() {
                    sh.split = None;
                }
                Ok(())
            })?;
        }
    } else if let Some(name) = str_param(p, "delete") {
        if let Some(o) = views.as_object_mut() {
            o.remove(name);
        }
        let v = views.clone();
        edit(s, |cx| {
            crate::cmd::stash::set_json(&mut cx.wb, VIEWS_KEY, &v)?;
            Ok(())
        })?;
    }
    Ok(stash_get(&s.doc()?.wb, VIEWS_KEY))
}

pub(super) fn split(s: &mut Session, _: &Json) -> Result<Json> {
    let has = s.doc()?.wb.active().is_some_and(|sh| sh.freeze.is_some());
    if has { s.execute("view.unfreezePanes", json!({})) } else { s.execute("view.freezePanes", json!({})) }
}

pub(super) fn new_window(s: &mut Session, _: &Json) -> Result<Json> {
    let id = s.new_window()?;
    let doc = s.window(id).map(|w| w.doc_uid);
    Ok(json!({"window": id, "doc": doc, "title": s.window_title(id)}))
}

/// The window a window command names: `window` (an id), else `doc` (a workbook id: its most
/// recent window), else the active window.
pub(crate) fn window_param(s: &Session, cmd: &str, p: &Json) -> Result<u64> {
    let t = crate::Target::from_json(p).map_err(|e| bad(cmd, e.to_string()))?;
    s.target_window(t).map_err(|e| bad(cmd, e.to_string()))
}

/// View › Arrange All. The engine has no window geometry: it picks the windows and the layout,
/// and the interface moves its native windows ([`Session::window_list`] order, active first).
pub(super) fn arrange_all(s: &mut Session, p: &Json) -> Result<Json> {
    let arrange = match str_param(p, "arrange").unwrap_or("tiled") {
        a @ ("tiled" | "horizontal" | "vertical" | "cascade") => a,
        other => return Err(bad("view.arrangeAll", format!("`arrange` must be tiled, horizontal, vertical or cascade, not `{other}`"))),
    };
    let active = s.active_window();
    let doc = active.and_then(|w| s.window(w)).map(|w| w.doc_uid);
    let only_active = p.get("activeWorkbook").and_then(Json::as_bool).unwrap_or(false);
    let mut windows: Vec<u64> = s.windows().iter().filter(|w| !w.hidden && (!only_active || Some(w.doc_uid) == doc)).map(|w| w.id).collect();
    if let Some(at) = windows.iter().position(|w| Some(*w) == active)
        && let Some(first) = windows.get_mut(..=at)
    {
        first.rotate_right(1);
    }
    Ok(json!({"arrange": arrange, "windows": windows}))
}

/// View › View Side by Side: compares the active window with another visible one, arranged one
/// above the other, scrolling together. `with` picks the other window when more than two are
/// visible (the Compare Side by Side dialog); `on` sets instead of toggling.
pub(super) fn side_by_side(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "view.sideBySide";
    let on = bool_param(p, "on").unwrap_or(s.side_by_side().is_none());
    if !on {
        s.set_side_by_side(None);
        return Ok(json!({"on": false}));
    }
    let active = s.active_window().ok_or(EngineError::NoDocument)?;
    let others: Vec<u64> = s.windows().iter().filter(|w| !w.hidden && w.id != active).map(|w| w.id).collect();
    if others.is_empty() {
        return Err(bad(CMD, "View Side by Side needs two visible windows (View › New Window opens another)"));
    }
    let other = match p.get("with").filter(|v| !v.is_null()) {
        Some(v) => {
            let id = v.as_u64().ok_or_else(|| bad(CMD, "`with` must be a window id number"))?;
            if id == active {
                return Err(bad(CMD, "`with` must be another window than the active one"));
            }
            if !others.contains(&id) {
                return Err(bad(CMD, format!("no visible window has id {id}")));
            }
            id
        }
        None => match others.as_slice() {
            [one] => *one,
            _ => return Err(bad(CMD, "more than two windows are open: choose one in Compare Side by Side (`with`: a window id)")),
        },
    };
    s.set_side_by_side(Some([active, other]));
    Ok(json!({"on": true, "windows": [active, other], "synchronousScrolling": true, "arrange": "horizontal"}))
}

pub(super) fn synchronous_scrolling(s: &mut Session, p: &Json) -> Result<Json> {
    let current = s.side_by_side().ok_or_else(|| bad("view.synchronousScrolling", "View Side by Side is off"))?;
    let on = bool_param(p, "on").unwrap_or(!current.synchronous);
    s.set_synchronous_scrolling(on);
    Ok(json!({"on": on}))
}

/// View › Reset Window Position: the compared windows one above the other again, the active one
/// of the pair first.
pub(super) fn reset_window_position(s: &mut Session, _: &Json) -> Result<Json> {
    let [a, b] = s.side_by_side().ok_or_else(|| bad("view.resetWindowPosition", "View Side by Side is off"))?.windows;
    let windows = if s.active_window() == Some(b) { [b, a] } else { [a, b] };
    Ok(json!({"arrange": "horizontal", "windows": windows}))
}

pub(super) fn hide_window(s: &mut Session, p: &Json) -> Result<Json> {
    let id = window_param(s, "view.hideWindow", p)?;
    s.hide_window(id);
    ok()
}

pub(super) fn unhide_window(s: &mut Session, p: &Json) -> Result<Json> {
    let id = if p.get("window").is_some_and(|v| !v.is_null()) || p.get("doc").is_some_and(|v| !v.is_null()) {
        Some(window_param(s, "view.unhideWindow", p)?)
    } else if let Some(i) = u32_param(p, "index") {
        // A workbook's position in the document list.
        let uid = s.documents().get(i as usize).map(|d| d.uid).ok_or_else(|| bad("view.unhideWindow", "no such window"))?;
        s.windows().iter().filter(|w| w.doc_uid == uid && w.hidden).map(|w| w.id).next_back().or_else(|| s.doc_window(uid))
    } else {
        s.last_hidden_window()
    };
    if let Some(id) = id {
        s.unhide_window(id);
    }
    ok()
}

pub(super) fn switch_windows(s: &mut Session, p: &Json) -> Result<Json> {
    if p.get("window").is_some_and(|v| !v.is_null()) || p.get("doc").is_some_and(|v| !v.is_null()) {
        let id = window_param(s, "view.switchWindows", p)?;
        s.unhide_window(id);
    }
    Ok(s.window_list())
}

pub(super) fn watch_window(s: &mut Session, p: &Json) -> Result<Json> {
    let mut list: Vec<String> =
        stash_get(&s.doc()?.wb, WATCH_KEY).as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let mut changed = false;
    if let Some(a) = str_param(p, "add") {
        if !list.iter().any(|x| x == a) {
            list.push(a.to_string());
        }
        changed = true;
    }
    if let Some(r) = str_param(p, "remove") {
        list.retain(|x| x != r);
        changed = true;
    }
    if changed {
        let v = json!(list.clone());
        let d = s.doc_mut()?;
        // The watch list is view state: don't add an undo step.
        let wb = std::sync::Arc::make_mut(&mut d.wb);
        crate::cmd::stash::set_json(wb, WATCH_KEY, &v)?;
    }
    let d = s.doc()?;
    let rows: Vec<Json> = list
        .iter()
        .map(|w| {
            let (sheet, body) = split_sheet(w);
            let si = sheet.and_then(|n| d.wb.sheet_index(&n)).unwrap_or(d.wb.active_sheet());
            let c = CellRef::parse(body).unwrap_or_default();
            let sh = d.wb.sheet(si);
            json!({"cell": w, "value": sh.map(|s| s.value(c).display()), "formula": sh.and_then(|s| s.cell(c)).and_then(|x| x.formula.as_ref()).map(|f| format!("={}", f.text))})
        })
        .collect();
    Ok(Json::Array(rows))
}

#[cfg(test)]
mod tests {
    use crate::Session;
    use serde_json::json;

    /// Undo doesn't take back a view switch, so it keeps the zooms that came with it too: the sheet
    /// stays in Page Break Preview at that view's zoom.
    #[test]
    fn undo_keeps_the_zoom_of_a_view_switch() {
        let mut s = Session::new();
        s.new_workbook();
        s.execute("cell.set", json!({"cell": "A1", "input": "1"})).unwrap();
        s.execute("view.pageBreakPreview", json!({})).unwrap();
        s.execute("edit.undo", json!({})).unwrap();
        let sh = s.doc().unwrap().wb.active().unwrap();
        assert_eq!(sh.view, gridcraft_model::SheetViewMode::PageBreakPreview);
        assert_eq!((sh.zoom, sh.zoom_normal, sh.zoom_page_break), (60, Some(100), None));
    }
}
