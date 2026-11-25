//! Move or Copy Sheet into another open workbook or a new one (`sheet.move` with
//! `targetWorkbook`).
//!
//! A sheet goes across with everything it holds, and its sheet-level names and the
//! workbook-level names its formulas use come with it. What could not keep its meaning in the
//! other workbook is refused before anything changes, never converted or dropped: references
//! to sheets or tables that stay behind, INDIRECT (whose target can't be checked), content the
//! engine only carries for the file (VBA, preserved parts, PivotTables, slicers, form controls,
//! Python cells), and, for a move, anything left behind that still reads the sheet.
//!
//! A copy changes only the destination, so it is an ordinary undo step there. A move changes
//! both workbooks, and its two undo steps are linked ([`LinkedStep`]): Undo or Redo from either
//! workbook takes both back together, and is refused when either has been edited since or has
//! been closed.

use std::sync::{Arc, Weak};

use gridcraft_formula::{Expr, SheetSel};
use gridcraft_model::{DefinedName, Sheet, StyleId, Visibility, Workbook};
use serde_json::{Value as Json, json};

use crate::{EngineError, Result, Session, Trust};

const LABEL: &str = "Move or Copy Sheet";

/// One side of a linked undo step: the document and the workbook versions its undo entry goes
/// between. Held weakly, so a link keeps no history alive; an allocation a weak pointer still
/// points at can't be reused, so a pointer match is the entry itself.
#[derive(Clone, Debug)]
pub(crate) struct LinkSide {
    doc: u64,
    before: Weak<Workbook>,
    after: Weak<Workbook>,
}

impl LinkSide {
    fn at(&self, undo: bool) -> *const Workbook {
        if undo { self.before.as_ptr() } else { self.after.as_ptr() }
    }
}

/// The two undo entries of a move between workbooks, which Undo and Redo take together.
#[derive(Clone, Debug)]
pub(crate) struct LinkedStep {
    sides: [LinkSide; 2],
}

impl LinkedStep {
    fn dead(&self) -> bool {
        self.sides.iter().all(|s| s.before.strong_count() == 0 && s.after.strong_count() == 0)
    }
}

fn refuse(msg: impl Into<String>) -> EngineError {
    EngineError::Other(msg.into())
}

/// Where `targetWorkbook` sends the sheet.
enum Target {
    Doc(usize),
    New,
}

/// Runs a cross-workbook Move or Copy. `None` when `target` names the sheet's own workbook,
/// which is the ordinary in-workbook move.
pub(crate) fn run(s: &mut Session, p: &Json, target: &Json) -> Result<Option<Json>> {
    let target = match target {
        Json::String(t) if t.eq_ignore_ascii_case("new") => Target::New,
        Json::Number(_) => {
            let uid = target.as_u64().ok_or_else(|| crate::cmd::bad("sheet.move", "`targetWorkbook` must be an open workbook's id or \"new\""))?;
            let i = s.document_index(uid).ok_or_else(|| refuse("The workbook to move or copy to is not open."))?;
            if i == s.active_index() {
                return Ok(None);
            }
            Target::Doc(i)
        }
        _ => return Err(crate::cmd::bad("sheet.move", "`targetWorkbook` must be an open workbook's id or \"new\"")),
    };
    let i = crate::cmd::target_sheet(s, p)?;
    let copy = crate::cmd::bool_param(p, "copy").unwrap_or(false);
    let to = match p.get("to") {
        Some(v) => v
            .as_u64()
            .map(|v| usize::try_from(v).unwrap_or(usize::MAX))
            .ok_or_else(|| crate::cmd::bad("sheet.move", "`to` must be a sheet position"))?,
        None => return Err(crate::cmd::bad("sheet.move", "missing `to`")),
    };
    let src_index = s.active_index();
    let src = s.doc()?;
    let src_uid = src.uid;
    let src_trust = src.trust;
    let src_before = src.wb.clone();
    let dst = match target {
        Target::Doc(di) => Some(s.docs.get(di).ok_or_else(|| refuse("The workbook to move or copy to is not open."))?),
        Target::New => None,
    };
    // An action under way in either workbook owns its history: a linked step can't be made.
    let busy = |uid: u64| s.in_group(uid) || s.macro_debug.as_ref().is_some_and(|m| m.locks(uid));
    if busy(src_uid) || dst.is_some_and(|d| busy(d.uid)) {
        return Err(refuse("A sheet can't be moved or copied to another workbook while an action is running in either workbook."));
    }
    let plan = plan(&src_before, i, dst.map(|d| &*d.wb), copy)?;
    if !copy {
        check_move(&src_before, i)?;
    }

    // Everything is checked: from here on only the destination's own checks can refuse, and a
    // refusal puts back what was done.
    let (di, created) = match target {
        Target::Doc(di) => (di, false),
        Target::New => {
            let di = s.new_workbook();
            let d = s.docs.get_mut(di).ok_or(EngineError::NoDocument)?;
            let wb = Arc::make_mut(&mut d.wb);
            wb.theme = src_before.theme.clone();
            wb.date_system = src_before.date_system;
            d.saved = d.wb.clone();
            (di, true)
        }
    };
    let Some(d) = s.docs.get_mut(di) else { return Err(EngineError::NoDocument) };
    let (dst_uid, dst_before, dst_selection) = (d.uid, d.wb.clone(), d.selection.clone());
    let placed = crate::cmd::commit(d, |cx| insert(cx, &src_before, plan, to, created));
    let (at, name) = match placed {
        Ok(r) => r,
        Err(e) => {
            if created {
                s.close_document(di);
                s.set_active(src_index);
            }
            return Err(e);
        }
    };
    if let Some(d) = s.docs.get_mut(di) {
        if created {
            d.sheet_selections.clear();
        } else {
            d.sheet_selections.insert(at.min(d.sheet_selections.len()), crate::Selection::default());
        }
    }
    if !copy {
        let removed = s.docs.get_mut(src_index).ok_or(EngineError::NoDocument).and_then(|d| crate::cmd::commit(d, |cx| remove(cx, i)));
        if let Err(e) = removed {
            if created {
                s.close_document(di);
                s.set_active(src_index);
            } else if let Some(d) = s.docs.get_mut(di) {
                d.wb = dst_before;
                d.selection = dst_selection;
                d.calc.rebuild(&d.wb);
                if at < d.sheet_selections.len() {
                    d.sheet_selections.remove(at);
                }
            }
            return Err(e);
        }
        if let Some(d) = s.docs.get_mut(src_index)
            && i < d.sheet_selections.len()
        {
            d.sheet_selections.remove(i);
        }
    }
    let Some(d) = s.docs.get_mut(di) else { return Err(EngineError::NoDocument) };
    crate::push_history(&mut d.undo, LABEL.into(), dst_before.clone(), &d.wb, dst_selection);
    d.redo.clear();
    d.revision += 1;
    // The destination holds content from the source now, with the source's provenance.
    d.trust = if created { Trust::Local } else { d.trust }.receive(src_trust);
    let dst_after = Arc::downgrade(&d.wb);
    if !copy && let Some(src_after) = s.docs.get(src_index).map(|d| Arc::downgrade(&d.wb)) {
        s.links.retain(|l| !l.dead());
        s.links.push(LinkedStep {
            sides: [
                LinkSide { doc: src_uid, before: Arc::downgrade(&src_before), after: src_after },
                LinkSide { doc: dst_uid, before: Arc::downgrade(&dst_before), after: dst_after },
            ],
        });
    }
    if let Some(di) = s.document_index(dst_uid) {
        s.set_active(di);
    }
    Ok(Some(json!({"workbook": dst_uid, "index": at, "name": name})))
}

/// The sheet as it will go in, with the names that come with it.
struct Plan {
    sheet: Sheet,
    /// The sheet's own names (scope `Some(0)`) and the workbook-level names it uses (`None`).
    names: Vec<DefinedName>,
    /// Series names that are labels, taken out of the sheet while its references were rewritten
    /// (chart, series, label).
    labels: Vec<(usize, usize, String)>,
}

/// What a formula reads, by kind.
#[derive(Default)]
struct Deps {
    sheets: Vec<String>,
    spans: Vec<(String, String)>,
    names: Vec<String>,
    tables: Vec<String>,
    indirect: bool,
    external: bool,
}

impl Deps {
    fn add(&mut self, e: &Expr) {
        e.walk(&mut |x| match x {
            Expr::Ref(r) => self.sel(&r.sheet),
            Expr::SheetRefError(sel) => self.sel(sel),
            Expr::LinkedRefError(_) => self.external = true,
            Expr::Struct(st) if !st.table.is_empty() => self.tables.push(st.table.to_lowercase()),
            Expr::Name(n) => self.names.push(n.clone()),
            Expr::Call(f, _) if f.eq_ignore_ascii_case("INDIRECT") => self.indirect = true,
            _ => {}
        });
    }
    fn sel(&mut self, sel: &SheetSel) {
        match sel {
            SheetSel::Current => {}
            SheetSel::Named(n) if n.starts_with('[') => self.external = true,
            SheetSel::Named(n) => self.sheets.push(n.clone()),
            SheetSel::Span(a, b) if a.starts_with('[') || b.starts_with('[') => self.external = true,
            SheetSel::Span(a, b) => self.spans.push((a.clone(), b.clone())),
        }
    }
    fn text(&mut self, t: &str) {
        if let Ok(e) = gridcraft_formula::parse(t.trim().trim_start_matches('=')) {
            self.add(&e);
        }
    }
    fn name_text(&mut self, t: &str) {
        if let Ok(e) = gridcraft_formula::parse_name(t.trim().trim_start_matches('=')) {
            self.add(&e);
        }
    }
}

/// Every reference sheet `si` holds: cell formulas, conditional formats, data validation, chart
/// series (a series name only when the chart reads it as a reference), sparklines, PivotTable
/// sources and form controls' linked cells.
fn sheet_deps(wb: &Workbook, si: usize, sh: &Sheet) -> Deps {
    let mut d = Deps::default();
    for (_, cell) in sh.cells.iter() {
        if let Some(f) = &cell.formula {
            f.with_expr(|e| d.add(e));
        }
    }
    for t in sh.cond_formats.iter().flat_map(|cf| cf.rule.formulas()) {
        d.text(t);
    }
    for t in sh.validations.iter().flat_map(|dv| dv.formulas()) {
        d.text(t);
    }
    for ch in &sh.charts {
        for se in &ch.series {
            d.text(&se.values);
            for t in [&se.categories, &se.bubble_sizes].into_iter().flatten() {
                d.text(t);
            }
            if let Some(t) = se.name.as_deref().filter(|t| gridcraft_chart::series_name_is_reference(wb, si, t)) {
                d.text(t);
            }
        }
        if let Some(t) = &ch.source {
            d.text(t);
        }
    }
    for sp in &sh.sparklines {
        d.text(&sp.source);
        if let Some(t) = &sp.group.date_range {
            d.text(t);
        }
    }
    for pt in &sh.pivots {
        d.text(&pt.source);
    }
    for c in sh.controls.iter().filter_map(|c| c.link.as_deref()) {
        d.text(c);
    }
    d
}

fn has_python(sh: &Sheet) -> bool {
    sh.cells.iter().any(|(_, c)| c.py.is_some())
}

/// A hyperlink to a file named relative to the workbook's folder, which would point somewhere
/// else from another workbook.
fn relative_file_link(target: &str) -> bool {
    let t = target.trim();
    let scheme = t.split_once(':').is_some_and(|(s, _)| s.len() > 1 && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')));
    let drive = t.as_bytes().get(1) == Some(&b':') && t.as_bytes().first().is_some_and(u8::is_ascii_alphabetic);
    !(scheme || drive || t.starts_with('/') || t.starts_with('\\') || t.starts_with('#') || t.is_empty())
}

/// Refuses what the sheet holds that can't go to another workbook as it is.
fn check_content(src: &Workbook, sh: &Sheet) -> Result<()> {
    let name = &sh.name;
    let why = if src.vba_project.is_some() {
        Some("its workbook has a VBA project")
    } else if sh.preserved.is_some() || !sh.embedded_objects.is_empty() || !sh.diagram_frames.is_empty() {
        Some("it holds content kept from its file (embedded objects or diagrams)")
    } else if !sh.pivots.is_empty() || sh.charts.iter().any(|c| c.pivot.is_some()) {
        Some("it holds a PivotTable or PivotChart")
    } else if !sh.slicers.is_empty() {
        Some("it holds a slicer")
    } else if !sh.controls.is_empty() {
        Some("it holds form controls, whose links can't be checked")
    } else if has_python(sh) {
        Some("it holds Python cells, whose references can't be checked")
    } else if sh.tables.iter().any(|t| t.connection_id.is_some() || t.table_type.as_deref().is_some_and(|k| k != "worksheet")) {
        Some("it holds a table bound to XML or an external connection")
    } else if sh.hyperlinks.values().any(|h| h.external && relative_file_link(&h.target)) {
        Some("it holds a hyperlink to a file named relative to its workbook")
    } else {
        None
    };
    match why {
        Some(why) => Err(refuse(format!("Sheet '{name}' can't be moved or copied to another workbook: {why}."))),
        None => Ok(()),
    }
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

/// Checks what sheet `i` reads, and collects the names that come with it.
fn plan(src: &Workbook, i: usize, dst: Option<&Workbook>, copy: bool) -> Result<Plan> {
    let sh = src.sheets.get(i).ok_or_else(|| crate::cmd::bad("sheet.move", "no such sheet"))?;
    let base = sh.name.clone();
    if src.protected_structure || dst.is_some_and(|d| d.protected_structure) {
        return Err(refuse("The workbook is protected and cannot be changed."));
    }
    if let Some(dst) = dst {
        if dst.date_system != src.date_system {
            return Err(refuse(
                "The workbooks use different date systems (1900 and 1904): dates would change, so the sheet can't be moved or copied.",
            ));
        }
        if dst.theme != src.theme {
            return Err(refuse("The workbooks use different themes: colours and fonts would change, so the sheet can't be moved or copied."));
        }
    }
    if !copy && sh.visibility == Visibility::Visible && src.sheets.iter().filter(|s| s.visibility == Visibility::Visible).count() <= 1 {
        return Err(refuse("A workbook must contain at least one visible worksheet."));
    }
    check_content(src, sh)?;
    let left = |what: &str| {
        refuse(format!("Sheet '{base}' refers to {what}, which would be left behind: move or copy it together, or remove the reference first."))
    };
    let own_tables: Vec<String> = sh.tables.iter().map(|t| t.name.to_lowercase()).collect();
    let other_tables: Vec<String> =
        src.sheets.iter().enumerate().filter(|(k, _)| *k != i).flat_map(|(_, s)| s.tables.iter().map(|t| t.name.to_lowercase())).collect();
    // The sheet's own names come along; the workbook names its references use are added as found.
    let mut scoped: Vec<usize> = src.names.iter().enumerate().filter(|(_, n)| n.scope == Some(i)).map(|(k, _)| k).collect();
    let mut globals: Vec<usize> = Vec::new();
    let mut queue = vec![sheet_deps(src, i, sh)];
    for &k in &scoped {
        let mut d = Deps::default();
        if let Some(n) = src.names.get(k) {
            d.name_text(&n.formula);
        }
        queue.push(d);
    }
    let lookup = |n: &str, scoped_only: bool| {
        src.names
            .iter()
            .position(|d| d.scope == Some(i) && same(&d.name, n))
            .map(|k| (k, true))
            .or_else(|| if scoped_only { None } else { src.names.iter().position(|d| d.scope.is_none() && same(&d.name, n)).map(|k| (k, false)) })
    };
    while let Some(d) = queue.pop() {
        if d.indirect {
            return Err(refuse(format!(
                "Sheet '{base}' uses INDIRECT, whose references can't be checked, so it can't be moved or copied to another workbook."
            )));
        }
        if d.external {
            return Err(refuse(format!("Sheet '{base}' refers to another workbook, so it can't be moved or copied to another workbook.")));
        }
        if let Some(other) = d.sheets.iter().find(|n| !same(n, &base)) {
            return Err(left(&format!("sheet '{other}'")));
        }
        if let Some((a, b)) = d.spans.iter().find(|(a, b)| !same(a, &base) || !same(b, &base)) {
            return Err(left(&format!("sheets '{a}' to '{b}'")));
        }
        for t in &d.tables {
            if !own_tables.contains(t) {
                return Err(left(&format!("table '{t}'")));
            }
        }
        for n in &d.names {
            let (sheet, bare) = match n.rsplit_once('!') {
                Some((s, b)) => (Some(s), b),
                None => (None, n.as_str()),
            };
            if let Some(s) = sheet
                && !same(s, &base)
            {
                return Err(left(&format!("'{n}'")));
            }
            let low = bare.to_lowercase();
            if sheet.is_none() && own_tables.contains(&low) {
                continue;
            }
            if sheet.is_none() && other_tables.contains(&low) {
                return Err(left(&format!("table '{bare}'")));
            }
            let found = lookup(bare, false);
            match found {
                Some((k, true)) => {
                    if !scoped.contains(&k) {
                        scoped.push(k);
                    }
                }
                Some((k, false)) => {
                    if !globals.contains(&k) {
                        globals.push(k);
                        let mut more = Deps::default();
                        if let Some(def) = src.names.get(k) {
                            more.name_text(&def.formula);
                        }
                        queue.push(more);
                    }
                }
                None => {
                    // Not defined here (a LET or LAMBDA parameter, or a #NAME?): it must not
                    // start reading something of that name in the destination.
                    if let Some(dst) = dst
                        && (dst.names.iter().any(|d| d.scope.is_none() && same(&d.name, bare))
                            || dst.sheets.iter().any(|s| s.tables.iter().any(|t| same(&t.name, bare))))
                    {
                        return Err(refuse(format!(
                            "'{bare}' would refer to the destination's name of that name, so the sheet can't be moved or copied."
                        )));
                    }
                }
            }
        }
    }
    scoped.sort_unstable();
    globals.sort_unstable();

    // The copy that goes in, named so it doesn't clash, its references following the new name.
    let mut sheet = (**sh).clone();
    if copy {
        sheet.uid = gridcraft_model::SheetUid::fresh();
    }
    let name = match dst {
        Some(dst) => unique_name(dst, &base),
        None => base.clone(),
    };
    sheet.name = name.clone();
    if copy || dst.is_some_and(|d| sheet.code_name.as_ref().is_some_and(|c| d.sheets.iter().any(|s| s.code_name.as_ref() == Some(c)))) {
        sheet.code_name = None;
    }
    // Series names the chart shows as written stay out of the rewrite.
    let mut labels = Vec::new();
    for (ci, ch) in sheet.charts.iter_mut().enumerate() {
        for (si, se) in ch.series.iter_mut().enumerate() {
            if se.name.as_deref().is_some_and(|t| !gridcraft_chart::series_name_is_reference(src, i, t))
                && let Some(t) = se.name.take()
            {
                labels.push((ci, si, t));
            }
        }
    }
    let mut names: Vec<DefinedName> = scoped.iter().filter_map(|&k| src.names.get(k)).map(|n| DefinedName { scope: Some(0), ..n.clone() }).collect();
    names.extend(globals.iter().filter_map(|&k| src.names.get(k)).cloned());
    let mut tmp = Workbook::new();
    tmp.sheets = vec![Arc::new(sheet)];
    tmp.names = names;
    if name != base {
        tmp.rewrite_references(&|_, e| gridcraft_formula::adjust::rename_sheet(e, &base, &name));
        crate::cmd::edit::rewrite_cell_links(&mut tmp, |_, e| gridcraft_formula::adjust::rename_sheet(e, &base, &name));
    }
    let names = std::mem::take(&mut tmp.names);
    let sheet = tmp.sheets.pop().map(Arc::unwrap_or_clone).ok_or_else(|| refuse("The sheet could not be prepared."))?;

    if let Some(dst) = dst {
        // Workbook names and table names are one namespace in the destination.
        for n in names.iter().filter(|n| n.scope.is_none()) {
            if dst.sheets.iter().any(|s| s.tables.iter().any(|t| same(&t.name, &n.name))) {
                return Err(refuse(format!("The name '{}' is already a table in the destination workbook.", n.name)));
            }
            if let Some(d) = dst.names.iter().find(|d| d.scope.is_none() && same(&d.name, &n.name))
                && d.formula.trim_start_matches('=') != n.formula.trim_start_matches('=')
            {
                return Err(refuse(format!("The destination workbook already has a name '{}' that means something else.", n.name)));
            }
        }
        for t in &sheet.tables {
            if dst.sheets.iter().any(|s| s.tables.iter().any(|o| same(&o.name, &t.name))) || dst.names.iter().any(|d| same(&d.name, &t.name)) {
                return Err(refuse(format!("The destination workbook already uses the name '{}' of table '{}'.", t.name, t.name)));
            }
        }
    }
    Ok(Plan { sheet, names, labels })
}

/// `Name (2)`, shortened so the suffix fits in 31 characters, when the destination has `base`.
fn unique_name(dst: &Workbook, base: &str) -> String {
    if dst.sheet_index(base).is_none() {
        return base.to_string();
    }
    (2..1000)
        .map(|k| {
            let suffix = format!(" ({k})");
            let keep = 31usize.saturating_sub(suffix.chars().count());
            format!("{}{suffix}", base.chars().take(keep).collect::<String>().trim_end())
        })
        .find(|nm| dst.sheet_index(nm).is_none())
        .unwrap_or_else(|| base.to_string())
}

/// For a move: what stays behind must not read the sheet, and must be checkable.
fn check_move(src: &Workbook, i: usize) -> Result<()> {
    let Some(sh) = src.sheets.get(i) else { return Err(crate::cmd::bad("sheet.move", "no such sheet")) };
    let base = sh.name.as_str();
    let tables: Vec<String> = sh.tables.iter().map(|t| t.name.to_lowercase()).collect();
    let reads = |d: &Deps| {
        d.indirect
            || d.sheets.iter().any(|n| same(n, base))
            || d.spans.iter().any(|(a, b)| {
                let (a, b) = (src.sheet_index(a), src.sheet_index(b));
                match (a, b) {
                    (Some(a), Some(b)) => (a.min(b)..=a.max(b)).contains(&i),
                    _ => true,
                }
            })
            || d.tables.iter().any(|t| tables.contains(t))
            || d.names.iter().any(|n| match n.rsplit_once('!') {
                Some((s, _)) => same(s, base),
                None => tables.contains(&n.to_lowercase()),
            })
    };
    let used = || refuse(format!("Other sheets or names in this workbook use sheet '{base}', so it can't be moved out of it (copy it instead)."));
    for (si, other) in src.sheets.iter().enumerate().filter(|(k, _)| *k != i) {
        if has_python(other) || !other.controls.is_empty() {
            return Err(refuse(format!(
                "Sheet '{}' holds Python cells or form controls whose references can't be checked, so sheet '{base}' can't be moved out of this workbook.",
                other.name
            )));
        }
        if reads(&sheet_deps(src, si, other)) {
            return Err(used());
        }
    }
    for n in src.names.iter().filter(|n| n.scope != Some(i)) {
        let mut d = Deps::default();
        d.name_text(&n.formula);
        if reads(&d) {
            return Err(used());
        }
    }
    Ok(())
}

fn quote_label(t: &str) -> String {
    format!("\"{}\"", t.replace('"', "\"\""))
}

/// Puts the planned sheet into the destination before sheet `to` (all of it, for a new book).
fn insert(cx: &mut crate::cmd::Ctx, src: &Workbook, plan: Plan, to: usize, replace: bool) -> Result<(usize, String)> {
    let Plan { mut sheet, names, labels } = plan;
    // Which series names on the destination's sheets the charts read as written, before the
    // sheet and its names arrive: they must stay labels.
    let literal: Vec<(usize, usize, usize)> = if replace {
        Vec::new()
    } else {
        cx.wb
            .sheets
            .iter()
            .enumerate()
            .flat_map(|(si, sh)| {
                let wb = &cx.wb;
                sh.charts.iter().enumerate().flat_map(move |(ci, ch)| {
                    ch.series.iter().enumerate().filter_map(move |(k, se)| {
                        se.name.as_deref().filter(|t| !gridcraft_chart::series_name_is_reference(wb, si, t)).map(|_| (si, ci, k))
                    })
                })
            })
            .collect()
    };
    // Styles are interned into the destination's table; a cell the source shows in its Normal
    // style keeps that look through the columns' format, without storing empty cells.
    let mut map: std::collections::BTreeMap<StyleId, StyleId> = std::collections::BTreeMap::new();
    let mut remap =
        |id: StyleId, styles: &mut gridcraft_model::StyleTable| *map.entry(id).or_insert_with(|| styles.intern(src.styles.get(id).clone()));
    let styled: Vec<(gridcraft_core::CellRef, StyleId)> = sheet.cells.iter().map(|(c, x)| (c, x.style)).collect();
    for (c, id) in styled {
        let new = remap(id, &mut cx.wb.styles);
        if new != id
            && let Some(cell) = sheet.cells.get_mut(c)
        {
            cell.style = new;
        }
    }
    for line in sheet.rows.values_mut().chain(sheet.cols.values_mut()) {
        if let Some(id) = line.style {
            line.style = Some(remap(id, &mut cx.wb.styles));
        }
    }
    let normal = remap(StyleId::DEFAULT, &mut cx.wb.styles);
    if normal != StyleId::DEFAULT {
        for col in 0..gridcraft_core::MAX_COLS {
            let line = sheet.cols.entry(col).or_default();
            if line.style.is_none() {
                line.style = Some(normal);
            }
        }
    }
    // Object ids are unique across a workbook: the arriving objects take free ones.
    let count = sheet.charts.len() + sheet.images.len() + sheet.shapes.len() + sheet.tables.len();
    let base =
        if replace { Workbook { sheets: Vec::new(), ..Workbook::new() } } else { Workbook { sheets: cx.wb.sheets.clone(), ..Workbook::new() } };
    let ids = base.free_object_ids(count);
    if ids.len() < count {
        return Err(refuse("No free object ids are left in the destination workbook for the sheet's objects."));
    }
    let mut ids = ids.into_iter();
    let mut renumbered: Vec<(gridcraft_model::ObjRef, u32)> = Vec::new();
    {
        use gridcraft_model::{ObjKind, ObjRef};
        let mut fresh = |kind: Option<ObjKind>, id: &mut u32| {
            let new = ids.next().unwrap_or(u32::MAX);
            if let Some(kind) = kind {
                renumbered.push((ObjRef::new(kind, *id), new));
            }
            *id = new;
        };
        sheet.charts.iter_mut().for_each(|o| fresh(Some(ObjKind::Chart), &mut o.id));
        sheet.images.iter_mut().for_each(|o| fresh(Some(ObjKind::Image), &mut o.id));
        sheet.shapes.iter_mut().for_each(|o| fresh(Some(ObjKind::Shape), &mut o.id));
        sheet.tables.iter_mut().for_each(|o| fresh(None, &mut o.id));
    }
    for di in sheet.drawing_identity.iter_mut() {
        if let Some((_, new)) = renumbered.iter().find(|(old, _)| *old == di.obj) {
            di.obj.id = *new;
        }
    }
    let name = sheet.name.clone();
    let hidden = sheet.visibility != Visibility::Visible;
    let at = if replace {
        cx.wb.sheets.clear();
        cx.wb.names.clear();
        0
    } else {
        to.min(cx.wb.sheets.len())
    };
    let active = cx.wb.active_sheet();
    for n in cx.wb.names.iter_mut() {
        if let Some(sc) = n.scope.as_mut()
            && *sc >= at
        {
            *sc += 1;
        }
    }
    for n in names {
        if n.scope.is_none() && cx.wb.names.iter().any(|d| d.scope.is_none() && same(&d.name, &n.name)) {
            continue;
        }
        cx.wb.names.push(DefinedName { scope: n.scope.map(|_| at), ..n });
    }
    cx.wb.sheets.insert(at, Arc::new(sheet));
    // Labels go back, quoted where the destination would now read them as references.
    let labels: Vec<(usize, usize, String)> = labels
        .into_iter()
        .map(|(ci, k, t)| {
            let t = if gridcraft_chart::series_name_is_reference(&cx.wb, at, &t) { quote_label(&t) } else { t };
            (ci, k, t)
        })
        .collect();
    if !labels.is_empty()
        && let Some(sh) = cx.wb.sheet_mut(at)
    {
        for (ci, k, t) in labels {
            if let Some(se) = sh.charts.get_mut(ci).and_then(|ch| ch.series.get_mut(k)) {
                se.name = Some(t);
            }
        }
    }
    let became: Vec<(usize, usize, usize)> = literal
        .into_iter()
        .map(|(si, ci, k)| (if si >= at { si + 1 } else { si }, ci, k))
        .filter(|&(si, ci, k)| {
            cx.wb
                .sheets
                .get(si)
                .and_then(|sh| sh.charts.get(ci))
                .and_then(|ch| ch.series.get(k))
                .and_then(|se| se.name.as_deref())
                .is_some_and(|t| gridcraft_chart::series_name_is_reference(&cx.wb, si, t))
        })
        .collect();
    for (si, ci, k) in became {
        if let Some(se) = cx.wb.sheet_mut(si).and_then(|sh| sh.charts.get_mut(ci)).and_then(|ch| ch.series.get_mut(k))
            && let Some(t) = se.name.as_mut()
        {
            *t = quote_label(t);
        }
    }
    let to_active = if replace || !hidden {
        at
    } else if active >= at {
        active + 1
    } else {
        active
    };
    cx.wb.set_active_sheet(to_active);
    if replace || !hidden {
        *cx.sel = crate::Selection::default();
    }
    cx.structural = true;
    Ok((at, name))
}

/// Takes sheet `i` out of the source after a move; nothing left reads it ([`check_move`]).
fn remove(cx: &mut crate::cmd::Ctx, i: usize) -> Result<()> {
    let active = cx.wb.active_sheet();
    let keep = if active == i { cx.wb.next_visible_sheet(i, 1).or_else(|| cx.wb.next_visible_sheet(i, -1)) } else { Some(active) };
    if i >= cx.wb.sheets.len() {
        return Err(crate::cmd::bad("sheet.move", "no such sheet"));
    }
    cx.wb.sheets.remove(i);
    cx.wb.names.retain(|n| n.scope != Some(i));
    for n in cx.wb.names.iter_mut() {
        if let Some(sc) = n.scope.as_mut()
            && *sc > i
        {
            *sc -= 1;
        }
    }
    let to = match keep {
        Some(k) if k > i => k - 1,
        Some(k) => k,
        None => cx.wb.visible_sheet_from(0).unwrap_or(0),
    };
    cx.wb.set_active_sheet(to.min(cx.wb.sheets.len().saturating_sub(1)));
    *cx.sel = crate::Selection::default();
    cx.structural = true;
    Ok(())
}

/// When the next Undo (`undo`) or Redo of the active workbook is one side of a move between
/// workbooks: both sides taken together, or the refusal. `None` for an ordinary step.
pub(crate) fn linked_step(s: &mut Session, undo: bool) -> Option<Result<String>> {
    let d = s.active()?;
    let uid = d.uid;
    let top = if undo { d.undo.last() } else { d.redo.last() }?;
    let ptr = Arc::as_ptr(&top.wb);
    let li = s.links.iter().position(|l| l.sides.iter().any(|side| side.doc == uid && side.at(undo) == ptr))?;
    Some(take_both(s, li, uid, undo))
}

fn take_both(s: &mut Session, li: usize, uid: u64, undo: bool) -> Result<String> {
    let link = s.links.get(li).cloned().ok_or(EngineError::NoDocument)?;
    let what = if undo { "undone" } else { "redone" };
    let Some(other) = link.sides.iter().find(|side| side.doc != uid) else { return Err(EngineError::NoDocument) };
    let Some(oi) = s.document_index(other.doc) else {
        return Err(refuse(format!("This sheet move can't be {what}: the other workbook it involved has been closed.")));
    };
    if s.in_group(other.doc) || s.macro_debug.as_ref().is_some_and(|m| m.locks(other.doc)) {
        return Err(refuse(format!("This sheet move can't be {what} while an action is running in the other workbook.")));
    }
    let partner_top = s.docs.get(oi).and_then(|d| if undo { d.undo.last() } else { d.redo.last() }).map(|e| Arc::as_ptr(&e.wb));
    if partner_top != Some(other.at(undo)) {
        return Err(refuse(format!("This sheet move can't be {what}: the other workbook it involved has been changed since.")));
    }
    let mi = s.active_index();
    let mut label = String::new();
    let mut pushed: Vec<(u64, Arc<Workbook>)> = Vec::new();
    for di in [mi, oi] {
        let Some(d) = s.docs.get_mut(di) else { continue };
        let now = d.wb.clone();
        let Some((l, wb)) = crate::cmd::edit::history_step(d, undo) else { continue };
        if di != mi {
            crate::cmd::extra::keep_watch_list(&now, &mut d.wb);
            d.calc.rebuild(&d.wb);
            d.revision += 1;
        }
        label = l;
        pushed.push((d.uid, wb));
    }
    if let Some(l) = s.links.get_mut(li) {
        for side in l.sides.iter_mut() {
            if let Some((_, wb)) = pushed.iter().find(|(doc, _)| *doc == side.doc) {
                if undo {
                    side.after = Arc::downgrade(wb);
                } else {
                    side.before = Arc::downgrade(wb);
                }
            }
        }
    }
    Ok(label)
}
