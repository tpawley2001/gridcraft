//! Reading the HTML flavour of the system clipboard on paste.
//!
//! Spreadsheets put an HTML table on the clipboard next to the tab-separated text. The text holds
//! what each cell *shows* ("Rp10,000.00"), which en-US input parsing can't always turn back into a
//! number. The HTML of the common sources also carries the underlying number as a cell attribute:
//! `x:num="10000"` (Excel, Excel for the web) and `sdval="10000"` (LibreOffice Calc). Paste uses
//! it to keep such cells numeric (#257). Only the table structure, the cell text and these two
//! attributes are read; everything else in the markup is ignored.

/// Largest clipboard HTML we look at; past this the paste uses the plain text alone.
const MAX_HTML: usize = 16 * 1024 * 1024;
/// Widest `colspan` honoured (the sheet's column count).
const MAX_SPAN: usize = gridcraft_core::MAX_COLS as usize;
/// Tallest `rowspan` honoured (the sheet's row count).
const MAX_ROW_SPAN: usize = gridcraft_core::MAX_ROWS as usize;
/// Most cells, span placeholders included, one paste reads from the HTML. Past it the rest of the
/// table is ignored: the HTML only refines cells of the tab-separated text, which stays the source.
const MAX_HTML_CELLS: usize = 1_000_000;
/// Stands for a `<br>` in a cell's raw text until [`decode`] turns it into a line feed: a
/// noncharacter, which pages don't contain (and which a numeric entity can't smuggle in).
const BREAK: char = '\u{FFFF}';

/// One table cell: its visible text, the number the source recorded for it, if any, whether it
/// is a header cell (`<th>`), and its link.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct HtmlCell {
    pub text: String,
    pub num: Option<f64>,
    pub header: bool,
    /// The first `<a href>` in the cell and its `title`, character references decoded. The href
    /// keeps its inner whitespace (a sheet name may hold two spaces) and is trimmed at its ends;
    /// the title is whitespace-collapsed like cell text. Paste ignores it.
    pub link: Option<(String, Option<String>)>,
}

/// The cells of the first table in `html`, row by row, read no further than `max_rows` rows of
/// `max_cols` cells (the pasted text's shape, itself clamped to the sheet) and [`MAX_HTML_CELLS`]
/// in all. A cell spanning columns is followed by empty cells, and a column covered by a `rowspan`
/// from above holds an empty cell, so positions line up with the tab-separated text. Empty when
/// there is no table. A table nested in a cell is left out: the outer table is the clipboard grid,
/// and its cells and rows after the nested table are still read.
pub(crate) fn table_cells(html: &str, max_rows: usize, max_cols: usize) -> Vec<Vec<HtmlCell>> {
    read_tables(html, max_rows, max_cols, false)
}

/// The cells of the first table of a web page opened as a workbook, as [`table_cells`] reads them
/// with the sheet's extent as the limit, except that the rows of a table nested in a cell follow
/// the outer row that holds it as rows of their own.
pub(crate) fn page_cells(html: &str) -> Vec<Vec<HtmlCell>> {
    read_tables(html, MAX_ROW_SPAN, MAX_SPAN, true)
}

/// Deepest table nesting followed; a `<table>` deeper than this is ignored with all its cells.
const MAX_TABLE_DEPTH: usize = 32;

/// One open table: its grid and its cell whose closing tag hasn't been seen yet.
struct Frame {
    grid: Grid,
    cell: Option<OpenCell>,
}

/// The innermost open table.
fn top<'a>(outer: &'a mut Frame, inner: &'a mut [Frame]) -> &'a mut Frame {
    match inner.last_mut() {
        Some(f) => f,
        None => outer,
    }
}

/// Reads the first table. A nested table's tags act on its own cells and rows only; its rows go
/// after the outer row that holds it when `keep_inner`, and are dropped otherwise.
fn read_tables(html: &str, max_rows: usize, max_cols: usize, keep_inner: bool) -> Vec<Vec<HtmlCell>> {
    let mut outer = Frame { grid: Grid::new(max_rows, max_cols), cell: None };
    if html.len() > MAX_HTML {
        return outer.grid.rows;
    }
    // Tables nested in the outer one, innermost last, and `<table>`s past the depth limit.
    let mut inner: Vec<Frame> = Vec::new();
    let mut ignored = 0usize;
    let mut in_table = false;
    let mut rest = html;
    while !rest.is_empty() && !outer.grid.full && !(keep_inner && inner.last().is_some_and(|f| f.grid.full)) {
        let frame = top(&mut outer, &mut inner);
        let Some(lt) = rest.find('<') else {
            if let Some(c) = frame.cell.as_mut() {
                c.cell.text.push_str(rest);
            }
            break;
        };
        if let Some(c) = frame.cell.as_mut() {
            c.cell.text.push_str(rest.get(..lt).unwrap_or_default());
        }
        rest = rest.get(lt..).unwrap_or_default();
        if let Some(after) = rest.strip_prefix("<!--") {
            rest = after.find("-->").and_then(|e| after.get(e + 3..)).unwrap_or_default();
            continue;
        }
        let Some(gt) = tag_end(rest) else { break };
        let tag = rest.get(1..gt).unwrap_or_default();
        rest = rest.get(gt + 1..).unwrap_or_default();
        let closing = tag.starts_with('/');
        let body = tag.trim_start_matches('/');
        let name_end = body.find(|c: char| c.is_whitespace() || c == '/').unwrap_or(body.len());
        let name = body.get(..name_end).unwrap_or_default().to_ascii_lowercase();
        let attrs = body.get(name_end..).unwrap_or_default();
        if ignored > 0 && !matches!(name.as_str(), "table" | "style" | "script") {
            continue;
        }
        if name == "table" && !closing {
            if !in_table {
                in_table = true;
            } else if ignored > 0 || inner.len() >= MAX_TABLE_DEPTH {
                ignored += 1;
            } else {
                // A nested table: kept, its cells share what is left of the cell budget;
                // dropped, it reads nothing.
                let (rows, cols, budget) = if keep_inner { (max_rows, max_cols, top(&mut outer, &mut inner).grid.budget) } else { (0, 0, 0) };
                let mut nested = Grid::new(rows, cols);
                nested.budget = nested.budget.min(budget);
                inner.push(Frame { grid: nested, cell: None });
            }
            continue;
        }
        if name == "table" && ignored > 0 {
            ignored -= 1;
            continue;
        }
        if name == "table"
            && let Some(nested) = inner.pop()
        {
            close_nested(nested, top(&mut outer, &mut inner), keep_inner);
            continue;
        }
        let frame = top(&mut outer, &mut inner);
        let (grid, cell) = (&mut frame.grid, &mut frame.cell);
        match (name.as_str(), closing) {
            ("thead" | "tbody" | "tfoot", false) if in_table => {
                grid.finish(cell);
                grid.start_group(&name);
            }
            ("thead" | "tbody" | "tfoot", true) if in_table => {
                grid.finish(cell);
                grid.end_group(&name);
            }
            ("style" | "script", false) => {
                // Raw text: skip to the closing tag, so markup inside it closes nothing.
                let end = format!("</{name}");
                rest = find_ci(rest, &end).and_then(|i| rest.get(i..)).unwrap_or_default();
            }
            ("table", true) => {
                grid.finish(cell);
                grid.end_row();
                if !grid.rows.is_empty() {
                    break;
                }
                in_table = false;
            }
            ("tr", false) if in_table => {
                grid.finish(cell);
                grid.end_row();
                grid.start_row();
                grid.extra_rows = attr(attrs, "style").and_then(excel_row_span).map_or(0, |n| n - 1);
            }
            ("td" | "th", false) if in_table => {
                grid.finish(cell);
                let num = attr(attrs, "x:num").or_else(|| attr(attrs, "sdval")).and_then(|v| v.trim().parse::<f64>().ok()).filter(|n| n.is_finite());
                let colspan = span(attrs, "colspan", MAX_SPAN);
                let rowspan = row_span(attrs);
                *cell = Some(OpenCell { cell: HtmlCell { text: String::new(), num, header: name == "th", link: None }, colspan, rowspan });
            }
            ("a", false) => {
                if let Some(c) = cell.as_mut().filter(|c| c.cell.link.is_none())
                    && let Some(href) = attr(attrs, "href")
                {
                    let title = attr(attrs, "title").map(decode).filter(|t| !t.is_empty());
                    c.cell.link = Some((decode_entities(href).trim().to_string(), title));
                }
            }
            ("td" | "th", true) | ("tr", true) => grid.finish(cell),
            ("br", _) => {
                if let Some(c) = cell.as_mut() {
                    c.cell.text.push(BREAK);
                }
            }
            _ => {}
        }
    }
    // Tables the page leaves open end with it.
    while let Some(nested) = inner.pop() {
        close_nested(nested, top(&mut outer, &mut inner), keep_inner);
    }
    outer.grid.finish(&mut outer.cell);
    outer.grid.end_row();
    outer.grid.rows
}

/// Ends a nested table: when kept, its rows wait in `parent` for the end of the parent's current
/// row, and the cells it used come off the parent's budget.
fn close_nested(mut nested: Frame, parent: &mut Frame, keep: bool) {
    if !keep {
        return;
    }
    nested.grid.finish(&mut nested.cell);
    nested.grid.end_row();
    parent.grid.budget = parent.grid.budget.min(nested.grid.budget);
    parent.grid.full |= nested.grid.full;
    parent.grid.pending.append(&mut nested.grid.rows);
}

/// A `rowspan` attribute: 1 when missing or not a count, `usize::MAX` for `0` (the rest of the
/// row group, per the HTML table model), otherwise clamped to the sheet's row count.
fn row_span(attrs: &str) -> usize {
    match attr(attrs, "rowspan").and_then(|v| v.trim().parse::<usize>().ok()) {
        Some(0) => usize::MAX,
        n => n.unwrap_or(1).clamp(1, MAX_ROW_SPAN),
    }
}

/// The `mso-xlrowspan` count in a `<tr>`'s `style`: Excel writes a run of N blank rows as one
/// row styled `mso-xlrowspan:N`. Only a whole positive decimal count is read; one past `usize`
/// saturates (the row limit stops it).
fn excel_row_span(style: &str) -> Option<usize> {
    let value = style.split(';').find_map(|decl| {
        let (key, value) = decl.split_once(':')?;
        key.trim().eq_ignore_ascii_case("mso-xlrowspan").then(|| value.trim())
    })?;
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n = value.parse::<usize>().unwrap_or(usize::MAX);
    (n > 0).then_some(n)
}

/// A `colspan`/`rowspan` attribute: at least 1, at most `max` (the sheet's extent), so a hostile
/// "999999999999" is clamped before anything is expanded.
fn span(attrs: &str, name: &str, max: usize) -> usize {
    attr(attrs, name).and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(1).clamp(1, max)
}

/// A cell whose closing tag hasn't been seen yet.
struct OpenCell {
    cell: HtmlCell,
    colspan: usize,
    rowspan: usize,
}

/// The table being read, with its size limits.
struct Grid {
    rows: Vec<Vec<HtmlCell>>,
    max_rows: usize,
    max_cols: usize,
    /// Cells still allowed before the table is cut short.
    budget: usize,
    /// Per column: the row index (exclusive) down to which a `rowspan` from above covers it.
    covered_until: Vec<usize>,
    /// The row or cell budget ran out: nothing more is read.
    full: bool,
    /// Empty rows still to add after the current one (its `mso-xlrowspan` count less one).
    extra_rows: usize,
    /// The open row group (`thead`, `tbody`, `tfoot`); rows outside any are an implicit `tbody`.
    group: Option<&'static str>,
    /// Rows of tables nested in the current row, added after it when it ends.
    pending: Vec<Vec<HtmlCell>>,
}

impl Grid {
    fn new(max_rows: usize, max_cols: usize) -> Self {
        let max_rows = max_rows.min(MAX_ROW_SPAN);
        let max_cols = max_cols.min(MAX_SPAN);
        let budget = MAX_HTML_CELLS.min(max_rows.saturating_mul(max_cols));
        Grid { rows: Vec::new(), max_rows, max_cols, budget, covered_until: Vec::new(), full: false, extra_rows: 0, group: None, pending: Vec::new() }
    }

    /// Ends the current row: adds the rows of the tables nested in it, then the empty rows its
    /// `mso-xlrowspan` stands for, up to the row limit. A `rowspan` reaching past the current row
    /// still covers the same rows of this table, so it moves down past the nested rows.
    fn end_row(&mut self) {
        if !self.pending.is_empty() {
            let room = self.max_rows.saturating_sub(self.rows.len());
            if self.pending.len() > room {
                self.pending.truncate(room);
                self.full = true;
            }
            let (next, added) = (self.rows.len(), self.pending.len());
            for u in self.covered_until.iter_mut().filter(|u| **u > next) {
                *u = u.saturating_add(added);
            }
            self.rows.append(&mut self.pending);
        }
        let extra = std::mem::take(&mut self.extra_rows);
        let room = self.max_rows.saturating_sub(self.rows.len());
        for _ in 0..extra.min(room) {
            self.rows.push(Vec::new());
        }
    }

    /// A `<thead>`, `<tbody>` or `<tfoot>` start tag: the open group ends and `kind` opens.
    fn start_group(&mut self, kind: &str) {
        self.covered_until.clear();
        self.group = group_kind(kind);
    }

    /// A group's closing tag ends the open group only when it is of that kind.
    fn end_group(&mut self, kind: &str) {
        if self.group.is_some() && self.group == group_kind(kind) {
            self.covered_until.clear();
            self.group = None;
        }
    }

    /// Opens a new row, or marks the grid full when the pasted text has no more rows.
    fn start_row(&mut self) {
        if self.group.is_none() {
            self.group = Some("tbody");
        }
        if self.rows.len() >= self.max_rows {
            self.full = true;
        } else {
            self.rows.push(Vec::new());
        }
    }

    /// Appends one cell to the current row; false when the row or the cell budget is used up.
    fn push(&mut self, cell: HtmlCell) -> bool {
        let Some(row) = self.rows.last_mut() else { return false };
        if row.len() >= self.max_cols {
            return false;
        }
        let Some(left) = self.budget.checked_sub(1) else {
            self.full = true;
            return false;
        };
        self.budget = left;
        row.push(cell);
        true
    }

    /// Closes the open cell (if any) into the current row, decoding its text: first past the
    /// columns a `rowspan` above still covers, then the cell, then a placeholder per extra column.
    fn finish(&mut self, open: &mut Option<OpenCell>) {
        let Some(OpenCell { mut cell, colspan, rowspan }) = open.take() else { return };
        if self.rows.is_empty() {
            self.start_row();
        }
        let Some(r) = self.rows.len().checked_sub(1) else { return };
        while self.covered_until.get(self.col()).is_some_and(|&until| until > r) {
            if !self.push(HtmlCell::default()) {
                return;
            }
        }
        let start = self.col();
        cell.text = decode(&cell.text);
        if !self.push(cell) {
            return;
        }
        for _ in 1..colspan {
            if !self.push(HtmlCell::default()) {
                break;
            }
        }
        if rowspan > 1 {
            let (end, until) = (self.col(), r.saturating_add(rowspan));
            if self.covered_until.len() < end {
                self.covered_until.resize(end, 0);
            }
            for u in self.covered_until.get_mut(start..end).into_iter().flatten() {
                *u = (*u).max(until);
            }
        }
    }

    /// The column the next cell of the current row lands in.
    fn col(&self) -> usize {
        self.rows.last().map_or(0, Vec::len)
    }
}

/// The static name of a row group tag.
fn group_kind(name: &str) -> Option<&'static str> {
    ["thead", "tbody", "tfoot"].into_iter().find(|k| *k == name)
}

/// Byte index of the `>` that closes the tag `rest` starts with; a `>` inside a quoted attribute
/// value (an inline `mso-number-format` condition such as `[>=1000]`) doesn't end it.
fn tag_end(rest: &str) -> Option<usize> {
    let mut quote: Option<char> = None;
    for (i, c) in rest.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(i),
            _ => {}
        }
    }
    None
}

/// Case-insensitive ASCII search.
fn find_ci(hay: &str, needle: &str) -> Option<usize> {
    let (h, n) = (hay.as_bytes(), needle.as_bytes());
    if n.is_empty() || h.len() < n.len() {
        return None;
    }
    (0..=h.len() - n.len()).find(|&i| h.get(i..i + n.len()).is_some_and(|w| w.eq_ignore_ascii_case(n)))
}

/// The value of attribute `name` in a tag's attribute text (quoted or bare). A bare attribute
/// without `=` has no value.
fn attr<'a>(attrs: &'a str, name: &str) -> Option<&'a str> {
    let mut s = attrs;
    loop {
        s = s.trim_start_matches(|c: char| c.is_whitespace() || c == '/');
        if s.is_empty() {
            return None;
        }
        let key_end = s.find(|c: char| c.is_whitespace() || c == '=' || c == '/').unwrap_or(s.len());
        let key = s.get(..key_end).unwrap_or_default();
        s = s.get(key_end..).unwrap_or_default().trim_start();
        let mut value = None;
        if let Some(after) = s.strip_prefix('=') {
            let after = after.trim_start();
            let (v, next) = match after.chars().next() {
                Some(q @ ('"' | '\'')) => {
                    let inner = after.get(1..).unwrap_or_default();
                    let end = inner.find(q).unwrap_or(inner.len());
                    (inner.get(..end).unwrap_or_default(), inner.get(end + 1..).unwrap_or_default())
                }
                _ => {
                    let end = after.find(char::is_whitespace).unwrap_or(after.len());
                    (after.get(..end).unwrap_or_default(), after.get(end..).unwrap_or_default())
                }
            };
            value = Some(v);
            s = next;
        }
        if key.eq_ignore_ascii_case(name) {
            return value;
        }
        if key.is_empty() && value.is_none() {
            // Stray character (e.g. a lone '='): skip it so the loop always advances.
            let mut chars = s.chars();
            chars.next();
            s = chars.as_str();
        }
    }
}

/// A named reference is at most `&` + 10 chars + `;`, so its semicolon is only looked for in the
/// first 12 bytes — and never in the remainder of the text (that turn re-scans per `&`, quadratic
/// when a paste holds many bare `&`). A numeric reference is read to the end of its digits.
const ENTITY_WINDOW: usize = 12;

/// HTML 4's Latin-1 named characters, U+00A0 to U+00FF in order.
const LATIN1: [&str; 96] = [
    "nbsp", "iexcl", "cent", "pound", "curren", "yen", "brvbar", "sect", "uml", "copy", "ordf", "laquo", "not", "shy", "reg", "macr", "deg",
    "plusmn", "sup2", "sup3", "acute", "micro", "para", "middot", "cedil", "sup1", "ordm", "raquo", "frac14", "frac12", "frac34", "iquest", "Agrave",
    "Aacute", "Acirc", "Atilde", "Auml", "Aring", "AElig", "Ccedil", "Egrave", "Eacute", "Ecirc", "Euml", "Igrave", "Iacute", "Icirc", "Iuml", "ETH",
    "Ntilde", "Ograve", "Oacute", "Ocirc", "Otilde", "Ouml", "times", "Oslash", "Ugrave", "Uacute", "Ucirc", "Uuml", "Yacute", "THORN", "szlig",
    "agrave", "aacute", "acirc", "atilde", "auml", "aring", "aelig", "ccedil", "egrave", "eacute", "ecirc", "euml", "igrave", "iacute", "icirc",
    "iuml", "eth", "ntilde", "ograve", "oacute", "ocirc", "otilde", "ouml", "divide", "oslash", "ugrave", "uacute", "ucirc", "uuml", "yacute",
    "thorn", "yuml",
];

/// HTML 4's Greek letters: lower case U+03B1 to U+03C9 in order (final sigma before sigma).
const GREEK_LOWER: [&str; 25] = [
    "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu", "xi", "omicron", "pi", "rho",
    "sigmaf", "sigma", "tau", "upsilon", "phi", "chi", "psi", "omega",
];

/// The capitals, U+0391 to U+03A9; U+03A2 is unassigned (there is no capital final sigma).
const GREEK_UPPER: [&str; 25] = [
    "Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta", "Theta", "Iota", "Kappa", "Lambda", "Mu", "Nu", "Xi", "Omicron", "Pi", "Rho", "",
    "Sigma", "Tau", "Upsilon", "Phi", "Chi", "Psi", "Omega",
];

/// A Greek letter's named reference (`alpha`, `Omega`).
fn greek(name: &str) -> Option<char> {
    if name.is_empty() {
        return None;
    }
    let (table, base) = if name.starts_with(|c: char| c.is_ascii_uppercase()) { (&GREEK_UPPER, 0x391) } else { (&GREEK_LOWER, 0x3B1) };
    let i = table.iter().position(|&n| n == name)?;
    char::from_u32(base + u32::try_from(i).ok()?)
}

/// The character a named reference stands for (case-sensitive, as in HTML).
fn named(name: &str) -> Option<char> {
    let c = match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "euro" => '\u{20AC}',
        "ndash" => '\u{2013}',
        "mdash" => '\u{2014}',
        "lsquo" => '\u{2018}',
        "rsquo" => '\u{2019}',
        "sbquo" => '\u{201A}',
        "ldquo" => '\u{201C}',
        "rdquo" => '\u{201D}',
        "bdquo" => '\u{201E}',
        "hellip" => '\u{2026}',
        "bull" => '\u{2022}',
        "trade" => '\u{2122}',
        "dagger" => '\u{2020}',
        "Dagger" => '\u{2021}',
        "permil" => '\u{2030}',
        "lsaquo" => '\u{2039}',
        "rsaquo" => '\u{203A}',
        _ => {
            if let Some(c) = greek(name) {
                return Some(c);
            }
            let i = LATIN1.iter().position(|&n| n == name)?;
            return char::from_u32(0xA0 + u32::try_from(i).ok()?);
        }
    };
    Some(c)
}

/// The reference `rest` starts with (`rest` begins with `&`): the character and the byte length
/// of the reference, `;` included. `None` when it isn't one we know, so it stays as written.
fn reference(rest: &str) -> Option<(char, usize)> {
    let bytes = rest.as_bytes();
    if bytes.get(1) == Some(&b'#') {
        let hex = matches!(bytes.get(2), Some(b'x' | b'X'));
        let start = if hex { 3 } else { 2 };
        let digits = bytes.get(start..)?.iter().take_while(|b| if hex { b.is_ascii_hexdigit() } else { b.is_ascii_digit() }).count();
        let end = start.checked_add(digits)?;
        if digits == 0 || bytes.get(end) != Some(&b';') {
            return None;
        }
        let text = rest.get(start..end)?.trim_start_matches('0');
        // Past 0x10FFFF in either base: no character, and the parse can't overflow.
        if text.len() > if hex { 6 } else { 7 } {
            return None;
        }
        let n = if text.is_empty() { 0 } else { u32::from_str_radix(text, if hex { 16 } else { 10 }).ok()? };
        let c = char::from_u32(n).filter(|&c| c != BREAK)?;
        return Some((c, end + 1));
    }
    // Bytes, not a `&str` slice: the window may end inside a multibyte character.
    let window = bytes.get(1..ENTITY_WINDOW.min(bytes.len()))?;
    let semi = window.iter().position(|&b| b == b';')?.checked_add(1)?;
    let c = named(rest.get(1..semi)?)?;
    Some((c, semi + 1))
}

/// Character references decoded, everything else (whitespace included) kept as written.
pub(crate) fn decode_entities(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(amp) = rest.find('&') {
        out.push_str(rest.get(..amp).unwrap_or_default());
        rest = rest.get(amp..).unwrap_or_default();
        match reference(rest) {
            Some((c, len)) => {
                out.push(c);
                rest = rest.get(len..).unwrap_or_default();
            }
            None => {
                out.push('&');
                rest = rest.get(1..).unwrap_or_default();
            }
        }
    }
    out.push_str(rest);
    out
}

/// HTML text to plain text: entities decoded, whitespace runs collapsed to one space, each
/// `<br>` a line feed (the layout whitespace around it dropped), trimmed. The text only serves to match a cell with the tab-separated text.
fn decode(raw: &str) -> String {
    let out = decode_entities(raw);
    let mut text = String::with_capacity(out.len());
    let (mut space, mut breaks) = (false, 0usize);
    for c in out.chars() {
        if c == BREAK {
            breaks += 1;
            continue;
        }
        // HTML's inter-element whitespace is ASCII only: U+00A0, U+202F, U+2009, U+2007… are text.
        if c.is_ascii_whitespace() {
            space = true;
            continue;
        }
        if !text.is_empty() {
            if breaks > 0 {
                text.extend(std::iter::repeat_n('\n', breaks));
            } else if space {
                text.push(' ');
            }
        }
        (space, breaks) = (false, 0);
        text.push(c);
    }
    text
}

/// Same-looking text: non-breaking spaces and line feeds as spaces, whitespace runs collapsed, trimmed.
pub(crate) fn normalized(s: &str) -> String {
    s.replace('\u{a0}', " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A number format that shows `n` exactly as `shown` ("Rp10,000.00" for 10000 →
/// `"Rp"#,##0.00`), inferred from the text around the digits. `None` unless the format renders
/// `shown` back character for character.
pub(crate) fn format_for(shown: &str, n: f64) -> Option<String> {
    let shown = normalized(shown);
    let start = shown.find(|c: char| c.is_ascii_digit())?;
    let end = shown.rfind(|c: char| c.is_ascii_digit()).map(|i| i + 1)?;
    let core = shown.get(start..end)?;
    let mut prefix = shown.get(..start)?.to_string();
    let suffix = shown.get(end..)?;
    if core.chars().any(|c| !(c.is_ascii_digit() || c == ',' || c == '.')) {
        return None;
    }
    if n < 0.0 {
        // A one-section format shows the minus sign itself, in front of everything.
        prefix = prefix.strip_prefix('-')?.to_string();
    }
    let decimals = core.split_once('.').map_or(0, |(_, f)| f.len());
    let mut code = String::new();
    let quote = |s: &str| if s.is_empty() { String::new() } else { format!("\"{}\"", s.replace('"', "")) };
    code.push_str(&quote(&prefix));
    code.push_str(if core.contains(',') { "#,##0" } else { "0" });
    if decimals > 0 {
        code.push('.');
        code.push_str(&"0".repeat(decimals.min(30)));
    }
    code.push_str(&quote(suffix));
    let rendered = gridcraft_numfmt::text_function(&gridcraft_core::Value::number(n), &code, gridcraft_core::date::DateSystem::D1900).ok()?;
    (normalized(&rendered) == shown).then_some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_excel_and_libreoffice_cell_values() {
        let excel = r#"<html><head><style>td{mso-number-format:General}</style></head><body><table>
            <!--StartFragment--><tr height=20><td class=xl65 x:num="10000">Rp10,000.00</td><td x:str>Name</td></tr>
            <tr><td colspan=2 x:num="2.5">2.50 &amp; up</td><td>x</td></tr><!--EndFragment--></table></body></html>"#;
        let rows = table_cells(excel, 2, 3);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0][0], HtmlCell { text: "Rp10,000.00".into(), num: Some(10000.0), ..HtmlCell::default() });
        assert_eq!(rows[0][1], HtmlCell { text: "Name".into(), num: None, ..HtmlCell::default() });
        assert_eq!(rows[1].len(), 3, "colspan keeps the next cell in its column");
        assert_eq!(rows[1][0].text, "2.50 & up");
        assert_eq!(rows[1][2].text, "x");

        let calc = r#"<table cellspacing="0" border="0"><colgroup width="85"></colgroup><tr>
            <td height="17" align="right" sdval="10000" sdnum="1033;0;[$Rp-421]#,##0.00"><font face="Liberation Sans">Rp10,000.00</font></td></tr></table>"#;
        assert_eq!(table_cells(calc, 1, 1), vec![vec![HtmlCell { text: "Rp10,000.00".into(), num: Some(10000.0), ..HtmlCell::default() }]]);

        let quoted_gt = r#"<table><tr><td style='mso-number-format:"\[>=1000\]0"' x:num="1500">1500</td></tr></table>"#;
        assert_eq!(table_cells(quoted_gt, 1, 1), vec![vec![HtmlCell { text: "1500".into(), num: Some(1500.0), ..HtmlCell::default() }]]);
    }

    #[test]
    fn entities_recognized_only_within_the_twelve_byte_window() {
        // The window never scans the rest of the text for a semicolon: a bare '&' followed by
        // long plain text stays a bare '&', and one '&' after another is linear.
        assert_eq!(decode("a&amplifier; b"), "a&amplifier; b");
        assert_eq!(decode("&ampampampampAMP;"), "&ampampampampAMP;");
        // Inside the window the usual forms still decode, and a trailing bare '&' too.
        assert_eq!(decode("&#38;"), "&");
        assert_eq!(decode("&#x266A;"), "\u{266A}");
        assert_eq!(decode("a&amp;b&nbsp;c"), "a&b\u{a0}c");
        assert_eq!(decode("amp&"), "amp&");
    }

    #[test]
    fn greek_names_decode_and_only_ascii_whitespace_folds() {
        assert_eq!(decode_entities("&alpha;&sigmaf;&sigma;&omega;&Alpha;&Sigma;&Omega;"), "\u{3b1}\u{3c2}\u{3c3}\u{3c9}\u{391}\u{3a3}\u{3a9}");
        assert_eq!(decode_entities("&ALPHA; &Sigmaf; &alphay;"), "&ALPHA; &Sigmaf; &alphay;");
        assert_eq!(decode("1\u{202f}000\u{2009}x\u{2007}y \t\n z&nbsp;w"), "1\u{202f}000\u{2009}x\u{2007}y z\u{a0}w");
    }

    #[test]
    fn named_and_numeric_references_decode_as_a_web_page_writes_them() {
        // HTML 4's Latin-1 names and the common typographic ones; unknown names stay as written.
        assert_eq!(decode_entities("&iexcl;&copy;&frac34;&Agrave;&eacute;&yuml;"), "\u{a1}\u{a9}\u{be}\u{c0}\u{e9}\u{ff}");
        assert_eq!(
            decode_entities("&euro;&ndash;&mdash;&hellip;&trade;&Dagger;&rsaquo;"),
            "\u{20ac}\u{2013}\u{2014}\u{2026}\u{2122}\u{2021}\u{203a}"
        );
        assert_eq!(decode_entities("&foo; &eacutex; &EACUTE;"), "&foo; &eacutex; &EACUTE;");
        // The window ends inside a multibyte character: the reference before it still decodes.
        assert_eq!(decode_entities("Caf&eacute;\u{2615}\u{2615}"), "Caf\u{e9}\u{2615}\u{2615}");
        assert_eq!(decode_entities("&\u{2615}\u{2615}\u{2615}\u{2615};"), "&\u{2615}\u{2615}\u{2615}\u{2615};");
        // Numeric references read to the end of their digits, leading zeros of any length.
        assert_eq!(decode_entities("&#00000000049;&#x00000000041;"), "1A");
        for kept in ["&#12345678;", "&#x1100000;", "&#;", "&#x;", "&#49", "&#49 ;"] {
            assert_eq!(decode_entities(kept), kept);
        }
        // `decode_entities` keeps whitespace; `decode` collapses it.
        assert_eq!(decode_entities(" a  &amp;\n b "), " a  &\n b ");
        assert_eq!(decode(" a  &amp;\n b "), "a & b");
    }

    #[test]
    fn hostile_markup_does_not_panic() {
        for html in [
            "",
            "<",
            "<td",
            "<table><td x:num=>",
            "<table><tr><td colspan=999999999>a",
            "&#xFFFFFFFF;&",
            "<table><td x:num='1e999'>1</td>",
            "<!--",
            "<style>",
            "<table><table><td>",
            "<table><tr><td><table><tr><td colspan=99999 rowspan=0>a",
            "</table></table><table><td><table></table></table></table>",
        ] {
            let _ = table_cells(html, MAX_ROW_SPAN, MAX_SPAN);
            let _ = page_cells(html);
        }
        assert_eq!(table_cells("<table><td x:num='1e999'>1</td></table>", 1, 1)[0][0].num, None);
        assert!(table_cells("<table><tr><td colspan=999999999>a</td></tr></table>", 1, usize::MAX)[0].len() <= MAX_SPAN);
    }

    #[test]
    fn huge_spans_stay_within_the_cell_budget() {
        // #2171: 100,000 rows of `colspan=16384` once expanded to ~1.6 billion cells (OOM). Even
        // with the sheet's full extent as the limit, at most MAX_HTML_CELLS are materialized.
        let row = "<tr><td colspan=16384 rowspan=99999999999 x:num='1'>1</td><td colspan=4294967296>2</td></tr>";
        let html = format!("<table>{}</table>", row.repeat(100_000));
        let rows = table_cells(&html, usize::MAX, usize::MAX);
        let cells: usize = rows.iter().map(Vec::len).sum();
        assert!(cells <= MAX_HTML_CELLS, "{cells} cells");
        assert!(rows.iter().all(|r| r.len() <= MAX_SPAN));
        assert_eq!(rows[0].len(), MAX_SPAN, "the first span fills the sheet's width");
        assert_eq!(rows[0][0], HtmlCell { text: "1".into(), num: Some(1.0), ..HtmlCell::default() });

        // Bounded by the pasted text's shape, the same markup yields just that shape.
        let rows = table_cells(&html, 3, 2);
        assert_eq!(rows.iter().map(Vec::len).collect::<Vec<_>>(), [2, 2, 2]);
        assert_eq!(rows[0][0].num, Some(1.0));
        assert!(table_cells(&html, 0, 5).is_empty());
        assert!(table_cells(&html, 4, 0).iter().all(Vec::is_empty));
    }

    #[test]
    fn a_nested_table_keeps_the_outer_cells_after_it() {
        let texts = |rows: Vec<Vec<HtmlCell>>| rows.into_iter().map(|r| r.into_iter().map(|c| c.text).collect::<Vec<_>>()).collect::<Vec<_>>();
        let html = "<table><tr><td rowspan=2>Tall</td><td>Box<table><tr><td>In</td></tr><tr><td>In 2</td></tr></table>tail</td><td>x</td></tr>\
            <tr><td><script>'</table></tr>'</script>y</td></tr></table><table><tr><td>second</td></tr></table>";
        // Paste: the outer table is the grid, the nested one is left out.
        assert_eq!(texts(table_cells(html, 10, 5)), [vec!["Tall", "Boxtail", "x"], vec!["", "y"]]);
        // Open: the nested rows follow the row holding them; the rowspan still covers the next outer row.
        assert_eq!(texts(page_cells(html)), [vec!["Tall", "Boxtail", "x"], vec!["In"], vec!["In 2"], vec!["", "y"]]);
        // Nesting past the depth limit is ignored and doesn't swallow the outer table.
        let deep = format!(
            "<table><tr><td>a{}{}</td><td>b</td></tr><tr><td>c</td></tr></table>",
            "<table><tr><td>".repeat(1000),
            "</td></tr></table>".repeat(1000)
        );
        for rows in [table_cells(&deep, MAX_ROW_SPAN, MAX_SPAN), page_cells(&deep)] {
            assert_eq!(rows.first().map(|r| r.len()), Some(2));
            assert_eq!(rows.last().map(|r| r[0].text.as_str()), Some("c"));
        }
    }

    #[test]
    fn rowspan_keeps_later_rows_in_their_columns() {
        // A merged A1:A2 is one `rowspan=2` cell; row 2 omits it, and its text has an empty field there.
        let html = r#"<table><tr><td rowspan=2 colspan=2>Merged</td><td x:num="1">1</td></tr>
            <tr><td x:num="2">2</td></tr><tr><td x:num="3">3</td><td>c</td></tr></table>"#;
        let rows = table_cells(html, 3, 3);
        assert_eq!(rows.iter().map(Vec::len).collect::<Vec<_>>(), [3, 3, 2]);
        assert_eq!(rows[0][2].num, Some(1.0));
        assert_eq!((rows[1][0].clone(), rows[1][1].clone()), (HtmlCell::default(), HtmlCell::default()));
        assert_eq!(rows[1][2].num, Some(2.0));
        assert_eq!(rows[2][0].num, Some(3.0), "the span ends after its second row");
    }

    #[test]
    fn infers_a_format_that_shows_the_same_text() {
        assert_eq!(format_for("Rp10,000.00", 10000.0).as_deref(), Some("\"Rp\"#,##0.00"));
        assert_eq!(format_for("1 234 kr", 1234.0), None, "space grouping is not reproduced");
        assert_eq!(format_for("10.000,00 €", 10000.0), None, "comma decimals don't render back in en-US");
        assert_eq!(format_for("-Rp5", -5.0).as_deref(), Some("\"Rp\"0"));
        assert_eq!(format_for("12 EUR", 12.0).as_deref(), Some("0\" EUR\""));
    }
}
