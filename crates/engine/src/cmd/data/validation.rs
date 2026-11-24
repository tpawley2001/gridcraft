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
    let f1 = str_param(p, "formula1").unwrap_or("");
    let f1 = if kind == ValidationKind::List { list_source(f1) } else { f1.trim_start_matches('=').to_string() };
    let dv = Validation {
        ranges: ranges.clone(),
        kind,
        op: op_param(str_param(p, "operator")),
        f1,
        f2: str_param(p, "formula2").map(|f| f.trim_start_matches('=').to_string()),
        allow_blank: bool_param(p, "ignoreBlank").unwrap_or(true),
        in_cell_dropdown: bool_param(p, "dropdown").unwrap_or(true),
        input_title: str_param(p, "inputTitle").unwrap_or("").into(),
        input_message: str_param(p, "inputMessage").unwrap_or("").into(),
        show_input: true,
        error_title: str_param(p, "errorTitle").unwrap_or("").into(),
        error_message: str_param(p, "errorMessage").unwrap_or("").into(),
        error_style,
        show_error: true,
    };
    edit(s, |cx| {
        let sh = cx.sheet_mut(sheet)?;
        remove_validation_cells(&mut sh.validations, &ranges);
        sh.validations.push(dv.clone());
        Ok(Json::Null)
    })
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

fn list_entries(wb: &Workbook, sheet: usize, at: CellRef, dv: &Validation) -> Vec<ListEntry> {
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
    let eval = |f: &str| gridcraft_calc::evaluate(wb, sheet, at, &formula_at(f, first, at));
    let num = |f: &str| eval(f).to_number().ok();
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
        ValidationKind::Custom => eval(&dv.f1).to_bool().unwrap_or(false),
        ValidationKind::TextLength if is_formula && shown.is_error() => false,
        ValidationKind::TextLength => {
            let n = if is_formula { shown.display().chars().count() } else { input.chars().count() } as f64;
            compare_op(dv.op, n, num(&dv.f1), dv.f2.as_deref().and_then(num))
        }
        _ => match shown.as_f64() {
            Some(n) => {
                if dv.kind == ValidationKind::Whole && n.fract() != 0.0 {
                    false
                } else {
                    compare_op(dv.op, n, num(&dv.f1), dv.f2.as_deref().and_then(num))
                }
            }
            None => false,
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
}
