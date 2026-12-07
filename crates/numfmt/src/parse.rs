//! Format code parsing: sections, bracket tags and tokens.

use crate::FormatColor;
use crate::calendar::Calendar;

/// At most this many sections (`pos;neg;zero;text`); a code with more is invalid.
const MAX_SECTIONS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum DatePart {
    Year(u8),
    /// A run of `b`s of any length: the Buddhist-era year (Gregorian + 543). Stored as 2 for one
    /// or two letters (two digits) and 4 for three or more (the full year).
    BuddhistYear(u8),
    Month(u8),
    Minute(u8),
    Day(u8),
    Hour(u8),
    Second(u8),
    /// `.0`, `.00`, `.000` after seconds.
    SubSec(u8),
    ElapsedH(u8),
    ElapsedM(u8),
    ElapsedS(u8),
    AmPm,
    /// `A/P` with the letters as typed.
    AP(char, char),
}

impl DatePart {
    /// `[h]`, `[m]` or `[s]`.
    pub(crate) fn is_elapsed(self) -> bool {
        matches!(self, DatePart::ElapsedH(_) | DatePart::ElapsedM(_) | DatePart::ElapsedS(_))
    }

    /// The Buddhist-year code for a run of `n` letters: two digits for one or two, else the full year.
    fn buddhist_year(n: usize) -> DatePart {
        DatePart::BuddhistYear(if n <= 2 { 2 } else { 4 })
    }

    pub(crate) fn is_calendar(self) -> bool {
        matches!(self, DatePart::Year(_) | DatePart::BuddhistYear(_) | DatePart::Month(_) | DatePart::Day(_))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Tok {
    Lit(String),
    /// `0`, `#` or `?`.
    Digit(char),
    /// The decimal point (only the first one in a number section).
    Point,
    /// Unresolved comma (resolved during analysis into thousands/scale markers or a literal).
    Comma,
    Percent,
    Exp {
        upper: bool,
        plus: bool,
    },
    /// The fraction bar (only after analysis decides the section is a fraction).
    Slash,
    /// A fixed fraction denominator such as the `8` in `?/8`.
    FixedDenom(String),
    Fill(char),
    At,
    General,
    Date(DatePart),
}

impl Tok {
    /// Appends the text this token shows when it has no special meaning in its section.
    pub(crate) fn push_literal(&self, out: &mut String) {
        match self {
            Tok::Lit(s) | Tok::FixedDenom(s) => out.push_str(s),
            Tok::Digit(c) => out.push(*c),
            Tok::Point => out.push('.'),
            Tok::Comma => out.push(','),
            Tok::Percent => out.push('%'),
            Tok::Exp { upper, plus } => {
                out.push(if *upper { 'E' } else { 'e' });
                out.push(if *plus { '+' } else { '-' });
            }
            Tok::Slash => out.push('/'),
            Tok::Fill(_) | Tok::At | Tok::General | Tok::Date(_) => {}
        }
    }

    /// The text this token shows when it has no special meaning in its section.
    pub(crate) fn literal_text(&self) -> String {
        let mut s = String::new();
        self.push_literal(&mut s);
        s
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CondOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cond {
    pub op: CondOp,
    pub value: f64,
}

impl Cond {
    pub(crate) fn test(&self, v: f64) -> bool {
        match self.op {
            CondOp::Eq => v == self.value,
            CondOp::Ne => v != self.value,
            CondOp::Lt => v < self.value,
            CondOp::Le => v <= self.value,
            CondOp::Gt => v > self.value,
            CondOp::Ge => v >= self.value,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SecKind {
    Number,
    Date,
    Text,
    General,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Section {
    pub toks: Vec<Tok>,
    pub color: Option<FormatColor>,
    pub cond: Option<Cond>,
    pub kind: SecKind,
    pub thousands: bool,
    /// Number of scaling commas (each divides by 1000).
    pub scale: i32,
    pub percent: i32,
    pub has_at: bool,
    pub has_digits: bool,
    pub exp: bool,
    pub fraction: bool,
    pub currency: bool,
    /// A quoted literal that is exactly `"$"` (`"$"#,##0.00`, the Accounting `_("$"* ...`):
    /// what CELL("format") reports as currency (a bare `$` reads as a literal, like `\$`).
    pub quoted_dollar: bool,
    /// The locale tag is the Windows system long date or system time LCID (`[$-F800]`,
    /// `[$-F400]`): CELL("format") reports such a section as G.
    pub system_lcid: bool,
    pub fill: bool,
    /// Date sections: the most digits of any `.0`/`.00`/`.000` part (at most 3), which decides how
    /// the time of day is rounded.
    pub sub_digits: u8,
    /// Date sections: has a year, month or day part, so the serial's date is needed.
    pub needs_date: bool,
    /// Date sections: has `AM/PM` or `A/P`, so hours show on the 12-hour clock.
    pub ampm: bool,
    pub calendar: Calendar,
    /// The zero digit the section shows its value's digits with (the digit-shape byte of a hex
    /// locale tag, `[$-D000409]` for Thai); `None` for ASCII digits.
    pub digit_zero: Option<char>,
    /// Excel rejects the whole code because of this section: a `B` and digit that is not a
    /// calendar prefix, or a prefix before a number format (`B20.00`).
    pub invalid: bool,
    /// `TEXT` rejects the whole code because of this section (a fraction sharing its section with
    /// a decimal point, exponent, `@` or date code); cell display is unchanged.
    pub text_invalid: bool,
}

impl Section {
    /// A date section whose only date or time code is one elapsed count (`[h]`, `[m]`, `[s]`).
    pub(crate) fn is_elapsed_only(&self) -> bool {
        let mut parts = self.toks.iter().filter_map(|t| if let Tok::Date(d) = t { Some(*d) } else { None });
        parts.next().is_some_and(DatePart::is_elapsed) && parts.next().is_none()
    }
}

/// Splits a code into sections at unquoted, unescaped, unbracketed semicolons.
///
/// A `[` opens a bracket only when a `]` follows it; the bracket then runs to the next `]` (quotes
/// inside it are not special), exactly as `tokenize` reads it. An unclosed `[` is a literal in both
/// passes, so a later `;` still separates sections. Linear: each `[` either jumps over its bracket
/// or, with no `]` left in the code, is a literal at once. The flag is true when the code has
/// more than [`MAX_SECTIONS`] sections (only the first ones are returned).
fn split_sections(code: &str) -> (Vec<String>, bool) {
    let cs: Vec<char> = code.chars().collect();
    let last_close = cs.iter().rposition(|&c| c == ']');
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut escape = false;
    let mut too_many = false;
    let mut i = 0usize;
    while let Some(&c) = cs.get(i) {
        i += 1;
        let cur = match out.last_mut() {
            Some(c) => c,
            None => break,
        };
        if escape {
            cur.push(c);
            escape = false;
            continue;
        }
        match c {
            '"' => {
                quoted = !quoted;
                cur.push(c);
            }
            '\\' | '_' | '*' if !quoted => {
                escape = true;
                cur.push(c);
            }
            '[' if !quoted && last_close.is_some_and(|l| l >= i) => {
                // `i` is already past the `[`; the closing bracket is at or after it.
                cur.push(c);
                while let Some(&d) = cs.get(i) {
                    i += 1;
                    cur.push(d);
                    if d == ']' {
                        break;
                    }
                }
            }
            ';' if !quoted => {
                if out.len() >= MAX_SECTIONS {
                    too_many = true;
                    break;
                }
                out.push(String::new());
            }
            _ => cur.push(c),
        }
    }
    (out, too_many)
}

fn starts_with_ci(cs: &[char], i: usize, pat: &str) -> bool {
    let mut k = i;
    for p in pat.chars() {
        match cs.get(k) {
            Some(c) if c.eq_ignore_ascii_case(&p) => k += 1,
            _ => return false,
        }
    }
    true
}

fn push_lit(toks: &mut Vec<Tok>, s: &str) {
    if s.is_empty() {
        return;
    }
    if let Some(Tok::Lit(last)) = toks.last_mut() {
        last.push_str(s);
    } else {
        toks.push(Tok::Lit(s.to_string()));
    }
}

fn is_currency_char(c: char) -> bool {
    matches!(c, '$' | '€' | '£' | '¥' | '₹' | '₩' | '₽' | '¢' | '₪' | '₫' | '฿')
}

fn parse_color(lc: &str) -> Option<FormatColor> {
    Some(match lc {
        "black" => FormatColor::Black,
        "blue" => FormatColor::Blue,
        "cyan" => FormatColor::Cyan,
        "green" => FormatColor::Green,
        "magenta" => FormatColor::Magenta,
        "red" => FormatColor::Red,
        "white" => FormatColor::White,
        "yellow" => FormatColor::Yellow,
        _ => {
            let n: u8 = lc.strip_prefix("color")?.trim().parse().ok()?;
            if (1..=56).contains(&n) {
                FormatColor::Indexed(n)
            } else {
                return None;
            }
        }
    })
}

fn parse_cond(s: &str) -> Option<Cond> {
    let s = s.trim();
    let (op, rest) = if let Some(r) = s.strip_prefix("<=") {
        (CondOp::Le, r)
    } else if let Some(r) = s.strip_prefix(">=") {
        (CondOp::Ge, r)
    } else if let Some(r) = s.strip_prefix("<>") {
        (CondOp::Ne, r)
    } else if let Some(r) = s.strip_prefix('<') {
        (CondOp::Lt, r)
    } else if let Some(r) = s.strip_prefix('>') {
        (CondOp::Gt, r)
    } else {
        (CondOp::Eq, s.strip_prefix('=')?)
    };
    let value: f64 = rest.trim().parse().ok()?;
    value.is_finite().then_some(Cond { op, value })
}

/// A `[$-F800]` / `[$-x-sysdate]` or `[$-F400]` / `[$-x-systime]` tag: the section shows the
/// system long date or long time instead of its own tokens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SystemTag {
    LongDate,
    LongTime,
}

impl SystemTag {
    /// The en-US system format the tag stands for.
    fn code(self) -> &'static str {
        match self {
            SystemTag::LongDate => "dddd, mmmm d, yyyy",
            SystemTag::LongTime => "h:mm:ss AM/PM",
        }
    }
}

/// What a section's `[$sym-locale]` tags say about its locale.
#[derive(Default)]
struct LocaleTag {
    /// A Thai locale (`th`, `th-TH`, or an LCID whose low 16 bits are `041E`).
    thai: bool,
    /// An explicit Korean locale (`ko-KR` or LCID `0412`).
    korean: bool,
    system: Option<SystemTag>,
    /// The LCID is exactly `F800` or `F400` (hex, any case).
    system_lcid: bool,
    /// Bits 16-23 of a hex tag: the calendar (`07` is Thai Buddhist).
    calendar: u8,
    /// Bits 24-31 of a hex tag: the digit shape (`0D` is Thai digits).
    digits: u8,
}

impl LocaleTag {
    /// Reads the locale part of a `[$...]` tag (after the first `-`).
    fn read(&mut self, locale: &str) {
        let lc = locale.trim().to_ascii_lowercase();
        match lc.as_str() {
            "x-sysdate" => self.system = Some(SystemTag::LongDate),
            "x-systime" => self.system = Some(SystemTag::LongTime),
            "ko-kr" => self.korean = true,
            "th" => self.thai = true,
            _ if lc.starts_with("th-") => self.thai = true,
            _ => match u64::from_str_radix(&lc, 16)
                .inspect(|n| {
                    self.system_lcid |= matches!(n, 0xF800 | 0xF400);
                    self.calendar = ((n >> 16) & 0xFF) as u8;
                    self.digits = ((n >> 24) & 0xFF) as u8;
                })
                .map(|n| n & 0xFFFF)
            {
                Ok(0xF800) => self.system = Some(SystemTag::LongDate),
                Ok(0xF400) => self.system = Some(SystemTag::LongTime),
                Ok(0x041E) => self.thai = true,
                Ok(0x0412) => self.korean = true,
                _ => {}
            },
        }
    }

    /// The calendar the tag asks for, `None` for plain Gregorian with English names.
    fn calendar(&self) -> Option<Calendar> {
        if self.calendar == 0x07 {
            Some(Calendar::ThaiBuddhist)
        } else if self.thai {
            Some(Calendar::GregorianThai)
        } else if self.korean {
            Some(Calendar::GregorianKorean)
        } else {
            None
        }
    }

    /// The zero digit of the tag's digit shape; `None` for ASCII or a shape not known.
    fn digit_zero(&self) -> Option<char> {
        match self.digits {
            0x02 => Some('\u{0660}'),
            0x03 => Some('\u{06F0}'),
            0x04 => Some('\u{0966}'),
            0x05 => Some('\u{09E6}'),
            0x0D => Some('\u{0E50}'),
            0x0E => Some('\u{0ED0}'),
            0x0F => Some('\u{0F20}'),
            0x10 => Some('\u{1040}'),
            _ => None,
        }
    }
}

struct Raw {
    toks: Vec<Tok>,
    color: Option<FormatColor>,
    cond: Option<Cond>,
    currency: bool,
    quoted_dollar: bool,
    calendar: Calendar,
    /// The section's calendar prefix as written, `'1'` or `'2'` (whether or not a locale tag
    /// cancels it).
    prefix: Option<char>,
    /// An unquoted `B` and digit that is not a calendar prefix: Excel rejects the code.
    invalid: bool,
    locale: LocaleTag,
}

/// Where a section's body starts: after its leading `[...]` tags, read as `tokenize` reads them.
/// Also whether one of those tags is a `[$...]` locale tag.
fn after_leading_brackets(cs: &[char]) -> (usize, bool) {
    let mut i = 0usize;
    let mut locale = false;
    while cs.get(i) == Some(&'[') {
        match cs.get(i + 1..).and_then(|r| r.iter().position(|&d| d == ']')) {
            Some(p) => {
                locale |= cs.get(i + 1) == Some(&'$');
                i += p + 2;
            }
            None => break,
        }
    }
    (i, locale)
}

fn tokenize(src: &str) -> Raw {
    let cs: Vec<char> = src.chars().collect();
    let mut raw = Raw {
        toks: Vec::new(),
        color: None,
        cond: None,
        currency: false,
        quoted_dollar: false,
        calendar: Calendar::Gregorian,
        prefix: None,
        invalid: false,
        locale: LocaleTag::default(),
    };
    let toks = &mut raw.toks;
    // With no `]` at or after a `[`, that `[` is a literal; checking this once keeps the scan linear.
    let last_close = cs.iter().rposition(|&c| c == ']');
    let (body_start, locale_first) = after_leading_brackets(&cs);
    // Where the next calendar prefix may stand: the body's start, or right after another prefix.
    let mut prefix_at = body_start;
    let mut i = 0usize;
    while let Some(&c) = cs.get(i) {
        match c {
            // A calendar prefix, never shown: `B1` or `B2`, any case, which Excel accepts repeated
            // (`B2B2`) but not mixed (`B2B1`) or with more digits (`B12`, `B02`).
            'B' | 'b' if i == prefix_at && cs.get(i + 1).is_some_and(char::is_ascii_digit) => {
                let d = cs.get(i + 1).copied();
                let ok = matches!(d, Some('1' | '2')) && !cs.get(i + 2).is_some_and(char::is_ascii_digit) && raw.prefix.is_none_or(|p| Some(p) == d);
                raw.invalid |= !ok;
                raw.prefix = d;
                i += 2;
                prefix_at = i;
                continue;
            }
            // Any other `B` and digit (`B3dd`, `dd/mm/yyyyB2`, `dd B2 mm`, `B2[Red]B2`) makes Excel
            // reject the code.
            'B' | 'b' if cs.get(i + 1).is_some_and(char::is_ascii_digit) => {
                raw.invalid = true;
                push_lit(toks, c.encode_utf8(&mut [0; 4]));
            }
            'B' | 'b' if buddhist_run(&cs, i) > 0 => {
                let n = buddhist_run(&cs, i);
                toks.push(Tok::Date(DatePart::buddhist_year(n)));
                i += n;
                continue;
            }
            '"' => {
                let s = quoted_text(&cs, &mut i);
                if s.chars().any(is_currency_char) {
                    raw.currency = true;
                }
                raw.quoted_dollar |= s == "$";
                push_lit(toks, &s);
                continue;
            }
            '\\' => {
                if let Some(&d) = cs.get(i + 1) {
                    if is_currency_char(d) {
                        raw.currency = true;
                    }
                    // Excel rejects an escaped `\B2` as well.
                    raw.invalid |= matches!(d, 'B' | 'b') && cs.get(i + 2).is_some_and(char::is_ascii_digit);
                    push_lit(toks, d.encode_utf8(&mut [0; 4]));
                }
                i += 2;
                continue;
            }
            '_' => {
                if cs.get(i + 1).is_some() {
                    push_lit(toks, " ");
                }
                i += 2;
                continue;
            }
            '*' => {
                if let Some(&d) = cs.get(i + 1) {
                    toks.push(Tok::Fill(d));
                }
                i += 2;
                continue;
            }
            '[' => {
                let close = if last_close.is_some_and(|l| l > i) { cs.get(i + 1..).and_then(|r| r.iter().position(|&d| d == ']')) } else { None };
                if let Some(p) = close {
                    let content: String = cs.get(i + 1..i + 1 + p).unwrap_or(&[]).iter().collect();
                    bracket(
                        &mut RawParts { toks, color: &mut raw.color, cond: &mut raw.cond, currency: &mut raw.currency, locale: &mut raw.locale },
                        &content,
                    );
                    i += p + 2;
                } else {
                    push_lit(toks, "[");
                    i += 1;
                }
                continue;
            }
            '0' | '#' | '?' => toks.push(Tok::Digit(c)),
            '.' => toks.push(Tok::Point),
            ',' => toks.push(Tok::Comma),
            '%' => toks.push(Tok::Percent),
            '@' => toks.push(Tok::At),
            '/' => {
                toks.push(Tok::Slash);
                i += 1;
                if matches!(cs.get(i), Some('1'..='9')) {
                    let mut s = String::new();
                    while let Some(&d) = cs.get(i) {
                        if !d.is_ascii_digit() {
                            break;
                        }
                        s.push(d);
                        i += 1;
                    }
                    toks.push(Tok::FixedDenom(s));
                }
                continue;
            }
            'e' | 'E' if matches!(cs.get(i + 1), Some('+' | '-')) => {
                toks.push(Tok::Exp { upper: c == 'E', plus: cs.get(i + 1) == Some(&'+') });
                i += 2;
                continue;
            }
            'G' | 'g' if starts_with_ci(&cs, i, "general") => {
                toks.push(Tok::General);
                i += 7;
                continue;
            }
            'A' | 'a' if starts_with_ci(&cs, i, "am/pm") => {
                toks.push(Tok::Date(DatePart::AmPm));
                i += 5;
                continue;
            }
            'A' | 'a' if starts_with_ci(&cs, i, "a/p") => {
                let p = cs.get(i + 2).copied().unwrap_or('P');
                toks.push(Tok::Date(DatePart::AP(c, p)));
                i += 3;
                continue;
            }
            'A' | 'a' => {
                i += weekday_alias(&cs, i, toks);
                continue;
            }
            'y' | 'Y' | 'm' | 'M' | 'd' | 'D' | 'h' | 'H' | 's' | 'S' | 'e' | 'E' => {
                let lc = c.to_ascii_lowercase();
                let mut n = 0usize;
                while cs.get(i + n).is_some_and(|d| d.to_ascii_lowercase() == lc) {
                    n += 1;
                }
                // Only a lower-case `e` is the year; an upper-case `E` that does not start an
                // exponent makes Excel reject the code (`E`, `eE`, `E.0`).
                raw.invalid |= lc == 'e' && cs.get(i..i + n).is_some_and(|r| r.contains(&'E'));
                let n8 = n.min(255) as u8;
                toks.push(Tok::Date(match lc {
                    'y' => DatePart::Year(n8),
                    'e' => DatePart::Year(4),
                    'm' => DatePart::Month(n8),
                    'd' => DatePart::Day(n8),
                    'h' => DatePart::Hour(n8),
                    _ => DatePart::Second(n8),
                }));
                i += n.max(1);
                continue;
            }
            _ => {
                if is_currency_char(c) {
                    raw.currency = true;
                }
                push_lit(toks, c.encode_utf8(&mut [0; 4]));
            }
        }
        i += 1;
    }
    // Excel keeps the date Gregorian when a `[$-401]`-style locale or currency tag comes before
    // `B2` (`B2[$-401]` is still Hijri).
    if raw.prefix == Some('2') && !locale_first {
        raw.calendar = Calendar::Hijri;
    } else if let Some(calendar) = raw.locale.calendar() {
        raw.calendar = calendar;
    }
    raw
}

/// Reads an unescaped run of `a` letters; only `aaa` and `aaaa` are weekday aliases.
fn weekday_alias(cs: &[char], start: usize, toks: &mut Vec<Tok>) -> usize {
    let n = cs.iter().skip(start).take_while(|c| c.eq_ignore_ascii_case(&'a')).count();
    if matches!(n, 3 | 4) {
        toks.push(Tok::Date(DatePart::Day(n as u8)));
    } else {
        for c in cs.iter().skip(start).take(n) {
            push_lit(toks, c.encode_utf8(&mut [0; 4]));
        }
    }
    n
}

/// The text of a quoted literal whose opening `"` is at `*i`; moves `*i` past the closing quote
/// (or to the end of an unclosed one).
fn quoted_text(cs: &[char], i: &mut usize) -> String {
    let mut s = String::new();
    *i += 1;
    while let Some(&d) = cs.get(*i) {
        *i += 1;
        if d == '"' {
            break;
        }
        s.push(d);
    }
    s
}

/// The length of a Buddhist-era year code at `i`: a run of any number of `b`s (any case), which
/// Excel reads as one code (one or two letters: two digits; three or more: the full year). 0 when
/// a digit follows the run (`bb1`), which the calendar-prefix arms then reject.
fn buddhist_run(cs: &[char], i: usize) -> usize {
    let n = cs.get(i..).map_or(0, |r| r.iter().take_while(|c| matches!(c, 'b' | 'B')).count());
    let digit_after = cs.get(i + n).is_some_and(char::is_ascii_digit);
    if digit_after { 0 } else { n }
}

/// Measured in Excel: a code whose last character is an unquoted, unescaped upper-case `B` with
/// no upper-case `B` right before it (`B`, `bB`, `yyyy B`, `d;B`) is rejected; `BB`, `bBB` and a
/// lower-case `b` at the end are fine.
fn ends_with_lone_upper_b(code: &str) -> bool {
    let mut quoted = false;
    let mut escape = false;
    let mut prev: Option<char> = None;
    let mut last: Option<(char, bool)> = None;
    for c in code.chars() {
        let literal = quoted || escape;
        if escape {
            escape = false;
        } else if c == '"' {
            quoted = !quoted;
        } else if !quoted && matches!(c, '\\' | '_' | '*') {
            escape = true;
        }
        if let Some((l, _)) = last {
            prev = Some(l);
        }
        last = Some((c, literal));
    }
    matches!(last, Some(('B', false))) && prev != Some('B')
}

/// Measured in Excel: a section with a date or time code (other than only `AM/PM` or `A/P`) cannot
/// also hold a number placeholder (`0`, `#`, `?`, `%`, `@`, an exponent), in either order
/// (`yy 0`, `0 yy`, `h:mm #`). Zeros right after a `.` that follows a date code are fractional
/// seconds or literal text (`s.00`, `yy .0`) and are allowed.
fn date_beside_placeholder(toks: &[Tok]) -> bool {
    if !toks.iter().any(|t| matches!(t, Tok::Date(d) if !matches!(d, DatePart::AmPm | DatePart::AP(..)))) {
        return false;
    }
    let mut seen_date = false;
    let mut i = 0usize;
    while let Some(t) = toks.get(i) {
        match t {
            Tok::Date(_) => seen_date = true,
            Tok::Point if seen_date => {
                while toks.get(i + 1) == Some(&Tok::Digit('0')) {
                    i += 1;
                }
            }
            Tok::Digit(_) | Tok::Percent | Tok::At | Tok::Exp { .. } => return true,
            _ => {}
        }
        i += 1;
    }
    false
}

/// Measured in Excel: codes a section may not hold where it stands, any of which makes the whole
/// code invalid. `k` is the section's index among `count`.
///
/// - `@` only in the last section.
/// - The fourth (text) section holds no date or time code (other than only `AM/PM` / `A/P`) and
///   no number placeholder (`0`, `#`, `?`, `%`, `.`, `/`, an exponent).
/// - An exponent needs a digit placeholder before it and after its sign (`E+`, `E+0`, `0E+`).
/// - `General` is alone: no second `General`, `@`, digit placeholder, `.`, `/` or exponent.
fn misplaced_codes(toks: &[Tok], k: usize, count: usize) -> bool {
    let number_placeholder = |t: &Tok| matches!(t, Tok::Digit(_) | Tok::Point | Tok::Slash | Tok::FixedDenom(_) | Tok::Exp { .. });
    if k + 1 < count && toks.iter().any(|t| matches!(t, Tok::At)) {
        return true;
    }
    if k == 3
        && toks.iter().any(|t| {
            number_placeholder(t) || matches!(t, Tok::Percent) || matches!(t, Tok::Date(d) if !matches!(d, DatePart::AmPm | DatePart::AP(..)))
        })
    {
        return true;
    }
    let first_digit = toks.iter().position(|t| matches!(t, Tok::Digit(_)));
    let last_digit = toks.iter().rposition(|t| matches!(t, Tok::Digit(_)));
    let bad_exp = toks
        .iter()
        .enumerate()
        .any(|(j, t)| matches!(t, Tok::Exp { .. }) && !(first_digit.is_some_and(|f| f < j) && last_digit.is_some_and(|l| l > j)));
    if bad_exp {
        return true;
    }
    let generals = toks.iter().filter(|t| matches!(t, Tok::General)).count();
    generals > 1 || (generals == 1 && toks.iter().any(|t| number_placeholder(t) || matches!(t, Tok::At)))
}

struct RawParts<'a> {
    toks: &'a mut Vec<Tok>,
    color: &'a mut Option<FormatColor>,
    cond: &'a mut Option<Cond>,
    currency: &'a mut bool,
    locale: &'a mut LocaleTag,
}

/// Handles the content of a `[...]` tag.
fn bracket(p: &mut RawParts<'_>, content: &str) {
    let lc = content.trim().to_ascii_lowercase();
    if let Some(color) = parse_color(&lc) {
        *p.color = Some(color);
        return;
    }
    if lc.starts_with(['<', '>', '=']) {
        if let Some(c) = parse_cond(&lc) {
            *p.cond = Some(c);
        }
        return;
    }
    if let Some(body) = content.strip_prefix('$') {
        let (sym, locale) = body.split_once('-').unwrap_or((body, ""));
        p.locale.read(locale);
        if !sym.is_empty() {
            *p.currency = true;
            push_lit(p.toks, sym);
        }
        return;
    }
    let mut chars = lc.chars();
    if let Some(first) = chars.next()
        && matches!(first, 'h' | 'm' | 's')
        && lc.chars().all(|c| c == first)
    {
        let n = lc.chars().count().min(255) as u8;
        p.toks.push(Tok::Date(match first {
            'h' => DatePart::ElapsedH(n),
            'm' => DatePart::ElapsedM(n),
            _ => DatePart::ElapsedS(n),
        }));
    }
    // Anything else ([DBNum1], [natural], locale tags…) is ignored.
}

fn date_part(t: &Tok) -> Option<DatePart> {
    if let Tok::Date(d) = t { Some(*d) } else { None }
}

fn analyze(raw: Raw) -> Section {
    let Raw { mut toks, color, cond, currency, quoted_dollar, calendar, prefix, invalid, locale } = raw;
    // A system long date or time tag replaces the section's own tokens, except in a text section.
    if let Some(sys) = locale.system
        && !toks.iter().any(|t| matches!(t, Tok::At))
    {
        toks = tokenize(sys.code()).toks;
    }
    let is_date = toks.iter().any(|t| matches!(t, Tok::Date(_)));
    let has_general = toks.iter().any(|t| matches!(t, Tok::General));
    let mut sec = Section {
        toks: Vec::new(),
        color,
        cond,
        kind: SecKind::Number,
        thousands: false,
        scale: 0,
        percent: 0,
        has_at: toks.iter().any(|t| matches!(t, Tok::At)),
        has_digits: false,
        exp: false,
        fraction: false,
        currency,
        quoted_dollar,
        system_lcid: locale.system_lcid,
        fill: toks.iter().any(|t| matches!(t, Tok::Fill(_))),
        sub_digits: 0,
        needs_date: false,
        ampm: false,
        calendar,
        digit_zero: locale.digit_zero(),
        invalid,
        text_invalid: false,
    };
    if is_date {
        sec.kind = SecKind::Date;
        return analyze_date(toks, sec);
    }
    if has_general {
        sec.kind = SecKind::General;
        return analyze_general(toks, sec);
    }
    sec.has_digits = toks.iter().any(|t| matches!(t, Tok::Digit(_)));
    if sec.has_at && !sec.has_digits {
        sec.kind = SecKind::Text;
        return analyze_text(toks, sec);
    }
    // Number section. Excel rejects a calendar prefix before digits (`B20.00`, `B1#,##0`);
    // `B2General`, `B2@` and `B2"x"` show as without the prefix.
    sec.invalid |= prefix.is_some() && sec.has_digits;
    analyze_number(toks, sec)
}

/// The first date/time part at or after `from`, reading a `.` followed by `0`s as fractional
/// seconds (as [`analyze_date`] later does).
fn next_date_part(toks: &[Tok], from: usize) -> Option<DatePart> {
    let rest = toks.get(from..)?;
    rest.iter().enumerate().find_map(|(k, t)| match t {
        Tok::Date(d) => Some(*d),
        Tok::Point if rest.get(k + 1) == Some(&Tok::Digit('0')) => Some(DatePart::SubSec(1)),
        _ => None,
    })
}

fn analyze_date(mut toks: Vec<Tok>, mut sec: Section) -> Section {
    // m/mm after hours or seconds, or before seconds, means minutes.
    for i in 0..toks.len() {
        let Some(Tok::Date(DatePart::Month(n))) = toks.get(i) else { continue };
        let n = *n;
        if n > 2 {
            continue;
        }
        let prev = toks.get(..i).and_then(|s| s.iter().rev().find_map(date_part));
        let next = next_date_part(&toks, i + 1);
        let after_h_or_s = matches!(prev, Some(DatePart::Hour(_) | DatePart::ElapsedH(_) | DatePart::Second(_) | DatePart::ElapsedS(_)));
        // Measured: `m` right before fractional seconds (`m.0`, `m .00`) is minutes too.
        let before_s = matches!(next, Some(DatePart::Second(_) | DatePart::ElapsedS(_) | DatePart::SubSec(_)));
        if (after_h_or_s || before_s)
            && let Some(t) = toks.get_mut(i)
        {
            *t = Tok::Date(DatePart::Minute(n));
        }
    }
    // Observed in Excel: a section takes at most one elapsed token (`[h]:[mm]` and `[h]:mm [s]` are
    // invalid), and no plain time token of a larger unit may come before it (`h [m]`).
    sec.invalid |= !elapsed_tokens_valid(&toks);
    // Measured: a fraction (`[h] ?/?`) cannot share a section with date or time codes.
    sec.text_invalid |= fraction_bar(&toks).is_some();
    // Resolve minutes first, then apply each elapsed unit throughout this section.
    // Reusing elapsed tokens also keeps fractional-second rounding consistent.
    let elapsed_h = toks.iter().any(|t| matches!(t, Tok::Date(DatePart::ElapsedH(_))));
    let elapsed_m = toks.iter().any(|t| matches!(t, Tok::Date(DatePart::ElapsedM(_))));
    let elapsed_s = toks.iter().any(|t| matches!(t, Tok::Date(DatePart::ElapsedS(_))));
    for t in &mut toks {
        *t = match t {
            Tok::Date(DatePart::Hour(n)) if elapsed_h => Tok::Date(DatePart::ElapsedH(*n)),
            Tok::Date(DatePart::Minute(n)) if elapsed_m => Tok::Date(DatePart::ElapsedM(*n)),
            Tok::Date(DatePart::Second(n)) if elapsed_s => Tok::Date(DatePart::ElapsedS(*n)),
            _ => continue,
        };
    }
    let mut out = Vec::with_capacity(toks.len());
    let mut i = 0;
    while let Some(t) = toks.get(i) {
        if matches!(t, Tok::Point) && toks.get(i + 1) == Some(&Tok::Digit('0')) {
            let mut n = 0usize;
            while toks.get(i + 1 + n) == Some(&Tok::Digit('0')) {
                n += 1;
            }
            out.push(Tok::Date(DatePart::SubSec(n.min(255) as u8)));
            i += 1 + n;
            continue;
        }
        match t {
            Tok::Date(_) | Tok::Fill(_) => out.push(t.clone()),
            other => push_lit(&mut out, &other.literal_text()),
        }
        i += 1;
    }
    sec.sub_digits = out.iter().filter_map(|t| if let Tok::Date(DatePart::SubSec(n)) = t { Some(*n) } else { None }).max().unwrap_or(0).min(3);
    sec.needs_date = out.iter().any(|t| matches!(t, Tok::Date(d) if d.is_calendar()));
    sec.ampm = out.iter().any(|t| matches!(t, Tok::Date(DatePart::AmPm | DatePart::AP(..))));
    sec.toks = out;
    sec
}

/// Whether a date section's elapsed tokens are usable: none, or exactly one with no plain hour,
/// minute or second token of a larger unit before it (`h [m]` is invalid; `[s]:m` and
/// `h [h]:mm` are fine).
fn elapsed_tokens_valid(toks: &[Tok]) -> bool {
    // Units ranked seconds < minutes < hours.
    let elapsed_unit = |t: &Tok| match t {
        Tok::Date(DatePart::ElapsedH(_)) => Some(3u8),
        Tok::Date(DatePart::ElapsedM(_)) => Some(2),
        Tok::Date(DatePart::ElapsedS(_)) => Some(1),
        _ => None,
    };
    let plain_unit = |t: &Tok| match t {
        Tok::Date(DatePart::Hour(_)) => Some(3u8),
        Tok::Date(DatePart::Minute(_)) => Some(2),
        Tok::Date(DatePart::Second(_)) => Some(1),
        _ => None,
    };
    if toks.iter().filter(|t| elapsed_unit(t).is_some()).count() > 1 {
        return false;
    }
    let Some(at) = toks.iter().position(|t| elapsed_unit(t).is_some()) else { return true };
    let unit = toks.get(at).and_then(elapsed_unit).unwrap_or(0);
    toks.get(..at).is_none_or(|before| before.iter().filter_map(plain_unit).all(|p| p <= unit))
}

fn analyze_general(toks: Vec<Tok>, mut sec: Section) -> Section {
    let mut out = Vec::with_capacity(toks.len());
    for t in &toks {
        match t {
            Tok::General | Tok::Fill(_) => out.push(t.clone()),
            other => push_lit(&mut out, &other.literal_text()),
        }
    }
    sec.toks = out;
    sec
}

fn analyze_text(toks: Vec<Tok>, mut sec: Section) -> Section {
    let mut out = Vec::with_capacity(toks.len());
    for t in &toks {
        match t {
            Tok::At | Tok::Fill(_) => out.push(t.clone()),
            other => push_lit(&mut out, &other.literal_text()),
        }
    }
    sec.toks = out;
    sec
}

/// The first `/` that has a digit placeholder somewhere before it and a denominator after it
/// (digit placeholders, possibly past literal text, or a fixed number), with the index just past
/// that denominator.
fn fraction_bar(toks: &[Tok]) -> Option<(usize, usize)> {
    let first_digit = toks.iter().position(|t| matches!(t, Tok::Digit(_)))?;
    let rest = toks.get(first_digit..)?;
    rest.iter().enumerate().find_map(|(k, t)| {
        if !matches!(t, Tok::Slash) {
            return None;
        }
        let slash = first_digit + k;
        if matches!(toks.get(slash + 1), Some(Tok::FixedDenom(_))) {
            return Some((slash, slash + 2));
        }
        let mut end = slash + 1;
        while matches!(toks.get(end), Some(Tok::Lit(_))) {
            end += 1;
        }
        if !matches!(toks.get(end), Some(Tok::Digit(_))) {
            return None;
        }
        while matches!(toks.get(end), Some(Tok::Digit(_))) {
            end += 1;
        }
        Some((slash, end))
    })
}

/// Measured in Excel: a fraction cannot share its section with a decimal point (before the bar, or
/// right after the denominator), a scientific exponent or an `@`; such a code is refused.
fn fraction_conflicts(toks: &[Tok], has_at: bool) -> bool {
    let Some((slash, den_end)) = fraction_bar(toks) else { return false };
    let before = toks.get(..slash).unwrap_or(&[]);
    let mut seen_digit = false;
    let exp_or_point_before = before.iter().any(|t| {
        seen_digit |= matches!(t, Tok::Digit(_));
        matches!(t, Tok::Point) || (seen_digit && matches!(t, Tok::Exp { .. }))
    });
    has_at || exp_or_point_before || matches!(toks.get(den_end), Some(Tok::Point | Tok::Exp { .. }))
}

fn analyze_number(mut toks: Vec<Tok>, mut sec: Section) -> Section {
    // Number section.
    sec.text_invalid |= fraction_conflicts(&toks, sec.has_at);
    let mut seen_point = false;
    let mut seen_exp = false;
    let mut seen_digit = false;
    let mut fraction_slash = false;
    // Precomputed so each comma and slash is O(1) (a long run of them stays linear): whether the
    // first non-comma token after a position is a digit, and where the last exponent marker is.
    let mut digit_after_commas = vec![false; toks.len()];
    let mut after = false;
    for (j, t) in toks.iter().enumerate().rev() {
        if let Some(slot) = digit_after_commas.get_mut(j) {
            *slot = after;
        }
        if !matches!(t, Tok::Comma) {
            after = matches!(t, Tok::Digit(_));
        }
    }
    let last_exp = toks.iter().rposition(|t| matches!(t, Tok::Exp { .. }));
    let scientific = toks.iter().skip_while(|t| !matches!(t, Tok::Digit(_))).any(|t| matches!(t, Tok::Exp { .. }));
    for i in 0..toks.len() {
        let Some(t) = toks.get(i).cloned() else { break };
        let replace = match t {
            Tok::Digit(_) => {
                seen_digit = true;
                None
            }
            Tok::Point => {
                if seen_point || seen_exp {
                    Some(Tok::Lit(".".into()))
                } else {
                    seen_point = true;
                    None
                }
            }
            Tok::Percent => {
                sec.percent += 1;
                None
            }
            Tok::Exp { .. } => {
                if seen_exp || !seen_digit {
                    Some(Tok::Lit(t.literal_text()))
                } else {
                    seen_exp = true;
                    sec.exp = true;
                    None
                }
            }
            Tok::Comma => {
                let next_digit = digit_after_commas.get(i).copied().unwrap_or(false);
                if seen_digit && next_digit && !seen_point && !seen_exp {
                    sec.thousands = true;
                    Some(Tok::Lit(String::new()))
                } else if seen_digit && scientific {
                    // Observed: a scientific section never scales; any other comma after the
                    // first digit shows nothing (`#,e+#`, `#e+#,`, `#e+000,00`).
                    Some(Tok::Lit(String::new()))
                } else if seen_digit && !next_digit {
                    sec.scale += 1;
                    Some(Tok::Lit(String::new()))
                } else {
                    Some(Tok::Lit(",".into()))
                }
            }
            Tok::Slash => {
                // Literal text may sit between the bar and the denominator (`#/ #`, `# ?=/=?`).
                let next_ok = matches!(toks.get(i + 1), Some(Tok::FixedDenom(_)))
                    || matches!(toks.get(i + 1..).and_then(|s| s.iter().find(|t| !matches!(t, Tok::Lit(_)))), Some(Tok::Digit(_)));
                // An exponent kept before this bar (`seen_exp`) or any marker still ahead of it.
                let has_exp = seen_exp || last_exp.is_some_and(|l| l > i);
                if !fraction_slash && seen_digit && next_ok && !seen_point && !has_exp {
                    fraction_slash = true;
                    sec.fraction = true;
                    None
                } else {
                    Some(Tok::Lit("/".into()))
                }
            }
            Tok::FixedDenom(ref s) => {
                if matches!(i.checked_sub(1).and_then(|p| toks.get(p)), Some(Tok::Slash)) && sec.fraction {
                    None
                } else {
                    Some(Tok::Lit(s.clone()))
                }
            }
            _ => None,
        };
        if let Some(r) = replace
            && let Some(slot) = toks.get_mut(i)
        {
            *slot = r;
        }
    }
    if sec.fraction {
        // Measured: past the denominator, digit placeholders are literal text (`?/? 0.0`).
        if let Some((_, den_end)) = fraction_bar(&toks) {
            for t in toks.iter_mut().skip(den_end) {
                if let Tok::Digit(c) = t {
                    *t = Tok::Lit(c.to_string());
                }
            }
        }
        // A decimal point in a fraction section is literal.
        for t in toks.iter_mut() {
            if matches!(t, Tok::Point) {
                *t = Tok::Lit(".".into());
            }
        }
    }
    // Merge literals (removed commas left empty ones).
    let mut out = Vec::with_capacity(toks.len());
    for t in toks {
        match t {
            Tok::Lit(s) => push_lit(&mut out, &s),
            other => out.push(other),
        }
    }
    sec.toks = out;
    sec
}

/// Parses a whole format code into its sections.
pub(crate) fn parse_sections(code: &str) -> Vec<Section> {
    let (parts, too_many) = split_sections(code);
    let count = parts.len();
    let mut whole_code_invalid = too_many;
    let mut sections: Vec<Section> = parts
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let raw = tokenize(s);
            // A system date or time tag replaces the section's tokens, so its own are not checked.
            let mixed = k < 3 && raw.locale.system.is_none() && date_beside_placeholder(&raw.toks);
            whole_code_invalid |= misplaced_codes(&raw.toks, k, count);
            let mut sec = analyze(raw);
            sec.invalid |= mixed;
            sec
        })
        .collect();
    if whole_code_invalid && let Some(first) = sections.first_mut() {
        first.invalid = true;
    }
    if ends_with_lone_upper_b(code)
        && let Some(last) = sections.last_mut()
    {
        last.invalid = true;
    }
    sections
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_split() {
        assert_eq!(split_sections("0;-0;;@").0.len(), 4);
        assert_eq!(split_sections("\"a;b\"0").0.len(), 1);
        assert_eq!(split_sections("\\;0").0.len(), 1);
        assert!(split_sections("0;0;0;0;0;0").1);
    }

    #[test]
    fn minutes_vs_months() {
        let s = parse_sections("h:mm");
        assert!(s[0].toks.contains(&Tok::Date(DatePart::Minute(2))));
        let s = parse_sections("m/d");
        assert!(s[0].toks.contains(&Tok::Date(DatePart::Month(1))));
        let s = parse_sections("mm:ss");
        assert!(s[0].toks.contains(&Tok::Date(DatePart::Minute(2))));
    }

    #[test]
    fn commas() {
        let s = &parse_sections("#,##0,")[0];
        assert!(s.thousands);
        assert_eq!(s.scale, 1);
        let s = &parse_sections("0.0,,")[0];
        assert!(!s.thousands);
        assert_eq!(s.scale, 2);
    }
}
