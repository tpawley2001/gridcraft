//! Formatting part of a cell's text: the Home › Font commands with `chars: [start, len]`
//! (character offsets into one text cell) change only those characters' rich-text runs
//! (`Sheet::cell_runs`, ECMA-376 Part 1 §18.4.4 `r` / §18.4.7 `rPr`), never the cell style.

use gridcraft_core::CellRef;
use gridcraft_model::{Font, Run, RunColor, RunFont, RunsError, Underline, VertAlign};
use serde_json::{Value as Json, json};

use super::super::{EngineError, Result, Session, bad, bool_param, edit, f64_param, str_param, target_ranges, target_sheet};

/// The one text cell a `chars` form formats, and the bytes of its text the characters cover.
struct Target {
    sheet: usize,
    at: CellRef,
    text: String,
    bytes: std::ops::Range<usize>,
    runs: Option<Vec<Run>>,
    base: Font,
}

/// Whether the command was called with `chars` (so it formats characters, not cells).
pub(super) fn has_chars(p: &Json) -> bool {
    p.get("chars").is_some_and(|v| !v.is_null())
}

/// The bytes characters `[start, start + len)` of `text` cover; `None` when they reach past it
/// or cover nothing.
fn char_bytes(text: &str, start: u64, len: u64) -> Option<std::ops::Range<usize>> {
    if len == 0 {
        return None;
    }
    let end = start.checked_add(len)?;
    let byte_at = |n: u64| -> Option<usize> {
        let n = usize::try_from(n).ok()?;
        if n == text.chars().count() { Some(text.len()) } else { text.char_indices().nth(n).map(|(i, _)| i) }
    };
    Some(byte_at(start)?..byte_at(end)?)
}

fn target(s: &Session, p: &Json, cmd: &str) -> Result<Target> {
    let pair = p.get("chars").and_then(Json::as_array).filter(|a| a.len() == 2);
    let (start, len) = match pair.map(|a| (a.first().and_then(Json::as_u64), a.get(1).and_then(Json::as_u64))) {
        Some((Some(start), Some(len))) => (start, len),
        _ => return Err(bad(cmd, "`chars` must be [start, len] in characters")),
    };
    let sheet = target_sheet(s, p)?;
    let ranges = target_ranges(s, p)?;
    let at = match ranges.as_slice() {
        [r] if r.is_single() => r.start,
        _ => return Err(bad(cmd, "`chars` formats characters of one cell: give a one-cell `range`")),
    };
    let d = s.doc()?;
    let sh = d.wb.sheet(sheet).ok_or_else(|| bad(cmd, "no such sheet"))?;
    if sh.protection.as_ref().is_some_and(|pr| !pr.format_cells) {
        return Err(EngineError::Other("The cell or chart you're trying to change is on a protected sheet.".into()));
    }
    let text = match sh.cells.get(at) {
        Some(c) if c.formula.is_none() => c.value.as_text().map(str::to_string),
        _ => None,
    };
    let Some(text) = text else { return Err(bad(cmd, "only the characters of a text cell can be formatted (not a formula or number)")) };
    let Some(bytes) = char_bytes(&text, start, len) else {
        return Err(bad(cmd, format!("`chars` [{start}, {len}] is not within the cell's {} characters", text.chars().count())));
    };
    let base = d.wb.styles.get(sh.style_id(at)).font.clone();
    Ok(Target { sheet, at, text, bytes, runs: sh.cell_runs.get(&at).cloned(), base })
}

/// Gives every character of the target the font `f` returns for its current run font, as one
/// undoable edit.
fn apply(s: &mut Session, t: Target, cmd: &str, f: impl Fn(&RunFont) -> RunFont) -> Result<()> {
    let out = gridcraft_model::format_bytes(t.runs.as_deref(), &t.text, t.bytes.clone(), &t.base, f).map_err(|e| match e {
        RunsError::Cap => bad(cmd, format!("the cell's text would need more than {} runs", gridcraft_model::MAX_RUNS_PER_CELL)),
        RunsError::Range => bad(cmd, "`chars` is not within the cell's text"),
    })?;
    edit(s, |cx| {
        let sh = cx.sheet_mut(t.sheet)?;
        match out {
            Some(runs) => {
                sh.cell_runs.insert(t.at, runs);
            }
            None => {
                sh.cell_runs.remove(&t.at);
            }
        }
        // A size or font change can change the row's fitted height.
        cx.fit_rows.push((t.sheet, t.at.row));
        Ok(())
    })
}

/// How a Font command changes the font of characters: given a character's current run font,
/// its new one.
pub type CharChange = Box<dyn Fn(&RunFont) -> RunFont>;

/// Answers Excel's all-covered rule: whether every character being formatted has the property
/// the given test reads off its drawn font.
pub type Covered<'a> = &'a dyn Fn(&dyn Fn(&Font) -> bool) -> bool;

/// The run-font change Font command `id` with params `p` makes to characters, and the command's
/// result (`{"on": …}` for a toggle). `base` is the cell's font; `covered` answers Excel's
/// all-covered rule for a property over the characters being formatted (a toggle turns the
/// property off only when every one of them has it). Shared by the `chars` form and the cell
/// editor, which formats the characters selected while typing.
pub fn char_change(id: &str, p: &Json, base: &Font, covered: Covered<'_>) -> Result<(CharChange, Json)> {
    let toggle = |has: &dyn Fn(&Font) -> bool, delta: fn(bool) -> RunFont| -> (CharChange, Json) {
        let on = bool_param(p, "on").unwrap_or_else(|| !covered(has));
        let d = delta(on);
        (Box::new(move |f: &RunFont| f.overlay(&d)), json!({"on": on}))
    };
    let set = |d: RunFont| -> (CharChange, Json) { (Box::new(move |f: &RunFont| f.overlay(&d)), Json::Null) };
    Ok(match id {
        "home.bold" => toggle(&|f| f.bold, |on| RunFont { bold: Some(on), ..RunFont::default() }),
        "home.italic" => toggle(&|f| f.italic, |on| RunFont { italic: Some(on), ..RunFont::default() }),
        "home.strikethrough" => toggle(&|f| f.strike, |on| RunFont { strike: Some(on), ..RunFont::default() }),
        "home.superscript" => toggle(&|f| f.vert == VertAlign::Superscript, |on| RunFont {
            vert_align: Some(if on { VertAlign::Superscript } else { VertAlign::Baseline }),
            ..RunFont::default()
        }),
        "home.subscript" => toggle(&|f| f.vert == VertAlign::Subscript, |on| RunFont {
            vert_align: Some(if on { VertAlign::Subscript } else { VertAlign::Baseline }),
            ..RunFont::default()
        }),
        "home.underline" | "home.doubleUnderline" => {
            let style = match (id, str_param(p, "style").unwrap_or("single")) {
                ("home.doubleUnderline", _) | (_, "double") => Underline::Double,
                (_, "singleAccounting") => Underline::SingleAccounting,
                (_, "doubleAccounting") => Underline::DoubleAccounting,
                (_, "none") => Underline::None,
                _ => Underline::Single,
            };
            let on = bool_param(p, "on").unwrap_or_else(|| !covered(&|f: &Font| f.underline == style));
            let d = RunFont { underline: Some(if on { style } else { Underline::None }), ..RunFont::default() };
            (Box::new(move |f: &RunFont| f.overlay(&d)), json!({"on": on}))
        }
        "home.fontName" => {
            let name = str_param(p, "name").filter(|n| !n.trim().is_empty()).ok_or_else(|| bad(id, "missing `name`"))?;
            set(RunFont { name: Some(name.to_string()), ..RunFont::default() })
        }
        "home.fontSize" => {
            let size = f64_param(p, "size").ok_or_else(|| bad(id, "missing `size`"))?;
            if !(1.0..=409.0).contains(&size) {
                return Err(EngineError::Other("The number must be between 1 and 409.".into()));
            }
            set(RunFont { size: Some((size * 2.0).round() / 2.0), ..RunFont::default() })
        }
        "home.fontColor" => {
            let c = super::color_param(p.get("color")).ok_or_else(|| bad(id, "missing or invalid `color`"))?;
            set(RunFont { color: Some(RunColor::from_color(c)), ..RunFont::default() })
        }
        "home.increaseFontSize" | "home.decreaseFontSize" => {
            // Each run steps from its own drawn size.
            let up = id == "home.increaseFontSize";
            let base = base.clone();
            let change: CharChange =
                Box::new(move |f: &RunFont| RunFont { size: Some(f64::from(super::next_size(f.over(&base, &[]).size, up))), ..f.clone() });
            (change, Json::Null)
        }
        "home.formatCells" => set(format_cells_font(p)?),
        _ => return Err(bad(id, "this command doesn't format characters")),
    })
}

/// The font of Format Cells' `style` as a run font: only `style.font` applies to characters
/// (Excel's Font tab).
fn format_cells_font(p: &Json) -> Result<RunFont> {
    let cmd = "home.formatCells";
    let only_font = || bad(cmd, "with `chars` only `style.font` applies: fill, borders, alignment and number formats are for whole cells");
    let obj = p.get("style").and_then(Json::as_object).ok_or_else(only_font)?;
    if obj.keys().any(|k| k != "font") {
        return Err(only_font());
    }
    let font = obj.get("font").and_then(Json::as_object).ok_or_else(only_font)?;
    let mut d = RunFont::default();
    for (k, v) in font {
        let wrong = || bad(cmd, format!("invalid `style.font.{k}`"));
        match k.as_str() {
            "name" => d.name = Some(v.as_str().filter(|n| !n.trim().is_empty()).ok_or_else(wrong)?.to_string()),
            "size" => {
                let size = v.as_f64().filter(|x| (1.0..=409.0).contains(x)).ok_or_else(wrong)?;
                d.size = Some((size * 2.0).round() / 2.0);
            }
            "bold" => d.bold = Some(v.as_bool().ok_or_else(wrong)?),
            "italic" => d.italic = Some(v.as_bool().ok_or_else(wrong)?),
            "strike" => d.strike = Some(v.as_bool().ok_or_else(wrong)?),
            "underline" => d.underline = Some(serde_json::from_value(v.clone()).map_err(|_| wrong())?),
            "vert" => d.vert_align = Some(serde_json::from_value(v.clone()).map_err(|_| wrong())?),
            "color" => {
                let c = super::color_param(Some(v)).or_else(|| serde_json::from_value(v.clone()).ok()).ok_or_else(wrong)?;
                d.color = Some(RunColor::from_color(c));
            }
            _ => return Err(bad(cmd, format!("`style.font.{k}` can't apply to characters"))),
        }
    }
    Ok(d)
}

/// Runs Font command `id` in its `chars` form: formats those characters of the one target cell.
pub(super) fn run(s: &mut Session, p: &Json, id: &str) -> Result<Json> {
    let t = target(s, p, id)?;
    let (change, out) = {
        let covered = |has: &dyn Fn(&Font) -> bool| gridcraft_model::all_covered(t.runs.as_deref(), &t.text, t.bytes.clone(), &t.base, has);
        char_change(id, p, &t.base, &covered)?
    };
    apply(s, t, id, change)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::char_bytes;

    #[test]
    fn character_offsets_map_to_byte_ranges() {
        assert_eq!(char_bytes("héllo", 1, 1), Some(1..3));
        assert_eq!(char_bytes("héllo", 2, 3), Some(3..6));
        assert_eq!(char_bytes("héllo", 3, 3), None, "past the end");
        assert_eq!(char_bytes("héllo", 1, 0), None, "nothing");
        assert_eq!(char_bytes("ab", u64::MAX, 2), None, "overflow");
    }
}
