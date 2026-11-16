//! `pivot.getPivotDataFormula`: the GETPIVOTDATA formula for a PivotTable value cell
//! ("Generate GetPivotData").

use gridcraft_core::{CellRef, quote_sheet};
use gridcraft_model::{PivotTable, Workbook};

use super::{EngineError, Json, Result, Session, bad, json, pv};

/// Whether the source column `field` of a PivotTable holds dates (its first record has a date
/// number format).
fn is_date_field(wb: &Workbook, sheet: usize, pt: &PivotTable, field: &str) -> bool {
    let Ok((si, r)) = pv::resolve_source(wb, &pt.source, sheet) else { return false };
    let Some(sh) = wb.sheet(si) else { return false };
    if r.end.row <= r.start.row {
        return false;
    }
    let Some(col) =
        (r.start.col..=r.end.col).find(|c| crate::display::cell_text(wb, sh, CellRef::new(r.start.row, *c)).trim().eq_ignore_ascii_case(field))
    else {
        return false;
    };
    let fmt = wb.styles.get(sh.style_id(CellRef::new(r.start.row + 1, col))).num_fmt.as_str().to_string();
    crate::display::parsed(&fmt).is_date()
}

fn sheet_arg(wb: &Workbook, p: &Json, key: &str) -> Result<usize> {
    match p.get(key) {
        None | Some(Json::Null) => Ok(wb.active_sheet()),
        Some(Json::String(n)) => wb.sheet_index(n).ok_or_else(|| bad(key, format!("no sheet `{n}`"))),
        Some(v) => Err(bad(key, format!("invalid sheet `{v}`"))),
    }
}

/// `{cell, sheet?, formulaSheet?}` → `{formula: "GETPIVOTDATA(...)" | null}`. Read-only.
pub(super) fn getpivotdata_formula(s: &mut Session, p: &Json) -> Result<Json> {
    let d = s.doc()?;
    let wb = &d.wb;
    let sheet = sheet_arg(wb, p, "sheet")?;
    let formula_sheet = sheet_arg(wb, p, "formulaSheet")?;
    let text = p.get("cell").and_then(Json::as_str).ok_or_else(|| bad("cell", "`cell` is required"))?;
    let (named, body) = gridcraft_core::split_sheet(text);
    if named.is_some_and(|n| wb.sheet_index(&n) != Some(sheet)) {
        return Err(bad("cell", format!("`{text}` names a sheet other than `sheet`")));
    }
    let at = CellRef::parse(body).ok_or_else(|| bad("cell", format!("invalid cell reference `{text}`")))?;
    let sh = wb.sheet(sheet).ok_or(EngineError::NoDocument)?;
    let none = Ok(json!({ "formula": Json::Null }));
    let Some((pt, report)) = sh.pivots.iter().find_map(|pt| pt.last_range.filter(|r| r.contains(at)).map(|r| (pt, r))) else { return none };
    // The value cells are a cache: build them once for a report loaded without them. A report
    // that no longer matches its source has none, so no formula is generated.
    if pt.data_index.cells().is_none()
        && let Ok(cells) = pv::index_cells(wb, sheet, pt)
    {
        pt.data_index.set_cells(cells);
    }
    let Some(cells) = pt.data_index.cells() else { return none };
    let (row, col) = (at.row.saturating_sub(report.start.row), at.col.saturating_sub(report.start.col));
    let Some(cell) = cells.iter().find(|c| c.row == row && c.col == col) else { return none };
    let corner = format!("${}${}", gridcraft_core::col_to_letters(report.start.col), u64::from(report.start.row) + 1);
    let table_ref = if formula_sheet == sheet { corner } else { format!("{}!{corner}", quote_sheet(&sh.name)) };
    let is_date = |f: &str| is_date_field(wb, sheet, pt, f);
    Ok(json!({ "formula": pv::getpivotdata_formula(cell, &table_ref, &is_date, wb.date_system) }))
}
