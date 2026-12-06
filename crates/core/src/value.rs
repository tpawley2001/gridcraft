//! Cell values and Excel's coercion and comparison rules.

use std::cmp::Ordering;
use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

/// Excel's error values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CellError {
    Null,
    Div0,
    Value,
    Ref,
    Name,
    Num,
    NA,
    GettingData,
    Spill,
    Calc,
    /// A connection to an external source failed (IMAGE could not fetch its picture).
    Connect,
    /// Circular reference that could not be resolved (shown as 0 by Excel; we keep it explicit).
    Circ,
    /// A Python cell's code raised an error, or Python stopped.
    Python,
    /// A Python cell is waiting to run.
    Busy,
    /// A Python cell ran longer than the time limit.
    Timeout,
    /// Access is turned off: IMAGE has no picture fetcher, or Python can't run here (the
    /// workbook's content isn't enabled, or this build has no Python).
    Blocked,
}

impl CellError {
    pub const ALL: [CellError; 15] = [
        CellError::Null,
        CellError::Div0,
        CellError::Value,
        CellError::Ref,
        CellError::Name,
        CellError::Num,
        CellError::NA,
        CellError::GettingData,
        CellError::Spill,
        CellError::Calc,
        CellError::Connect,
        CellError::Python,
        CellError::Busy,
        CellError::Timeout,
        CellError::Blocked,
    ];
    pub fn as_str(&self) -> &'static str {
        match self {
            CellError::Null => "#NULL!",
            CellError::Div0 => "#DIV/0!",
            CellError::Value => "#VALUE!",
            CellError::Ref => "#REF!",
            CellError::Name => "#NAME?",
            CellError::Num => "#NUM!",
            CellError::NA => "#N/A",
            CellError::GettingData => "#GETTING_DATA",
            CellError::Spill => "#SPILL!",
            CellError::Calc => "#CALC!",
            CellError::Connect => "#CONNECT!",
            CellError::Circ => "#CIRC!",
            CellError::Python => "#PYTHON!",
            CellError::Busy => "#BUSY!",
            CellError::Timeout => "#TIMEOUT!",
            CellError::Blocked => "#BLOCKED!",
        }
    }
    /// `ERROR.TYPE` number. Microsoft documents 1 to 8; 9 (#SPILL!), 10 (#CONNECT!), 11 (#BLOCKED!)
    /// and 14 (#CALC!) are the numbers Excel returns. Microsoft documents no number for #PYTHON!, #BUSY! or
    /// #TIMEOUT!: 19, 20 and 21 are GridCraft's own choice, after the numbers Excel is known to use,
    /// and may change if Excel's numbers become known.
    pub fn code(&self) -> u32 {
        match self {
            CellError::Null => 1,
            CellError::Div0 => 2,
            CellError::Value => 3,
            CellError::Ref => 4,
            CellError::Name => 5,
            CellError::Num => 6,
            CellError::NA => 7,
            CellError::GettingData => 8,
            CellError::Spill => 9,
            CellError::Calc => 14,
            CellError::Connect => 10,
            CellError::Circ => 15,
            CellError::Blocked => 11,
            CellError::Python => 19,
            CellError::Busy => 20,
            CellError::Timeout => 21,
        }
    }
    pub fn parse(s: &str) -> Option<CellError> {
        let u = s.to_ascii_uppercase();
        CellError::ALL.iter().chain([CellError::Circ].iter()).find(|e| e.as_str() == u).copied()
    }
}

impl fmt::Display for CellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A 2-D array of values (row-major). Always at least 1×1.
///
/// Indexing assumes `data` holds `rows × cols` values. Loading doesn't check that (the fields are
/// public, so a file can say anything): whoever loads values from a file checks them with
/// [`Value::is_well_formed`] and repairs what fails (#2160).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Array {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<Value>,
    /// Which elements are the blank cells of a reference that an array function laid out
    /// (`TOCOL(A1:A5)`), row-major like `data`. Such an element holds `Value::Empty`: it is
    /// blank (ISBLANK, empty text to TEXTJOIN and CONCAT), computes and spills as 0, is not a
    /// number to COUNT, and COUNTA counts it, as in Excel. TRIMRANGE's blanks
    /// ([`Array::with_blanks_as_zero`]) hold 0 instead. `None` when there are none; an array built
    /// from this one by another operation drops the marks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blanks: Option<Vec<bool>>,
}

impl Array {
    pub fn new(rows: usize, cols: usize, data: Vec<Value>) -> Option<Array> {
        if rows == 0 || cols == 0 || rows.checked_mul(cols)? != data.len() {
            return None;
        }
        Some(Array { rows, cols, data, blanks: None })
    }
    pub fn filled(rows: usize, cols: usize, v: Value) -> Array {
        let (rows, cols) = (rows.max(1), cols.max(1));
        Array { rows, cols, data: vec![v; rows.saturating_mul(cols)], blanks: None }
    }
    pub fn scalar(v: Value) -> Array {
        Array { rows: 1, cols: 1, data: vec![v], blanks: None }
    }
    pub fn column(v: Vec<Value>) -> Array {
        if v.is_empty() {
            return Array::scalar(Value::Error(CellError::Calc));
        }
        Array { rows: v.len(), cols: 1, data: v, blanks: None }
    }
    pub fn row(v: Vec<Value>) -> Array {
        if v.is_empty() {
            return Array::scalar(Value::Error(CellError::Calc));
        }
        Array { rows: 1, cols: v.len(), data: v, blanks: None }
    }
    pub fn get(&self, r: usize, c: usize) -> Option<&Value> {
        if r >= self.rows || c >= self.cols {
            return None;
        }
        self.data.get(r * self.cols + c)
    }
    /// Excel's broadcasting read: a 1-row or 1-column array repeats along that axis; outside the
    /// array is `#N/A`.
    pub fn get_broadcast(&self, r: usize, c: usize) -> Value {
        let rr = if self.rows == 1 { 0 } else { r };
        let cc = if self.cols == 1 { 0 } else { c };
        self.get(rr, cc).cloned().unwrap_or(Value::Error(CellError::NA))
    }
    pub fn transpose(&self) -> Array {
        let mut data = Vec::with_capacity(self.data.len());
        for c in 0..self.cols {
            for r in 0..self.rows {
                data.push(self.get(r, c).cloned().unwrap_or(Value::Empty));
            }
        }
        Array { rows: self.cols, cols: self.rows, data, blanks: None }
    }
    pub fn iter(&self) -> impl Iterator<Item = &Value> {
        self.data.iter()
    }
    /// The elements that are numbers, leaving out the marked blanks of a reference (see
    /// [`Array::blanks`]).
    pub fn numbers(&self) -> impl Iterator<Item = &Value> {
        let marks = self.blanks.as_deref().unwrap_or(&[]);
        self.data.iter().enumerate().filter(move |(i, _)| !marks.get(*i).copied().unwrap_or(false)).map(|(_, v)| v)
    }
    /// Values with the blank cells of a reference as 0, each marked as such (see [`Array::blanks`]).
    pub fn with_blanks_as_zero(rows: usize, cols: usize, data: Vec<Value>) -> Option<Array> {
        let marks: Vec<bool> = data.iter().map(Value::is_empty).collect();
        let data = data.into_iter().map(Value::empty_to_zero).collect();
        let mut a = Array::new(rows, cols, data)?;
        a.blanks = marks.contains(&true).then_some(marks);
        Some(a)
    }
}

/// A cell value or an intermediate formula result.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(tag = "t", content = "v")]
pub enum Value {
    #[default]
    Empty,
    Number(f64),
    Text(Arc<str>),
    Bool(bool),
    Error(CellError),
    Array(Arc<Array>),
}

impl From<f64> for Value {
    fn from(v: f64) -> Self {
        Value::number(v)
    }
}
impl From<bool> for Value {
    fn from(v: bool) -> Self {
        Value::Bool(v)
    }
}
impl From<&str> for Value {
    fn from(v: &str) -> Self {
        Value::Text(Arc::from(v))
    }
}
impl From<String> for Value {
    fn from(v: String) -> Self {
        Value::Text(Arc::from(v))
    }
}
impl From<CellError> for Value {
    fn from(v: CellError) -> Self {
        Value::Error(v)
    }
}
impl From<Array> for Value {
    fn from(a: Array) -> Self {
        Value::Array(Arc::new(a))
    }
}

impl Value {
    /// Converts a blank cell to its numeric value when materializing a value array.
    pub fn empty_to_zero(self) -> Value {
        if matches!(self, Value::Empty) { Value::Number(0.0) } else { self }
    }

    /// Whether every array in this value, including arrays nested in another array's values, is
    /// at least 1×1 and holds exactly `rows × cols` values, as indexing assumes. Values built in
    /// code always are; values loaded from a file may not be (#2160). Walks without recursion,
    /// so a deeply nested value can't overflow the stack.
    pub fn is_well_formed(&self) -> bool {
        let mut pending = vec![self];
        while let Some(v) = pending.pop() {
            if let Value::Array(a) = v {
                if a.rows == 0 || a.cols == 0 || a.rows.checked_mul(a.cols) != Some(a.data.len()) {
                    return false;
                }
                pending.extend(a.data.iter().filter(|x| matches!(x, Value::Array(_))));
            }
        }
        true
    }

    /// A number, or `#NUM!` when it is NaN or infinite (Excel never stores those).
    pub fn number(v: f64) -> Value {
        if v.is_finite() { Value::Number(if v == 0.0 { 0.0 } else { v }) } else { Value::Error(CellError::Num) }
    }
    pub fn text(s: impl Into<Arc<str>>) -> Value {
        Value::Text(s.into())
    }
    pub fn is_empty(&self) -> bool {
        matches!(self, Value::Empty)
    }
    pub fn is_error(&self) -> bool {
        matches!(self, Value::Error(_))
    }
    pub fn is_number(&self) -> bool {
        matches!(self, Value::Number(_))
    }
    pub fn is_text(&self) -> bool {
        matches!(self, Value::Text(_))
    }
    pub fn as_error(&self) -> Option<CellError> {
        if let Value::Error(e) = self { Some(*e) } else { None }
    }
    pub fn as_f64(&self) -> Option<f64> {
        if let Value::Number(n) = self { Some(*n) } else { None }
    }
    pub fn as_text(&self) -> Option<&str> {
        if let Value::Text(t) = self { Some(t) } else { None }
    }
    /// Top-left element of an array, the value itself otherwise.
    pub fn scalar(&self) -> Value {
        match self {
            Value::Array(a) => a.data.first().cloned().unwrap_or(Value::Empty),
            v => v.clone(),
        }
    }

    /// Coercion to a number as arithmetic does it: empty = 0, TRUE = 1, numeric text parses
    /// (including dates, times, percentages and currency), other text = `#VALUE!`.
    pub fn to_number(&self) -> Result<f64, CellError> {
        self.to_number_in(crate::DateSystem::D1900)
    }
    /// [`Value::to_number`] with date text read in the given workbook date system.
    pub fn to_number_in(&self, sys: crate::DateSystem) -> Result<f64, CellError> {
        match self {
            Value::Empty => Ok(0.0),
            Value::Number(n) => Ok(*n),
            Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            Value::Text(t) => crate::parse::parse_number_text_in(t, sys).ok_or(CellError::Value),
            Value::Error(e) => Err(*e),
            Value::Array(a) => a.data.first().map(|v| v.to_number_in(sys)).unwrap_or(Ok(0.0)),
        }
    }
    /// Coercion to text as `&` does it.
    pub fn to_text(&self) -> Result<String, CellError> {
        match self {
            Value::Empty => Ok(String::new()),
            Value::Number(n) => Ok(number_to_text(*n)),
            Value::Bool(b) => Ok(if *b { "TRUE".into() } else { "FALSE".into() }),
            Value::Text(t) => Ok(t.to_string()),
            Value::Error(e) => Err(*e),
            Value::Array(a) => a.data.first().map(Value::to_text).unwrap_or(Ok(String::new())),
        }
    }
    /// Coercion to a boolean as `IF` does it.
    pub fn to_bool(&self) -> Result<bool, CellError> {
        match self {
            Value::Empty => Ok(false),
            Value::Number(n) => Ok(*n != 0.0),
            Value::Bool(b) => Ok(*b),
            Value::Text(t) => {
                if t.eq_ignore_ascii_case("TRUE") {
                    Ok(true)
                } else if t.eq_ignore_ascii_case("FALSE") {
                    Ok(false)
                } else {
                    Err(CellError::Value)
                }
            }
            Value::Error(e) => Err(*e),
            Value::Array(a) => a.data.first().map(Value::to_bool).unwrap_or(Ok(false)),
        }
    }
    /// Display text with General formatting (for logs, CSV and tests).
    pub fn display(&self) -> String {
        match self {
            Value::Error(e) => e.as_str().to_string(),
            v => v.to_text().unwrap_or_default(),
        }
    }
    /// Type rank for comparison and sorting: numbers < text < booleans < errors; empty sorts last.
    fn rank(&self) -> u8 {
        match self {
            Value::Number(_) => 0,
            Value::Text(_) => 1,
            Value::Bool(_) => 2,
            Value::Error(_) => 3,
            Value::Empty => 4,
            Value::Array(_) => 5,
        }
    }
}

/// Excel's comparison for `=`, `<`… operators. Text compares case-insensitively; empty acts as
/// 0, "" or FALSE depending on the other side. Errors are handled by the caller.
pub fn compare(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Empty, Value::Empty) => Ordering::Equal,
        (Value::Empty, Value::Number(n)) => compare_numbers(0.0, *n),
        (Value::Number(n), Value::Empty) => compare_numbers(*n, 0.0),
        (Value::Empty, Value::Text(t)) => "".cmp(&t.to_lowercase() as &str),
        (Value::Text(t), Value::Empty) => (t.to_lowercase() as String).as_str().cmp(""),
        (Value::Empty, Value::Bool(b)) => false.cmp(b),
        (Value::Bool(b), Value::Empty) => b.cmp(&false),
        (Value::Number(x), Value::Number(y)) => compare_numbers(*x, *y),
        (Value::Text(x), Value::Text(y)) => compare_text(x, y),
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        (Value::Error(x), Value::Error(y)) => x.code().cmp(&y.code()),
        _ => a.rank().cmp(&b.rank()),
    }
}

/// Compares numbers the way Excel does: both are rounded to 15 significant digits first, so binary
/// noise such as `0.1+0.2` versus `0.3` counts as equal.
pub fn compare_numbers(a: f64, b: f64) -> Ordering {
    fn round15(x: f64) -> f64 {
        if !x.is_finite() || x == 0.0 { x } else { format!("{x:.14e}").parse().unwrap_or(x) }
    }
    if a == b {
        return Ordering::Equal;
    }
    // Numbers further apart than the 15th digit can't round together, and rounding keeps their
    // order: skip the text round trip (this is on the sort and lookup hot path).
    if (a - b).abs() > a.abs().max(b.abs()) * 1e-13 {
        return a.partial_cmp(&b).unwrap_or(Ordering::Equal);
    }
    round15(a).partial_cmp(&round15(b)).unwrap_or(Ordering::Equal)
}

/// Case-insensitive text order in levels, as Excel's ("word sort") collation compares text:
/// 1. letters, digits and symbols alone: ASCII symbols first, then digits, then letters; case folded,
///    accents removed (`é` reads as `e`), `ß` as `ss`, `æ` as `ae`, `œ` as `oe`; hyphens, dashes,
///    apostrophes, Arabic marks, tatweel and invisible format characters skipped; Arabic-Indic
///    digits read as digits;
/// 2. letter by letter, the marks on each letter (none first, then acute, grave, circumflex,
///    diaeresis, ring… and Excel's Arabic mark order) and the digit script (ASCII, Arabic-Indic,
///    Extended Arabic-Indic);
/// 3. the skipped hyphens, dashes, apostrophes and format characters (`ab` < `a-b` < `a–b`).
///
/// Case never orders and only text equal at every level compares equal, so `"ß"="ss"` and
/// `"a"="A"` hold but `"a-c"="ac"` does not. Measured in Microsoft 365 Excel.
pub fn compare_text(a: &str, b: &str) -> Ordering {
    let primary = |s| units(s).filter_map(|u| if let Unit::Base(w, _, _) = u { Some(w) } else { None });
    primary(a).cmp(primary(b)).then_with(|| secondary_weights(a).cmp(secondary_weights(b))).then_with(|| tie_breaks(a).cmp(tie_breaks(b)))
}

/// Case-insensitive equality with Excel's expanding compare (`=`, XLOOKUP, XMATCH, the COUNTIF
/// family, UNIQUE): text equal under [`compare_text`], so `"ß"="ss"`, `"æ"="AE"`, `"ﬁ"="fi"` and
/// `"ǆ"="dž"` hold, while `"ſ"="s"` does not. Measured in Microsoft 365 Excel.
pub fn text_eq_expanding(a: &str, b: &str) -> bool {
    compare_text(a, b) == Ordering::Equal
}

/// A key equal for two texts exactly when [`text_eq_expanding`] holds, for hashing (UNIQUE).
pub fn text_key_expanding(s: &str) -> String {
    use std::fmt::Write as _;
    let mut k = String::new();
    for u in units(s) {
        if let Unit::Base(w, _, _) = u {
            let _ = write!(k, "{w:x},");
        }
    }
    k.push('|');
    for w in secondary_weights(s) {
        let _ = write!(k, "{w:x},");
    }
    k.push('|');
    for (std::cmp::Reverse(n), w) in tie_breaks(s) {
        let _ = write!(k, "{n}.{w:x},");
    }
    k
}

/// Case-insensitive equality with Excel's simple compare (MATCH 0, VLOOKUP / HLOOKUP exact): each
/// character folded by [`fold_case_char`] and nothing more, so `"σ"` equals `"ς"` but `"ss"` is not
/// `"ß"`, `"ae"` is not `"æ"` and `"İ"` is not `"i"` + U+0307. Measured in Microsoft 365 Excel.
pub fn text_eq_simple(a: &str, b: &str) -> bool {
    a.chars().map(fold_case_char).eq(b.chars().map(fold_case_char))
}

/// Case fold of one character for case-insensitive matching (SEARCH, MATCH, COUNTIF, `=`), as Excel
/// folds each UTF-16 code unit with the one-to-one case mapping: final `ς` folds with `σ`/`Σ`, `İ`
/// (whose lowercase is two characters) does not fold to `i`, and characters outside the BMP (a
/// surrogate pair in Excel) are not folded at all. Measured in Microsoft 365 Excel.
pub fn fold_case_char(c: char) -> char {
    if c == '\u{3C2}' {
        return '\u{3C3}';
    }
    if u32::from(c) > 0xFFFF {
        return c;
    }
    let mut lower = c.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(l), None) => l,
        _ => c,
    }
}

/// Characters of `s` lowercased for collation. `İ` still expands to `i` + combining dot, so it sorts
/// beside `i` but never equals it; otherwise case folds as `fold_case_char`.
fn lowercase_chars(s: &str) -> impl Iterator<Item = char> + '_ {
    s.chars().flat_map(|c| {
        let full = (c == '\u{130}').then(|| c.to_lowercase());
        let simple = full.is_none().then(|| fold_case_char(c));
        full.into_iter().flatten().chain(simple)
    })
}

/// Characters Excel's text order skips entirely: tatweel and invisible format characters (soft
/// hyphen, combining grapheme joiner, zero-width (non-)joiner, bidi marks, embeddings, overrides
/// and isolates, word joiner, byte order mark). The zero-width space is not one.
fn ignorable(c: char) -> bool {
    matches!(
        c,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{0640}'
            | '\u{200C}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'
            | '\u{2066}'..='\u{2069}'
            | '\u{FEFF}'
    )
}

/// Arabic combining marks in the order Excel sorts a letter carrying them; an unmarked letter
/// sorts before all of them. Measured in Excel 16.0 (build 20527, en-US) with one mark on a letter.
/// U+06D6 and U+06D7 sort as letters in Excel, so they are not listed.
const ARABIC_MARK_ORDER: [char; 48] = [
    '\u{06EC}', '\u{0611}', '\u{0612}', '\u{0613}', '\u{0614}', '\u{06DB}', '\u{0656}', '\u{0657}', '\u{0610}', '\u{06EB}', '\u{0615}', '\u{06D9}',
    '\u{06E4}', '\u{06E1}', '\u{06DA}', '\u{06DC}', '\u{06EA}', '\u{06E3}', '\u{06D8}', '\u{0655}', '\u{065F}', '\u{0654}', '\u{06E7}', '\u{0653}',
    '\u{06E8}', '\u{06ED}', '\u{06E2}', '\u{0658}', '\u{064B}', '\u{064C}', '\u{064D}', '\u{064E}', '\u{064F}', '\u{0650}', '\u{0652}', '\u{0651}',
    '\u{0670}', '\u{0659}', '\u{065A}', '\u{065B}', '\u{065C}', '\u{065D}', '\u{065E}', '\u{0616}', '\u{0617}', '\u{0618}', '\u{0619}', '\u{061A}',
];

/// Rank of an Arabic mark that letter order skips (its index in `ARABIC_MARK_ORDER`).
fn arabic_mark_rank(c: char) -> Option<u16> {
    ARABIC_MARK_ORDER.iter().position(|&m| m == c).and_then(|i| u16::try_from(i).ok())
}

/// Digit script of `c` (0 ASCII, 1 Arabic-Indic, 2 Extended Arabic-Indic) and its ASCII digit.
fn digit(c: char) -> Option<(u16, char)> {
    let (script, zero) = match c {
        '0'..='9' => return Some((0, c)),
        '\u{0660}'..='\u{0669}' => (1, 0x0660),
        '\u{06F0}'..='\u{06F9}' => (2, 0x06F0),
        _ => return None,
    };
    char::from_u32(u32::from(c) - zero + u32::from('0')).map(|d| (script, d))
}

/// One collation element of a text: a base character with its primary weight, digit script and
/// accent; a mark that only weighs at the second level; or a character that only breaks ties.
#[derive(Clone, Copy)]
enum Unit {
    Base(u32, u16, u16),
    Mark(u16),
    Tie(u32),
}

/// Primary weight classes: symbols, then digits, then letters.
const DIGIT_CLASS: u32 = 0x0020_0000;
const LETTER_CLASS: u32 = 0x0030_0000;

/// ASCII symbols in Excel's order (hyphen and apostrophe only break ties, so they are not here).
const ASCII_SYMBOLS: &str = " !\"#$%&()*,./:;?@[\\]^_`{|}~+<=>";

/// Accents on a letter, in the order Excel sorts letters that carry them (an unaccented letter
/// first). Arabic marks rank before all of these.
const ACUTE: u16 = 0x100;
const GRAVE: u16 = 0x101;
const CIRCUMFLEX: u16 = 0x102;
const DIAERESIS: u16 = 0x103;
const RING: u16 = 0x104;
const TILDE: u16 = 0x105;
const CEDILLA: u16 = 0x106;
const CARON: u16 = 0x107;
const MACRON: u16 = 0x108;
const BREVE: u16 = 0x109;
const OGONEK: u16 = 0x10A;
const DOT: u16 = 0x10B;
const DOUBLE_ACUTE: u16 = 0x10C;
const STROKE: u16 = 0x10D;
/// The long s `ſ`: an `s` that sorts after the plain one and never equals it.
const LONG: u16 = 0x10E;

/// Base letter and accent of an accented lowercase Latin-1 or Latin Extended-A letter.
fn latin_base(c: char) -> Option<(char, u16)> {
    Some(match c {
        'à' => ('a', GRAVE),
        'á' => ('a', ACUTE),
        'â' => ('a', CIRCUMFLEX),
        'ã' => ('a', TILDE),
        'ä' => ('a', DIAERESIS),
        'å' => ('a', RING),
        'ā' => ('a', MACRON),
        'ă' => ('a', BREVE),
        'ą' => ('a', OGONEK),
        'ç' => ('c', CEDILLA),
        'ć' => ('c', ACUTE),
        'ĉ' => ('c', CIRCUMFLEX),
        'ċ' => ('c', DOT),
        'č' => ('c', CARON),
        'ď' => ('d', CARON),
        'đ' => ('d', STROKE),
        'è' => ('e', GRAVE),
        'é' => ('e', ACUTE),
        'ê' => ('e', CIRCUMFLEX),
        'ë' => ('e', DIAERESIS),
        'ē' => ('e', MACRON),
        'ĕ' => ('e', BREVE),
        'ė' => ('e', DOT),
        'ę' => ('e', OGONEK),
        'ě' => ('e', CARON),
        'ĝ' => ('g', CIRCUMFLEX),
        'ğ' => ('g', BREVE),
        'ġ' => ('g', DOT),
        'ģ' => ('g', CEDILLA),
        'ĥ' => ('h', CIRCUMFLEX),
        'ħ' => ('h', STROKE),
        'ì' => ('i', GRAVE),
        'í' => ('i', ACUTE),
        'î' => ('i', CIRCUMFLEX),
        'ï' => ('i', DIAERESIS),
        'ĩ' => ('i', TILDE),
        'ī' => ('i', MACRON),
        'ĭ' => ('i', BREVE),
        'į' => ('i', OGONEK),
        'ĵ' => ('j', CIRCUMFLEX),
        'ķ' => ('k', CEDILLA),
        'ĺ' => ('l', ACUTE),
        'ļ' => ('l', CEDILLA),
        'ľ' => ('l', CARON),
        'ŀ' => ('l', DOT),
        'ł' => ('l', STROKE),
        'ñ' => ('n', TILDE),
        'ń' => ('n', ACUTE),
        'ņ' => ('n', CEDILLA),
        'ň' => ('n', CARON),
        'ò' => ('o', GRAVE),
        'ó' => ('o', ACUTE),
        'ô' => ('o', CIRCUMFLEX),
        'õ' => ('o', TILDE),
        'ö' => ('o', DIAERESIS),
        'ø' => ('o', STROKE),
        'ō' => ('o', MACRON),
        'ŏ' => ('o', BREVE),
        'ő' => ('o', DOUBLE_ACUTE),
        'ŕ' => ('r', ACUTE),
        'ŗ' => ('r', CEDILLA),
        'ř' => ('r', CARON),
        'ś' => ('s', ACUTE),
        'ŝ' => ('s', CIRCUMFLEX),
        'ş' => ('s', CEDILLA),
        'š' => ('s', CARON),
        'ſ' => ('s', LONG),
        'ţ' => ('t', CEDILLA),
        'ť' => ('t', CARON),
        'ŧ' => ('t', STROKE),
        'ù' => ('u', GRAVE),
        'ú' => ('u', ACUTE),
        'û' => ('u', CIRCUMFLEX),
        'ü' => ('u', DIAERESIS),
        'ũ' => ('u', TILDE),
        'ū' => ('u', MACRON),
        'ŭ' => ('u', BREVE),
        'ů' => ('u', RING),
        'ű' => ('u', DOUBLE_ACUTE),
        'ų' => ('u', OGONEK),
        'ŵ' => ('w', CIRCUMFLEX),
        'ý' => ('y', ACUTE),
        'ÿ' => ('y', DIAERESIS),
        'ŷ' => ('y', CIRCUMFLEX),
        'ź' => ('z', ACUTE),
        'ż' => ('z', DOT),
        'ž' => ('z', CARON),
        _ => return None,
    })
}

/// Lowercase letters and ligatures that compare as the letters they stand for, with no accent:
/// `ß` = `ss`, `æ` = `ae`, `ﬁ` = `fi`, `ǆ` = `dž`, `ﬓ` = `մն`. Measured in Microsoft 365 Excel for all
/// but the `lj`/`nj` digraphs and the other Armenian ligatures, included as the same kind of letter.
/// `ſ`, `ﬅ` and `ŉ` are not expanded (Excel keeps them apart from `s`, `st` and `ʼn`).
fn expansion(c: char) -> Option<&'static str> {
    Some(match c {
        'ß' => "ss",
        'æ' => "ae",
        'œ' => "oe",
        'ĳ' => "ij",
        'ǆ' => "dž",
        'ǉ' => "lj",
        'ǌ' => "nj",
        'ǳ' => "dz",
        '\u{FB00}' => "ff",
        '\u{FB01}' => "fi",
        '\u{FB02}' => "fl",
        '\u{FB03}' => "ffi",
        '\u{FB04}' => "ffl",
        '\u{FB06}' => "st",
        '\u{FB13}' => "\u{574}\u{576}",
        '\u{FB14}' => "\u{574}\u{565}",
        '\u{FB15}' => "\u{574}\u{56B}",
        '\u{FB16}' => "\u{57E}\u{576}",
        '\u{FB17}' => "\u{574}\u{56D}",
        '\u{587}' => "\u{565}\u{582}",
        _ => return None,
    })
}

/// Accent of a combining diacritical mark (U+0300–U+036F), so `e` + U+0301 sorts as `é`.
fn combining_accent(c: char) -> Option<u16> {
    Some(match c {
        '\u{0300}' => GRAVE,
        '\u{0301}' => ACUTE,
        '\u{0302}' => CIRCUMFLEX,
        '\u{0303}' => TILDE,
        '\u{0304}' => MACRON,
        '\u{0306}' => BREVE,
        '\u{0307}' => DOT,
        '\u{0308}' => DIAERESIS,
        '\u{030A}' => RING,
        '\u{030B}' => DOUBLE_ACUTE,
        '\u{030C}' => CARON,
        '\u{0327}' => CEDILLA,
        '\u{0328}' => OGONEK,
        '\u{0300}'..='\u{036F}' => 0x200 + u16::try_from(u32::from(c) - 0x0300).unwrap_or(0),
        _ => return None,
    })
}

/// Tie-break weight of a character the first two levels skip.
fn tie_weight(c: char) -> Option<u32> {
    match c {
        '\'' => Some(1),
        '-' => Some(2),
        '\u{2013}' => Some(3),
        '\u{2014}' => Some(4),
        _ if ignorable(c) => Some(0x100 + u32::from(c)),
        _ => None,
    }
}

/// Primary weight of a symbol (neither letter nor digit): ASCII symbols in Excel's order, before
/// digits; other symbols keep their code-point place among the letters, as before.
fn symbol_weight(c: char) -> u32 {
    match ASCII_SYMBOLS.find(c) {
        Some(i) => 0x80 + u32::try_from(i).unwrap_or(0),
        None if c.is_ascii() => u32::from(c),
        None => LETTER_CLASS + u32::from(c),
    }
}

/// The collation elements of `s`, one or two per character.
fn units(s: &str) -> impl Iterator<Item = Unit> + '_ {
    let letter = |c: char, accent| Unit::Base(LETTER_CLASS + u32::from(c), 0, accent);
    lowercase_chars(s)
        .flat_map(|c| {
            let e = expansion(c);
            e.unwrap_or("").chars().chain(e.is_none().then_some(c))
        })
        .flat_map(move |c| {
            let one = |u| [Some(u), None];
            if let Some(w) = tie_weight(c) {
                one(Unit::Tie(w))
            } else if let Some(rank) = arabic_mark_rank(c) {
                one(Unit::Mark(rank.saturating_add(1)))
            } else if let Some(accent) = combining_accent(c) {
                one(Unit::Mark(accent))
            } else if let Some((script, d)) = digit(c) {
                one(Unit::Base(DIGIT_CLASS + u32::from(d), script, 0))
            } else if let Some((base, accent)) = latin_base(c) {
                one(letter(base, accent))
            } else if c.is_alphanumeric() {
                one(letter(c, 0))
            } else {
                one(Unit::Base(symbol_weight(c), 0, 0))
            }
        })
        .flatten()
}

/// The second level, for text whose primary weights are equal: per base character, its digit
/// script and then its marks, the lists closed by 0 so that an unmarked character sorts first.
/// Marks before the first base character form a list of their own.
fn secondary_weights(s: &str) -> impl Iterator<Item = u16> + '_ {
    units(s)
        .flat_map(|u| match u {
            Unit::Base(_, script, 0) => [Some(0), Some(script), None],
            Unit::Base(_, script, accent) => [Some(0), Some(script), Some(accent)],
            Unit::Mark(rank) => [Some(rank), None, None],
            Unit::Tie(_) => [None, None, None],
        })
        .flatten()
        .chain(std::iter::once(0))
}

/// The last level: each skipped character's weight, a later one sorting first (`1-` < `-1`).
fn tie_breaks(s: &str) -> impl Iterator<Item = (std::cmp::Reverse<usize>, u32)> + '_ {
    units(s)
        .scan(0usize, |bases, u| {
            Some(match u {
                Unit::Base(..) => {
                    *bases += 1;
                    None
                }
                Unit::Mark(_) => None,
                Unit::Tie(w) => Some((std::cmp::Reverse(*bases), w)),
            })
        })
        .flatten()
}

/// Sorting order used by Sort (ascending): numbers, text, booleans, errors, then blanks last.
/// Numbers compare exactly, not at the 15 digits of [`compare`]. Observed in Excel 365: SORT,
/// SORTBY, Data > Sort, the AutoFilter sort and table sort all put 0.3 before `=0.1+0.2`
/// (0.30000000000000004) ascending and after it descending, whatever the input order.
pub fn sort_compare(a: &Value, b: &Value) -> Ordering {
    match (a, b) {
        (Value::Empty, Value::Empty) => Ordering::Equal,
        (Value::Empty, _) => Ordering::Greater,
        (_, Value::Empty) => Ordering::Less,
        (Value::Error(_), Value::Error(_)) => Ordering::Equal,
        (Value::Number(x), Value::Number(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        _ => compare(a, b),
    }
}

/// Number → text the way Excel converts in `&`, CONCATENATE, LEN and other text contexts (not
/// `TEXT(x,"General")`): rounded to 15 significant digits (an exact tie at the 16th digit goes toward zero),
/// then plain digits for magnitudes from 1E-15 up to (not including) 1E+20, E notation from 1E+20 up.
/// Below 1E-15 the result is [`number_to_short_text`]. Measured in Excel: `2^53` gives `9007199254740990`,
/// `1E+20` gives `1E+20`, `1E-15` gives `0.000000000000001`.
/// Below 1 a decimal longer than 20 characters (sign excluded: `0.` plus 18 decimals) is also
/// written in E notation (measured: `1.23456789012345E-5&""` is `1.23456789012345E-05`, while
/// `1.23456789012345E-4&""` is `0.000123456789012345`). Complex-number text keeps its own 21-character rule.
pub fn number_to_text(n: f64) -> String {
    if n == 0.0 || !n.is_finite() {
        return "0".into();
    }
    let Some((digits, exp)) = fifteen_digits(n.abs()) else { return number_to_short_text(n) };
    if exp < -15 {
        return number_to_short_text(n);
    }
    let digits = digits.trim_end_matches('0');
    // Below 1: `0.`, the leading zeros, then the digits; past 18 decimals Excel switches to E notation.
    if exp < 0 && usize::try_from(-exp - 1).unwrap_or(0) + digits.len() > 18 {
        return sci_text(n, 15);
    }
    let mut out = String::with_capacity(40);
    if n < 0.0 {
        out.push('-');
    }
    if exp >= 20 {
        let (first, rest) = digits.split_at(digits.len().min(1));
        out.push_str(if first.is_empty() { "0" } else { first });
        if !rest.is_empty() {
            out.push('.');
            out.push_str(rest);
        }
        out.push_str(&format!("E+{exp:02}"));
    } else if let Ok(int_len) = usize::try_from(exp.saturating_add(1)) {
        let (int, frac) = digits.split_at(digits.len().min(int_len));
        out.push_str(if int.is_empty() { "0" } else { int });
        out.extend(std::iter::repeat_n('0', int_len.saturating_sub(int.len())));
        if !frac.is_empty() {
            out.push('.');
            out.push_str(frac);
        }
    } else {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', usize::try_from(-exp - 1).unwrap_or(0)));
        out.push_str(digits);
    }
    out
}

/// The 15 significant digits of a positive finite number and the power of ten of the first, rounded to
/// nearest with an exact tie at the 16th digit going toward zero, as Excel does (`1E+15-0.5` shows
/// `999999999999999`).
fn fifteen_digits(a: f64) -> Option<(String, i32)> {
    fn split(s: &str) -> Option<(String, i32)> {
        let (mant, exp) = s.split_once('e')?;
        Some((mant.chars().filter(char::is_ascii_digit).collect(), exp.parse().ok()?))
    }
    // A tie needs a 5 as the 16th digit followed only by zeros. A double has at most 767 significant digits,
    // so 800 cover the exact expansion; the 30-digit screen avoids that work for almost every number.
    let is_tie = |ds: &str| ds.get(15..16) == Some("5") && ds.get(16..).is_some_and(|t| t.bytes().all(|d| d == b'0'));
    let (screen, _) = split(&format!("{a:.29e}"))?;
    if is_tie(&screen) {
        let (exact, exp) = split(&format!("{a:.799e}"))?;
        if is_tie(&exact) {
            return Some((exact.get(..15)?.to_string(), exp));
        }
    }
    split(&format!("{a:.14e}"))
}

/// [`number_to_text`] without writing out big whole numbers: everything from 1E+15 up is in E notation, the
/// way a number constant is shown in formula text (`=1E+20`).
pub fn number_to_short_text(n: f64) -> String {
    if n == 0.0 || !n.is_finite() {
        return "0".into();
    }
    let a = n.abs();
    let sci = format!("{:.14e}", n);
    let (mant, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let mag: i32 = exp.parse().unwrap_or(0);
    let sig = mant.bytes().filter(u8::is_ascii_digit).count() - mant.bytes().rev().take_while(|&b| b == b'0').count();
    // Characters after `0.` for |n| < 1: the leading zeros, then the significant digits.
    let decimals_below_one = -mag - 1 + sig as i32;
    if !(-9..15).contains(&mag) || decimals_below_one > 19 {
        return sci_text(n, 15);
    }
    // A value just below 1e15 can round up to 1e15 at 15 significant digits. Only that narrow
    // band pays for the exact formatting: it runs for every number literal a formula prints.
    if a >= 9.999_999_999_999_9e14 && format!("{:.14e}", a).parse::<f64>().is_ok_and(|r| r >= 1e15) {
        return sci_text(n, 15);
    }
    // 15 significant digits, trailing zeros trimmed.
    let decimals = (14 - mag).clamp(0, 30) as usize;
    let s = format!("{:.*}", decimals, n);
    trim_decimal(&s)
}

/// Removes trailing zeros (and a trailing point) from a decimal string.
pub fn trim_decimal(s: &str) -> String {
    if s.contains('.') {
        let t = s.trim_end_matches('0').trim_end_matches('.');
        if t == "-0" { "0".into() } else { t.to_string() }
    } else {
        s.to_string()
    }
}

/// Scientific text like `1.23456789012346E+15` with up to `sig` significant digits.
pub fn sci_text(n: f64, sig: usize) -> String {
    let s = format!("{:.*e}", sig.saturating_sub(1), n);
    let Some((mant, exp)) = s.split_once('e') else { return s };
    let mant = trim_decimal(mant);
    let e: i32 = exp.parse().unwrap_or(0);
    format!("{}E{}{:02}", mant, if e < 0 { '-' } else { '+' }, e.abs())
}

/// Longest text a cell can hold, in UTF-16 code units: Excel's limit,
/// [`MAX_CELL_CHARS`](crate::addr::MAX_CELL_CHARS), as a `usize`.
pub const MAX_TEXT_CHARS: usize = crate::addr::MAX_CELL_CHARS as usize;

/// `s` cut to [`MAX_TEXT_CHARS`] UTF-16 code units without splitting a Unicode scalar value
/// (a surrogate pair that would straddle the limit is dropped whole).
pub fn cap_text(mut s: String) -> String {
    // A UTF-8 byte count is never below the UTF-16 unit count, so short text skips the scan.
    if s.len() > MAX_TEXT_CHARS {
        let mut units = 0;
        if let Some((i, _)) = s.char_indices().find(|(_, c)| {
            units += c.len_utf16();
            units > MAX_TEXT_CHARS
        }) {
            s.truncate(i);
        }
    }
    s
}

/// `v` with text cut to [`MAX_TEXT_CHARS`] UTF-16 code units; other values pass through.
pub fn cap_value(v: Value) -> Value {
    match v {
        Value::Text(t) if t.len() > MAX_TEXT_CHARS => Value::text(cap_text(t.to_string())),
        v => v,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loaded_array_is_checked_by_is_well_formed() {
        // #2160: indexing assumes `data.len() == rows * cols`. A file can say otherwise; loading
        // keeps what it says and `is_well_formed` tells the loader to repair it.
        let number = |n: f64| Value::Number(n);
        let loaded = |json: &str| serde_json::from_str::<Value>(json).unwrap();
        for bad in [
            r#"{"t":"Array","v":{"rows":3,"cols":2,"data":[{"t":"Number","v":1.0}]}}"#,
            r#"{"t":"Array","v":{"rows":0,"cols":1,"data":[]}}"#,
            r#"{"t":"Array","v":{"rows":18446744073709551615,"cols":2,"data":[]}}"#,
            // Nested in a well-formed array.
            r#"{"t":"Array","v":{"rows":1,"cols":2,"data":[{"t":"Number","v":1.0},{"t":"Array","v":{"rows":2,"cols":2,"data":[]}}]}}"#,
        ] {
            assert!(!loaded(bad).is_well_formed(), "{bad}");
        }
        let ok = Value::from(Array::new(1, 2, vec![number(1.0), Value::from(Array::scalar(number(2.0)))]).unwrap());
        let back = loaded(&serde_json::to_string(&ok).unwrap());
        assert_eq!(back, ok, "what is saved loads back unchanged");
        assert!(back.is_well_formed() && number(1.0).is_well_formed() && Value::Empty.is_well_formed());
    }

    #[test]
    fn number_text() {
        assert_eq!(number_to_text(1.0), "1");
        assert_eq!(number_to_text(-2.5), "-2.5");
        assert_eq!(number_to_text(0.1 + 0.2), "0.3");
        assert_eq!(number_to_text(123456789012345.0), "123456789012345");
        assert_eq!(number_to_text(1e15), "1000000000000000");
        assert_eq!(number_to_text(123456789012345000.0), "123456789012345000");
        assert_eq!(number_to_text(-123456789012345000.0), "-123456789012345000");
        assert_eq!(number_to_text(1e20), "1E+20");
        assert_eq!(number_to_text(99999999999999900000.0), "99999999999999900000");
        assert_eq!(number_to_text(2f64.powi(53)), "9007199254740990");
        assert_eq!(number_to_text(1.23456789012345e20), "1.23456789012345E+20");
        assert_eq!(number_to_text(1e21), "1E+21");
        assert_eq!(number_to_text(1e-20), "1E-20");
        assert_eq!(number_to_short_text(1e20), "1E+20");
        assert_eq!(number_to_text(1234567890123456.0), "1234567890123460");
        assert_eq!(number_to_text(0.0001), "0.0001");
        assert_eq!(number_to_text(1e-10), "0.0000000001");
        assert_eq!(number_to_text(1e-15), "0.000000000000001");
        assert_eq!(number_to_text(1.23e-13), "0.000000000000123");
        assert_eq!(number_to_text(-1.5e-14), "-0.000000000000015");
        assert_eq!(number_to_text(999999999999999.0), "999999999999999");
        assert_eq!(number_to_text(9.999999999999999e-10), "0.000000001");
        assert_eq!(number_to_text(-9.999999999999999e-10), "-0.000000001");
        assert_eq!(number_to_text(0.0000692361330972509), "6.92361330972509E-05");
        assert_eq!(number_to_text(1.0 / 3.0), "0.333333333333333");
    }

    /// Excel switches to scientific when the 15-digit decimal would be longer than 20 characters
    /// (`0.` plus 18 decimals), sign not counted. Measured in Excel 365 for Windows with `(x)&""`.
    #[test]
    fn number_text_small_magnitudes() {
        assert_eq!(number_to_text(6.92361330972509e-5), "6.92361330972509E-05");
        assert_eq!(number_to_text(2.41377759972715e-4), "0.000241377759972715");
        assert_eq!(number_to_text(1.28233995888454e-6), "1.28233995888454E-06");
        assert_eq!(number_to_text(-4.48088972789593e-6), "-4.48088972789593E-06");
        assert_eq!(number_to_text(5.98317105631764e-7), "5.98317105631764E-07");
        assert_eq!(number_to_text(-2.99158552811404e-7), "-2.99158552811404E-07");
        // Just below powers of ten: the 20-character limit, and the rounded magnitude.
        assert_eq!(number_to_text(9.99999999999999e-5), "9.99999999999999E-05");
        assert_eq!(number_to_text(9.99999999999999e-6), "9.99999999999999E-06");
        assert_eq!(number_to_text(9.9999999999999e-6), "9.9999999999999E-06");
        assert_eq!(number_to_text(9.99999999999999e-9), "9.99999999999999E-09");
        assert_eq!(number_to_text(-9.99999999999999e-9), "-9.99999999999999E-09");
        assert_eq!(number_to_text(9.99999999999999e-10), "9.99999999999999E-10");
        assert_eq!(number_to_text(9.999999999999999e-6), "0.00001");
        assert_eq!(number_to_text(0.00001), "0.00001");
        assert_eq!(number_to_text(0.000001), "0.000001");
        assert_eq!(number_to_text(1.5e-9), "0.0000000015");
        // Large side: 15 significant digits, whole numbers written out below 1E+20 (Excel-measured).
        assert_eq!(number_to_text(99999999999999.9), "99999999999999.9");
        assert_eq!(number_to_text(999999999999999.4), "999999999999999");
        assert_eq!(number_to_text(9999999999999998.0), "10000000000000000");
        assert_eq!(number_to_text(9.99999999999999e15), "9999999999999990");
    }

    #[test]
    fn number_text_rounds_up_to_scientific_boundary() {
        assert_eq!(number_to_text(999999999999999.9), "1000000000000000");
        assert_eq!(number_to_text(-999999999999999.9), "-1000000000000000");
        // An exact tie at the 16th digit goes toward zero.
        assert_eq!(number_to_text(999999999999999.5), "999999999999999");
        assert_eq!(number_to_text(1234567890123455.0), "1234567890123450");
        assert_eq!(number_to_text(999999999999999.0), "999999999999999");
        assert_eq!(number_to_text(999999999999999.4), "999999999999999");
        assert_eq!(number_to_text(999999999999989.9), "999999999999990");
    }

    #[test]
    fn coercion() {
        assert_eq!(Value::from("12").to_number(), Ok(12.0));
        assert_eq!(Value::from(" 1,234.5 ").to_number(), Ok(1234.5));
        assert_eq!(Value::from("50%").to_number(), Ok(0.5));
        assert_eq!(Value::from("abc").to_number(), Err(CellError::Value));
        assert_eq!(Value::Bool(true).to_number(), Ok(1.0));
        assert_eq!(Value::Empty.to_text(), Ok(String::new()));
        assert_eq!(Value::from("true").to_bool(), Ok(true));
        assert!(Value::number(f64::NAN).is_error());
    }

    #[test]
    fn comparisons() {
        assert_eq!(compare(&Value::from("abc"), &Value::from("ABC")), Ordering::Equal);
        assert_eq!(compare(&Value::Number(5.0), &Value::from("1")), Ordering::Less);
        assert_eq!(compare(&Value::from("z"), &Value::Bool(false)), Ordering::Less);
        assert_eq!(compare(&Value::Empty, &Value::Number(0.0)), Ordering::Equal);
        assert_eq!(sort_compare(&Value::Empty, &Value::Number(1.0)), Ordering::Greater);
    }

    #[test]
    fn cap_text_uses_utf16_units_without_splitting_surrogate_pairs() {
        let face = "😀";
        assert_eq!(cap_text("x".repeat(MAX_TEXT_CHARS)), "x".repeat(MAX_TEXT_CHARS));
        assert_eq!(cap_text("x".repeat(MAX_TEXT_CHARS + 1)), "x".repeat(MAX_TEXT_CHARS));
        assert_eq!(cap_text(format!("{}{}", "x".repeat(MAX_TEXT_CHARS - 2), face)), format!("{}{}", "x".repeat(MAX_TEXT_CHARS - 2), face));
        assert_eq!(cap_text(format!("{}{}", "x".repeat(MAX_TEXT_CHARS - 1), face)), "x".repeat(MAX_TEXT_CHARS - 1));
        assert_eq!(cap_text(face.repeat(16_384)), face.repeat(16_383));
    }

    #[test]
    fn arabic_diacritics_sort_with_their_base_letter() {
        assert_eq!(compare_text("بَاب", "بيت"), Ordering::Less);
        assert_eq!(compare_text("بيت", "بَاب"), Ordering::Greater);
        assert_eq!(compare_text("كِتاب", "كتب"), Ordering::Less);
        assert_eq!(compare_text("رحمٰن", "رحمي"), Ordering::Less);
        assert_eq!(compare(&Value::from("بَاب"), &Value::from("بيت")), Ordering::Less);
    }

    #[test]
    fn arabic_indic_digits_sort_with_digits() {
        assert_eq!(compare_text("١٢", "ب"), Ordering::Less);
        assert_eq!(compare_text("۱۲", "ب"), Ordering::Less);
        assert_eq!(compare_text("١", "a"), Ordering::Less);
        assert_eq!(compare_text("١٢", "13"), Ordering::Less);
        assert_eq!(compare_text("۱۴", "13"), Ordering::Greater);
    }

    #[test]
    fn tatweel_and_bidi_marks_do_not_move_sort_order() {
        assert_eq!(compare_text("بـاب", "بت"), Ordering::Less);
        assert_eq!(compare_text("\u{200F}apple", "banana"), Ordering::Less);
        assert_eq!(compare_text("\u{200E}zebra", "apple"), Ordering::Greater);
        assert_eq!(compare_text("\u{061C}a", "b"), Ordering::Less);
        assert_eq!(compare_text("a\u{200C}b", "ac"), Ordering::Less);
        assert_eq!(compare_text("a\u{200D}b", "ac"), Ordering::Less);
    }

    #[test]
    fn primary_ties_keep_equality_unchanged() {
        assert_eq!(compare_text("ABC", "abc"), Ordering::Equal);
        assert_eq!(compare_text("باب", "بَاب"), Ordering::Less);
        assert_eq!(compare_text("12", "١٢"), Ordering::Less);
        assert_eq!(compare_text("a", "\u{200F}a"), Ordering::Less);
        let samples = [
            "",
            "abc",
            "ABC",
            "abd",
            "ab",
            "باب",
            "بَاب",
            "بِاب",
            "بـاب",
            "بيت",
            "١٢",
            "۱۲",
            "12",
            "\u{200F}12",
            "\u{200F}a",
            "a",
            "A\u{200C}",
            "a\u{200F}",
            "b",
            "Straße",
            "STRASSE",
            "ΣΑΣ",
            "σας",
            "İ",
            "i̇",
            "ǅ",
            "dž",
            "ﬃ",
            "ffi",
        ];
        // Excel reads ß as ss, so "Straße" = "STRASSE", and folds final ς with σ, so "ΣΑΣ" = "σας".
        let lowered = |s: &str| {
            s.chars().flat_map(char::to_lowercase).collect::<String>().replace('ß', "ss").replace('ς', "σ").replace('ǆ', "dž").replace('ﬃ', "ffi")
        };
        for a in samples {
            for b in samples {
                let order = compare_text(a, b);
                assert_eq!(order.is_eq(), lowered(a) == lowered(b), "{a:?} vs {b:?}");
                assert_eq!(order.is_eq(), text_key_expanding(a) == text_key_expanding(b), "{a:?} vs {b:?}");
                assert_eq!(order, compare_text(b, a).reverse(), "{a:?} vs {b:?}");
                for c in samples {
                    if order.is_le() && compare_text(b, c).is_le() {
                        assert!(compare_text(a, c).is_le(), "{a:?} <= {b:?} <= {c:?}");
                    }
                }
            }
        }
    }

    /// Sorts `expected` from reversed and rotated starts and checks each comes back as `expected`.
    #[track_caller]
    fn assert_sorts_to(expected: &[&str]) {
        let mut reversed: Vec<&str> = expected.iter().rev().copied().collect();
        reversed.sort_by(|a, b| compare_text(a, b));
        assert_eq!(reversed, expected);
        let mut rotated: Vec<&str> = expected.to_vec();
        rotated.rotate_left(expected.len() / 2);
        rotated.sort_by(|a, b| compare_text(a, b));
        assert_eq!(rotated, expected);
    }

    // The expected orders below are Excel's, observed with Range.Sort, =SORT() and the `<`
    // operator in Excel 16.0 (build 20527, en-US). Strings Excel ranks equal are left out.

    #[test]
    fn excel_orders_a_letter_by_its_mark() {
        assert_sorts_to(&[
            "باب",
            "ب\u{0611}اب",
            "ب\u{0610}اب",
            "ب\u{0654}اب",
            "ب\u{064B}اب",
            "ب\u{064C}اب",
            "ب\u{064D}اب",
            "ب\u{064E}اب",
            "ب\u{064F}اب",
            "ب\u{0650}اب",
            "ب\u{0652}اب",
            "ب\u{0651}اب",
            "ب\u{0670}اب",
            "ب\u{065E}اب",
            "ب\u{061A}اب",
        ]);
        // Quranic marks are skipped by letter order like harakat (hamza sorts before alef).
        assert_eq!(compare_text("ب\u{0610}ء", "باب"), Ordering::Less);
        assert_eq!(compare_text("ب\u{06E1}ء", "باب"), Ordering::Less);
    }

    #[test]
    fn excel_compares_marks_letter_by_letter() {
        assert_sorts_to(&[
            "بت",
            "بت\u{064E}",
            "بت\u{064F}",
            "بت\u{0650}",
            "ب\u{064E}ت",
            "ب\u{064E}ت\u{064E}",
            "ب\u{064E}ت\u{064F}",
            "ب\u{064F}ت",
            "ب\u{064F}ت\u{064E}",
            "ب\u{0650}ت\u{0650}",
        ]);
        assert_sorts_to(&["مـحـمـد", "محم\u{0651}د", "م\u{064E}حمد", "م\u{064F}ح\u{064E}م\u{064E}\u{0651}د", "محمدي"]);
    }

    #[test]
    fn excel_weighs_marks_and_digit_scripts_by_position() {
        // A mark on an earlier letter outranks the digit script or letter after it, whatever the
        // code point of that next character.
        assert_sorts_to(&[
            "ب",
            "ب\u{064E}",
            "ب1",
            "ب١",
            "ب۱",
            "ب\u{064E}1",
            "ب\u{064E}١",
            "ب\u{064E}۱",
            "بa",
            "ب\u{064E}a",
            "با",
            "ب\u{064E}ا",
            "ب\u{067E}",
            "ب\u{064E}\u{067E}",
            "ب\u{06CC}",
            "ب\u{064E}\u{06CC}",
        ]);
        // And an earlier digit script outranks a later mark.
        assert_sorts_to(&["12", "1٢", "١2", "١٢", "1ب", "1ب\u{064E}", "1ب\u{0650}", "١ب", "١ب\u{064E}", "١ب\u{0650}", "۱ب", "۱ب\u{064E}"]);
        assert_sorts_to(&["ب1ب", "ب1ب\u{064E}", "ب١ب", "ب\u{064E}ب", "بب1", "بب١", "ب\u{064E}ب1"]);
    }

    #[test]
    fn excel_skips_invisible_format_characters() {
        for c in ['\u{00AD}', '\u{034F}', '\u{061C}', '\u{200C}', '\u{200D}', '\u{200E}', '\u{200F}', '\u{202A}', '\u{202B}']
            .into_iter()
            .chain(['\u{202C}', '\u{202D}', '\u{202E}', '\u{2060}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}', '\u{FEFF}'])
        {
            let s = format!("{c}b");
            assert_eq!(compare_text(&s, "a"), Ordering::Greater, "{s:?}");
            assert_eq!(compare_text(&s, "ba"), Ordering::Less, "{s:?}");
            assert_eq!(compare_text(&format!("ب{c}\u{064E}اب"), "باب\u{064B}"), Ordering::Greater, "{c:?}");
        }
        // Not even as a tie-break: a leading mark doesn't push text past marked or other-script forms.
        assert_sorts_to(&["\u{200F}باب", "ب\u{064B}اب", "ب\u{064E}اب", "ب\u{0670}اب"]);
        assert_sorts_to(&["\u{200F}12", "١٢", "۱۲"]);
        assert_sorts_to(&["ب\u{200F}ب\u{064E}", "\u{200F}ب\u{064E}ب"]);
    }

    #[test]
    fn errors() {
        for e in CellError::ALL {
            assert_eq!(CellError::parse(e.as_str()), Some(e));
        }
        assert_eq!(CellError::parse("#div/0!"), Some(CellError::Div0));
    }

    #[test]
    fn numbers_compare_at_15_significant_digits() {
        let num = Value::Number;
        assert_eq!(compare(&num(0.1 + 0.2), &num(0.3)), Ordering::Equal);
        assert_eq!(compare(&num(1.1 * 3.0), &num(3.3)), Ordering::Equal);
        assert_eq!(compare(&num(1.0), &num(1.0 + 1e-16)), Ordering::Equal);
        assert_ne!(compare(&num(0.1 + 0.2), &num(0.3)), Ordering::Greater);
        assert_eq!(compare(&num(1.0), &num(1.00000000000001)), Ordering::Less);
        assert_eq!(compare(&num(1.0), &num(2.0)), Ordering::Less);
    }

    #[test]
    fn sort_orders_numbers_exactly() {
        let num = Value::Number;
        let e = 0.1 + 0.2;
        assert_eq!(sort_compare(&num(0.3), &num(e)), Ordering::Less);
        assert_eq!(sort_compare(&num(e), &num(0.3)), Ordering::Greater);
        assert_eq!(sort_compare(&num(100.0), &num(100.0 + 1e-14)), Ordering::Less);
        assert_eq!(sort_compare(&num(0.0), &num(-0.0)), Ordering::Equal);
        assert_eq!(sort_compare(&num(1.0), &Value::from("a")), Ordering::Less);
        // `=` keeps its 15-digit comparison.
        assert_eq!(compare(&num(0.3), &num(e)), Ordering::Equal);
    }

    #[test]
    fn arrays() -> Result<(), std::io::Error> {
        let a = Array::new(2, 2, vec![1.0.into(), 2.0.into(), 3.0.into(), 4.0.into()]).ok_or_else(|| std::io::Error::other("valid array"))?;
        assert_eq!(a.transpose().get(0, 1), Some(&Value::Number(3.0)));
        assert!(Array::new(2, 2, vec![]).is_none());
        let row = Array::row(vec![1.0.into(), 2.0.into()]);
        assert_eq!(row.get_broadcast(5, 1), Value::Number(2.0));
        Ok(())
    }
}
