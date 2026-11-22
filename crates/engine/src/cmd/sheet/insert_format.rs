//! Formats for inserted rows, columns and cells: like Excel's default Insert Options ("Format
//! Same As Above" / "Format Same As Left"), the new cells take the formats of the cells before
//! them, and the cells after them when there are none before (row 1, column A).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use gridcraft_core::{CellRef, MAX_COLS, MAX_ROWS, RangeRef};
use gridcraft_formula::adjust::Axis;
use gridcraft_model::{Sheet, StyleId, StyleTable, Workbook};
use serde_json::{Value as Json, json};

use super::super::{EngineError, Result, Session, edit};

/// Most cell formats one insert stores. Past it (a thousand rows under a row formatted cell by
/// cell across the sheet) the inserted cells are left as the insert made them rather than storing
/// millions of cells; whole rows and columns still take the line's own format.
pub(super) const MAX_FORMAT_CELLS: u64 = 1_000_000;
/// Most style comparisons one insert makes while working out which cells need a format.
pub(super) const MAX_FORMAT_COMPARISONS: u64 = 4_000_000;

/// The command result for an insert: `null`, or the skipped-formatting report.
pub(super) fn insert_result(formatting_skipped: bool) -> Json {
    if formatting_skipped {
        json!({"formattingSkipped": true, "formattingCellLimit": MAX_FORMAT_CELLS, "formattingComparisonLimit": MAX_FORMAT_COMPARISONS})
    } else {
        Json::Null
    }
}

fn limit(axis: Axis) -> u32 {
    if axis == Axis::Rows { MAX_ROWS } else { MAX_COLS }
}

fn lines_of(sh: &Sheet, axis: Axis) -> &BTreeMap<u32, gridcraft_model::LineInfo> {
    if axis == Axis::Rows { &sh.rows } else { &sh.cols }
}

/// Whole lines inserted at `at..at + count` take the row or column format of the line before
/// (the line after, for an insert at the first line). Sizes are kept from the line before, as
/// they were; visibility and outline levels are not.
pub(super) fn inherit_line_format(sh: &mut Sheet, axis: Axis, at: u32, count: u32) {
    let map = if axis == Axis::Rows { &mut sh.rows } else { &mut sh.cols };
    let end = at.saturating_add(count).min(limit(axis));
    match at.checked_sub(1) {
        Some(prev) => {
            if let Some(info) = map.get(&prev).copied() {
                for i in at..end {
                    map.insert(i, gridcraft_model::LineInfo { hidden: false, outline: 0, collapsed: false, ..info });
                }
            }
        }
        None => {
            if let Some(style) = map.get(&end).and_then(|info| info.style) {
                for i in at..end {
                    map.entry(i).or_default().style = Some(style);
                }
            }
        }
    }
}

/// Gives the cells inserted at lines `at..at + count`, over `k0..=k1` across, the formats of the
/// cells in the line before (or, at the first line, the line after). Only formats: values,
/// formulas, comments and links stay behind. With `whole_lines` the new lines already took the
/// line format, so only cells whose format differs from it are stored. Returns `true` when the
/// formats were skipped for exceeding [`MAX_FORMAT_CELLS`] or [`MAX_FORMAT_COMPARISONS`].
pub(super) fn format_inserted(wb: &mut Workbook, sheet: usize, axis: Axis, at: u32, count: u32, (k0, k1): (u32, u32), whole_lines: bool) -> bool {
    let Workbook { sheets, styles, .. } = wb;
    let Some(sh) = sheets.get_mut(sheet).map(Arc::make_mut) else { return false };
    let lim = limit(axis);
    let end = at.saturating_add(count).min(lim);
    if k0 > k1 || at >= end {
        return false;
    }
    // The source line, the line across the inserted block from it, and which side the source is.
    let (src, far, after) = match at.checked_sub(1) {
        Some(prev) => (prev, (end < lim).then_some(end), false),
        None if end < lim => (end, None, true),
        None => return false,
    };
    let lines = u64::from(end - at);
    let cell = |line: u32, k: u32| if axis == Axis::Rows { CellRef::new(line, k) } else { CellRef::new(k, line) };
    let line_style = lines_of(sh, axis).get(&src).and_then(|l| l.style);
    let other = if axis == Axis::Rows { &sh.cols } else { &sh.rows };
    // Where a source cell's format can differ from what the new cell gets from its row and
    // column: where a cell is stored, where a row or column format reaches, or where the edge rule
    // drops a border from an inherited format.
    let line_has_borders = line_style.is_some_and(|id| styles.get(id).borders != Default::default());
    let destination_line_format =
        !whole_lines && lines_of(sh, axis).range(at..end).any(|(_, info)| info.style.is_some_and(|id| id != StyleId::DEFAULT));
    let across: Vec<u32> = if destination_line_format || line_style.is_some() && (!whole_lines || line_has_borders) {
        (k0..=k1).collect()
    } else {
        let mut v: Vec<u32> = if axis == Axis::Rows {
            sh.cells.row(src, k0, k1).map(|(k, _)| k).collect()
        } else {
            sh.cells.iter_range(RangeRef::new(cell(src, k0), cell(src, k1))).map(|(c, _)| c.row).collect()
        };
        v.extend(
            other
                .range(k0..=k1)
                .filter(|(_, l)| l.style.is_some_and(|id| !whole_lines || styles.get(id).borders != Default::default()))
                .map(|(k, _)| *k),
        );
        v.sort_unstable();
        v.dedup();
        v
    };
    // Each distinct (source, far side) pair derives its style once.
    let mut derived = HashMap::new();
    let styled: Vec<(u32, StyleId)> = across
        .into_iter()
        .map(|k| {
            // An absent cell has the default format too: it can reset an inherited one.
            let source = sh.style_id(cell(src, k));
            let far = far.map(|f| sh.style_id(cell(f, k))).unwrap_or_default();
            (k, *derived.entry((source, far)).or_insert_with(|| inserted_style(styles, source, far, axis, after)))
        })
        .collect();
    // The new cells are empty. Group the new lines by their own line format, then count only the
    // cells whose wanted format differs from what they inherit.
    let mut groups = BTreeMap::new();
    let mut unstyled_lines = lines;
    for (_, info) in lines_of(sh, axis).range(at..end) {
        if let Some(style) = info.style {
            *groups.entry(Some(style)).or_insert(0_u64) += 1;
            unstyled_lines = unstyled_lines.saturating_sub(1);
        }
    }
    if unstyled_lines > 0 {
        groups.insert(None, unstyled_lines);
    }
    if (styled.len() as u64).saturating_mul(groups.len() as u64 + 1) > MAX_FORMAT_COMPARISONS {
        return true;
    }
    let mut work = BTreeMap::new();
    let mut copies = 0_u64;
    for (group_style, n) in groups {
        let needed: Vec<(u32, StyleId)> = styled
            .iter()
            .copied()
            .filter(|(k, wanted)| {
                let cross = other.get(k).and_then(|info| info.style);
                // A row format wins over a column format.
                let inherited = if axis == Axis::Rows { group_style.or(cross) } else { cross.or(group_style) };
                inherited.unwrap_or_default() != *wanted
            })
            .collect();
        copies = copies.saturating_add((needed.len() as u64).saturating_mul(n));
        if copies > MAX_FORMAT_CELLS {
            return true;
        }
        work.insert(group_style, needed);
    }
    if copies == 0 {
        return false;
    }
    for line in at..end {
        let group_style = lines_of(sh, axis).get(&line).and_then(|info| info.style);
        if let Some(needed) = work.get(&group_style) {
            for &(k, st) in needed {
                sh.set_style(cell(line, k), st);
            }
        }
    }
    false
}

/// The format an inserted cell takes from `source`. Borders follow Excel's edge rule for a boxed
/// list: the edge the new cell shares with the source keeps the source's border; the opposite
/// edge and the side edges keep theirs only where the cell across the insert (`far`) has the same
/// edge too, so inserting inside a box keeps all four and inserting next to one keeps only the
/// shared edge. `after`: the source is after the inserted cells (an insert at row 1 or column A).
fn inserted_style(styles: &mut StyleTable, source: StyleId, far: StyleId, axis: Axis, after: bool) -> StyleId {
    let far = styles.get(far).borders;
    styles.derive(source, |style| {
        let b = &mut style.borders;
        let rows = axis == Axis::Rows;
        let (near, opposite, side_a, side_b) =
            if rows { (&mut b.top, &mut b.bottom, &mut b.left, &mut b.right) } else { (&mut b.left, &mut b.right, &mut b.top, &mut b.bottom) };
        // The far cell's edge facing the inserted cells, for a source before / after them.
        let (far_facing, far_a, far_b) = if rows {
            (if after { far.bottom } else { far.top }, far.left, far.right)
        } else {
            (if after { far.right } else { far.left }, far.top, far.bottom)
        };
        if after {
            // Mirror image: the shared edge is the source's leading edge.
            *opposite = *near;
            if far_facing.is_none() {
                *near = Default::default();
            }
        } else {
            *near = *opposite;
            if far_facing.is_none() {
                *opposite = Default::default();
            }
        }
        if far_a.is_none() {
            *side_a = Default::default();
        }
        if far_b.is_none() {
            *side_b = Default::default();
        }
    })
}

/// Insert Copied Cells: the inserted cells take the copied cells' effective formats, the ones
/// they inherit from their row or column included. The styles come from the clipboard's snapshot
/// of the style catalog, re-interned here (undo can give a numeric id to another format). Whole
/// copied lines carry their line format; source sizes and visibility stay behind. Errors past
/// [`MAX_FORMAT_CELLS`] differing cells or [`MAX_FORMAT_COMPARISONS`] comparisons, so the caller
/// rolls the whole insertion back.
pub(super) fn copy_inserted_formats(s: &mut Session, clip: &crate::Clipboard, sheet: usize, inserted: RangeRef) -> Result<()> {
    let src = if clip.selected.is_full_rows() || clip.selected.is_full_cols() { clip.selected } else { clip.range };
    let source = clip.wb.sheet(clip.sheet).ok_or_else(|| EngineError::Other("The copied sheet no longer exists.".into()))?;
    edit(s, |cx| {
        // Re-intern every style the source area can show before borrowing the destination.
        let mut map = HashMap::new();
        for id in source
            .cells
            .iter_range(src)
            .map(|(_, c)| c.style)
            .chain(source.rows.values().chain(source.cols.values()).filter_map(|i| i.style))
            .chain(std::iter::once(StyleId::DEFAULT))
        {
            map.entry(id).or_insert_with(|| cx.wb.styles.intern(clip.wb.styles.get(id).clone()));
        }
        let mapped = |id: StyleId| map.get(&id).copied().unwrap_or_default();
        let dest = cx.sheet_mut(sheet)?;
        if src.is_full_rows() || src.is_full_cols() {
            let (from, to, start, end, dest_start) = if src.is_full_rows() {
                (&source.rows, &mut dest.rows, src.start.row, src.end.row, inserted.start.row)
            } else {
                (&source.cols, &mut dest.cols, src.start.col, src.end.col, inserted.start.col)
            };
            for i in start..=end {
                let style = from.get(&i).and_then(|info| info.style).map(mapped);
                let key = dest_start.saturating_add(i - start);
                if style.is_some() || to.contains_key(&key) {
                    to.entry(key).or_default().style = style;
                }
            }
        }
        let height = src.height().min(inserted.height());
        let width = src.width().min(inserted.width());
        let mut candidates = BTreeSet::new();
        let mut visits = 0_u64;
        let mut add = |r: u32, c: u32| -> Result<()> {
            if r >= height || c >= width {
                return Ok(());
            }
            visits += 1;
            if visits > MAX_FORMAT_COMPARISONS {
                return Err(EngineError::Other("Too many cell formats to compare at once (limit: 4,000,000).".into()));
            }
            let from = CellRef::new(src.start.row + r, src.start.col + c);
            let to = CellRef::new(inserted.start.row + r, inserted.start.col + c);
            if mapped(source.style_id(from)) == dest.style_id(to) {
                return Ok(());
            }
            candidates.insert((r, c));
            if candidates.len() as u64 > MAX_FORMAT_CELLS {
                return Err(EngineError::Other("Too many differing cell formats to insert at once (limit: 1,000,000).".into()));
            }
            Ok(())
        };
        for (c, _) in source.cells.iter_range(src) {
            add(c.row - src.start.row, c.col - src.start.col)?;
        }
        for (c, _) in dest.cells.iter_range(inserted) {
            add(c.row - inserted.start.row, c.col - inserted.start.col)?;
        }
        // Lines whose line formats differ: every cell across them is compared. Equal line formats
        // need no visits.
        for (a, b, source_start, dest_start, count, across, rows) in [
            (&source.rows, &dest.rows, src.start.row, inserted.start.row, height, width, true),
            (&source.cols, &dest.cols, src.start.col, inserted.start.col, width, height, false),
        ] {
            let lines: BTreeSet<u32> = a
                .range(source_start..source_start.saturating_add(count))
                .map(|(i, _)| i - source_start)
                .chain(b.range(dest_start..dest_start.saturating_add(count)).map(|(i, _)| i - dest_start))
                .collect();
            for i in lines {
                let from = a.get(&(source_start + i)).and_then(|x| x.style).unwrap_or_default();
                let to = b.get(&(dest_start + i)).and_then(|x| x.style).unwrap_or_default();
                if mapped(from) == to {
                    continue;
                }
                for j in 0..across {
                    if rows { add(i, j)? } else { add(j, i)? }
                }
            }
        }
        for (r, c) in candidates {
            let from = CellRef::new(src.start.row + r, src.start.col + c);
            let to = CellRef::new(inserted.start.row + r, inserted.start.col + c);
            let style = mapped(source.style_id(from));
            if dest.style_id(to) != style {
                dest.set_style(to, style);
            }
        }
        Ok(())
    })
    .map(|_| ())
}

/// The stored empty default-format cells in `area`: explicit overrides of a row or column format,
/// which the cell store's shifts drop like any blank cell. See [`restore_default_overrides`].
pub(super) fn default_overrides(sh: &Sheet, area: RangeRef) -> Vec<CellRef> {
    sh.cells.iter_range(area).filter(|(_, cell)| cell.is_blank()).map(|(c, _)| c).collect()
}

/// Puts the overrides [`default_overrides`] found back where the shift moved them (`moved`),
/// where they still override a row or column format.
pub(super) fn restore_default_overrides(sh: &mut Sheet, cells: Vec<CellRef>, moved: impl Fn(CellRef) -> Option<CellRef>) {
    for to in cells.into_iter().filter_map(moved) {
        if sh.cells.get(to).is_none() {
            sh.set_style(to, StyleId::DEFAULT);
        }
    }
}
