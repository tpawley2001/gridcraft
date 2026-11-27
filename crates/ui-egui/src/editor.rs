//! In-cell / formula-bar editing state: point mode, reference colouring, function
//! autocomplete and argument hints.

use gridcraft_engine::core::{CellRef, RangeRef};
use gridcraft_engine::model::{Font, Run, RunFont};

/// How many distinct reference colours a formula cycles through (`Tokens::ref_colors`).
pub const REF_COLOR_COUNT: usize = 8;

/// A character of a function or defined name at the caret: letters (any script), digits and
/// `_ . \ ?`, as Excel's name syntax allows.
fn is_formula_name_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '.' | '\\' | '?')
}

#[derive(Clone, Debug)]
pub struct EditState {
    /// The workbook (`DocState::uid`) the draft belongs to: it is drawn and committed only there.
    pub doc: u64,
    /// The window it was typed in: switching to another window, even on the same workbook,
    /// commits it there first (`None` until the app sets it).
    pub window: Option<u64>,
    /// The sheet's index when the draft was last resolved; [`EditState::sheet_in`] finds it again
    /// by `sheet_uid` after sheets are inserted, deleted or moved.
    pub sheet: usize,
    /// The sheet's identity while the app runs (`model::SheetUid`), recorded when the draft is
    /// created ([`EditState::on_sheet`]); 0 (never given out) when none was.
    pub sheet_uid: u64,
    /// The draft began on a Python cell, with its code as the text. Kept so the code stays out of
    /// view once the cell can't be looked at, its sheet gone.
    pub py_cell: bool,
    /// The order of the workbook's sheets ([`sheet_order`]) when the draft was last resolved: a
    /// change after a command points the draft at its sheet again and lets go of
    /// `point_anchor`, which holds a sheet index.
    pub sheet_order: u64,
    /// Syntax of this edit, captured when it starts (prevents a language switch reinterpreting it).
    pub locale: gridcraft_engine::formula::FormulaLocale,
    pub cell: CellRef,
    pub text: String,
    /// Started by typing (Enter mode: arrows commit) rather than F2 (Edit mode: arrows move the caret).
    pub enter_mode: bool,
    pub from_formula_bar: bool,
    /// Caret position (char index), mirrored from the text widget.
    pub caret: usize,
    /// The other end of the selected text (char index), mirrored like `caret`; equal to `caret`
    /// when nothing is selected.
    pub anchor: usize,
    /// The reference most recently inserted by point mode (byte range) — arrows/clicks replace it.
    pub point: Option<(usize, usize)>,
    /// Where point mode's keyboard cursor is.
    pub point_cell: Option<CellRef>,
    /// The sheet `point_cell` is on (`None`: the edit's own); on any other sheet the arrows start from its selection.
    pub point_sheet: Option<usize>,
    /// The fixed range anchor and its sheet while pointing with the mouse or keyboard.
    pub point_anchor: Option<(usize, CellRef)>,
    pub autocomplete: Vec<String>,
    /// AutoComplete candidates that are defined names, not functions: accepting one adds no `(`.
    pub plain_names: Vec<String>,
    pub ac_index: usize,
    pub request_focus: bool,
    /// The text changed programmatically: push `caret` into the widget on the next frame.
    pub sync_caret: bool,
    /// A dialog opened over the edit has the keyboard: when the editor takes it back without a
    /// change to the caret, the selected text (`anchor`..`caret`) stays selected.
    pub keep_selection: bool,
    /// Column AutoComplete: the full entry the typed text completes to.
    pub completion: Option<String>,
    /// Move the caret to the end on the next frame.
    pub caret_to_end: bool,
    /// Select from this char index to `caret` when the caret is next pushed into the widget.
    pub select_from: Option<usize>,
    /// The cell's text when an F2-style edit began. Committing it unchanged leaves the cell alone
    /// (no undo step, the workbook stays clean). `None` for an edit started by typing.
    pub original: Option<String>,
    /// The searchable list of a cell with an in-cell list validation dropdown.
    pub list: Option<ListSearch>,
    /// The user accepted the list's highlighted entry (Enter, Tab or a click on it). Any other
    /// commit (clicking elsewhere, a ribbon command, saving) keeps the typed text.
    pub list_accept: bool,
    /// Python mode: the text is a Python cell's code, edited in the formula bar's code editor and
    /// committed with Ctrl+Enter (Cmd+Enter on macOS) through `python.set`.
    pub python: bool,
    /// Character formatting of the text being edited, committed with it.
    pub rich: EditRuns,
}

/// Entries of a list validation, searched as the user types (Excel's searchable dropdown).
#[derive(Clone, Debug, Default)]
pub struct ListSearch {
    pub items: Vec<String>,
    /// `items` folded for search once, so each keystroke only compares.
    folded: Vec<String>,
    /// Indices into `items` of the entries matching the typed text, in list order.
    pub matches: Vec<usize>,
    /// The highlighted entry, an index into `matches`.
    pub index: usize,
    /// Closed with Escape: hidden until the text changes again.
    pub closed: bool,
    /// First visible row of the popup (an index into `matches`).
    pub top: usize,
    /// The highlight moved: scroll the popup so it shows.
    pub reveal: bool,
    /// The list's source was longer than its read budget: `items` holds only its beginning.
    pub truncated: bool,
    /// Width of the longest of the first matches as the popup measured it, so it is laid out once
    /// per search rather than every frame. `None` until measured, and again when the matches change.
    pub text_width: Option<f32>,
}

impl ListSearch {
    /// Rows the popup shows at once.
    pub const VISIBLE: usize = 8;

    /// Scrolls `top` just enough to show the highlighted row.
    fn keep_visible(&mut self) {
        if self.index < self.top {
            self.top = self.index;
        } else if self.index >= self.top.saturating_add(Self::VISIBLE) {
            self.top = self.index.saturating_add(1).saturating_sub(Self::VISIBLE);
        }
        self.reveal = true;
    }
}

/// A digest of the order of `wb`'s sheets by identity: it changes when a sheet is inserted,
/// deleted or moved, not when one is renamed or edited.
pub fn sheet_order(wb: &gridcraft_engine::model::Workbook) -> u64 {
    wb.sheets.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, sh| (h ^ sh.uid.get()).wrapping_mul(0x0000_0100_0000_01b3))
}

impl EditState {
    pub fn new(doc: u64, sheet: usize, cell: CellRef, text: String, enter_mode: bool, from_formula_bar: bool) -> EditState {
        let caret = text.chars().count();
        let original = (!enter_mode).then(|| text.clone());
        EditState {
            doc,
            window: None,
            sheet,
            sheet_uid: 0,
            py_cell: false,
            sheet_order: 0,
            locale: Default::default(),
            cell,
            text,
            enter_mode,
            from_formula_bar,
            caret,
            anchor: caret,
            point: None,
            point_cell: None,
            point_sheet: None,
            point_anchor: None,
            autocomplete: vec![],
            plain_names: vec![],
            ac_index: 0,
            request_focus: true,
            sync_caret: true,
            keep_selection: false,
            caret_to_end: true,
            completion: None,
            select_from: None,
            original,
            list: None,
            list_accept: false,
            python: false,
            rich: EditRuns::default(),
        }
    }

    /// Gives this edit the entries of its cell's list validation. `search_now` filters them
    /// against the text right away (an edit started by typing); otherwise the list waits for
    /// the first change (F2 on an existing value).
    pub fn set_list_items(&mut self, items: Vec<String>, search_now: bool) {
        let folded = items.iter().map(|i| gridcraft_engine::cmd::data::search_fold(i)).collect();
        self.list = Some(ListSearch { items, folded, ..Default::default() });
        if search_now {
            self.update_list();
        }
    }

    /// Gives this edit a list read within the source budget
    /// ([`gridcraft_engine::cmd::data::list_search_source`]), remembering whether it was cut short.
    pub fn set_list_source(&mut self, source: gridcraft_engine::cmd::data::ListSource, search_now: bool) {
        self.set_list_items(source.items, search_now);
        if let Some(l) = self.list.as_mut() {
            l.truncated = source.truncated;
        }
    }

    /// Refilters the list against the typed text (call when the text changes).
    pub fn update_list(&mut self) {
        let typed = if self.is_formula() || self.text.trim().is_empty() { None } else { Some(self.text.as_str()) };
        let Some(list) = self.list.as_mut() else { return };
        list.matches.clear();
        list.text_width = None;
        list.index = 0;
        list.top = 0;
        list.reveal = true;
        list.closed = false;
        let Some(typed) = typed else { return };
        let term = gridcraft_engine::cmd::data::search_term(typed);
        let cap = gridcraft_engine::cmd::data::LIST_MATCH_CAP;
        // Text naming an entry exactly highlights that entry rather than the first match. The
        // kept matches stay the first `cap` in list order (as `data.validationList` returns), so
        // an exact entry past the cap isn't shown.
        let whole = gridcraft_engine::cmd::data::search_fold(typed.trim());
        let mut exact = None;
        for (i, f) in list.folded.iter().enumerate() {
            if list.matches.len() >= cap {
                break;
            }
            if !gridcraft_engine::cmd::data::search_matches(f, &term) {
                continue;
            }
            if exact.is_none() && *f == whole {
                exact = Some(list.matches.len());
            }
            list.matches.push(i);
        }
        if let Some(pos) = exact {
            list.index = pos;
            list.keep_visible();
        }
    }

    /// Whether the searched list is showing (it has matches and wasn't closed).
    pub fn list_open(&self) -> bool {
        self.list.as_ref().is_some_and(|l| !l.closed && !l.matches.is_empty())
    }

    /// The highlighted entry of the open list: what Enter or Tab commits (see `list_accept`).
    pub fn list_choice(&self) -> Option<&str> {
        let l = self.list.as_ref().filter(|_| self.list_open())?;
        l.matches.get(l.index).and_then(|&i| l.items.get(i)).map(String::as_str)
    }

    /// Moves the highlight down (or up), wrapping around.
    pub fn list_step(&mut self, down: bool) {
        if let Some(l) = self.list.as_mut()
            && !l.matches.is_empty()
        {
            let n = l.matches.len();
            l.index = if down { (l.index + 1) % n } else { (l.index + n - 1) % n };
            l.keep_visible();
        }
    }

    /// Hides the list until the text changes (Escape).
    pub fn close_list(&mut self) {
        if let Some(l) = self.list.as_mut() {
            l.closed = true;
        }
    }

    /// An edit of a cell's Python code, in the formula bar.
    pub fn python(doc: u64, sheet: usize, cell: CellRef, code: String) -> EditState {
        let mut ed = EditState::new(doc, sheet, cell, code, false, true);
        ed.python = true;
        ed
    }

    /// Records the identity of the draft's sheet, from the workbook it is typed in.
    pub fn on_sheet(mut self, wb: &gridcraft_engine::model::Workbook) -> EditState {
        self.sheet_uid = wb.sheet(self.sheet).map_or(0, |sh| sh.uid.get());
        self.sheet_order = sheet_order(wb);
        self
    }

    /// The draft's sheet's index now, found by its identity, since commands insert, delete and
    /// move sheets under an open draft; `None` once the sheet is gone (or none was recorded).
    pub fn sheet_in(&self, wb: &gridcraft_engine::model::Workbook) -> Option<usize> {
        if self.sheet_uid == 0 {
            return None;
        }
        if wb.sheet(self.sheet).is_some_and(|sh| sh.uid.get() == self.sheet_uid) {
            return Some(self.sheet);
        }
        wb.sheets.iter().position(|sh| sh.uid.get() == self.sheet_uid)
    }

    /// Whether the text is the `=PY` that Tab turns into Python mode, as in Excel (`=PY(` too,
    /// in any letter case).
    pub fn is_py_trigger(&self) -> bool {
        let t = self.text.trim();
        !self.python && (t.eq_ignore_ascii_case("=PY") || t.eq_ignore_ascii_case("=PY("))
    }

    /// Switches the edit to Python mode, in the formula bar. The `=PY` trigger becomes empty code;
    /// other text is kept as the code, so the shortcut pressed mid-edit loses nothing.
    pub fn enter_python(&mut self) {
        if self.is_py_trigger() {
            self.text.clear();
        }
        self.python = true;
        self.from_formula_bar = true;
        self.enter_mode = false;
        self.point = None;
        self.point_cell = None;
        self.point_sheet = None;
        self.point_anchor = None;
        self.autocomplete.clear();
        self.completion = None;
        self.list = None;
        self.caret = self.text.chars().count();
        self.anchor = self.caret;
        self.caret_to_end = false;
        self.request_focus = true;
        self.sync_caret = true;
    }

    /// Leaves Python mode: the edit goes on as an ordinary entry of the same text.
    pub fn leave_python(&mut self) {
        self.python = false;
        self.caret = self.text.chars().count();
        self.anchor = self.caret;
        self.request_focus = true;
        self.sync_caret = true;
    }

    /// Whether the text is a formula (never in Python mode: there it is code). A lone `+` or `-`
    /// counts, as in Excel, so a click or an arrow next inserts a reference; `-5` does not.
    pub fn is_formula(&self) -> bool {
        !self.python
            && (self.text.starts_with('=')
                || self.text.starts_with('+')
                || self.text.strip_prefix('-').is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit())))
    }

    fn byte_caret(&self) -> usize {
        self.text.char_indices().nth(self.caret).map(|(i, _)| i).unwrap_or(self.text.len())
    }

    /// Point mode: the caret follows an operator, `(`, `,` or `=` in a formula, so clicking a
    /// cell or pressing an arrow inserts a reference.
    pub fn can_point(&self) -> bool {
        if !self.is_formula() {
            return false;
        }
        if self.point_at_caret() {
            return true;
        }
        let before = self.text.get(..self.byte_caret()).unwrap_or("");
        let last = before.trim_end().chars().last();
        matches!(last, Some('=' | '(' | ',' | '+' | '-' | '*' | '/' | '^' | '&' | '<' | '>' | ':' | ';' | '{'))
    }

    pub fn point_at_caret(&self) -> bool {
        self.point.is_some_and(|(start, end)| end == self.byte_caret() && self.text.get(start..end).is_some())
    }

    /// Inserts (or replaces the last pointed) reference text at the caret.
    pub fn insert_ref(&mut self, r: &str) {
        let caret_b = self.byte_caret();
        let (start, end) = match self.point {
            Some((s, e)) if e == caret_b => (s, e),
            _ => (caret_b, caret_b),
        };
        let (Some(a), Some(b)) = (self.text.get(..start), self.text.get(end..)) else { return };
        self.text = format!("{a}{r}{b}");
        let new_end = start + r.len();
        self.point = Some((start, new_end));
        self.caret = self.text.get(..new_end).map(|s| s.chars().count()).unwrap_or(0);
        self.caret_to_end = false;
        self.sync_caret = true;
    }

    /// Inserts `t` at the caret as typed text (Paste Names), in place of the selected text: the
    /// caret ends after it, and point mode starts afresh.
    pub fn insert_at_caret(&mut self, t: &str) {
        // When code moved the caret this frame (`sync_caret`), the widget has not yet stored it, so `anchor` is out of
        // date and the name goes in at the caret.
        let (from, to) = if self.sync_caret { (self.caret, self.caret) } else { (self.anchor.min(self.caret), self.anchor.max(self.caret)) };
        let byte = |c: usize| self.text.char_indices().nth(c).map(|(i, _)| i).unwrap_or(self.text.len());
        let (Some(a), Some(b)) = (self.text.get(..byte(from)), self.text.get(byte(to)..)) else { return };
        self.text = format!("{a}{t}{b}");
        self.point = None;
        self.caret = from + t.chars().count();
        self.anchor = self.caret;
        // A function suggestion shown before the name went in no longer fits the text.
        self.autocomplete.clear();
        self.ac_index = 0;
        self.completion = None;
        self.caret_to_end = false;
        self.sync_caret = true;
        self.request_focus = true;
    }

    /// Add another argument after the current pointed reference. Keep only the new reference
    /// replaceable, so a subsequent plain click does not remove earlier arguments or the separator.
    pub fn append_ref(&mut self, r: &str) {
        let separator = if self.point_at_caret() { self.locale.list_separator().to_string() } else { String::new() };
        self.point = None;
        self.insert_ref(&format!("{separator}{r}"));
        if let Some((start, end)) = self.point {
            self.point = Some((start + separator.len(), end));
        }
    }

    /// Updates function autocomplete for the word before the caret.
    pub fn update_autocomplete(&mut self, names: &[String]) {
        self.autocomplete.clear();
        if self.python || !self.is_formula() {
            return;
        }
        let before = self.text.get(..self.byte_caret()).unwrap_or("");
        let word: String = before.chars().rev().take_while(|c| is_formula_name_char(*c)).collect::<String>().chars().rev().collect();
        if word.is_empty() || word.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            return;
        }
        let folded = gridcraft_engine::formula::fold_name(&word);
        // Case-insensitive, at the start of the name or of any `_`/`.`-delimited segment
        // (`wdv` offers BI_WDVSchedule). Not after a column letter of a reference like A1
        // (digits follow) – fine either way.
        self.autocomplete = names
            .iter()
            .filter(|n| {
                let f = gridcraft_engine::formula::fold_name(n);
                f.starts_with(&folded) || f.split(|c: char| !c.is_alphanumeric()).any(|part| part.starts_with(&folded))
            })
            .take(12)
            .cloned()
            .collect();
        if self.autocomplete.len() == 1 && self.autocomplete.first().is_some_and(|n| gridcraft_engine::formula::fold_name(n) == folded) {
            self.autocomplete.clear();
        }
        self.ac_index = self.ac_index.min(self.autocomplete.len().saturating_sub(1));
    }

    /// Accepts the highlighted autocomplete entry: replaces the word and adds `(`, except after a
    /// defined name that is not a LAMBDA (one of `plain_names`), which goes in as it is.
    pub fn accept_autocomplete(&mut self) -> bool {
        let Some(name) = self.autocomplete.get(self.ac_index).cloned() else { return false };
        let caret_b = self.byte_caret();
        let before = self.text.get(..caret_b).unwrap_or("");
        let wlen: usize = before.chars().rev().take_while(|c| is_formula_name_char(*c)).map(char::len_utf8).sum();
        let start = caret_b - wlen;
        let (Some(a), Some(b)) = (self.text.get(..start), self.text.get(caret_b..)) else { return false };
        let open = if self.plain_names.iter().any(|p| p == &name) { "" } else { "(" };
        self.text = format!("{a}{name}{open}{b}");
        self.caret = self.text.get(..start + name.len() + open.len()).map(|s| s.chars().count()).unwrap_or(0);
        self.autocomplete.clear();
        self.caret_to_end = false;
        self.sync_caret = true;
        true
    }

    /// Ctrl+Shift+A, as in Excel: right after a function name, or after its `(`, inserts the
    /// argument names (optional ones without their brackets) and the closing parenthesis, and
    /// the `(` too when missing. Anywhere else nothing changes and it returns false.
    pub fn insert_argument_names(&mut self, language: crate::i18n::Language) -> bool {
        if !self.is_formula() {
            return false;
        }
        let caret_b = self.byte_caret();
        let (Some(before), Some(after)) = (self.text.get(..caret_b), self.text.get(caret_b..)) else { return false };
        // An odd number of quotes before the caret: it is inside a text literal.
        if before.matches('"').count() % 2 == 1 {
            return false;
        }
        let open = before.ends_with('(');
        if !open && after.starts_with('(') {
            return false;
        }
        let head = before.strip_suffix('(').unwrap_or(before);
        let name: String = head.chars().rev().take_while(|c| is_formula_name_char(*c)).collect::<String>().chars().rev().collect();
        if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
            return false;
        }
        let Some(signature) = crate::formula_locale::signature(&name, self.locale, language) else { return false };
        let sep = self.locale.list_separator();
        let inner = signature.split_once('(').map(|(_, rest)| rest.trim_end().trim_end_matches(')')).unwrap_or("");
        let args: Vec<&str> = inner.split(sep).map(|a| a.trim().trim_start_matches('[').trim_end_matches(']')).filter(|a| !a.is_empty()).collect();
        let close = if open && after.starts_with(')') { "" } else { ")" };
        let inserted = format!("{}{}{close}", if open { "" } else { "(" }, args.join(&sep.to_string()));
        self.text = format!("{before}{inserted}{after}");
        self.caret += inserted.chars().count();
        self.autocomplete.clear();
        self.completion = None;
        self.caret_to_end = false;
        self.sync_caret = true;
        true
    }

    /// The function call the caret is inside and the argument index (for the hint tooltip).
    pub fn current_function(&self) -> Option<(String, usize)> {
        if self.python || !self.is_formula() {
            return None;
        }
        let before = self.text.get(..self.byte_caret())?;
        let mut depth = 0i32;
        let mut arg = 0usize;
        let chars: Vec<char> = before.chars().collect();
        let mut in_str = false;
        let mut i = chars.len();
        while i > 0 {
            i -= 1;
            let c = chars[i];
            if c == '"' {
                in_str = !in_str;
                continue;
            }
            if in_str {
                continue;
            }
            match c {
                ')' | '}' | ']' => depth += 1,
                '{' | '[' => depth -= 1,
                '(' => {
                    if depth == 0 {
                        let name: String =
                            chars[..i].iter().rev().take_while(|c| is_formula_name_char(**c)).collect::<String>().chars().rev().collect();
                        if name.is_empty() {
                            return None;
                        }
                        return Some((name.to_ascii_uppercase(), arg));
                    }
                    depth -= 1;
                }
                c if c == self.locale.list_separator() && depth == 0 => arg += 1,
                _ => {}
            }
        }
        None
    }

    /// Points and selects the argument of the call that ends the text, as AutoSum proposes it
    /// (`=SUM(B1:B3)`): a click, drag, arrow key or typing replaces `B1:B3`. An arrow key moves
    /// from the range's first cell, as in Excel: ↑ on `=SUM(A2:A4)` gives `=SUM(A1)`. With no
    /// argument (`=SUM()`) the caret goes between the parentheses.
    pub fn point_last_argument(&mut self) {
        let Some(open) = self.text.rfind('(') else { return };
        let Some(close) = self.text.len().checked_sub(1).filter(|&c| c > open && self.text.ends_with(')')) else { return };
        let chars = |byte: usize| self.text.get(..byte).map_or(0, |t| t.chars().count());
        let (start, end) = (open + 1, close);
        self.caret = chars(end);
        self.point = (start < end).then_some((start, end));
        self.select_from = (start < end).then(|| chars(start));
        self.point_cell = self.text.get(start..end).and_then(RangeRef::parse).map(|r| r.start);
        self.caret_to_end = false;
        self.sync_caret = true;
    }
}

/// A reference found in formula text: byte span, range, sheet name, colour index, and whether it
/// is a spill reference (`A1#`, whose span includes the `#`).
pub type FormulaRef = (usize, usize, RangeRef, Option<String>, usize, bool);

/// References in formula text with their byte spans and colour index (same reference text ⇒
/// same colour; `A1#` shares the colour of `A1`), for colouring the editor and outlining ranges
/// on the grid.
pub fn formula_refs(text: &str) -> Vec<FormulaRef> {
    let body = text.strip_prefix('=').or_else(|| text.strip_prefix('+')).unwrap_or(text);
    let offset = text.len() - body.len();
    let Ok(toks) = gridcraft_engine::formula::lexer::tokenize(body) else { return vec![] };
    let mut out: Vec<FormulaRef> = Vec::new();
    let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut i = 0;
    while i < toks.len() {
        use gridcraft_engine::formula::lexer::Tok;
        let (sheet, start, j) = match &toks[i].tok {
            Tok::Sheet(a, _) => (Some(a.clone()), toks[i].start, i + 1),
            _ => (None, toks[i].start, i),
        };
        if let Some(Tok::Word(w)) = toks.get(j).map(|t| &t.tok) {
            let range_end = if matches!(toks.get(j + 1).map(|t| &t.tok), Some(Tok::Colon | Tok::Trim(_))) {
                toks.get(j + 2).and_then(|token| {
                    let end = match &token.tok {
                        Tok::Word(w) => Some(w.clone()),
                        Tok::Number(n) if n.fract() == 0.0 && *n >= 1.0 => Some(format!("{n}")),
                        _ => None,
                    }?;
                    RangeRef::parse(&format!("{w}:{end}")).map(|range| (range, token.end))
                })
            } else {
                None
            };
            let (range, end) = if let Some(range_end) = range_end {
                i = j + 3;
                range_end
            } else if let Some(c) = CellRef::parse(w) {
                i = j + 1;
                (RangeRef::cell(c), toks[j].end)
            } else {
                i += 1;
                continue;
            };
            let key = body.get(start..end).unwrap_or("").replace('$', "").to_ascii_uppercase();
            let next = seen.len();
            let idx = *seen.entry(key).or_insert(next);
            // `A1#`: the spill operator straight after a single cell belongs to the reference.
            let spill_end = match toks.get(i) {
                Some(t) if range.is_single() && t.start == end && matches!(t.tok, Tok::Op("#")) => Some(t.end),
                _ => None,
            };
            if spill_end.is_some() {
                i += 1;
            }
            out.push((start + offset, spill_end.unwrap_or(end) + offset, range, sheet, idx % REF_COLOR_COUNT, spill_end.is_some()));
            continue;
        }
        i += 1;
    }
    out
}

/// The live rectangle a formula reference denotes on `sheet`: `A1#` (spill) is the anchor's
/// current spill range, or just the anchor when it has no successful spill.
pub fn resolved_formula_range(sheet: &gridcraft_engine::model::Sheet, range: RangeRef, spill: bool) -> RangeRef {
    if spill && range.is_single() { sheet.spill_ranges.get(&range.start).copied().unwrap_or(range) } else { range }
}

/// The spill range to outline when `active` is the only selected cell: the spill `active`
/// anchors or lies inside.
pub fn selected_spill_range(sheet: &gridcraft_engine::model::Sheet, active: CellRef) -> Option<RangeRef> {
    let anchor = sheet.spill_anchor(active).unwrap_or(active);
    sheet.spill_ranges.get(&anchor).copied()
}

/// Whether a reference of the formula being edited belongs on the sheet shown: a reference with a
/// sheet name is on that sheet, one without is on the sheet the edit started on, even while
/// pointing at another sheet.
pub fn ref_is_on_sheet(ref_sheet: Option<&str>, origin: &str, shown: &str) -> bool {
    ref_sheet.unwrap_or(origin).eq_ignore_ascii_case(shown)
}

/// Excel-style AutoComplete: the one distinct text entry in the same column (contiguous data
/// above and below) that starts with `typed` (case-insensitive). `None` when ambiguous.
pub fn column_completion(sheet: &gridcraft_engine::model::Sheet, at: CellRef, typed: &str) -> Option<String> {
    if typed.is_empty() || typed.starts_with('=') || typed.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') {
        return None;
    }
    let lower = typed.to_lowercase();
    let mut found: Option<String> = None;
    let mut ambiguous = false;
    let mut scan = |row: u32| -> bool {
        match sheet.value(CellRef::new(row, at.col)) {
            gridcraft_engine::core::Value::Empty => false,
            gridcraft_engine::core::Value::Text(t) => {
                let folded = t.to_lowercase();
                if folded.starts_with(&lower) && folded.len() > lower.len() {
                    match &found {
                        Some(f) if f.to_lowercase() != folded => ambiguous = true,
                        None => found = Some(t.to_string()),
                        _ => {}
                    }
                }
                true
            }
            _ => true,
        }
    };
    let mut r = at.row;
    let mut n = 0;
    while r > 0 && n < 5000 {
        r -= 1;
        n += 1;
        if !scan(r) {
            break;
        }
    }
    let mut r = at.row + 1;
    n = 0;
    while n < 5000 && scan(r) {
        r += 1;
        n += 1;
    }
    if ambiguous { None } else { found }
}

/// The part of `full` after the `typed` prefix, counted in characters: case folding can change
/// a character's byte length ("ß" is two bytes, "ẞ" three).
pub fn completion_rest<'a>(full: &'a str, typed: &str) -> Option<&'a str> {
    let start = full.char_indices().nth(typed.chars().count())?.0;
    full.get(start..)
}

/// The function call the caret is in (Ctrl+A, the formula bar's fx button): its canonical English
/// name, the byte span from its name to its closing parenthesis (or the end of the text when
/// unclosed) and its arguments as typed, split at its own top-level list separators.
#[derive(Clone, Debug, PartialEq)]
pub struct CallAtCaret {
    pub name: String,
    pub start: usize,
    pub end: usize,
    pub args: Vec<String>,
}

/// The function whose name, as typed in `locale`, ends at byte `end` of `text`, with its name's
/// start; `None` when the identifier there is not a function.
fn function_name_before(text: &str, end: usize, locale: gridcraft_engine::formula::FormulaLocale) -> Option<(String, usize)> {
    let head = text.get(..end)?;
    let start = head.trim_end_matches(|c: char| c.is_alphanumeric() || c == '.' || c == '_').len();
    let typed = head.get(start..)?;
    if typed.is_empty() || typed.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let signature = crate::formula_bar::function_signature(locale.canonical_name(typed))?;
    let name = signature.split_once('(').map_or(signature.as_str(), |(n, _)| n).to_string();
    Some((name, start))
}

impl EditState {
    /// The innermost function call containing the caret, or the function whose name the caret
    /// directly follows (`=VLOOKUP|`); `None` anywhere else and outside formulas.
    pub fn call_at_caret(&self) -> Option<CallAtCaret> {
        if !self.is_formula() {
            return None;
        }
        let caret = self.byte_caret();
        let before = self.text.get(..caret)?;
        // The parentheses still open at the caret, outside text and quoted sheet names.
        let (mut in_text, mut in_quote) = (false, false);
        let mut open: Vec<usize> = Vec::new();
        for (i, c) in before.char_indices() {
            match c {
                '"' if !in_quote => in_text = !in_text,
                '\'' if !in_text => in_quote = !in_quote,
                _ if in_text || in_quote => {}
                '(' => open.push(i),
                ')' => {
                    open.pop();
                }
                _ => {}
            }
        }
        let (name, start, paren) =
            if let Some((name, start)) = (!in_text && !in_quote).then(|| function_name_before(&self.text, caret, self.locale)).flatten() {
                (name, start, self.text.get(caret..).is_some_and(|rest| rest.starts_with('(')).then_some(caret))
            } else {
                open.iter().rev().find_map(|&p| function_name_before(&self.text, p, self.locale).map(|(name, start)| (name, start, Some(p))))?
            };
        let Some(paren) = paren else {
            return Some(CallAtCaret { name, start, end: caret, args: Vec::new() });
        };
        let (end, args) = split_call_arguments(&self.text, paren + 1, self.locale.list_separator());
        Some(CallAtCaret { name, start, end, args })
    }
}

/// The arguments of a call whose text starts at byte `from` (after its `(`), split at top-level
/// `sep`s (not inside text, quoted sheet names, parentheses or braces), and the byte just past its
/// closing parenthesis (the text's end when unclosed).
fn split_call_arguments(text: &str, from: usize, sep: char) -> (usize, Vec<String>) {
    let Some(body) = text.get(from..) else { return (text.len(), Vec::new()) };
    let (mut in_text, mut in_quote, mut depth) = (false, false, 0usize);
    let mut args = Vec::new();
    let mut arg_start = 0;
    let mut end = None;
    for (i, c) in body.char_indices() {
        match c {
            '"' if !in_quote => in_text = !in_text,
            '\'' if !in_text => in_quote = !in_quote,
            _ if in_text || in_quote => {}
            '(' | '{' | '[' => depth += 1,
            ')' if depth == 0 => {
                end = Some(i);
                break;
            }
            ')' | '}' | ']' => depth = depth.saturating_sub(1),
            c if c == sep && depth == 0 => {
                args.push(body.get(arg_start..i).unwrap_or("").trim().to_string());
                arg_start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    let last = body.get(arg_start..end.unwrap_or(body.len())).unwrap_or("").trim().to_string();
    if !(args.is_empty() && last.is_empty()) {
        args.push(last);
    }
    (end.map_or(text.len(), |i| from + i + 1), args)
}

/// The character formatting of an edit's text (rich-text runs): the font commands format the
/// selected characters, or the text typed next at the caret, and Enter commits the runs with the
/// text through `cell.set`.
#[derive(Clone, Debug, Default)]
pub struct EditRuns {
    /// The runs over `text`; `None` while all of it is in the cell's font.
    pub runs: Option<Vec<Run>>,
    /// The text `runs` describe: the edit's text is compared with it to carry the runs along
    /// whatever changed the text (typing, a paste, the control channel).
    pub text: String,
    /// The cell's font, the runs' base.
    pub base: Font,
    /// A font chosen with no characters selected: the text typed next at the caret takes it.
    pub typing: Option<RunFont>,
    /// The formatting changed during the edit (an otherwise untouched draft is still committed).
    pub changed: bool,
}

impl EditRuns {
    /// The formatting of a cell's `text`, as an edit starts on it.
    pub fn of(runs: Option<Vec<Run>>, text: String, base: Font) -> EditRuns {
        EditRuns { runs, text, base, typing: None, changed: false }
    }

    /// Carries the runs over to `now`, the edit's text: unchanged leading and trailing text keeps
    /// its font and inserted text takes the font of the character before it (or the font chosen
    /// for typing at the caret).
    pub fn sync(&mut self, now: &str) {
        if self.text == now {
            return;
        }
        let old = std::mem::replace(&mut self.text, now.to_string());
        if self.runs.is_none() && self.typing.is_none() {
            return;
        }
        let plain = || u32::try_from(old.len()).ok().map(|len| vec![Run { len, font: RunFont::default() }]);
        let mut runs = self.runs.take().or_else(plain).and_then(|r| gridcraft_engine::model::runs::filled(&r, &old, now));
        let inserted = inserted_bytes(&old, now);
        if let Some(typing) = self.typing.take() {
            if inserted.is_empty() {
                self.typing = Some(typing);
            } else if let Ok(out) = gridcraft_engine::model::format_bytes(runs.as_deref(), now, inserted, &self.base, |f| f.overlay(&typing)) {
                runs = out;
            }
        }
        self.runs = runs.filter(|r| !r.iter().all(|x| x.font.draws_as(&self.base)));
    }

    /// The runs for `committed`, the text the edit commits (an AutoComplete entry, a corrected
    /// word, it can differ from the edit's text); `None` when it is all in the cell's font.
    pub fn for_commit(&self, committed: &str) -> Option<Vec<Run>> {
        let runs = self.runs.as_ref()?;
        if committed == self.text { Some(runs.clone()) } else { gridcraft_engine::model::runs::filled(runs, &self.text, committed) }
    }
}

/// The bytes of `new` that an edit of `old` inserted (between their common prefix and suffix).
fn inserted_bytes(old: &str, new: &str) -> std::ops::Range<usize> {
    let prefix: usize = old.chars().zip(new.chars()).take_while(|(a, b)| a == b).map(|(a, _)| a.len_utf8()).sum();
    let room = old.len().min(new.len()) - prefix;
    let mut suffix = 0usize;
    for (a, b) in old.chars().rev().zip(new.chars().rev()) {
        if a != b || suffix + a.len_utf8() > room {
            break;
        }
        suffix += a.len_utf8();
    }
    prefix..new.len() - suffix
}

/// The Font commands that format the characters of an edit while it is open.
pub const RUN_FONT_IDS: &[&str] = &[
    "home.bold",
    "home.italic",
    "home.underline",
    "home.doubleUnderline",
    "home.strikethrough",
    "home.superscript",
    "home.subscript",
    "home.fontName",
    "home.fontSize",
    "home.increaseFontSize",
    "home.decreaseFontSize",
    "home.fontColor",
    "home.formatCells",
];

/// Whether Font command `id` with `params`, run while `ed` is open, formats the edit's characters
/// rather than cells: the edit's own form (no `cell`, `range` or `chars`), and for Format Cells
/// only a given `style` (without one it opens its dialog).
pub fn formats_edit(ed: &EditState, id: &str, params: &serde_json::Value) -> bool {
    !ed.python
        && RUN_FONT_IDS.contains(&id)
        && ["cell", "range", "chars", "sheet"].iter().all(|k| params.get(*k).is_none_or(serde_json::Value::is_null))
        && (id != "home.formatCells" || params.get("style").is_some())
}

/// The edit's selection as bytes of its text (`None` when nothing is selected).
pub fn sel_bytes(ed: &EditState) -> Option<std::ops::Range<usize>> {
    let (from, to) = (ed.caret.min(ed.anchor), ed.caret.max(ed.anchor));
    if from >= to {
        return None;
    }
    let byte = |at: usize| ed.text.char_indices().nth(at).map_or(ed.text.len(), |(i, _)| i);
    Some(byte(from)..byte(to))
}

/// Runs Font command `id` on the edit: the selected characters change (Excel's all-covered rule
/// for toggles); with nothing selected, the text typed next at the caret takes the change.
pub fn format_chars(ed: &mut EditState, id: &str, params: &serde_json::Value) -> Result<serde_json::Value, String> {
    if ed.is_formula() {
        return Err("Character formatting applies to text: a formula, number or date takes the cell's font.".into());
    }
    ed.rich.sync(&ed.text);
    let base = ed.rich.base.clone();
    let text = ed.text.clone();
    let runs = ed.rich.runs.clone();
    match sel_bytes(ed) {
        Some(range) => {
            let covered = |has: &dyn Fn(&Font) -> bool| gridcraft_engine::model::all_covered(runs.as_deref(), &text, range.clone(), &base, has);
            let (change, out) = gridcraft_engine::cmd::format::char_change(id, params, &base, &covered).map_err(|e| e.to_string())?;
            ed.rich.runs = gridcraft_engine::model::format_bytes(runs.as_deref(), &text, range, &base, change).map_err(|e| match e {
                gridcraft_engine::model::RunsError::Cap => "The cell's text has too many differently formatted pieces.".to_string(),
                gridcraft_engine::model::RunsError::Range => "The selection is not within the cell's text.".to_string(),
            })?;
            ed.rich.changed = true;
            Ok(out)
        }
        None => {
            // The font at the caret: the character before it (the first one at the start).
            let caret = ed.text.char_indices().nth(ed.caret).map_or(ed.text.len(), |(i, _)| i);
            let byte = caret.saturating_sub(1);
            let mut here = RunFont::default();
            let mut end = 0usize;
            for r in runs.iter().flatten() {
                end += r.len as usize;
                if byte < end {
                    here = r.font.clone();
                    break;
                }
            }
            if let Some(t) = &ed.rich.typing {
                here = here.overlay(t);
            }
            let drawn = here.over(&base, &[]);
            let covered = |has: &dyn Fn(&Font) -> bool| has(&drawn);
            let (change, out) = gridcraft_engine::cmd::format::char_change(id, params, &base, &covered).map_err(|e| e.to_string())?;
            ed.rich.typing = Some(change(&here));
            Ok(out)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn autocomplete_matches_a_delimited_name_segment() {
        let names = vec!["BI_WDVSchedule".to_string()];
        let mut e = EditState::new(1, 0, CellRef::new(0, 0), "=wdv".into(), true, false);
        e.update_autocomplete(&names);
        assert_eq!(e.autocomplete, names);
    }

    #[test]
    fn autocomplete_keeps_unicode_letters_in_names() {
        let names = vec!["BI_Économie".to_string()];
        let mut e = EditState::new(1, 0, CellRef::new(0, 0), "=BI_é".into(), true, false);
        e.update_autocomplete(&names);
        assert_eq!(e.autocomplete, names);
    }

    #[test]
    fn accepting_a_plain_name_adds_no_parenthesis() {
        let names = vec!["TaxRate".to_string(), "TAN".to_string()];
        let mut e = EditState::new(1, 0, CellRef::new(0, 0), "=1+ta".into(), true, false);
        e.plain_names = vec!["TaxRate".into()];
        e.update_autocomplete(&names);
        e.ac_index = e.autocomplete.iter().position(|n| n == "TaxRate").unwrap();
        assert!(e.accept_autocomplete());
        assert_eq!(e.text, "=1+TaxRate");
        e.text = "=ta".into();
        e.caret = 3;
        e.update_autocomplete(&names);
        e.ac_index = e.autocomplete.iter().position(|n| n == "TAN").unwrap();
        assert!(e.accept_autocomplete());
        assert_eq!(e.text, "=TAN(");
    }

    #[test]
    fn call_at_caret_finds_the_innermost_call_and_its_top_level_arguments() {
        let at = |text: &str, caret: usize| {
            let mut e = EditState::new(1, 0, CellRef::new(0, 0), text.into(), true, false);
            e.caret = caret;
            e.call_at_caret().map(|c| (c.name, c.start, c.end, c.args))
        };
        let strings = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(at("=ROUND(PI(),2)+1", 9), Some(("PI".into(), 7, 11, vec![])));
        assert_eq!(at("=ROUND(PI(),2)+1", 12), Some(("ROUND".into(), 1, 14, strings(&["PI()", "2"]))));
        assert_eq!(at("=sum(\"a)\",{1,2})", 6), Some(("SUM".into(), 1, 16, strings(&["\"a)\"", "{1,2}"]))));
        assert_eq!(at("=vlookup", 8), Some(("VLOOKUP".into(), 1, 8, vec![])));
        assert_eq!(at("=A1+(A2", 7), None);
        assert_eq!(at("plain", 5), None);
    }

    #[test]
    fn point_mode() {
        let mut e = EditState::new(1, 0, CellRef::new(0, 0), "=SUM(".into(), true, false);
        assert!(e.can_point());
        e.insert_ref("A1");
        assert_eq!(e.text, "=SUM(A1");
        e.insert_ref("A2");
        assert_eq!(e.text, "=SUM(A2");
        e.text.push(':');
        e.caret += 1;
        e.point = None;
        assert!(e.can_point());
        let e2 = EditState::new(1, 0, CellRef::new(0, 0), "hello".into(), true, false);
        assert!(!e2.can_point());
    }

    #[test]
    fn autosum_points_and_selects_its_proposed_range() {
        // #1834: Excel leaves AutoSum's range ready to be replaced by pointing or typing.
        let mut e = EditState::new(1, 0, CellRef::new(3, 0), "=SUM(A1:A3)".into(), true, false);
        e.point_last_argument();
        assert!(e.can_point());
        assert_eq!((e.caret, e.select_from, e.point), (10, Some(5), Some((5, 10))));
        assert_eq!(e.point_cell, Some(CellRef::new(0, 0)), "arrow keys move from the range's first cell");
        e.insert_ref("A2");
        assert_eq!(e.text, "=SUM(A2)");
        // No proposal: the caret waits between the parentheses.
        let mut e = EditState::new(1, 0, CellRef::new(3, 0), "=SUMA()".into(), true, false);
        e.point_last_argument();
        assert!(e.can_point());
        assert_eq!((e.caret, e.select_from, e.point), (6, None, None));
        e.insert_ref("B2");
        assert_eq!(e.text, "=SUMA(B2)");
        // Text without a closing call is left alone.
        let mut e = EditState::new(1, 0, CellRef::new(3, 0), "=SUM(".into(), true, false);
        e.point_last_argument();
        assert_eq!((e.caret, e.point), (5, None));
    }

    #[test]
    fn a_pasted_name_replaces_the_selected_text() {
        let mut e = EditState::new(1, 0, CellRef::new(0, 0), "=OldName+1".into(), false, false);
        e.sync_caret = false;
        (e.anchor, e.caret) = (8, 1);
        e.autocomplete = vec!["SUM".into()];
        e.insert_at_caret("Sales");
        assert_eq!((e.text.as_str(), e.caret, e.anchor), ("=Sales+1", 6, 6));
        assert!(e.autocomplete.is_empty(), "the earlier function suggestion is gone");
        // Nothing selected: the name goes in at the caret.
        e.sync_caret = false;
        e.insert_at_caret("Rate");
        assert_eq!((e.text.as_str(), e.caret), ("=SalesRate+1", 10));
    }

    #[test]
    fn autocomplete_and_hints() {
        let names: Vec<String> = ["SUM", "SUMIF", "SUMPRODUCT", "AVERAGE"].iter().map(|s| s.to_string()).collect();
        let mut e = EditState::new(1, 0, CellRef::new(0, 0), "=su".into(), true, false);
        e.update_autocomplete(&names);
        assert_eq!(e.autocomplete.len(), 3);
        assert!(e.accept_autocomplete());
        assert_eq!(e.text, "=SUM(");
        let e = EditState::new(1, 0, CellRef::new(0, 0), "=IF(A1>0,SUM(B1,".into(), true, false);
        assert_eq!(e.current_function(), Some(("SUM".into(), 1)));
    }

    #[test]
    fn ref_spans() {
        let r = formula_refs("=A1+B2:C3*a1+Sheet2!D4");
        assert_eq!(r.len(), 4);
        assert_eq!(r[0].4, r[2].4); // A1 and a1 share a colour
        assert_eq!(r[1].2.a1(), "B2:C3");
        assert_eq!(r[3].3.as_deref(), Some("Sheet2"));
    }

    #[test]
    fn refs_are_outlined_on_their_own_sheet_only() {
        // Pointing at Sheet2 while the edit started on Sheet1: `A1` stays on Sheet1, `Sheet2!B2` shows on Sheet2.
        assert!(ref_is_on_sheet(None, "Sheet1", "Sheet1"));
        assert!(!ref_is_on_sheet(None, "Sheet1", "Sheet2"));
        assert!(ref_is_on_sheet(Some("Sheet2"), "Sheet1", "Sheet2"));
        assert!(!ref_is_on_sheet(Some("Sheet2"), "Sheet1", "Sheet1"));
        assert!(ref_is_on_sheet(Some("sheet2"), "Sheet1", "Sheet2"), "sheet names compare ignoring case");
    }

    fn cities() -> Vec<String> {
        ["Dubai - United Arab Emirates", "Paris - France", "London - United Kingdom", "Boston - United States", "Los Angeles - United States"]
            .iter()
            .map(|s| s.to_string())
            .collect()
    }

    fn typed(text: &str) -> EditState {
        let mut e = EditState::new(1, 0, CellRef::new(0, 0), text.into(), true, false);
        e.set_list_items(cities(), true);
        e
    }

    #[test]
    fn list_search_filters_as_typed_and_picks_the_first_match() {
        let mut e = typed("u");
        assert!(e.list_open());
        e.text = "United".into();
        e.update_list();
        assert_eq!(e.list.as_ref().map(|l| l.matches.clone()), Some(vec![0, 2, 3, 4]));
        assert_eq!(e.list_choice(), Some("Dubai - United Arab Emirates"));
        e.text = "united st".into();
        e.update_list();
        assert_eq!(e.list_choice(), Some("Boston - United States"));
        e.list_step(true);
        assert_eq!(e.list_choice(), Some("Los Angeles - United States"));
        e.list_step(true);
        assert_eq!(e.list_choice(), Some("Boston - United States"), "the highlight wraps");
        e.list_step(false);
        assert_eq!(e.list_choice(), Some("Los Angeles - United States"));
    }

    #[test]
    fn list_search_hides_without_matches_formulas_or_text() {
        assert!(!typed("Tokyo").list_open());
        assert!(!typed("=A1").list_open());
        assert!(!typed("  ").list_open());
        assert_eq!(typed("Tokyo").list_choice(), None);
    }

    #[test]
    fn list_search_escape_closes_until_the_text_changes() {
        let mut e = typed("Par");
        e.close_list();
        assert!(!e.list_open());
        assert_eq!(e.list_choice(), None, "a closed list commits the typed text");
        e.text = "Pari".into();
        e.update_list();
        assert_eq!(e.list_choice(), Some("Paris - France"));
    }

    #[test]
    fn list_search_prefers_an_exact_entry() {
        let mut e = EditState::new(1, 0, CellRef::new(0, 0), "paris".into(), true, false);
        e.set_list_items(vec!["Paris - France".into(), "Paris".into()], true);
        assert_eq!(e.list_choice(), Some("Paris"));
    }

    #[test]
    fn list_search_waits_for_a_change_when_editing_an_existing_value() {
        let mut e = EditState::new(1, 0, CellRef::new(0, 0), "Paris - France".into(), false, false);
        e.set_list_items(cities(), false);
        assert!(!e.list_open(), "F2 doesn't pop the list up");
        e.text = "Paris".into();
        e.update_list();
        assert!(e.list_open());
    }

    #[test]
    fn list_search_keeps_the_highlight_in_view() {
        let items: Vec<String> = (0..20).map(|i| format!("Item {i}")).collect();
        let mut e = EditState::new(1, 0, CellRef::new(0, 0), "item".into(), true, false);
        e.set_list_items(items, true);
        for _ in 0..10 {
            e.list_step(true);
        }
        let l = e.list.as_ref().map(|l| (l.index, l.top)).unwrap_or_default();
        assert_eq!(l, (10, 10 + 1 - ListSearch::VISIBLE));
        e.list_step(false);
        e.list_step(false);
        e.list_step(false);
        e.list_step(false);
        e.list_step(false);
        e.list_step(false);
        e.list_step(false);
        let l = e.list.as_ref().map(|l| (l.index, l.top)).unwrap_or_default();
        assert_eq!(l, (3, 3));
    }

    #[test]
    fn list_search_keeps_list_order_when_the_exact_entry_is_past_the_cap() {
        let cap = gridcraft_engine::cmd::data::LIST_MATCH_CAP;
        let mut items: Vec<String> = (0..cap + 5).map(|i| format!("Item {i}")).collect();
        items.push("Item".into());
        let mut e = EditState::new(1, 0, CellRef::new(0, 0), "item".into(), true, false);
        e.set_list_items(items, true);
        let (matches, index) = e.list.as_ref().map(|l| (l.matches.clone(), l.index)).unwrap_or_default();
        assert_eq!(matches, (0..cap).collect::<Vec<_>>(), "the first `cap` matches, in list order");
        assert_eq!(index, 0, "the first match stays highlighted");
        assert_eq!(e.list_choice(), Some("Item 0"));
    }

    #[test]
    fn list_search_highlights_an_exact_entry_within_the_cap() {
        let items: Vec<String> = (0..20).map(|i| format!("Item {i}")).chain(["Item".to_string()]).collect();
        let mut e = EditState::new(1, 0, CellRef::new(0, 0), "item".into(), true, false);
        e.set_list_items(items, true);
        let (index, top) = e.list.as_ref().map(|l| (l.index, l.top)).unwrap_or_default();
        assert_eq!(index, 20);
        assert_eq!(top, 21 - ListSearch::VISIBLE, "scrolled into view");
        assert_eq!(e.list_choice(), Some("Item"));
    }

    #[test]
    fn whole_row_and_column_ref_spans() {
        let refs = formula_refs("=SUM(C:C,4:6,$D:$E,Sheet2!7:8)");
        assert_eq!(refs.len(), 4);
        assert_eq!(refs[0].2.a1(), "C:C");
        assert_eq!(refs[1].2.a1(), "4:6");
        assert_eq!(refs[2].2.a1(), "D:E");
        assert_eq!(refs[3].2.a1(), "7:8");
        assert_eq!(refs[3].3.as_deref(), Some("Sheet2"));
    }

    #[test]
    fn inserting_a_union_keeps_each_reference_separately_pointed() {
        let mut edit = EditState::new(1, 0, CellRef::new(0, 0), "=SUM(".into(), true, false);
        edit.insert_ref("C:C");
        edit.append_ref("E:E");
        assert_eq!(edit.text, "=SUM(C:C,E:E");
        assert_eq!(formula_refs(&edit.text).iter().map(|r| r.2.a1()).collect::<Vec<_>>(), ["C:C", "E:E"]);
        assert_eq!(edit.point, Some((9, 12)));
        assert!(edit.can_point());
    }
}
