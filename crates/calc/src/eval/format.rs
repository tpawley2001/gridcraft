use super::{CellError, Value};
use gridcraft_core::{CellRef, MAX_COLS, MAX_ROWS};

pub(super) fn same_kind(a: &Value, b: &Value) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b) || (a.is_empty() || b.is_empty())
}

/// Converts an R1C1 reference text to A1 (for INDIRECT(…, FALSE)). `Ok(None)` means the text is
/// not R1C1; `Err` means it is R1C1 but points past the sheet. A bare `R2` is the whole row 2 and a
/// bare `C4` the whole column 4 (`2:2`, `D:D`).
pub fn r1c1_to_a1(s: &str, at: CellRef) -> Result<Option<String>, CellError> {
    let (sheet, body) = match s.rsplit_once('!') {
        Some((sh, b)) => (format!("{sh}!"), b),
        None => (String::new(), s),
    };
    // A spill reference `R1C4#` (spaces may come before `#`): an absolute cell only.
    if let Some(cell) = body.trim_end().strip_suffix('#') {
        return match r1c1_part(cell.trim_end(), at)? {
            Some(R1c1Part::Cell(x)) if x.matches('$').count() == 2 => Ok(Some(format!("{sheet}{x}#"))),
            Some(_) => Err(CellError::Ref),
            None => Ok(None),
        };
    }
    let out = match body.split_once(':') {
        Some((a, b)) => match (r1c1_part(a, at)?, r1c1_part(b, at)?) {
            (Some(R1c1Part::Cell(a)), Some(R1c1Part::Cell(b)))
            | (Some(R1c1Part::Row(a)), Some(R1c1Part::Row(b)))
            | (Some(R1c1Part::Col(a)), Some(R1c1Part::Col(b))) => format!("{a}:{b}"),
            _ => return Ok(None),
        },
        None => match r1c1_part(body, at)? {
            Some(R1c1Part::Cell(x)) => x,
            Some(R1c1Part::Row(x) | R1c1Part::Col(x)) => format!("{x}:{x}"),
            None => return Ok(None),
        },
    };
    Ok(Some(format!("{sheet}{out}")))
}

/// One side of an R1C1 reference, in A1 terms.
enum R1c1Part {
    /// `R2C4` → `$D$2`.
    Cell(String),
    /// `R2` → `$2`.
    Row(String),
    /// `C4` → `$D`.
    Col(String),
}

/// `None`: not R1C1. `Err`: R1C1, but past the sheet.
fn r1c1_part(part: &str, at: CellRef) -> Result<Option<R1c1Part>, CellError> {
    // A number's `None`: not R1C1. `Some(None)`: R1C1, but past the sheet.
    let num = |p: &str, base: u32, max: u32| -> Option<Option<(u32, bool)>> {
        let (v, absolute) = if p.is_empty() {
            (Some(i64::from(base)), false)
        } else if let Some(inner) = p.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            (i64::from(base).checked_add(inner.parse().ok()?), false)
        } else {
            (p.parse::<u32>().ok()?.checked_sub(1).map(i64::from), true)
        };
        Some(v.filter(|v| (0..i64::from(max)).contains(v)).map(|v| (v as u32, absolute)))
    };
    let dollar = |abs: bool| if abs { "$" } else { "" };
    let u = part.to_ascii_uppercase();
    if let Some(rest) = u.strip_prefix('R') {
        if let Some((rpart, cpart)) = rest.split_once('C') {
            let (Some(r), Some(c)) = (num(rpart, at.row, MAX_ROWS), num(cpart, at.col, MAX_COLS)) else { return Ok(None) };
            let (Some((r, ra)), Some((c, ca))) = (r, c) else { return Err(CellError::Ref) };
            let a1 = format!("{}{}{}{}", dollar(ca), gridcraft_core::col_to_letters(c), dollar(ra), r + 1);
            return Ok(Some(R1c1Part::Cell(a1)));
        }
        let Some(r) = num(rest, at.row, MAX_ROWS) else { return Ok(None) };
        let Some((r, ra)) = r else { return Err(CellError::Ref) };
        return Ok(Some(R1c1Part::Row(format!("{}{}", dollar(ra), r + 1))));
    }
    if let Some(rest) = u.strip_prefix('C') {
        let Some(c) = num(rest, at.col, MAX_COLS) else { return Ok(None) };
        let Some((c, ca)) = c else { return Err(CellError::Ref) };
        return Ok(Some(R1c1Part::Col(format!("{}{}", dollar(ca), gridcraft_core::col_to_letters(c)))));
    }
    Ok(None)
}
