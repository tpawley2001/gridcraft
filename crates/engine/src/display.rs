//! How cells look as text: number formats applied, for the grid, clipboard, CSV and agents.

use std::collections::HashMap;
use std::sync::Mutex;

use gridcraft_core::{CellRef, RangeRef, Value};
use gridcraft_model::{Sheet, Workbook};
use gridcraft_numfmt::{Formatted, NumberFormat, format_value, format_value_full};

/// Parsed number formats are cached by code.
pub(crate) fn parsed(code: &str) -> NumberFormat {
    static CACHE: std::sync::LazyLock<Mutex<HashMap<String, NumberFormat>>> = std::sync::LazyLock::new(|| Mutex::new(HashMap::new()));
    // A code of more bytes than 4 × the character limit can't be within it: it shows as General
    // without being hashed or scanned again for every cell that shares it.
    if code.len() > 4 * gridcraft_numfmt::MAX_FORMAT_CODE_CHARS {
        return NumberFormat::parse("General");
    }
    let lock = || CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(f) = lock().get(code) {
        return f.clone();
    }
    // Parse outside the lock, so a slow code never blocks the other threads' lookups.
    let f = NumberFormat::parse(code);
    let mut m = lock();
    if m.len() > 4096 {
        m.clear();
    }
    m.insert(code.to_string(), f.clone());
    f
}

/// The parsed format of `code`; one longer than the character limit is a General format that keeps
/// the code it was made from. The engine itself formats through `parsed`, which doesn't copy it.
pub fn number_format(code: &str) -> NumberFormat {
    if code.len() > 4 * gridcraft_numfmt::MAX_FORMAT_CODE_CHARS {
        return NumberFormat::parse(code);
    }
    parsed(code)
}

/// Most characters a cell displays: Excel shows the first 1,024 characters of a cell's text
/// ("Excel specifications and limits"); the rest is visible only in the formula bar, and printing
/// shows what the cell displays. Layout that measures, wraps or overflows cell text looks at no
/// more than this, so its cost per cell is bounded however long the stored value is.
pub const MAX_DISPLAY_CHARS: usize = 1024;

/// The first [`MAX_DISPLAY_CHARS`] characters of `text`: the part of a cell's text it displays.
pub fn displayed_prefix(text: &str) -> &str {
    // Byte length bounds the char count, so short text skips the scan.
    if text.len() <= MAX_DISPLAY_CHARS {
        return text;
    }
    match text.char_indices().nth(MAX_DISPLAY_CHARS) {
        Some((end, _)) => text.get(..end).unwrap_or(text),
        None => text,
    }
}

/// Cuts `text` in place to what a cell displays (see [`displayed_prefix`]).
pub fn truncate_displayed(text: &mut String) {
    let end = displayed_prefix(text).len();
    text.truncate(end);
}

/// The graphemes vertical (stacked, `textRotation` 255) text draws, one per line, top to
/// bottom: line breaks are dropped so the lines join into one column, and at most `max` are
/// kept (no row fits more).
pub fn stacked_graphemes(text: &str, max: usize) -> Vec<&str> {
    use unicode_segmentation::UnicodeSegmentation;
    text.graphemes(true).filter(|g| !g.chars().all(|c| c == '\n' || c == '\r')).take(max).collect()
}

/// A text value cut to what a cell displays; other values are returned as they are. Formatting
/// the cut text gives the displayed prefix of the formatted full text (a text section only adds
/// literals around it), without copying a huge string first.
pub fn displayed_value(v: Value) -> Value {
    match v {
        Value::Text(t) if t.len() > MAX_DISPLAY_CHARS => Value::from(displayed_prefix(&t)),
        v => v,
    }
}

/// Formats a value with a format code.
pub fn format(v: &Value, code: &str, wb: &Workbook) -> Formatted {
    format_value(v, &parsed(code), wb.date_system)
}

/// Whether typing `t` back into a General cell would not give the text `t` again (it would parse
/// as a number, boolean, error, date or formula, or lose a leading apostrophe). Such text is shown
/// for editing with a leading `'`, as Excel does for text carrying a quote prefix, so that
/// committing the editor unchanged keeps the cell as text.
fn text_needs_quote_prefix(t: &str, sys: gridcraft_core::date::DateSystem) -> bool {
    if t.is_empty() {
        return false;
    }
    let first = t.chars().next();
    if matches!(first, Some('=' | '\'')) {
        return true;
    }
    // A `+` or `-` entry that reads as a formula becomes one (`+5+4`, `-abc`); one that doesn't
    // stays text (`--`, `+49 170 1234567`), as `input_to_cell` decides it.
    if matches!(first, Some('+' | '-'))
        && gridcraft_core::parse::starts_formula(t)
        && crate::cmd::edit::parse_typed_formula(t)
            .is_ok_and(|e| crate::cmd::edit::check_arg_counts(&e).is_ok() && crate::cmd::edit::check_formula_grammar(&e).is_ok())
    {
        return true;
    }
    !matches!(gridcraft_core::parse::parse_input(t, sys).value, Value::Text(ref x) if x.as_ref() == t)
}

/// The short date the formula bar writes dates with (built-in number format 14 in en-US). The
/// engine does not follow the regional short date yet, so this is the en-US one.
const SHORT_DATE: &str = "m/d/yyyy";
/// The time the formula bar writes with a date or alone (with seconds).
const EDIT_TIME: &str = "h:mm:ss AM/PM";
/// The date and time the formula bar writes for a serial with a time of day.
const SHORT_DATE_TIME: &str = "m/d/yyyy h:mm:ss AM/PM";

/// What the cell editor and the formula bar start from. Same as `Cell::input_text`, except that
/// references into linked workbooks name the linked file (`Workbook::shown_formula`) and a
/// constant number in a date or time format is shown the same way whatever that format is, as
/// Excel: the short date ([`SHORT_DATE`]), with the time and its seconds when there is a time of
/// day (`9/1/2026 1:30:00 PM`), the time alone below 1 (`9:36:00 AM`). When that text would not
/// read back as the same number (a negative number, a fraction of a second), the serial.
pub fn edit_text(wb: &Workbook, sheet: &Sheet, c: CellRef) -> String {
    let raw = sheet.input_text(c);
    let Some(cell) = sheet.cell(c) else { return raw };
    // References into linked workbooks name the linked file, as Excel shows them.
    if let Some(f) = &cell.formula
        && cell.py.is_none()
        && !raw.is_empty()
    {
        return format!("={}", wb.shown_formula(&f.text));
    }
    // A text cell marked with the quote prefix (typed with a leading `'`, or `xf quotePrefix` in a
    // file) shows the apostrophe, as Excel does; unmarked text that would not read back as itself
    // gets one too, so committing the editor unchanged keeps it text.
    let style = wb.styles.get(cell.style);
    if let Value::Text(t) = &cell.value
        && cell.formula.is_none()
        && (style.quote_prefix || (style.num_fmt.as_str() != "@" && text_needs_quote_prefix(t, wb.date_system)))
    {
        return format!("'{raw}");
    }
    let Value::Number(n) = &cell.value else { return raw };
    let code = wb.styles.get(cell.style).num_fmt.as_str();
    if cell.formula.is_some() || !parsed(code).is_date() {
        return raw;
    }
    let edit_code = if *n < 1.0 {
        EDIT_TIME
    } else if n.fract() == 0.0 {
        SHORT_DATE
    } else {
        SHORT_DATE_TIME
    };
    let shown = format(&cell.value, edit_code, wb).text;
    let reads_back = matches!(gridcraft_core::parse::parse_input(&shown, wb.date_system).value, Value::Number(m) if (m - n).abs() < 1e-9);
    if reads_back { shown } else { raw }
}

/// Whether `c` has a formula or Python code that must not be shown: its cell is formatted
/// Hidden on a protected sheet. A spilled cell follows its anchor.
pub fn formula_hidden(wb: &Workbook, sheet: &Sheet, c: CellRef) -> bool {
    if !sheet.is_protected() {
        return false;
    }
    let at = match sheet.cell(c) {
        Some(x) if x.formula.is_some() || x.py.is_some() => c,
        _ => match sheet.spill_ranges.iter().find(|(_, r)| r.contains(c)) {
            Some((anchor, _)) => *anchor,
            None => return false,
        },
    };
    wb.styles.get(sheet.style_id(at)).protection.hidden
}

/// The text a cell shows (General up to the 11-character cell width; the grid narrows General
/// further to fit the column).
pub fn cell_text(wb: &Workbook, sheet: &Sheet, c: CellRef) -> String {
    if sheet.show_formulas
        && let Some(f) = sheet.cell(c).and_then(|x| x.formula.as_ref())
        && !formula_hidden(wb, sheet, c)
    {
        return format!("={}", wb.shown_formula(&f.text));
    }
    shown_text(wb, sheet, c)
}

/// A cell's value with its number format applied, independent of column width: no `#####`
/// and no General narrowing (Save As CSV/Text writes this). Formulas give their result. A number
/// shown as General (also through a coloured or sectioned General, or a Text format) is written
/// as [`format_value_full`] writes it, never with an exponent: `&`'s 15 significant digits below
/// 1E+15 (`124412140710`, not `1.24412E+11`), the shortest round-trip digits from 1E+15 (every
/// integer below 1e16 exactly). Excel writes the cell display.
pub fn value_text(wb: &Workbook, sheet: &Sheet, c: CellRef) -> String {
    value_text_of(wb, sheet, c, &sheet.value(c))
}

/// [`value_text`] of a value given apart from the cell (a formula's result not yet stored),
/// through the cell's number format.
pub(crate) fn value_text_of(wb: &Workbook, sheet: &Sheet, c: CellRef, v: &Value) -> String {
    let style = wb.styles.get(sheet.style_id(c));
    with_fill_space(format_value_full(v, &parsed(style.num_fmt.as_str()), wb.date_system))
}

/// A cell's value through its number format, General at the 11-character cell width.
fn shown_text(wb: &Workbook, sheet: &Sheet, c: CellRef) -> String {
    let style = wb.styles.get(sheet.style_id(c));
    value_text_as(wb, &sheet.value(c), style.num_fmt.as_str())
}

/// A value through a format code given apart from a cell, as a cell shows it (General at the
/// 11-character cell width). Print takes the code from the cell's effective look, which a
/// conditional format can override.
pub fn value_text_as(wb: &Workbook, v: &Value, code: &str) -> String {
    with_fill_space(format(v, code, wb))
}

/// A value through a format code given apart from a cell, not narrowed to the cell width: a number
/// shown as General keeps every digit (`124412140710`, not `1.24412E+11`), as [`format_value_full`]
/// writes it. For comparing values, where the display text's rounding would merge two of them.
pub(crate) fn value_text_full_as(wb: &Workbook, v: &Value, code: &str) -> String {
    with_fill_space(format_value_full(v, &parsed(code), wb.date_system))
}

/// The formatted text with a single space where a `*x` repeat fill would expand.
fn with_fill_space(f: Formatted) -> String {
    match f.fill {
        Some((_, pos)) => {
            let mut t = f.text;
            if pos <= t.len() && t.is_char_boundary(pos) {
                t.insert(pos, ' ');
            }
            t
        }
        None => f.text,
    }
}

/// The largest clipboard text a copy builds (256 MiB); a bigger selection is refused.
pub const CLIPBOARD_TEXT_MAX_BYTES: usize = 256 * 1024 * 1024;

fn too_big_to_copy() -> crate::EngineError {
    crate::EngineError::Other("The selection is too big to copy. Select fewer cells (the copy would pass 256 MiB).".into())
}

/// Tab-separated text of a range, as the system clipboard gets it: the whole range, rows hidden
/// skipped. Only text with a tab or line break is quoted (its quotes doubled). A text that would
/// pass [`CLIPBOARD_TEXT_MAX_BYTES`] is an error, found while building it.
pub fn range_text(wb: &Workbook, sheet: usize, r: RangeRef) -> crate::Result<String> {
    range_text_capped(wb, sheet, r, CLIPBOARD_TEXT_MAX_BYTES)
}

fn range_text_capped(wb: &Workbook, sheet: usize, r: RangeRef, max: usize) -> crate::Result<String> {
    let Some(sh) = wb.sheet(sheet) else { return Ok(String::new()) };
    // Each row shown takes at least its tabs and line break; an empty cell adds nothing more.
    let row_min = usize::try_from(r.width()).unwrap_or(usize::MAX);
    let shown_rows = (r.start.row..=r.end.row).filter(|&row| !sh.is_row_hidden(row)).count();
    let floor = shown_rows.checked_mul(row_min).filter(|&n| n <= max).ok_or_else(too_big_to_copy)?;
    let mut out = String::with_capacity(floor);
    let mut cols: Vec<u32> = Vec::new();
    for row in r.start.row..=r.end.row {
        if sh.is_row_hidden(row) {
            continue;
        }
        // Only stored and spilled cells can show text; every other cell copies as empty.
        cols.clear();
        cols.extend(sh.cells.row(row, r.start.col, r.end.col).map(|(c, _)| c));
        let spilled = sh.spill.range(CellRef::new(row, r.start.col)..=CellRef::new(row, r.end.col)).map(|(c, _)| c.col);
        let stored = cols.len();
        cols.extend(spilled);
        if cols.len() > stored {
            cols.sort_unstable();
            cols.dedup();
        }
        let mut at = r.start.col;
        for &col in &cols {
            push_tabs(&mut out, col - at);
            at = col;
            let t = cell_text(wb, sh, CellRef::new(row, col));
            // Like Excel, only text with a tab or line break is quoted (its quotes doubled);
            // `say "hi"` is copied as it is (#2225).
            if t.contains(['\t', '\n', '\r']) {
                out.push('"');
                for ch in t.chars() {
                    if ch == '"' {
                        out.push('"');
                    }
                    out.push(ch);
                }
                out.push('"');
            } else {
                out.push_str(&t);
            }
            if out.len().saturating_add((r.end.col - col) as usize).saturating_add(1) > max {
                return Err(too_big_to_copy());
            }
        }
        push_tabs(&mut out, r.end.col - at);
        out.push('\n');
        if out.len() > max {
            return Err(too_big_to_copy());
        }
    }
    Ok(out)
}

fn push_tabs(out: &mut String, n: u32) {
    const TABS: &str = "\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t\t";
    let mut left = n as usize;
    while left > 0 {
        let k = left.min(TABS.len());
        out.push_str(TABS.get(..k).unwrap_or_default());
        left -= k;
    }
}

/// Status-bar statistics for a selection: average, count (non-empty), numerical count, min,
/// max, sum.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct Stats {
    pub count: u64,
    pub numeric: u64,
    pub sum: f64,
    pub min: f64,
    pub max: f64,
    pub average: Option<f64>,
}

pub fn stats(sheet: &Sheet, ranges: &[RangeRef]) -> Stats {
    let mut s = Stats { min: f64::INFINITY, max: f64::NEG_INFINITY, ..Default::default() };
    let mut seen = std::collections::HashSet::new();
    for r in ranges {
        let r = match sheet.used_range().and_then(|u| r.intersection(&u)) {
            Some(x) => x,
            None => continue,
        };
        let mut visit = |c: CellRef, v: &Value| {
            if !seen.insert(c) || sheet.is_row_hidden(c.row) {
                return;
            }
            if v.is_empty() {
                return;
            }
            s.count += 1;
            if let Value::Number(n) = v {
                s.numeric += 1;
                s.sum += n;
                s.min = s.min.min(*n);
                s.max = s.max.max(*n);
            }
        };
        for (c, cell) in sheet.cells.iter_range(r) {
            visit(c, &cell.value);
        }
        for (c, v) in sheet.spill.range(r.start..=r.end) {
            if r.contains(*c) {
                visit(*c, v);
            }
        }
    }
    if s.numeric > 0 {
        s.average = Some(s.sum / s.numeric as f64);
    } else {
        s.min = 0.0;
        s.max = 0.0;
    }
    s
}

/// Brings the text of every shape linked to a cell (`Shape::text_link`) up to the linked cell's
/// displayed text, number format applied, as Excel shows it in the shape. A link that names no
/// cell (a missing sheet, `#REF!`) leaves the text the shape last showed. Runs after every edit's
/// recalculation and when a document opens.
pub(crate) fn refresh_text_links(wb: &mut Workbook) {
    for si in 0..wb.sheets.len() {
        let Some(sheet) = wb.sheet(si) else { continue };
        if sheet.shapes.iter().all(|sh| sh.text_link.is_none()) {
            continue;
        }
        let updates: Vec<(usize, String)> = sheet
            .shapes
            .iter()
            .enumerate()
            .filter_map(|(i, sh)| {
                let (ts, c) = wb.text_link_cell(si, sh.text_link.as_deref()?)?;
                let text = value_text(wb, wb.sheet(ts)?, c);
                (text != sh.text).then_some((i, text))
            })
            .collect();
        if updates.is_empty() {
            continue;
        }
        let Some(sheet) = wb.sheet_mut(si) else { continue };
        for (i, text) in updates {
            if let Some(sh) = sheet.shapes.get_mut(i) {
                sh.text = text;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A whole empty sheet (17 G cells) would pass 256 MiB of tabs: the copy is refused at once
    /// with a message, not built first.
    #[test]
    fn a_copy_past_256_mib_is_refused() {
        let wb = Workbook::new();
        let all = RangeRef::new(CellRef::new(0, 0), CellRef::new(1_048_575, 16_383));
        let err = range_text(&wb, 0, all).expect_err("too big").to_string();
        assert!(err.contains("too big to copy") && err.contains("256 MiB"), "{err}");
    }

    /// Copy and Cut of a selection past 256 MiB fail with the message and change nothing.
    #[test]
    fn copy_and_cut_past_256_mib_change_nothing() {
        use serde_json::json;
        let mut s = crate::Session::new();
        s.new_workbook();
        s.execute("cell.set", json!({"cell": "A1", "input": "kept"})).expect("set");
        s.execute("cell.set", json!({"cell": "XFD1048576", "input": "end"})).expect("set");
        for cmd in ["edit.copy", "edit.cut"] {
            let err = s.execute(cmd, json!({"range": "A1:XFD1048576"})).expect_err("too big").to_string();
            assert!(err.contains("too big to copy"), "{cmd}: {err}");
            assert!(s.clipboard.is_none(), "{cmd} left no clipboard");
        }
        let wb = s.doc().expect("doc").wb.clone();
        let Some(sh) = wb.sheet(0) else { panic!("sheet") };
        assert_eq!(sh.value(CellRef::new(0, 0)), Value::text("kept"));
    }

    /// Cell text that takes the copy past the limit stops it there.
    #[test]
    fn cell_text_past_the_limit_stops_the_copy() {
        let mut wb = Workbook::new();
        let Some(sh) = wb.sheet_mut(0) else { panic!("sheet") };
        sh.set_value(CellRef::new(0, 0), Value::text("x".repeat(60)));
        sh.set_value(CellRef::new(1, 0), Value::text("y".repeat(60)));
        let r = RangeRef::new(CellRef::new(0, 0), CellRef::new(1, 2));
        let full = range_text_capped(&wb, 0, r, usize::MAX).expect("fits");
        assert!(range_text_capped(&wb, 0, r, full.len()).is_ok());
        assert!(range_text_capped(&wb, 0, r, full.len() - 1).is_err());
        assert!(range_text_capped(&wb, 0, r, 70).is_err());
    }

    /// A format code far past Excel's 255 characters shows its values as General, for every cell
    /// that shares it, without being hashed into the cache each time.
    #[test]
    fn an_overlong_code_formats_as_general() {
        let wb = Workbook::new();
        let code = format!("0.00{}", "\"x\"".repeat(400_000));
        for _ in 0..1_000 {
            assert_eq!(format(&Value::Number(1.5), &code, &wb).text, "1.5");
        }
        assert_eq!(format(&Value::Number(1.5), "0.00", &wb).text, "1.50");
    }

    /// The public `number_format` keeps the code of an overlong format; it is General, but not the
    /// same format as a real `General`.
    #[test]
    fn number_format_keeps_an_overlong_code() {
        let code = format!("0.00{}", "\"x\"".repeat(2_000));
        let f = number_format(&code);
        assert!(f.is_general());
        assert_eq!(f.code(), code);
        assert_ne!(f, number_format("General"));
    }
}
