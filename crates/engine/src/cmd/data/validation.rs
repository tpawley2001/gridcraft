use super::{
    Cell, CellRef, CfOperator, EngineError, ErrorStyle, Json, RangeRef, Result, Session, Validation, ValidationKind, Value, Workbook, bad,
    bool_param, cell_param, edit, json, ok, str_param, target_ranges, target_sheet,
};
use gridcraft_core::CellError;

// ---------------------------------------------------------------- validation

fn op_param(s: Option<&str>) -> CfOperator {
    match s.unwrap_or("between") {
        "notBetween" => CfOperator::NotBetween,
        "equal" => CfOperator::Equal,
        "notEqual" => CfOperator::NotEqual,
        "greater" | "greaterThan" => CfOperator::Greater,
        "less" | "lessThan" => CfOperator::Less,
        "greaterOrEqual" | "greaterThanOrEqual" => CfOperator::GreaterOrEqual,
        "lessOrEqual" | "lessThanOrEqual" => CfOperator::LessOrEqual,
        _ => CfOperator::Between,
    }
}

/// Removes a set of cuts from one validation range in a row sweep, updating the result once
/// instead of fragmenting it again for every cut.
fn subtract_ranges(r: RangeRef, cuts: &[RangeRef]) -> Vec<RangeRef> {
    let mut events = std::collections::BTreeMap::<u64, Vec<((u32, u32), bool)>>::new();
    for cut in cuts {
        let Some(i) = r.intersection(cut) else { continue };
        let columns = (i.start.col, i.end.col);
        events.entry(u64::from(i.start.row)).or_default().push((columns, true));
        events.entry(u64::from(i.end.row) + 1).or_default().push((columns, false));
    }
    if events.is_empty() {
        return vec![r];
    }
    events.entry(u64::from(r.end.row) + 1).or_default();

    let mut active = std::collections::BTreeMap::<(u32, u32), usize>::new();
    let mut out: Vec<RangeRef> = Vec::new();
    let mut last_by_columns = std::collections::BTreeMap::<(u32, u32), usize>::new();
    let mut previous_row = u64::from(r.start.row);
    for (row, changes) in events {
        if previous_row < row {
            let start_row = previous_row as u32;
            let end_row = (row - 1).min(u64::from(r.end.row)) as u32;
            let mut covered = Vec::<(u32, u32)>::new();
            for &(start, end) in active.keys() {
                match covered.last_mut() {
                    Some(last) if start <= last.1.saturating_add(1) => last.1 = last.1.max(end),
                    _ => covered.push((start, end)),
                }
            }
            let mut next_col = u64::from(r.start.col);
            let mut remaining = Vec::new();
            for (start, end) in covered {
                if next_col < u64::from(start) {
                    remaining.push((next_col as u32, start - 1));
                }
                next_col = u64::from(end) + 1;
            }
            if next_col <= u64::from(r.end.col) {
                remaining.push((next_col as u32, r.end.col));
            }
            for (start_col, end_col) in remaining {
                let columns = (start_col, end_col);
                if let Some(&index) = last_by_columns.get(&columns)
                    && out[index].end.row.saturating_add(1) == start_row
                {
                    out[index].end.row = end_row;
                } else {
                    let index = out.len();
                    out.push(RangeRef::new(CellRef::new(start_row, start_col), CellRef::new(end_row, end_col)));
                    last_by_columns.insert(columns, index);
                }
            }
        }
        for (columns, add) in changes {
            if add {
                *active.entry(columns).or_default() += 1;
            } else if let Some(count) = active.get_mut(&columns) {
                *count -= 1;
                if *count == 0 {
                    active.remove(&columns);
                }
            }
        }
        previous_row = row;
    }
    out
}

/// A conditional format or validation: ranges, and formulas written for their top-left cell.
pub(in super::super) trait Rule: Clone {
    fn parts(&mut self) -> (&mut Vec<RangeRef>, Vec<&mut String>);
}

impl Rule for Validation {
    fn parts(&mut self) -> (&mut Vec<RangeRef>, Vec<&mut String>) {
        let Validation { ranges, f1, f2, .. } = self;
        (ranges, std::iter::once(f1).chain(f2.as_mut()).collect())
    }
}

impl Rule for gridcraft_model::CondFormat {
    fn parts(&mut self) -> (&mut Vec<RangeRef>, Vec<&mut String>) {
        (&mut self.ranges, self.rule.relative_formulas_mut())
    }
}

/// Removes the cells of `cuts` from every validation, keeping the rest of each rule's ranges.
/// When the rule's top-left cell goes, its relative formulas are rewritten for the new top-left
/// cell, so the cells left keep checking the same cells. A rule with several areas is split into
/// one rule per area left, each rewritten for its own top-left cell, as relative references are
/// read from each cell's distance to the rule's top-left cell.
pub(in super::super) fn remove_validation_cells(validations: &mut Vec<Validation>, cuts: &[RangeRef]) {
    let mut out = Vec::with_capacity(validations.len());
    for mut dv in validations.drain(..) {
        let before = RangeRef::top_left(&dv.ranges);
        dv.ranges = dv.ranges.iter().flat_map(|r| subtract_ranges(*r, cuts)).collect();
        let (Some(from), Some(to)) = (before, RangeRef::top_left(&dv.ranges)) else {
            out.push(dv);
            continue;
        };
        if from == to || dv.ranges.len() <= 1 {
            dv.f1 = move_rule_formula(&dv.f1, from, to);
            dv.f2 = dv.f2.take().map(|f| move_rule_formula(&f, from, to));
            out.push(dv);
            continue;
        }
        // The part holding the new top-left cell comes first, where the rule was.
        let mut areas = std::mem::take(&mut dv.ranges);
        areas.sort_by_key(|r| (r.start.row, r.start.col));
        for area in areas {
            let mut part = dv.clone();
            part.ranges = vec![area];
            part.f1 = move_rule_formula(&dv.f1, from, area.start);
            part.f2 = dv.f2.as_deref().map(|f| move_rule_formula(f, from, area.start));
            out.push(part);
        }
    }
    out.retain(|d| !d.ranges.is_empty());
    *validations = out;
}

/// [`remove_validation_cells`] for any kind of rule.
pub(in super::super) fn remove_rule_cells<T: Rule>(rules: &mut Vec<T>, cuts: &[RangeRef]) {
    for rule in rules.iter_mut() {
        let (ranges, formulas) = rule.parts();
        let before = RangeRef::top_left(ranges);
        *ranges = ranges.iter().flat_map(|r| subtract_ranges(*r, cuts)).collect();
        if let (Some(from), Some(to)) = (before, RangeRef::top_left(ranges)) {
            for f in formulas {
                *f = move_rule_formula(f, from, to);
            }
        }
    }
    rules.retain_mut(|r| !r.parts().0.is_empty());
}

/// The parts of `rules` inside `block`, moved to the block at `to`, as a cut takes them with
/// its cells. Each part's formulas stay written for where its top-left cell was, as a cut
/// cell's formula is copied: the reference rewrite for the move then shifts them.
pub(in super::super) fn moved_rule_parts<T: Rule>(rules: &[T], block: RangeRef, to: CellRef) -> Vec<T> {
    let dr = i64::from(to.row) - i64::from(block.start.row);
    let dc = i64::from(to.col) - i64::from(block.start.col);
    let mut out = Vec::new();
    for rule in rules {
        let mut part = rule.clone();
        let (ranges, formulas) = part.parts();
        let Some(first) = RangeRef::top_left(ranges) else { continue };
        let inside: Vec<RangeRef> = ranges.iter().filter_map(|r| r.intersection(&block)).collect();
        let Some(from) = RangeRef::top_left(&inside) else { continue };
        let moved: Vec<RangeRef> = inside.iter().filter_map(|r| Some(RangeRef::new(r.start.offset(dr, dc)?, r.end.offset(dr, dc)?))).collect();
        for f in formulas {
            *f = move_rule_formula(f, first, from);
        }
        *ranges = moved;
        out.push(part);
    }
    out
}

pub(super) fn validation(s: &mut Session, p: &Json) -> Result<Json> {
    let ranges = target_ranges(s, p)?;
    let sheet = target_sheet(s, p)?;
    if bool_param(p, "clear").unwrap_or(false) {
        return edit(s, |cx| {
            let sh = cx.sheet_mut(sheet)?;
            remove_validation_cells(&mut sh.validations, &ranges);
            Ok(Json::Null)
        });
    }
    let Some(kind) = str_param(p, "type") else {
        s.ui_requests.push(crate::UiRequest::Dialog("dataValidation".into(), json!({})));
        return ok();
    };
    // Excel greys Data Validation on a protected sheet; clearing a rule (above) stays allowed.
    if s.doc()?.wb.sheet(sheet).is_some_and(|sh| sh.is_protected()) {
        return Err(crate::EngineError::Other("You can't change data validation on a protected sheet. Unprotect it first.".into()));
    }
    // ECMA-376 Part 1 §18.3.1.32 sets no lengths, but Excel's dialog stops a title at 32 characters,
    // an input message at 255 and an error message at 224 (UTF-16 units); a longer one is refused.
    for (key, what, max) in
        [("inputTitle", "title", 32), ("errorTitle", "title", 32), ("inputMessage", "input message", 255), ("errorMessage", "error message", 224)]
    {
        if str_param(p, key).is_some_and(|t| t.encode_utf16().count() > max) {
            return Err(bad("data.validation", format!("The {what} (`{key}`) is longer than {max} characters.")));
        }
    }
    let kind = match kind {
        "whole" => ValidationKind::Whole,
        "decimal" => ValidationKind::Decimal,
        "list" => ValidationKind::List,
        "date" => ValidationKind::Date,
        "time" => ValidationKind::Time,
        "textLength" => ValidationKind::TextLength,
        "custom" => ValidationKind::Custom,
        "any" => ValidationKind::Any,
        // An unknown type used to give an "any value" rule, saved as `type="none"`: no validation.
        other => return Err(bad("data.validation", format!("unknown type `{other}` (any, whole, decimal, list, date, time, textLength, custom)"))),
    };
    for f in [str_param(p, "formula1"), str_param(p, "formula2")].into_iter().flatten() {
        super::edit::refuse_linked_books(f)?;
    }
    if kind == ValidationKind::List && str_param(p, "formula1").is_none_or(|f| f.trim().trim_start_matches('=').is_empty()) {
        return Err(bad("data.validation", "a list validation needs `formula1`"));
    }
    const OPERATORS: [&str; 12] = [
        "between",
        "notBetween",
        "equal",
        "notEqual",
        "greater",
        "greaterThan",
        "less",
        "lessThan",
        "greaterOrEqual",
        "greaterThanOrEqual",
        "lessOrEqual",
        "lessThanOrEqual",
    ];
    if let Some(op) = str_param(p, "operator").filter(|op| !OPERATORS.contains(op)) {
        return Err(bad("data.validation", format!("unknown operator `{op}` ({})", OPERATORS.join(", "))));
    }
    let error_style = match str_param(p, "errorStyle") {
        None | Some("stop") => ErrorStyle::Stop,
        Some("warning") => ErrorStyle::Warning,
        Some("information") => ErrorStyle::Information,
        Some(other) => return Err(bad("data.validation", format!("unknown errorStyle `{other}` (stop, warning, information)"))),
    };
    let sys = s.doc()?.wb.date_system;
    let limit = |f: &str| typed_limit(f, kind, sys);
    let f1 = str_param(p, "formula1").unwrap_or("");
    let f1 = if kind == ValidationKind::List { list_source(f1) } else { limit(f1) };
    let dv = Validation {
        ranges: ranges.clone(),
        kind,
        op: op_param(str_param(p, "operator")),
        f1,
        f2: str_param(p, "formula2").map(limit),
        allow_blank: bool_param(p, "ignoreBlank").unwrap_or(true),
        in_cell_dropdown: bool_param(p, "dropdown").unwrap_or(true),
        input_title: str_param(p, "inputTitle").unwrap_or("").into(),
        input_message: str_param(p, "inputMessage").unwrap_or("").into(),
        show_input: true,
        error_title: str_param(p, "errorTitle").unwrap_or("").into(),
        error_message: str_param(p, "errorMessage").unwrap_or("").into(),
        error_style,
        show_error: true,

        // A new source: Excel's quoted-item form of an earlier one no longer applies.
        list_quoted: None,
    };
    // [MS-XLSX] 2.2.2.3: Excel's dialog refuses these shapes and won't open a file holding them.
    // A literal list is a quoted string by now, so it parses like any formula.
    for f in std::iter::once(&dv.f1).chain(dv.f2.as_ref()) {
        if f.trim().is_empty() {
            continue;
        }
        // Text that doesn't follow the grammar (`SUM(`, `!A1`) would be saved verbatim and break the file.
        let Ok(e) = gridcraft_formula::parse(f) else {
            return Err(bad("data.validation", format!("the formula `={f}` does not parse; Excel would reject the saved file")));
        };
        if let Some(why) = gridcraft_formula::dv_formula_violation(&e) {
            return Err(bad("data.validation", format!("the formula `={f}` can't be used for data validation: {why}")));
        }
    }
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        remove_validation_cells(&mut sh.validations, &ranges);
        sh.validations.push(dv.clone());
        Ok(Json::Null)
    })
}

/// A limit as typed in the dialog, stored as a formula without its `=`. A date or time rule's
/// limit typed without `=` that reads as a number (`2026-01-01`, `12:00`) is stored as its serial
/// number, as Excel stores it (ECMA-376 §18.3.1.33): `2026-1-1` would be arithmetic.
fn typed_limit(f: &str, kind: ValidationKind, sys: gridcraft_core::DateSystem) -> String {
    if matches!(kind, ValidationKind::Date | ValidationKind::Time)
        && !f.trim_start().starts_with('=')
        && let Value::Number(n) = gridcraft_core::parse::parse_input(f, sys).value
        && n.is_finite()
    {
        // Rust's `Display` for f64 is the shortest text that reads back as the same number.
        return n.to_string();
    }
    f.trim_start_matches('=').to_string()
}

/// Whether a list source typed in the Source box is a literal list (`"a,b"`, or `a,b` typed
/// without quotes) rather than a reference or a name to evaluate. Only the command entry guesses;
/// a stored source is a literal list only when quoted (ECMA-376 §18.3.1.32).
fn is_literal_list(f: &str) -> bool {
    f.starts_with('"')
        || (!f.contains('!')
            && gridcraft_formula::parse(f).map(|e| !matches!(e, gridcraft_formula::Expr::Ref(_) | gridcraft_formula::Expr::Name(_))).unwrap_or(true))
}

/// Splits a literal list source into its items. A quoted list is a string literal: `""` inside
/// stands for one `"`.
fn literal_items(f: &str) -> Vec<String> {
    let items = match f.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
        Some(body) => body.replace("\"\"", "\""),
        None => f.trim_matches('"').to_string(),
    };
    items.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

/// Whether a parsed source is only bare words (names, constants and unions of them, `a,b,c`),
/// as an old file may store a word list without its quotes: no reference, call or structured reference.
fn only_bare_words(e: &gridcraft_formula::Expr) -> bool {
    use gridcraft_formula::Expr;
    let mut words = true;
    e.walk(&mut |n| {
        if matches!(n, Expr::Ref(_) | Expr::Struct(_) | Expr::Call(..) | Expr::Invoke(..) | Expr::LinkedRefError(_) | Expr::SheetRefError(_)) {
            words = false;
        }
    });
    words
}

/// A list rule's source as a file stores it. A literal list typed without quotes, as in Excel's
/// Source box (`Open,In progress,Closed`), becomes the quoted string Excel saves
/// (`"Open,In progress,Closed"`, inner quotes doubled); unquoted, the file would read it as a
/// formula. A formula (`=…`), a reference, a name or an already quoted list is kept as before.
fn list_source(f: &str) -> String {
    let t = f.trim();
    if t.is_empty() || t.starts_with('=') || t.starts_with('"') || !is_literal_list(t) {
        return f.trim_start_matches('=').to_string();
    }
    format!("\"{}\"", t.replace('"', "\"\""))
}

/// List entries of a list validation (literal or from a range) for the cell `at`. A relative
/// source is written for the rule's top-left cell and read from `at`, as in Excel (`=$B1:$B3` on
/// A1:A9 lists B5:B7 at A5). Cells of a range, name or table source are listed as the grid shows
/// them, with their number format (`Jan-26`, not `46023`), as Excel's dropdown does.
pub fn list_items(wb: &Workbook, sheet: usize, at: CellRef, dv: &Validation) -> Vec<String> {
    list_entries(wb, sheet, at, dv).into_iter().map(|e| e.label).collect()
}

/// One list choice: the text the dropdown shows and the source value behind it (`Empty` for a
/// literal or word-list item, which is only its text).
struct ListEntry {
    label: String,
    value: Value,
}

impl ListEntry {
    fn literal(label: String) -> Self {
        ListEntry { label, value: Value::Empty }
    }
}

/// Splits Excel's quoted-item list (`x12ac:list`, `1,"2,3",4`): commas outside quotes separate
/// items, a quoted item loses its outer quotes and has `""` for `"`, an unquoted item is trimmed,
/// and empty items are dropped.
fn quoted_items(list: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut in_quotes = false;
    let mut chars = list.chars().peekable();
    let push = |cur: &mut String, quoted: bool, items: &mut Vec<String>| {
        let item = if quoted { std::mem::take(cur) } else { std::mem::take(cur).trim().to_string() };
        if !item.is_empty() {
            items.push(item);
        }
    };
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cur.push(c);
            }
        } else if c == ',' {
            push(&mut cur, quoted, &mut items);
            quoted = false;
        } else if c == '"' && cur.trim().is_empty() && !quoted {
            cur.clear();
            quoted = true;
            in_quotes = true;
        } else if quoted && c.is_whitespace() {
            // Spaces after a quoted item's closing quote.
        } else {
            cur.push(c);
        }
    }
    push(&mut cur, quoted, &mut items);
    items
}

fn list_entries(wb: &Workbook, sheet: usize, at: CellRef, dv: &Validation) -> Vec<ListEntry> {
    if let Some(list) = dv.list_quoted.as_deref().filter(|_| dv.kind == ValidationKind::List) {
        return quoted_items(list).into_iter().map(ListEntry::literal).collect();
    }
    let f = dv.f1.trim();
    let literal = |f: &str| literal_items(f).into_iter().map(ListEntry::literal).collect();
    if f.starts_with('"') {
        return literal(f);
    }
    // Any other source is a formula whose range or array gives the items (`=INDIRECT(B1)`,
    // `=OFFSET($K$1,0,0,3,1)`, `=$L$1#`). One that doesn't parse, or a word list an old file
    // stored without quotes that doesn't evaluate, is still read as a comma list.
    let Ok(parsed) = gridcraft_formula::parse(f.trim_start_matches('=')) else {
        return literal(f);
    };
    let first = RangeRef::top_left(&dv.ranges).unwrap_or(at);
    let formula = formula_at(f, first, at);
    // A reference source: the block it reads, so each value can take its cell's number format.
    let block = match gridcraft_calc::evaluate_areas(wb, sheet, at, &formula).as_deref() {
        Some([a]) => wb.sheet(a.sheet).map(|sh| (sh, a.range)),
        _ => None,
    };
    let label = |i: usize, cols: usize, v: &Value| -> String {
        let Some((sh, range)) = block else { return v.display() };
        let (r, c) = i.checked_div(cols).zip(i.checked_rem(cols)).unwrap_or((0, 0));
        let cell = u32::try_from(r)
            .ok()
            .zip(u32::try_from(c).ok())
            .and_then(|(r, c)| range.start.offset(i64::from(r), i64::from(c)))
            .filter(|c| range.contains(*c));
        match cell {
            Some(c) => crate::display::value_text_as(wb, v, wb.styles.get(sh.style_id(c)).num_fmt.as_str()),
            None => v.display(),
        }
    };
    match gridcraft_calc::evaluate(wb, sheet, at, &formula) {
        Value::Array(a) => {
            // The array is the block's values row by row only when it has the block's shape.
            let shaped = block.is_some_and(|(_, r)| r.height() as usize == a.rows && r.width() as usize == a.cols);
            a.data
                .iter()
                .enumerate()
                .filter(|(_, v)| !v.is_empty())
                .map(|(i, v)| ListEntry { label: if shaped { label(i, a.cols, v) } else { v.display() }, value: v.clone() })
                .collect()
        }
        v if v.is_error() && f.contains(',') && !f.contains('!') && only_bare_words(&parsed) => literal(f),
        v if !v.is_empty() && !v.is_error() => {
            let single = block.is_some_and(|(_, r)| r.is_single());
            vec![ListEntry { label: if single { label(0, 1, &v) } else { v.display() }, value: v }]
        }
        _ => vec![],
    }
}

/// Most entries a searched validation list returns (lists can come from huge ranges).
pub const LIST_MATCH_CAP: usize = 10_000;

/// Source work a searched validation list may do: cells of its range read (or entries of a literal
/// list, or units of formula work for a computed source). A list from a huge range (`$B:$B` on a
/// sheet used to row 1,048,576) stops here instead of reading every cell, whatever is typed.
pub const LIST_SOURCE_BUDGET: usize = 200_000;

/// The entries of a list validation read for search, within a source-work budget.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListSource {
    /// Nonempty entries in list order, up to where the budget ran out.
    pub items: Vec<String>,
    /// The budget ran out before the whole source was read: `items` is only its beginning.
    pub truncated: bool,
}

/// The entries of a list validation for the cell `at`, as [`list_items`] gives them, but reading at
/// most `budget` units of the source (see [`LIST_SOURCE_BUDGET`]). A range source is walked cell by
/// cell, within the sheet's used range, rather than evaluated into an array first.
pub fn list_search_source(wb: &Workbook, sheet: usize, at: CellRef, dv: &Validation, budget: usize) -> ListSource {
    let f = dv.f1.trim();
    if is_literal_list(f) {
        // A literal list is bounded by the rule's text; the budget still caps the entries kept.
        let mut items = list_items(wb, sheet, at, dv);
        let truncated = items.len() > budget;
        items.truncate(budget);
        return ListSource { items, truncated };
    }
    let first = RangeRef::top_left(&dv.ranges).unwrap_or(at);
    let work = u64::try_from(budget).unwrap_or(u64::MAX);
    match gridcraft_calc::evaluate_bounded(wb, sheet, at, &formula_at(f, first, at), work) {
        // One area is read as the evaluator would (several areas or sheets are `#VALUE!`: no list).
        gridcraft_calc::Bounded::Areas(areas) => match areas.as_slice() {
            [a] => walk_area(wb, a.sheet, a.range, budget),
            _ => ListSource::default(),
        },
        gridcraft_calc::Bounded::Value(Value::Array(a)) => {
            let mut out = ListSource::default();
            for (n, v) in a.data.iter().enumerate() {
                if n >= budget {
                    out.truncated = true;
                    break;
                }
                if !v.is_empty() {
                    out.items.push(v.display());
                }
            }
            out
        }
        gridcraft_calc::Bounded::Value(v) if !v.is_empty() && !v.is_error() => ListSource { items: vec![v.display()], truncated: false },
        gridcraft_calc::Bounded::Value(_) => ListSource::default(),
        gridcraft_calc::Bounded::Exhausted => ListSource { items: vec![], truncated: true },
    }
}

/// The nonempty values of `range` on `sheet`, row-major, reading at most `budget` cells. Without
/// spilled values in the range only stored cells are visited; with them, every cell inside the
/// sheet's used range (and the spills) is. Each visited cell counts against the budget.
fn walk_area(wb: &Workbook, sheet: usize, range: RangeRef, budget: usize) -> ListSource {
    let mut out = ListSource::default();
    let Some(sh) = wb.sheet(sheet) else { return out };
    let spilled = sh.spill_ranges.values().filter_map(|r| r.intersection(&range)).collect::<Vec<_>>();
    let mut seen = 0usize;
    let mut take = |v: &Value, out: &mut ListSource| {
        if seen >= budget {
            out.truncated = true;
            return false;
        }
        seen += 1;
        if !v.is_empty() {
            out.items.push(v.display());
        }
        true
    };
    if spilled.is_empty() {
        for (_, cell) in sh.cells.iter_range(range) {
            if !take(&cell.value, &mut out) {
                break;
            }
        }
    } else {
        let extent = spilled.iter().fold(sh.used_range(), |u, r| Some(u.map_or(*r, |u| u.union(r))));
        let Some(range) = extent.and_then(|u| u.intersection(&range)) else { return out };
        for c in range.iter() {
            if !take(&sh.value(c), &mut out) {
                break;
            }
        }
    }
    out
}

/// Text folded for list search: lower case, with the accents of Latin letters removed
/// (`É` → `e`, `ß` → `ss`, `Œ` → `oe`, `Ộ` → `o`) and combining marks dropped. Covers Latin-1,
/// Latin Extended-A and -B and Latin Extended Additional; other scripts keep their marks.
pub fn search_fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars().flat_map(char::to_lowercase) {
        match fold_latin(ch) {
            Some(f) => out.push_str(f),
            None => out.push(ch),
        }
    }
    out
}

/// The unaccented spelling of a lower-case Latin letter (`é` → `e`, `ß` → `ss`, `ộ` → `o`);
/// combining marks fold to nothing. `None` leaves the character as it is.
fn fold_latin(c: char) -> Option<&'static str> {
    Some(match c {
        '\u{300}'..='\u{36f}' => "",
        'à'..='å' | 'ā' | 'ă' | 'ą' => "a",
        'æ' => "ae",
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
        'ð' | 'ď' | 'đ' => "d",
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e",
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
        'ĥ' | 'ħ' => "h",
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => "i",
        'ĵ' => "j",
        'ķ' => "k",
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => "l",
        'ñ' | 'ń' | 'ņ' | 'ň' => "n",
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => "o",
        'œ' => "oe",
        'ŕ' | 'ŗ' | 'ř' => "r",
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => "s",
        'ß' => "ss",
        'ţ' | 'ť' | 'ŧ' | 'ț' => "t",
        'þ' => "th",
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => "u",
        'ŵ' => "w",
        'ý' | 'ÿ' | 'ŷ' => "y",
        'ź' | 'ż' | 'ž' => "z",
        // Latin Extended-B and Latin Extended Additional (Vietnamese, pinyin tones, …): the base
        // letter of each canonical decomposition (Unicode 15).
        'ǎ' | 'ǟ' | 'ǡ' | 'ǻ' | 'ȁ' | 'ȃ' | 'ȧ' | 'ḁ' | 'ạ' | 'ả' | 'ấ' | 'ầ' | 'ẩ' | 'ẫ' | 'ậ' | 'ắ' | 'ằ' | 'ẳ' | 'ẵ' | 'ặ' => {
            "a"
        }
        'ḃ' | 'ḅ' | 'ḇ' => "b",
        'ḉ' => "c",
        'ḋ' | 'ḍ' | 'ḏ' | 'ḑ' | 'ḓ' => "d",
        'ȅ' | 'ȇ' | 'ȩ' | 'ḕ' | 'ḗ' | 'ḙ' | 'ḛ' | 'ḝ' | 'ẹ' | 'ẻ' | 'ẽ' | 'ế' | 'ề' | 'ể' | 'ễ' | 'ệ' => "e",
        'ḟ' => "f",
        'ǧ' | 'ǵ' | 'ḡ' => "g",
        'ȟ' | 'ḣ' | 'ḥ' | 'ḧ' | 'ḩ' | 'ḫ' | 'ẖ' => "h",
        'ǐ' | 'ȉ' | 'ȋ' | 'ḭ' | 'ḯ' | 'ỉ' | 'ị' => "i",
        'ǰ' => "j",
        'ǩ' | 'ḱ' | 'ḳ' | 'ḵ' => "k",
        'ḷ' | 'ḹ' | 'ḻ' | 'ḽ' => "l",
        'ḿ' | 'ṁ' | 'ṃ' => "m",
        'ǹ' | 'ṅ' | 'ṇ' | 'ṉ' | 'ṋ' => "n",
        'ơ' | 'ǒ' | 'ǫ' | 'ǭ' | 'ȍ' | 'ȏ' | 'ȫ' | 'ȭ' | 'ȯ' | 'ȱ' | 'ṍ' | 'ṏ' | 'ṑ' | 'ṓ' | 'ọ' | 'ỏ' | 'ố' | 'ồ' | 'ổ' | 'ỗ' | 'ộ' | 'ớ' | 'ờ'
        | 'ở' | 'ỡ' | 'ợ' => "o",
        'ṕ' | 'ṗ' => "p",
        'ȑ' | 'ȓ' | 'ṙ' | 'ṛ' | 'ṝ' | 'ṟ' => "r",
        'ṡ' | 'ṣ' | 'ṥ' | 'ṧ' | 'ṩ' => "s",
        'ṫ' | 'ṭ' | 'ṯ' | 'ṱ' | 'ẗ' => "t",
        'ư' | 'ǔ' | 'ǖ' | 'ǘ' | 'ǚ' | 'ǜ' | 'ȕ' | 'ȗ' | 'ṳ' | 'ṵ' | 'ṷ' | 'ṹ' | 'ṻ' | 'ụ' | 'ủ' | 'ứ' | 'ừ' | 'ử' | 'ữ' | 'ự' => {
            "u"
        }
        'ṽ' | 'ṿ' => "v",
        'ẁ' | 'ẃ' | 'ẅ' | 'ẇ' | 'ẉ' | 'ẘ' => "w",
        'ẋ' | 'ẍ' => "x",
        'ȳ' | 'ẏ' | 'ẙ' | 'ỳ' | 'ỵ' | 'ỷ' | 'ỹ' => "y",
        'ẑ' | 'ẓ' | 'ẕ' => "z",
        _ => return None,
    })
}

/// The search term as typed, folded for [`search_matches`]. Leading spaces are ignored.
pub fn search_term(typed: &str) -> String {
    search_fold(typed.trim_start())
}

/// Whether a folded list entry matches a folded search term, as Excel's in-cell list search:
/// the term appears as one piece that starts at the beginning of a word ("United St" finds
/// "Los Angeles - United States", "geles" and "United Amer" don't).
pub fn search_matches(folded_item: &str, folded_term: &str) -> bool {
    if folded_term.is_empty() {
        return true;
    }
    let mut prev: Option<char> = None;
    for (i, ch) in folded_item.char_indices() {
        if prev.is_none_or(|p| !p.is_alphanumeric()) && folded_item.get(i..).is_some_and(|rest| rest.starts_with(folded_term)) {
            return true;
        }
        prev = Some(ch);
    }
    false
}

/// Indices of the list entries matching `typed`, in list order, at most `cap` of them.
pub fn filter_list_items(items: &[String], typed: &str, cap: usize) -> Vec<usize> {
    let term = search_term(typed);
    items.iter().enumerate().filter(|(_, it)| search_matches(&search_fold(it), &term)).map(|(i, _)| i).take(cap).collect()
}

/// `data.validationList`: a cell's list validation entries, searched like the in-cell dropdown,
/// at most [`LIST_MATCH_CAP`] of them, from at most [`LIST_SOURCE_BUDGET`] of source work.
/// `truncated` says that more entries may exist (past the match cap, or past the source budget).
pub(super) fn validation_list_cmd(s: &mut Session, p: &Json) -> Result<Json> {
    let d = s.doc()?;
    let at = cell_param(s, p, "cell")?.unwrap_or(d.selection.active);
    let sheet = d.wb.active_sheet();
    let dv =
        d.wb.sheet(sheet)
            .and_then(|sh| sh.validations.iter().find(|v| v.kind == ValidationKind::List && v.ranges.iter().any(|r| r.contains(at))))
            .ok_or_else(|| EngineError::Other(format!("{} has no list validation", at.a1())))?;
    let ListSource { items, truncated: source_truncated } = list_search_source(&d.wb, sheet, at, dv, LIST_SOURCE_BUDGET);
    let picked: Vec<usize> = match str_param(p, "search") {
        Some(term) => filter_list_items(&items, term, LIST_MATCH_CAP.saturating_add(1)),
        None => (0..items.len().min(LIST_MATCH_CAP.saturating_add(1))).collect(),
    };
    let truncated = source_truncated || picked.len() > LIST_MATCH_CAP;
    let out: Vec<&String> = picked.iter().take(LIST_MATCH_CAP).filter_map(|&i| items.get(i)).collect();
    Ok(json!({"items": out, "truncated": truncated}))
}

/// Checks typed input against the validation of a cell. `Ok(None)` = valid.
pub fn check_validation(wb: &Workbook, sheet: usize, at: CellRef, input: &str) -> Option<(Validation, String)> {
    let sh = wb.sheet(sheet)?;
    let dv = sh.validations.iter().find(|d| d.ranges.iter().any(|r| r.contains(at)))?;
    if dv.kind == ValidationKind::Any || !dv.show_error {
        return None;
    }
    if input.is_empty() && dv.allow_blank {
        return None;
    }
    // Formula input is checked by its result, as if entered here (Excel); a cell formatted as Text
    // stores it as typed.
    let text_fmt = wb.styles.get(sh.style_id(at)).num_fmt.as_str() == "@";
    let is_formula = !text_fmt && edit::is_formula_input(input);
    // The formulas are written for the top-left cell of all the areas and see the value being entered,
    // as in Excel (a custom `=A1>10` on A1:A9 checks A5's new value at A5).
    let first = RangeRef::top_left(&dv.ranges).unwrap_or(at);
    let original = wb;
    let entered;
    let (v, wb) = if is_formula {
        let mut w = wb.clone();
        let v = formula_result(&mut w, sheet, at, input);
        entered = w;
        (v, &entered)
    } else {
        let v = if text_fmt && edit::is_formula_input(input) {
            Value::text(input)
        } else {
            gridcraft_core::parse::parse_input(input, wb.date_system).value
        };
        if sh.value(at) == v {
            (v, wb)
        } else {
            let mut w = wb.clone();
            if let Some(sh) = w.sheet_mut(sheet) {
                let style = sh.style_id(at);
                sh.cells.set(at, Cell { value: v.clone(), style, ..Default::default() });
            }
            entered = w;
            (v, &entered)
        }
    };
    // An array result is checked by its first item (the value the cell shows), except by lists.
    let shown = match &v {
        Value::Array(a) => a.data.first().cloned().unwrap_or(Value::Empty),
        x => x.clone(),
    };
    // The minimum and, for between / not between, the maximum of a compared rule, each evaluated
    // once; `None` when Ignore blank is on and one is a blank cell, which makes any value valid
    // (Excel's `Validation.IgnoreBlank`). Other operators don't read formula2.
    let bounds = || -> Option<(Option<f64>, Option<f64>)> {
        let limit = |f: &str| match rule_limit(wb, sheet, at, &formula_at(f, first, at)) {
            Limit::Blank if dv.allow_blank => None,
            Limit::Blank => Some(Some(0.0)),
            Limit::Num(n) => Some(n),
        };
        let lo = limit(&dv.f1)?;
        let hi = match dv.op {
            CfOperator::Between | CfOperator::NotBetween => match dv.f2.as_deref() {
                Some(f) => limit(f)?,
                None => None,
            },
            _ => None,
        };
        Some((lo, hi))
    };
    let ok = match dv.kind {
        // The list is the one the dropdown showed before the entry, as in Excel: a source that takes
        // in the cell itself (`=$A1:$A2` on A2:A3 is A2:A3 at A3) doesn't list the value being typed.
        ValidationKind::List if is_formula => match &v {
            Value::Array(a) => a.data.iter().any(|x| list_accepts(original, sheet, at, dv, x)),
            x => list_accepts(original, sheet, at, dv, x),
        },
        // The dropdown's label (`Feb-26`), the source value as text (`46054`) or an entry that is the
        // same value (`2/1/2026` for a date listed as `Feb-26`).
        ValidationKind::List => list_entries(original, sheet, at, dv).iter().any(|e| {
            e.label.eq_ignore_ascii_case(input)
                || (!e.value.is_empty()
                    && (e.value.display().eq_ignore_ascii_case(input)
                        || (!v.is_empty() && !e.value.is_error() && gridcraft_core::compare(&e.value, &v) == std::cmp::Ordering::Equal)))
        }),
        ValidationKind::Custom => {
            let f = formula_at(&dv.f1, first, at);
            (dv.allow_blank && refers_to_blank_cell(wb, sheet, at, &f)) || gridcraft_calc::evaluate(wb, sheet, at, &f).to_bool().unwrap_or(false)
        }
        _ => match bounds() {
            // A blank limit with Ignore blank: any value is valid.
            None => true,
            Some((lo, hi)) => match dv.kind {
                ValidationKind::TextLength if is_formula && shown.is_error() => false,
                ValidationKind::TextLength => {
                    let n = if is_formula { shown.display().chars().count() } else { input.chars().count() } as f64;
                    compare_op(dv.op, n, lo, hi)
                }
                _ => match shown.as_f64() {
                    Some(n) => !(dv.kind == ValidationKind::Whole && n.fract() != 0.0) && compare_op(dv.op, n, lo, hi),
                    None => false,
                },
            },
        },
    };
    if ok {
        return None;
    }
    let msg = if dv.error_message.is_empty() {
        "This value doesn't match the data validation restrictions defined for this cell.".to_string()
    } else {
        dv.error_message.clone()
    };
    Some((dv.clone(), msg))
}

/// A limit of a compared validation rule.
enum Limit {
    /// The limit is a blank cell (`=$A$1` with A1 empty, or a name for it).
    Blank,
    /// The limit as a number, `None` when it isn't one.
    Num(Option<f64>),
}

/// The single cell `area` is, unless it is `at` (the cell being checked, which holds the value
/// being entered).
fn single_cell(area: &gridcraft_calc::Area, sheet: usize, at: CellRef) -> Option<CellRef> {
    let c = area.range.start;
    (area.range.start == area.range.end && !(area.sheet == sheet && c == at)).then_some(c)
}

/// Whether `area` is one blank cell other than `at`.
fn blank_cell(wb: &Workbook, area: &gridcraft_calc::Area, sheet: usize, at: CellRef) -> bool {
    single_cell(area, sheet, at).is_some_and(|c| wb.sheet(area.sheet).is_some_and(|sh| sh.value(c).is_empty()))
}

/// Evaluates a minimum or maximum formula once at `at`. A formula that is one cell (or a name for
/// one) reads that cell, so a blank one can be told from 0; a formula that computes from it
/// (`=$A$1+1`) is a number.
fn rule_limit(wb: &Workbook, sheet: usize, at: CellRef, f: &str) -> Limit {
    if f.trim().trim_start_matches('=').trim().is_empty() {
        return Limit::Num(None);
    }
    match gridcraft_calc::evaluate_bounded(wb, sheet, at, f, u64::MAX) {
        gridcraft_calc::Bounded::Areas(areas) => match areas.as_slice() {
            [a] if a.range.start == a.range.end => {
                let v = wb.sheet(a.sheet).map(|sh| sh.value(a.range.start)).unwrap_or(Value::Empty);
                if v.is_empty() { Limit::Blank } else { Limit::Num(v.to_number().ok()) }
            }
            _ => Limit::Num(gridcraft_calc::evaluate(wb, sheet, at, f).to_number().ok()),
        },
        gridcraft_calc::Bounded::Value(v) => Limit::Num(v.to_number().ok()),
        gridcraft_calc::Bounded::Exhausted => Limit::Num(None),
    }
}

/// Whether a custom rule's formula (as seen from `at`) refers to a blank single cell, a defined
/// name for one or a structured reference to one (`[@Limit]`): with Ignore blank, Excel counts
/// the value as valid then. Cells within a range and the ends of a range (`$D$1:INDEX(…)`) don't
/// count, nor LET / LAMBDA variables, nor `at` itself.
fn refers_to_blank_cell(wb: &Workbook, sheet: usize, at: CellRef, f: &str) -> bool {
    use gridcraft_formula::{BinOp, Expr, RefKind};
    let Ok(expr) = gridcraft_formula::parse(f.trim_start_matches('=')) else { return false };
    // Names a LET or LAMBDA binds anywhere in the formula are its own values.
    let mut bound: Vec<String> = Vec::new();
    expr.walk(&mut |e| {
        if let Expr::Call(name, args) = e {
            let params: Vec<&Expr> = match name.as_str() {
                "LET" => args.iter().step_by(2).take(args.len() / 2).collect(),
                "LAMBDA" => args.iter().take(args.len().saturating_sub(1)).collect(),
                _ => Vec::new(),
            };
            bound.extend(params.into_iter().filter_map(|p| match p {
                Expr::Name(n) => Some(n.to_ascii_lowercase()),
                _ => None,
            }));
        }
    });
    // An explicit stack with whether the node is part of a range operand.
    let mut pending: Vec<(&Expr, bool)> = vec![(&expr, false)];
    while let Some((e, in_range)) = pending.pop() {
        let candidate = match e {
            Expr::Ref(r) => matches!(r.kind, RefKind::Cell(_)),
            Expr::Name(n) => !bound.contains(&n.to_ascii_lowercase()),
            Expr::Struct(_) => true,
            _ => false,
        };
        if candidate && !in_range {
            let text = gridcraft_formula::print(e);
            if let Some(area) = gridcraft_calc::evaluate_area(wb, sheet, at, &text)
                && blank_cell(wb, &area, sheet, at)
            {
                return true;
            }
        }
        match e {
            Expr::Binary(BinOp::Range, a, b) => {
                pending.push((a, true));
                pending.push((b, true));
            }
            Expr::Binary(_, a, b) => {
                pending.push((a, in_range));
                pending.push((b, in_range));
            }
            Expr::Unary(_, x) | Expr::Paren(x) => pending.push((x, in_range)),
            Expr::Array(rows) => pending.extend(rows.iter().flatten().map(|x| (x, in_range))),
            Expr::Call(_, args) => pending.extend(args.iter().map(|x| (x, in_range))),
            Expr::Invoke(c, args) => {
                pending.push((c, in_range));
                pending.extend(args.iter().map(|x| (x, in_range)));
            }
            _ => {}
        }
    }
    false
}

/// The result of formula input typed at `at`, entered into `w` (a copy of the workbook) as cell
/// entry would enter it. A formula that reads its own cell is a circular reference: it shows 0, as
/// recalculation leaves it. Input that isn't a valid formula gives an error, which no rule accepts.
fn formula_result(w: &mut Workbook, sheet: usize, at: CellRef, input: &str) -> Value {
    let cell = match edit::input_to_cell(input, sheet, at, w) {
        Ok(Some(c)) => c,
        _ => return Value::Error(CellError::Name),
    };
    let expr = match cell.formula.as_ref() {
        Some(f) => match f.expr.as_deref().cloned().map(Ok).unwrap_or_else(|| gridcraft_formula::parse(&f.text)) {
            Ok(e) => e,
            Err(_) => return Value::Error(CellError::Name),
        },
        // A constant (input_to_cell keeps text-formatted input as text).
        None => return cell.value,
    };
    let Some(sh) = w.sheet_mut(sheet) else { return Value::Error(CellError::Ref) };
    // The cell reads as a marker first: a result that carries it reads the cell itself.
    sh.cells.set(at, Cell { value: Value::Error(CellError::Circ), ..cell.clone() });
    let circular = gridcraft_calc::recalc::evaluate_expr(w, sheet, at, &expr) == Value::Error(CellError::Circ);
    let v = if circular { Value::Number(0.0) } else { gridcraft_calc::recalc::evaluate_expr(w, sheet, at, &expr) };
    if let Some(sh) = w.sheet_mut(sheet) {
        sh.cells.set(at, Cell { value: v.clone(), ..cell });
    }
    v
}

/// Whether a list rule accepts a formula's result. A literal list matches the displayed result
/// without regard to case; a reference or name source keeps number and text apart (number 11 is not
/// text "11") and compares numbers at spreadsheet precision. Errors never match.
fn list_accepts(wb: &Workbook, sheet: usize, at: CellRef, dv: &Validation, v: &Value) -> bool {
    if v.is_error() {
        return false;
    }
    let f = dv.f1.trim();
    let literal = || {
        let shown = v.display();
        list_items(wb, sheet, at, dv).iter().any(|x| x.eq_ignore_ascii_case(&shown))
    };
    if f.starts_with('"') || is_literal_list(f.trim_start_matches('=')) {
        return literal();
    }
    let first = RangeRef::top_left(&dv.ranges).unwrap_or(at);
    let item = |x: &Value| !x.is_empty() && !x.is_error() && gridcraft_core::compare(x, v) == std::cmp::Ordering::Equal;
    match gridcraft_calc::evaluate(wb, sheet, at, &formula_at(f, first, at)) {
        Value::Array(a) => a.data.iter().any(item),
        // A source that doesn't evaluate may be an old word list (see `list_items`).
        x if x.is_error() => literal(),
        x => item(&x),
    }
}

/// A formula written for `first`, as seen from `at` (relative references shifted).
fn formula_at(f: &str, first: CellRef, at: CellRef) -> String {
    if first == at {
        return f.to_string();
    }
    match gridcraft_formula::parse(f.trim_start_matches('=')) {
        Ok(e) => gridcraft_formula::print(&gridcraft_formula::adjust::shift_relative(
            e,
            at.row as i64 - first.row as i64,
            at.col as i64 - first.col as i64,
        )),
        Err(_) => f.to_string(),
    }
}

/// Moves the relative references of a rule formula written for `first` so it reads the same cells from `to`
/// (pasting a rule); text without relative references (constants, literal lists) stays as typed.
pub(in super::super) fn move_rule_formula(f: &str, first: CellRef, to: CellRef) -> String {
    if first == to {
        return f.to_string();
    }
    let moved = formula_at(f, first, to);
    let has_relative = gridcraft_formula::parse(f.trim_start_matches('=')).is_ok_and(|e| gridcraft_formula::print(&e) != moved);
    let eq = if f.starts_with('=') { "=" } else { "" };
    if has_relative { format!("{eq}{moved}") } else { f.to_string() }
}

fn compare_op(op: CfOperator, n: f64, a: Option<f64>, b: Option<f64>) -> bool {
    let Some(a) = a else { return false };
    match op {
        CfOperator::Between => b.is_some_and(|b| n >= a.min(b) && n <= a.max(b)),
        CfOperator::NotBetween => b.is_some_and(|b| n < a.min(b) || n > a.max(b)),
        CfOperator::Equal => n == a,
        CfOperator::NotEqual => n != a,
        CfOperator::Greater => n > a,
        CfOperator::Less => n < a,
        CfOperator::GreaterOrEqual => n >= a,
        CfOperator::LessOrEqual => n <= a,
    }
}

pub(super) fn validate_cmd(s: &mut Session, p: &Json) -> Result<Json> {
    let d = s.doc()?;
    let at = cell_param(s, p, "cell")?.unwrap_or(d.selection.active);
    let input = str_param(p, "input").unwrap_or("");
    match check_validation(&d.wb, d.wb.active_sheet(), at, input) {
        None => Ok(json!({"ok": true})),
        Some((dv, msg)) => Ok(json!({"ok": false, "message": msg, "title": dv.error_title, "style": format!("{:?}", dv.error_style)})),
    }
}

pub(super) fn circle_invalid(s: &mut Session, _: &Json) -> Result<Json> {
    let d = s.doc()?;
    let sheet = d.wb.active_sheet();
    let Some(sh) = d.wb.sheet(sheet) else { return Err(EngineError::NoDocument) };
    let mut bad_cells = Vec::new();
    // One scan allowance for the whole command: duplicate or overlapping ranges don't multiply it.
    let mut budget = 100_000usize;
    // Cells were left unchecked because the allowance ran out: said in the result.
    let mut truncated = false;
    for dv in &sh.validations {
        for r in &dv.ranges {
            let r = sh.used_range().and_then(|u| r.intersection(&u));
            let Some(r) = r else { continue };
            truncated |= r.count() > budget as u64;
            for c in r.iter().take(budget) {
                budget -= 1;
                let text = sh.input_text(c);
                if !text.is_empty() && check_validation(&d.wb, sheet, c, &text).is_some() {
                    bad_cells.push(c.a1());
                }
            }
        }
    }
    Ok(json!({"invalid": bad_cells, "truncated": truncated}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    #[test]
    fn a_word_list_stored_without_quotes_still_lists_its_words() {
        let mut s = Session::new();
        s.new_workbook();
        s.execute("data.validation", json!({"range": "A1", "type": "list", "formula1": "Open,Closed"})).unwrap();
        let wb = s.doc().unwrap().wb.clone();
        let at = CellRef::parse("A1").unwrap();
        let mut dv = wb.active().unwrap().validations.first().unwrap().clone();
        // As an old file may store it: no quotes, so it parses as a formula that doesn't evaluate.
        dv.f1 = "Open,Closed".into();
        assert_eq!(list_items(&wb, 0, at, &dv), ["Open", "Closed"]);
    }

    #[test]
    fn quoted_items_split_only_outside_quotes() {
        assert_eq!(quoted_items(r#" a , "b, ""c""" ,,"",d"#), ["a", "b, \"c\"", "d"]);
    }
}
