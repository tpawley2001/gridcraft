use super::group_key::GroupKey;
use super::{Cell, CellRef, EngineError, HashSet, Json, RangeRef, Result, Session, Value, bad, bool_param, edit, json, parse_range, str_param};

// ---------------------------------------------------------------- advanced filter

#[derive(Clone, Debug)]
enum Cond {
    /// Column offset in the list, comparison operator and operand text.
    Compare(u32, Value),
    /// A computed criterion: formula relative to the first data row, evaluated at `at`.
    Computed(gridcraft_formula::Expr, CellRef),
}

/// Moves a computed criterion to list record `dr` rows below the first one. Excel evaluates it
/// against the list's sheet: an unqualified reference with a relative row reads the list's sheet
/// and follows the record, as does an explicit reference to the list's sheet. Every other
/// reference stays put, and an unqualified one with an absolute row stays on the criteria sheet.
fn shift_computed(e: gridcraft_formula::Expr, list_sheet: &str, dr: i64) -> gridcraft_formula::Expr {
    use gridcraft_formula::{Expr, RefKind, SheetSel};
    e.map(&mut |x| match x {
        Expr::Ref(mut r) => {
            let row_relative = match &r.kind {
                RefKind::Cell(a) => !a.row_abs,
                RefKind::Range(a, b) => !a.row_abs || !b.row_abs,
                RefKind::Rows(_, a0, _, a1) => !a0 || !a1,
                RefKind::Cols(..) => false,
            };
            let follows = match &r.sheet {
                SheetSel::Current => row_relative,
                SheetSel::Named(n) => n.to_lowercase() == list_sheet.to_lowercase(),
                SheetSel::Span(..) | SheetSel::Bang => false,
            };
            if !follows {
                return Expr::Ref(r);
            }
            r.sheet = SheetSel::Named(list_sheet.to_string());
            gridcraft_formula::adjust::shift_relative(Expr::Ref(r), dr, 0)
        }
        other => other,
    })
}

/// Splits `">=10"` into (`">="`, `"10"`); text without an operator means "begins with".
fn split_op(t: &str) -> (&str, &str) {
    for op in ["<>", ">=", "<=", "=", ">", "<"] {
        if let Some(rest) = t.strip_prefix(op) {
            return (op, rest);
        }
    }
    ("begins", t)
}

/// Does a list value match one criteria cell's value (Excel's advanced-filter semantics)?
pub(crate) fn criterion_matches(v: &Value, text: &str, crit: &Value) -> bool {
    let crit_text = match crit {
        Value::Empty => return true,
        // Equality is exact: a tolerance would also admit distinct stored numbers.
        Value::Number(n) => return v.as_f64().is_some_and(|x| x == *n),
        Value::Bool(b) => return matches!(v, Value::Bool(x) if x == b),
        Value::Error(e) => return v.as_error() == Some(*e),
        // A criterion whose value is empty text (a formula returning "") is a begins-with test
        // with an empty prefix: every text value passes, empty text included, and nothing else.
        Value::Text(t) if t.is_empty() => return matches!(v.scalar(), Value::Text(_)),
        Value::Text(t) => t.to_string(),
        Value::Array(_) => return false,
    };
    let (op, operand) = split_op(&crit_text);
    if operand.is_empty() {
        // Number formats and formulas returning empty text can look blank; these criteria test
        // whether the list cell has a value.
        return match op {
            "=" => v.is_empty(),
            "<>" => !v.is_empty(),
            _ => true,
        };
    }
    let num = gridcraft_core::parse::parse_number_text(operand);
    let lower_text = text.to_lowercase();
    let lower_op = operand.to_lowercase();
    use std::cmp::Ordering;
    let cmp: Option<Ordering> = match (v, num) {
        (Value::Number(a), Some(b)) => a.partial_cmp(&b),
        (Value::Number(_), None) => None,
        (Value::Empty, _) => None,
        (_, Some(_)) if op != "begins" => None,
        _ => Some(gridcraft_core::compare_text(text, operand)),
    };
    let wild = |pat: &str| crate::cmd::edit::wildcard(&lower_text, pat);
    match op {
        "=" => {
            if num.is_none() && operand.contains(['*', '?']) {
                wild(&lower_op)
            } else if num.is_none() {
                lower_text == lower_op
            } else {
                cmp == Some(Ordering::Equal)
            }
        }
        "<>" => {
            if num.is_none() && operand.contains(['*', '?']) {
                !wild(&lower_op)
            } else if num.is_none() {
                lower_text != lower_op
            } else {
                cmp != Some(Ordering::Equal)
            }
        }
        ">" => cmp == Some(Ordering::Greater),
        "<" => cmp == Some(Ordering::Less),
        ">=" => matches!(cmp, Some(Ordering::Greater | Ordering::Equal)),
        "<=" => matches!(cmp, Some(Ordering::Less | Ordering::Equal)),
        _ => {
            // Plain text criterion: begins with (wildcards allowed); a plain number equals exactly, as
            // with an explicit `=` and a numeric criteria cell.
            match (v, num) {
                (Value::Number(a), Some(b)) => *a == b,
                _ => !v.is_empty() && wild(&format!("{lower_op}*")),
            }
        }
    }
}

/// Excel's built-in sheet-level name for the last Advanced Filter extract range ([ECMA-376]
/// Part 1 §18.2.6, built-in defined names).
const EXTRACT_NAME: &str = "_xlnm.Extract";

/// The extract range recorded on sheet `si`: a single absolute-or-relative `A1:B2` area on that
/// same sheet. Anything else (another sheet, whole rows or columns, text that doesn't parse) is
/// ignored, so nothing is cleared on its account.
fn recorded_extract(wb: &gridcraft_model::Workbook, si: usize) -> Option<RangeRef> {
    let n = wb.names.iter().find(|n| n.scope == Some(si) && n.name.eq_ignore_ascii_case(EXTRACT_NAME))?;
    let (sheet, body) = gridcraft_core::split_sheet(n.formula.trim().trim_start_matches('='));
    if let Some(sheet) = sheet
        && wb.sheet_index(&sheet) != Some(si)
    {
        return None;
    }
    let (a, b) = body.trim().split_once(':')?;
    let cell = |t: &str| CellRef::parse(&t.trim().replace('$', "")).filter(CellRef::is_valid);
    let (a, b) = (cell(a)?, cell(b)?);
    (a.row <= b.row && a.col <= b.col).then(|| RangeRef::new(a, b))
}

/// Records `out` as sheet `si`'s extract range (hidden, sheet-scoped, as Excel saves it).
fn record_extract(wb: &mut gridcraft_model::Workbook, si: usize, out: RangeRef) {
    let Some(sheet) = wb.sheet(si).map(|sh| gridcraft_core::quote_sheet(&sh.name)) else { return };
    let abs = |c: CellRef| format!("${}${}", gridcraft_core::col_to_letters(c.col), c.row as u64 + 1);
    let formula = format!("{sheet}!{}:{}", abs(out.start), abs(out.end));
    match wb.names.iter_mut().find(|n| n.scope == Some(si) && n.name.eq_ignore_ascii_case(EXTRACT_NAME)) {
        Some(n) => n.formula = formula,
        None => {
            wb.names.push(gridcraft_model::DefinedName { name: EXTRACT_NAME.into(), scope: Some(si), formula, comment: String::new(), hidden: true })
        }
    }
}

/// Most (list row, criteria row) pairs one Advanced Filter tests.
const MAX_FILTER_TESTS: u64 = 50_000_000;

pub(super) fn advanced_filter(s: &mut Session, p: &Json) -> Result<Json> {
    const CMD: &str = "data.advancedFilter";
    let d = s.doc()?;
    let (si, list) = match str_param(p, "range") {
        Some(t) => parse_range(&d.wb, t, CMD)?,
        None => {
            let sh = d.wb.active().ok_or(EngineError::NoDocument)?;
            (d.wb.active_sheet(), crate::selection::current_region(sh, d.selection.active))
        }
    };
    let criteria = str_param(p, "criteria").filter(|t| !t.trim().is_empty()).map(|t| parse_range(&d.wb, t, CMD)).transpose()?;
    if list.height() < 1 || list.count() > 50_000_000 {
        return Err(bad(CMD, "the list range is too large"));
    }
    if let Some((_, crit)) = criteria
        && (crit.width() > 1024 || crit.height() > 10_000)
    {
        return Err(bad(CMD, "the criteria range is too large"));
    }
    let wb = &d.wb;
    let sh = wb.sheet(si).ok_or(EngineError::NoDocument)?;
    // The value's General text, not the cell's display text: a format never changes the match, and
    // General's 11-character width never rounds two numeric headers into one key.
    let header_key =
        |sheet: &gridcraft_model::Sheet, c: CellRef| crate::display::value_text_full_as(wb, &sheet.value(c), "General").trim().to_lowercase();
    let headers: Vec<String> = (list.start.col..=list.end.col).map(|c| header_key(sh, CellRef::new(list.start.row, c))).collect();
    let first_data = list.start.row + 1;
    // Criteria rows → conditions.
    let mut rows: Vec<Vec<Cond>> = Vec::new();
    if let Some((csi, crit)) = criteria {
        let csh = wb.sheet(csi).ok_or(EngineError::NoDocument)?;
        for cr in crit.start.row + 1..=crit.end.row {
            let mut conds = Vec::new();
            for cc in crit.start.col..=crit.end.col {
                let at = CellRef::new(cr, cc);
                let cell = csh.cell(at);
                let v = csh.value(at);
                let formula = cell.and_then(|c| c.formula.as_ref());
                if v.is_empty() && formula.is_none() {
                    continue;
                }
                let head = header_key(csh, CellRef::new(crit.start.row, cc));
                match headers.iter().position(|h| !head.is_empty() && *h == head) {
                    Some(off) => conds.push(Cond::Compare(off as u32, v)),
                    None => match formula.and_then(|f| f.expr()) {
                        Some(e) => conds.push(Cond::Computed(e, at)),
                        None => return Err(EngineError::Other(format!("The criteria label `{head}` doesn't match a column of the list."))),
                    },
                }
            }
            rows.push(conds);
        }
    }
    // Each list row is tried against every criteria row, so bound their product too.
    if u64::from(list.height()) * rows.len() as u64 > MAX_FILTER_TESTS {
        return Err(bad(CMD, "the list and criteria ranges together are too large"));
    }
    let matches_row = |row: u32| -> bool {
        if rows.is_empty() {
            return true;
        }
        rows.iter().any(|conds| {
            conds.iter().all(|c| match c {
                Cond::Compare(off, crit) => {
                    let at = CellRef::new(row, list.start.col + off);
                    let v = sh.value(at);
                    let text = crate::display::cell_text(wb, sh, at);
                    criterion_matches(&v, &text, crit)
                }
                Cond::Computed(e, at) => {
                    let shifted = shift_computed(e.clone(), &sh.name, row as i64 - first_data as i64);
                    let v = gridcraft_calc::recalc::evaluate_expr(wb, criteria.map(|(si, _)| si).unwrap_or(si), *at, &shifted);
                    matches!(v.scalar().to_bool(), Ok(true))
                }
            })
        })
    };
    let unique = bool_param(p, "unique").unwrap_or(false);
    let mut seen: HashSet<Vec<GroupKey>> = HashSet::new();
    let mut keep: Vec<(u32, bool)> = Vec::new();
    for row in first_data..=list.end.row {
        let mut ok = matches_row(row);
        if ok && unique {
            let key: Vec<GroupKey> = (list.start.col..=list.end.col).map(|c| GroupKey::from_value(&sh.value(CellRef::new(row, c)))).collect();
            ok = seen.insert(key);
        }
        keep.push((row, ok));
    }
    let matched = keep.iter().filter(|(_, k)| *k).count();
    if let Some(t) = str_param(p, "copyTo") {
        let (dsi, dest) = parse_range(wb, t, CMD)?;
        let dest = dest.start;
        let mut rows_out: Vec<u32> = vec![list.start.row];
        rows_out.extend(keep.iter().filter(|(_, k)| *k).map(|(r, _)| *r));
        let end =
            dest.offset(rows_out.len() as i64 - 1, list.width() as i64 - 1).ok_or_else(|| bad(CMD, "the extract range exceeds the worksheet"))?;
        let out_range = RangeRef::new(dest, end);
        if dsi == si && out_range.intersects(&list) {
            return Err(EngineError::Other("The extract range can't overlap the list range.".into()));
        }
        // The previous extract at this destination, recorded in Excel's `Extract` name: rows and
        // columns a shorter or narrower result no longer fills are cleared too.
        let crit_range = criteria.filter(|(csi, _)| *csi == dsi).map(|(_, r)| r);
        let stale = recorded_extract(wb, dsi)
            .filter(|r| r.start == dest && !(dsi == si && r.intersects(&list)) && !crit_range.is_some_and(|c| r.intersects(&c)));
        let cells: Vec<(CellRef, Cell)> = rows_out
            .iter()
            .enumerate()
            .flat_map(|(i, row)| {
                (list.start.col..=list.end.col).map(move |c| {
                    let src = CellRef::new(*row, c);
                    // The full output footprint was checked above.
                    let to = CellRef::new(dest.row + i as u32, dest.col + c - list.start.col);
                    let style = sh.style_id(src);
                    (to, Cell { value: sh.value(src), formula: None, style, py: None })
                })
            })
            .collect();
        edit(s, |cx| {
            let shm = cx.sheet_mut(dsi)?;
            let old: Vec<CellRef> = shm.cells.iter_range(out_range).map(|(c, _)| c).collect();
            for c in &old {
                shm.remove_cell(*c);
            }
            let mut cleared: Vec<CellRef> = Vec::new();
            if let Some(stale) = stale {
                let extra: Vec<CellRef> = shm.cells.iter_range(stale).map(|(c, _)| c).filter(|c| !out_range.contains(*c)).collect();
                for c in extra {
                    // Contents go; the cell's format stays.
                    if let Some(prev) = shm.remove_cell(c)
                        && prev.style != Default::default()
                    {
                        shm.set_cell(c, Cell { style: prev.style, ..Cell::default() });
                    }
                    cleared.push(c);
                }
            }
            for (c, cell) in cells {
                shm.set_cell(c, cell);
            }
            for c in old.into_iter().chain(cleared) {
                cx.touch(dsi, c);
            }
            for c in out_range.iter() {
                cx.touch(dsi, c);
            }
            if let Some(stale) = stale {
                cx.written.push((dsi, stale));
            }
            record_extract(&mut cx.wb, dsi, out_range);
            Ok(())
        })?;
        return Ok(json!({"matched": matched, "range": out_range.a1()}));
    }
    let hidden = keep.iter().filter(|(_, k)| !*k).count();
    edit(s, |cx| {
        let shm = cx.sheet_mut(si)?;
        for (row, k) in &keep {
            if *k {
                if let Some(e) = shm.rows.get_mut(row) {
                    e.hidden = false;
                    if *e == gridcraft_model::LineInfo::default() {
                        shm.rows.remove(row);
                    }
                }
            } else {
                shm.rows.entry(*row).or_default().hidden = true;
            }
        }
        cx.structural = true;
        Ok(())
    })?;
    Ok(json!({"matched": matched, "hiddenRows": hidden}))
}
