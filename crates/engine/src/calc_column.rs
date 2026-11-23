//! Calculated columns of tables: one formula entered in an empty table column fills every data
//! row of it, and editing the formula of a consistent calculated column updates every row
//! (Microsoft Support, "Use calculated columns in an Excel table"). The column's formula is kept
//! in [`TableColumn::formula`](gridcraft_model::TableColumn), written relative to the column's
//! first data row, which is what `<calculatedColumnFormula>` holds in a file (ECMA-376 Part 1,
//! §18.5.1.1).

use std::sync::Arc;

use gridcraft_core::{CellRef, RangeRef, Value};
use gridcraft_formula::Expr;
use gridcraft_formula::adjust::{Axis, Edit, shift_relative};
use gridcraft_model::{Cell, Formula, Table, Workbook};

use crate::EngineError;
use crate::cmd::Ctx;

/// The most formula text a fill may generate, summed over its rows. A formula whose text is the
/// same in every row (structured references, absolute references) shares one parsed formula and
/// costs nothing here; one with relative references gets its own text per row.
const MAX_FILL_TEXT: usize = 32 << 20;

/// The first and last data rows of `t` (no header, no totals row), when it has any.
pub(crate) fn data_rows(t: &Table) -> Option<(u32, u32)> {
    let first = t.range.start.row.checked_add(u32::from(t.header_row))?;
    let last = t.range.end.row.checked_sub(u32::from(t.totals_row))?;
    (first <= last).then_some((first, last))
}

/// Where a formula entered at `at` fills: the table (index on the sheet), the column within it
/// and the data rows.
pub(crate) struct Fill {
    table: usize,
    column: usize,
    first: u32,
    last: u32,
}

/// Whether a formula entered at `at` on `sheet` fills its table column: `at` is a data cell of a
/// table whose column is empty apart from `at`, or is a consistent calculated column (every data
/// cell, `at` included, holds the column's formula).
pub(crate) fn plan(wb: &Workbook, sheet: usize, at: CellRef) -> Option<Fill> {
    let sh = wb.sheet(sheet)?;
    let (table, t) = sh.tables.iter().enumerate().find(|(_, t)| t.range.contains(at))?;
    let (first, last) = data_rows(t)?;
    if at.row < first || at.row > last {
        return None;
    }
    let column = usize::try_from(at.col.checked_sub(t.range.start.col)?).ok()?;
    let col = t.columns.get(column)?;
    let holds = |r: u32| sh.cell(CellRef::new(r, at.col)).is_some_and(Cell::has_content);
    // An array formula over the column is not something a fill may overwrite.
    let in_array = |r: u32| sh.cell(CellRef::new(r, at.col)).and_then(|c| c.formula.as_ref()).is_some_and(|f| f.array.is_some());
    if (first..=last).any(in_array) {
        return None;
    }
    let fill = Fill { table, column, first, last };
    if (first..=last).all(|r| r == at.row || !holds(r)) {
        return Some(fill);
    }
    let master = gridcraft_formula::parse(col.formula.as_deref()?).ok()?;
    consistent(wb, sheet, at.col, first, last, &master).then_some(fill)
}

/// Whether every data row of the column holds `master` (written for row `first`), as it reads in
/// that row.
fn consistent(wb: &Workbook, sheet: usize, col: u32, first: u32, last: u32, master: &Expr) -> bool {
    let Some(sh) = wb.sheet(sheet) else { return false };
    let invariant = shift_relative(master.clone(), 1, 0) == *master;
    (first..=last).all(|r| {
        let Some(f) = sh.cell(CellRef::new(r, col)).and_then(|c| c.formula.as_ref()) else { return false };
        f.with_expr(|e| if invariant { e == master } else { *e == shift_relative(master.clone(), i64::from(r - first), 0) }).unwrap_or(false)
    })
}

/// The formula `f` (as entered in row `from`) for each of `rows`, with relative references moved
/// to the row. Rows share `f` when its text reads the same in every row. Errors when the
/// generated text would pass [`MAX_FILL_TEXT`].
fn formulas_for(f: &Arc<Formula>, from: u32, rows: impl Iterator<Item = u32>) -> crate::Result<Vec<(u32, Arc<Formula>)>> {
    let Some(expr) = f.expr() else { return Ok(rows.map(|r| (r, f.clone())).collect()) };
    let invariant = shift_relative(expr.clone(), 1, 0) == expr;
    let mut out = Vec::new();
    let mut budget = MAX_FILL_TEXT;
    for r in rows {
        if invariant || r == from {
            out.push((r, f.clone()));
            continue;
        }
        let shifted = Arc::new(f.rewritten(shift_relative(expr.clone(), i64::from(r) - i64::from(from), 0)));
        budget = budget
            .checked_sub(shifted.text.len())
            .ok_or_else(|| EngineError::Other("The formula is too long to fill every row of the table column.".into()))?;
        out.push((r, shifted));
    }
    Ok(out)
}

/// Fills the formula just entered at `at` into every other data row of the column `fill` names,
/// keeping each cell's format, and records it as the column's calculated-column formula.
pub(crate) fn apply(cx: &mut Ctx, sheet: usize, at: CellRef, fill: &Fill) -> crate::Result<()> {
    let Some(f) = cx.wb.sheet(sheet).and_then(|sh| sh.cell(at)).and_then(|c| c.formula.clone()) else { return Ok(()) };
    let rows = formulas_for(&f, at.row, (fill.first..=fill.last).filter(|&r| r != at.row))?;
    let master = match f.expr() {
        Some(e) if fill.first != at.row => gridcraft_formula::print(&shift_relative(e, i64::from(fill.first) - i64::from(at.row), 0)),
        _ => f.text.clone(),
    };
    let sh = cx.sheet_mut(sheet)?;
    for (r, formula) in &rows {
        let dest = CellRef::new(*r, at.col);
        let style = sh.style_id(dest);
        sh.set_cell(dest, Cell { value: Value::Empty, formula: Some(formula.clone()), style, py: None });
    }
    if let Some(c) = sh.tables.get_mut(fill.table).and_then(|t| t.columns.get_mut(fill.column)) {
        c.formula = Some(master);
    }
    for (r, _) in rows {
        cx.touch(sheet, CellRef::new(r, at.col));
    }
    Ok(())
}

/// Gives rows `at..at + count`, just inserted on `sheet`, the formula of each calculated column of
/// a table they are data rows of. Skipped (the rows stay empty) when the formulas would pass the
/// fill budget.
pub(crate) fn fill_inserted_rows(cx: &mut Ctx, sheet: usize, at: u32, count: u32) {
    let Some(sh) = cx.wb.sheet(sheet) else { return };
    let mut writes: Vec<(CellRef, Arc<Formula>)> = Vec::new();
    for t in &sh.tables {
        let Some((first, last)) = data_rows(t) else { continue };
        let lo = at.max(first);
        let hi = at.saturating_add(count).saturating_sub(1).min(last);
        if lo > hi {
            continue;
        }
        for (i, c) in t.columns.iter().enumerate() {
            let Some(text) = c.formula.as_deref() else { continue };
            let Ok(col) = u32::try_from(i).map(|i| t.range.start.col.saturating_add(i)) else { continue };
            let master = Arc::new(Formula::new(text));
            let Ok(rows) = formulas_for(&master, first, (lo..=hi).filter(|&r| !sh.cell(CellRef::new(r, col)).is_some_and(Cell::has_content))) else {
                return;
            };
            writes.extend(rows.into_iter().map(|(r, f)| (CellRef::new(r, col), f)));
        }
    }
    let Some(sh) = cx.wb.sheet_mut(sheet) else { return };
    for (c, f) in &writes {
        let style = sh.style_id(*c);
        sh.set_cell(*c, Cell { value: Value::Empty, formula: Some(f.clone()), style, py: None });
    }
    for (c, _) in writes {
        cx.touch(sheet, c);
    }
}

/// Rewrites every calculated-column formula of the workbook with `f`, which gets the sheet index,
/// the table and the parsed formula and returns the new one (or `None` to keep it).
pub(crate) fn rewrite_masters(wb: &mut Workbook, mut f: impl FnMut(usize, &Table, Expr) -> Option<Expr>) {
    for si in 0..wb.sheets.len() {
        let Some(sh) = wb.sheets.get(si) else { continue };
        let mut updates: Vec<(usize, usize, String)> = Vec::new();
        for (ti, t) in sh.tables.iter().enumerate() {
            for (ci, c) in t.columns.iter().enumerate() {
                let Some(text) = c.formula.as_deref() else { continue };
                let Ok(e) = gridcraft_formula::parse(text) else { continue };
                if let Some(ne) = f(si, t, e) {
                    let ne = gridcraft_formula::print(&ne);
                    if ne != text {
                        updates.push((ti, ci, ne));
                    }
                }
            }
        }
        if updates.is_empty() {
            continue;
        }
        let Some(sh) = wb.sheet_mut(si) else { continue };
        for (ti, ci, text) in updates {
            if let Some(c) = sh.tables.get_mut(ti).and_then(|t| t.columns.get_mut(ci)) {
                c.formula = Some(text);
            }
        }
    }
}

/// The row a row of the edited sheet held before `e`, within `span` (the columns of a table);
/// `None` for a row the edit inserted, or when the edit moves the columns' rows unevenly.
fn row_before(row: u32, e: &Edit, span: (u32, u32)) -> Option<u32> {
    let covers = |r: &RangeRef| r.start.col <= span.0 && r.end.col >= span.1;
    let (insert, at, count) = match *e {
        Edit::Insert { axis: Axis::Rows, at, count } => (true, at, count),
        Edit::Delete { axis: Axis::Rows, at, count } => (false, at, count),
        Edit::Insert { axis: Axis::Cols, .. } | Edit::Delete { axis: Axis::Cols, .. } => return Some(row),
        Edit::InsertCells { axis: Axis::Rows, range } if covers(&range) => (true, range.start.row, range.end.row - range.start.row + 1),
        Edit::DeleteCells { axis: Axis::Rows, range } if covers(&range) => (false, range.start.row, range.end.row - range.start.row + 1),
        Edit::InsertCells { axis: Axis::Cols, .. } | Edit::DeleteCells { axis: Axis::Cols, .. } => return Some(row),
        _ => return None,
    };
    if row < at {
        Some(row)
    } else if insert {
        row.checked_sub(count).filter(|&r| r >= at)
    } else {
        row.checked_add(count)
    }
}

/// Moves the calculated-column formulas for structural `edits` on the sheet named `target`, as
/// the cells' formulas move, keeping each written for its column's (possibly moved) first data
/// row. Runs after the tables themselves were moved.
pub(crate) fn adjust_masters(wb: &mut Workbook, target: &str, edits: &[Edit]) {
    let names: Vec<String> = wb.sheets.iter().map(|s| s.name.clone()).collect();
    rewrite_masters(wb, |si, t, e| {
        let host = names.get(si).map(String::as_str).unwrap_or_default();
        let adjust = |e: Expr| edits.iter().fold(e, |e, ed| gridcraft_formula::adjust::adjust(e, host, target, ed));
        let Some((first, last)) = data_rows(t).filter(|_| host.eq_ignore_ascii_case(target)) else { return Some(adjust(e)) };
        // A row of the table that was a data row before the edit too, and where it was then.
        let span = (t.range.start.col, t.range.end.col);
        let before = |r: u32| edits.iter().rev().try_fold(r, |r, ed| row_before(r, ed, span));
        let old_first = before(t.range.start.row).and_then(|r| r.checked_add(u32::from(t.header_row)));
        let survivor = old_first.and_then(|of| (first..=last).find_map(|r| before(r).filter(|&o| o >= of).map(|o| (r, o, of))));
        let Some((now, then, old_first)) = survivor else { return Some(adjust(e)) };
        let at_then = shift_relative(e, i64::from(then) - i64::from(old_first), 0);
        Some(shift_relative(adjust(at_then), i64::from(first) - i64::from(now), 0))
    });
}

#[cfg(test)]
mod tests {
    use gridcraft_core::{CellRef, Value};
    use serde_json::json;

    use crate::Session;

    fn table() -> Session {
        let mut s = Session::new();
        s.new_workbook();
        s.execute("range.setValues", json!({"range": "A1", "values": [["Qty", "Price", "Total"], [2, 10, null], [3, 20, null], [4, 30, null]]}))
            .unwrap();
        s.execute("insert.table", json!({"range": "A1:C4", "header": true, "name": "Sales"})).unwrap();
        s
    }

    fn value(s: &Session, a1: &str) -> Value {
        s.doc().unwrap().wb.active().unwrap().value(CellRef::parse(a1).unwrap())
    }

    #[test]
    fn rows_inserted_inside_a_calculated_column_take_its_formula() {
        for at_first in [false, true] {
            let mut s = table();
            s.execute("cell.set", json!({"cell": "C3", "input": "=A3*B3"})).unwrap();
            let rows = if at_first { "2:2" } else { "3:3" };
            s.execute("home.insertRows", json!({"rows": rows})).unwrap();
            let new = if at_first { "2" } else { "3" };
            s.execute("cell.set", json!({"cell": format!("A{new}"), "input": 5})).unwrap();
            s.execute("cell.set", json!({"cell": format!("B{new}"), "input": 7})).unwrap();
            assert_eq!(value(&s, &format!("C{new}")), Value::Number(35.0), "inserted at {rows}");
            assert_eq!(s.doc().unwrap().wb.active().unwrap().tables[0].columns[2].formula.as_deref(), Some("A2*B2"), "inserted at {rows}");
            assert_eq!(value(&s, "C5"), Value::Number(120.0), "inserted at {rows}");
        }
    }

    #[test]
    fn deleting_the_first_data_row_keeps_the_master_on_the_new_first_row() {
        let mut s = table();
        s.execute("cell.set", json!({"cell": "C3", "input": "=A3*B3"})).unwrap();
        s.execute("home.deleteRows", json!({"rows": "2:2"})).unwrap();
        assert_eq!(s.doc().unwrap().wb.active().unwrap().tables[0].columns[2].formula.as_deref(), Some("A2*B2"));
        s.execute("cell.set", json!({"cell": "C2", "input": "=A2*B2*2"})).unwrap();
        assert_eq!(value(&s, "C3"), Value::Number(240.0));
    }

    #[test]
    fn a_fill_past_the_text_budget_says_why() {
        let mut s = Session::new();
        s.new_workbook();
        s.execute("insert.table", json!({"range": "A1:B200000", "header": true, "name": "Large"})).unwrap();
        let input = format!("=A2&\"{}\"", "x".repeat(200));
        let err = s.execute("cell.set", json!({"cell": "B2", "input": input})).unwrap_err();
        assert!(err.to_string().contains("too long"), "{err}");
        assert_eq!(value(&s, "B2"), Value::Empty);
    }
}
