//! Structured references to a table, or to table columns, that an edit removed become `#REF!`,
//! as every reference to deleted cells does: they never reconnect to a later table or column of
//! the same name, and a file never names a table or column the workbook no longer has
//! ([MS-XLSX] 2.2.2: a structured reference's table must be a table of the workbook).

use gridcraft_core::CellError;
use gridcraft_formula::Expr;
use gridcraft_model::{Sheet, Table};

use super::Ctx;

/// What an edit removed: whole tables, and columns of tables that remain.
#[derive(Default)]
pub(crate) struct Removed {
    /// Removed tables' names.
    pub tables: Vec<String>,
    /// `(sheet, table, column)` for each removed column of a table that is kept.
    pub columns: Vec<(usize, String, String)>,
}

impl Removed {
    fn is_empty(&self) -> bool {
        self.tables.is_empty() && self.columns.is_empty()
    }
}

/// The names of the tables on `sh`.
pub(super) fn table_names(sh: Option<&Sheet>) -> Vec<String> {
    sh.map(|sh| sh.tables.iter().map(|t| t.name.clone()).collect()).unwrap_or_default()
}

/// The tables of `before` that `after` no longer has.
pub(super) fn gone_tables(before: Vec<String>, after: Option<&Sheet>) -> Vec<String> {
    let after = table_names(after);
    before.into_iter().filter(|t| !after.iter().any(|a| a.eq_ignore_ascii_case(t))).collect()
}

/// The columns of table `name` on sheet `si` that resizing it from `old` to `new` drops: those
/// whose position falls outside the new range.
pub(crate) fn dropped_columns(si: usize, name: &str, old: &Table, new: gridcraft_core::RangeRef) -> Vec<(usize, String, String)> {
    (old.range.start.col..)
        .zip(&old.columns)
        .filter(|(c, _)| *c < new.start.col || *c > new.end.col)
        .map(|(_, col)| (si, name.to_string(), col.name.clone()))
        .collect()
}

/// The columns of tables on sheet `si` that deleting the columns `at..at + count` removes, from
/// tables that keep at least one column (a table losing every column is removed as a whole).
pub(super) fn deleted_columns(sh: Option<&Sheet>, si: usize, at: u32, count: u32) -> Vec<(usize, String, String)> {
    let end = at.saturating_add(count);
    let Some(sh) = sh else { return Vec::new() };
    let mut out = Vec::new();
    for t in &sh.tables {
        let (c0, c1) = (t.range.start.col, t.range.end.col);
        if at <= c0 && end > c1 {
            continue;
        }
        for (i, col) in t.columns.iter().enumerate() {
            let c = c0.saturating_add(u32::try_from(i).unwrap_or(u32::MAX));
            if c <= c1 && (at..end).contains(&c) {
                out.push((si, t.name.clone(), col.name.clone()));
            }
        }
    }
    out
}

/// Replaces each structured reference to what `removed` lists by `#REF!` in cell formulas on every
/// sheet, defined names, conditional formats, validations, charts and calculated-column formulas.
/// `host` is the sheet the reference is on, and `own` the table of a calculated column (both read
/// an unqualified `[@Col]` as their table's).
pub(crate) fn break_removed_table_refs(cx: &mut Ctx, removed: &Removed) {
    if removed.is_empty() {
        return;
    }
    let defined: Vec<String> = cx.wb.names.iter().map(|n| n.name.to_lowercase()).collect();
    let gone_table = |t: &str| removed.tables.iter().any(|g| g.eq_ignore_ascii_case(t));
    let hit = |host: Option<usize>, own: Option<&str>, st: &gridcraft_formula::StructRef| {
        if !st.table.is_empty() && gone_table(&st.table) {
            return true;
        }
        let ends: Vec<&String> = [&st.col_start, &st.col_end].into_iter().flatten().collect();
        removed.columns.iter().any(|(si, table, col)| {
            // An unqualified `[@Col]` is its own table's: one in a cell or a calculated column of
            // that table. Anywhere else it names no table and is left as written.
            let this = if st.table.is_empty() {
                host == Some(*si) && own.is_some_and(|o| o.eq_ignore_ascii_case(table))
            } else {
                st.table.eq_ignore_ascii_case(table)
            };
            this && ends.iter().any(|e| e.eq_ignore_ascii_case(col))
        })
    };
    let fix = |host: Option<usize>, own: Option<&str>, e: Expr| {
        e.map(&mut |x| match x {
            Expr::Struct(st) if hit(host, own, &st) => Expr::Error(CellError::Ref),
            // A table named alone (`=ROWS(Sales)`), unless a defined name of that name is meant.
            Expr::Name(n) if gone_table(&n) && !defined.contains(&n.to_lowercase()) => Expr::Error(CellError::Ref),
            o => o,
        })
    };
    // Cells whose formulas change are rewritten here, each read in the table it sits in, and lose
    // their value to be calculated again.
    for si in 0..cx.wb.sheets.len() {
        let hits: Vec<_> = cx
            .wb
            .sheet(si)
            .map(|sh| {
                sh.cells
                    .iter()
                    .filter_map(|(c, x)| {
                        let old = x.formula.as_ref()?;
                        let own = sh.table_at(c).map(|t| t.name.as_str());
                        let new = old.with_expr(|e| Some(fix(Some(si), own, e.clone())).filter(|n| n != e))??;
                        Some((c, gridcraft_model::Formula { array: old.array, ..old.rewritten(new) }))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let Some(sh) = cx.wb.sheet_mut(si) else { continue };
        for (c, f) in hits {
            if let Some(cell) = sh.cells.get_mut(c) {
                cell.formula = Some(std::sync::Arc::new(f));
                crate::cmd::edit::forget_value(cell);
                cx.changed.push((si, c));
            }
        }
    }
    let names: Vec<String> = cx
        .wb
        .names
        .iter()
        .filter(|n| gridcraft_formula::parse_name(&n.formula).is_ok_and(|e| fix(n.scope, None, e.clone()) != e))
        .map(|n| n.name.to_lowercase())
        .collect();
    cx.changed_names.extend(names);
    cx.wb.rewrite_references(&|host, e| fix(host.sheet, None, e));
    crate::calc_column::rewrite_masters(&mut cx.wb, |si, own: &Table, e| Some(fix(Some(si), Some(&own.name), e)));
}
