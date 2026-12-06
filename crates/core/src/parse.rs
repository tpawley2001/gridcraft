//! Parsing what people type into a cell (and numeric text in formulas).
//!
//! Recognises numbers with thousands separators, percentages, currency, scientific notation,
//! fractions (`1 1/2`), dates (`3/4/2026`, `2026-03-04`, `4-Mar-2026`, `Mar 4, 2026`), times
//! (`10:30`, `10:30:15 PM`) and date-times. Locale: en-US.

use crate::date::{DateSystem, MONTHS, serial_from_ymd, time_fraction};
use crate::value::{CellError, Value};

/// A parsed entry: its value and the number format Excel would apply automatically.
#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
    pub value: Value,
    pub format: Option<&'static str>,
}

/// Selects date-text rules for typed entry or formula text conversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseMode {
    Typed,
    Formula,
}

/// Interprets typed cell input (not formulas). Text that isn't a number, date, boolean or error
/// stays text. A leading apostrophe forces text.
pub fn parse_input(s: &str, sys: DateSystem) -> Parsed {
    parse_input_with(s, sys, ParseMode::Typed)
}

/// Like [`parse_input`], with date-text rules selected for the caller.
pub fn parse_input_with(s: &str, sys: DateSystem, mode: ParseMode) -> Parsed {
    if s.is_empty() {
        return Parsed { value: Value::Empty, format: None };
    }
    if let Some(rest) = s.strip_prefix('\'') {
        return Parsed { value: Value::text(rest), format: None };
    }
    let t = trim_spaces(s);
    if t.eq_ignore_ascii_case("TRUE") {
        return Parsed { value: Value::Bool(true), format: None };
    }
    if t.eq_ignore_ascii_case("FALSE") {
        return Parsed { value: Value::Bool(false), format: None };
    }
    if let Some(e) = CellError::parse(t) {
        return Parsed { value: Value::Error(e), format: None };
    }
    if let Some((n, f)) = parse_numeric(t, sys, mode) {
        return Parsed { value: Value::number(n), format: f };
    }
    Parsed { value: Value::text(s), format: None }
}

/// The most places "Automatically insert a decimal point" takes, either way.
pub const MAX_FIXED_DECIMAL_PLACES: i32 = 100;

/// The entry text for a typed whole number under "Automatically insert a decimal point" with
/// `places` places: `2834` with 2 places is `28.34`, with -2 places `283400`. Only a plain whole
/// number qualifies (ASCII digits after an optional sign, optionally with thousands separators in
/// groups of three, which are dropped); anything else, 0 places, more than
/// [`MAX_FIXED_DECIMAL_PLACES`] either way, or a result too large for a number gives `None`, and
/// the entry is read as typed.
pub fn fixed_decimal(text: &str, places: i32) -> Option<String> {
    if places == 0 || places.unsigned_abs() > MAX_FIXED_DECIMAL_PLACES.unsigned_abs() {
        return None;
    }
    let t = text.trim();
    let (neg, body) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let digits: String = if body.contains(',') {
        let groups: Vec<&str> = body.split(',').collect();
        let first = groups.first()?;
        if first.is_empty() || first.len() > 3 || groups.iter().skip(1).any(|g| g.len() != 3) {
            return None;
        }
        groups.concat()
    } else {
        body.to_string()
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let digits = digits.trim_start_matches('0');
    let shift = usize::try_from(places.unsigned_abs()).ok()?;
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if places < 0 {
        out.push_str(if digits.is_empty() { "0" } else { digits });
        if !digits.is_empty() {
            out.extend(std::iter::repeat_n('0', shift));
        }
    } else {
        let len = digits.len();
        if len > shift {
            out.push_str(digits.get(..len - shift)?);
            out.push('.');
            out.push_str(digits.get(len - shift..)?);
        } else {
            out.push_str("0.");
            out.extend(std::iter::repeat_n('0', shift - len));
            out.push_str(digits);
        }
    }
    out.parse::<f64>().ok().filter(|n| n.is_finite())?;
    Some(out)
}

/// Number text as Excel stores a number the user types: only the first 15 significant digits are kept,
/// the rest are cut (not rounded). Whole-number digits past the 15th become `0`, fraction digits past
/// it are dropped; leading zeros don't count, and the exponent after `e`/`E` is kept as typed. Other
/// characters (sign, `$`, `,`, `%`) pass through, so the result reads the way the input did.
pub fn keep_15_digits(num: &str) -> String {
    let mut out = String::with_capacity(num.len());
    let mut significant = 0usize;
    // Byte offset of the `.` in `out`, and whether a fraction digit was kept / dropped after it.
    let mut point: Option<usize> = None;
    let (mut kept_frac, mut dropped_frac) = (false, false);
    let mut in_exponent = false;
    let finish_fraction = |out: &mut String, point: Option<usize>, kept: bool, dropped: bool| {
        // `1234567890123456.7` keeps no fraction digit: drop the point too, so the text stays a plain number.
        if let Some(at) = point
            && dropped
            && !kept
            && out.get(at..at + 1) == Some(".")
            && at + 1 == out.len()
        {
            out.truncate(at);
        }
    };
    for c in num.chars() {
        if in_exponent {
            out.push(c);
            continue;
        }
        match c {
            'e' | 'E' => {
                finish_fraction(&mut out, point, kept_frac, dropped_frac);
                in_exponent = true;
                out.push(c);
            }
            '.' => {
                point = Some(out.len());
                out.push(c);
            }
            '0'..='9' => {
                if significant > 0 || c != '0' {
                    significant += 1;
                }
                if significant <= 15 {
                    out.push(c);
                    kept_frac |= point.is_some();
                } else if point.is_none() {
                    out.push('0');
                } else {
                    dropped_frac = true;
                }
            }
            _ => {
                finish_fraction(&mut out, point, kept_frac, dropped_frac);
                out.push(c);
            }
        }
    }
    if !in_exponent {
        finish_fraction(&mut out, point, kept_frac, dropped_frac);
    }
    out
}

/// Numeric text as arithmetic coerces it ("1,000", "50%", "$3", "1/2/2020", "10:00").
pub fn parse_number_text(s: &str) -> Option<f64> {
    parse_number_text_in(s, DateSystem::D1900)
}

/// Like [`parse_number_text`], with date text read in the given workbook date system.
/// Arabic-Indic digits (U+0660..U+0669) read as the digits 0..9, as in Excel; other digit sets
/// (fullwidth among them) are not numbers.
pub fn parse_number_text_in(s: &str, sys: DateSystem) -> Option<f64> {
    let ascii;
    let s = if s.contains(is_arabic_indic_digit) {
        ascii = s.chars().map(arabic_indic_to_ascii).collect::<String>();
        ascii.as_str()
    } else {
        s
    };
    let t = trim_spaces(s);
    let n = parse_numeric(t, sys, ParseMode::Formula)?.0;
    // As typed entry does, only the first 15 significant digits count (cut, not rounded).
    let n = parse_numeric(&keep_15_digits(t), sys, ParseMode::Formula).map_or(n, |(cut, _)| cut);
    if n == 0.0 && underflows(t) {
        return None;
    }
    in_text_number_range(n)
}

/// Exponent number text with a nonzero digit that still reads as 0: too small for any number (`1E-400`).
fn underflows(t: &str) -> bool {
    let Some((mantissa, _)) = t.split_once(['e', 'E']) else {
        return false;
    };
    t.chars().filter(char::is_ascii_alphabetic).count() == 1 && mantissa.bytes().any(|b| (b'1'..=b'9').contains(&b))
}

/// Text past Excel's number range is not a number: a magnitude from 1E+308 up (9.99999999999999E+307 is
/// the largest), or one below 1E-309 (measured: "1E-310" and "1E-400" refused). From 1E-309 up to the
/// smallest normal number (a subnormal) the text reads as 0 (measured: "1E-309"), as a formula literal does.
fn in_text_number_range(n: f64) -> Option<f64> {
    let m = n.abs();
    if !m.is_finite() || m >= 1E+308 || (m > 0.0 && m < 1E-309) {
        None
    } else if m < f64::MIN_POSITIVE {
        Some(0.0)
    } else {
        Some(n)
    }
}

fn is_arabic_indic_digit(c: char) -> bool {
    ('\u{660}'..='\u{669}').contains(&c)
}

fn arabic_indic_to_ascii(c: char) -> char {
    if is_arabic_indic_digit(c) { char::from_digit(c as u32 - 0x660, 10).unwrap_or(c) } else { c }
}

/// Drops the plain spaces around typed text. Excel keeps a no-break space, tab or line break
/// around digits as part of the text, so such a value stays text.
fn trim_spaces(s: &str) -> &str {
    s.trim_matches(' ')
}

/// Whether typed cell input is meant as a formula: it starts with `=`, or, as Lotus 1-2-3 users
/// type it, with `+` or `-` and isn't a number on its own (`+5+4` is `=+5+4`, `-5` the number -5,
/// a lone `+` or `-` text). A leading space or apostrophe makes the input text. Callers parse
/// the formula; a `+` or `-` entry that doesn't parse (`--`) stays text, as in Excel. So does `+`
/// before a time (`+1:30`), while `-1:30` is a formula (rows 1 to 30), as Excel for the web does.
pub fn starts_formula(input: &str) -> bool {
    input.starts_with('=')
        || (input.len() > 1
            && input.starts_with(['+', '-'])
            && parse_number_text(input).is_none()
            && !input.strip_prefix('+').is_some_and(|time| time.contains(':') && parse_number_text(time).is_some()))
}

/// Text that Excel's "Number Stored as Text" check flags: it would be a number if typed (signs,
/// thousands separators, currency, percent, exponent, a parenthesised negative). Dates, times and
/// fractions kept as text are not flagged, as in Excel.
pub fn number_stored_as_text(s: &str) -> Option<f64> {
    let t = trim_spaces(s);
    // The same parentheses typed entry reads, accounting forms included: `$(5)`, `(5)%`.
    match parenthesized(t) {
        Some(inner) if inner.strip_prefix('$').map_or(inner.as_str(), str::trim_start).starts_with(['-', '+', '(']) => None,
        Some(inner) => parse_plain(&inner).map(|(n, _)| -n),
        None => parse_plain(t).map(|(n, _)| n),
    }
}

fn parse_numeric(t: &str, sys: DateSystem, mode: ParseMode) -> Option<(f64, Option<&'static str>)> {
    // Parenthesised negatives: (100) = -100, and the accounting forms `$(100)` and `(5)%`.
    if let Some(inner) = parenthesized(t) {
        // Excel reads no sign and no nested parentheses inside: `(-5)`, `($-5)`, `((5))`.
        if inner.strip_prefix('$').map_or(inner.as_str(), str::trim_start).starts_with(['-', '+', '(']) {
            return None;
        }
        let r = parse_plain(&inner).or_else(|| parse_fraction(&inner).map(|n| (n, Some("# ?/?"))));
        return r.map(|(n, f)| (-n, f));
    }
    parse_unparenthesised(t, sys, mode)
}

fn parse_unparenthesised(t: &str, sys: DateSystem, mode: ParseMode) -> Option<(f64, Option<&'static str>)> {
    if t.is_empty() {
        return None;
    }
    if let Some(r) = parse_plain(t) {
        return Some(r);
    }
    if let Some(r) = parse_fraction(t) {
        return Some((r, Some("# ?/?")));
    }
    // In formula text a mixed number takes a currency sign or a percent sign, as a plain number
    // does: `$1 1/2` is 1.5 and `1 1/2%` is 0.015 (not both, as `$5%` is not a number).
    if mode == ParseMode::Formula {
        if let Some(r) = t.strip_prefix('$').and_then(|r| parse_fraction(r.trim_start())) {
            return Some((r, Some("# ?/?")));
        }
        if let Some(r) = t.strip_suffix('%').and_then(|r| parse_fraction(r.trim_end())) {
            return Some((r / 100.0, Some("# ?/?")));
        }
    }
    if let Some(r) = parse_datetime(t, sys, mode) {
        return Some(r);
    }
    None
}

/// The number inside accounting parentheses, as plain text: `(5)` gives `5`. A dollar sign may
/// stand before them (`$(5)` reads as `($5)`) and a percent sign after them (`(5)%` reads as
/// `(5%)`), with spaces around either. The caller reads only a plain number or a fraction from it.
fn parenthesized(t: &str) -> Option<String> {
    let (currency, rest) = match t.strip_prefix('$') {
        Some(r) => ("$", r.trim_start()),
        None => ("", t),
    };
    let rest = rest.strip_prefix('(')?;
    let (body, percent) = match rest.strip_suffix(')') {
        Some(b) => (b, ""),
        None => (rest.strip_suffix('%')?.trim_end().strip_suffix(')')?, "%"),
    };
    Some(format!("{currency}{}{percent}", body.trim()))
}

/// Signs, currency, thousands separators, percent, exponent.
fn parse_plain(t: &str) -> Option<(f64, Option<&'static str>)> {
    let mut s = t;
    let mut neg = false;
    let mut currency = false;
    let mut percent = false;
    if let Some(r) = s.strip_prefix('-') {
        neg = true;
        s = r.trim_start();
    } else if let Some(r) = s.strip_prefix('+') {
        s = r.trim_start();
    }
    if let Some(r) = s.strip_prefix('$') {
        currency = true;
        s = r.trim_start();
        if !neg && let Some(r2) = s.strip_prefix('-') {
            neg = true;
            s = r2;
        }
    }
    if let Some(r) = s.strip_prefix('%') {
        percent = true;
        s = r.trim_start();
    } else if let Some(r) = s.strip_suffix('%') {
        percent = true;
        s = r.trim_end();
    }
    // Excel reads `$5` and `5%` but not `$5%`.
    if s.is_empty() || currency && percent {
        return None;
    }
    let has_sep = s.contains(',');
    let digits: String = if has_sep {
        // Group only the mantissa's integer part; the exponent follows it unchanged.
        let (mantissa, exponent) = s.find(['e', 'E']).and_then(|i| Some((s.get(..i)?, s.get(i..)?))).unwrap_or((s, ""));
        let (int, frac) = mantissa.split_once('.').map_or((mantissa, None), |(a, b)| (a, Some(b)));
        let groups: Vec<&str> = int.split(',').collect();
        let first = groups.first()?;
        if first.is_empty()
            || first.len() > 3
            || groups.iter().skip(1).any(|g| g.len() != 3)
            || groups.iter().any(|g| !g.bytes().all(|b| b.is_ascii_digit()))
        {
            return None;
        }
        let mut d = groups.concat();
        if let Some(f) = frac {
            d.push('.');
            d.push_str(f);
        }
        d.push_str(exponent);
        d
    } else {
        s.to_string()
    };
    let b = digits.as_bytes();
    if !b.iter().all(|c| c.is_ascii_digit() || matches!(c, b'.' | b'e' | b'E' | b'+' | b'-')) {
        return None;
    }
    if !b.first().is_some_and(|c| c.is_ascii_digit() || *c == b'.') {
        return None;
    }
    let mut n: f64 = digits.parse().ok()?;
    if !n.is_finite() {
        return None;
    }
    let sci = digits.contains(['e', 'E']);
    if percent {
        n /= 100.0;
    }
    if neg {
        n = -n;
    }
    let fmt = if currency {
        Some(if digits.contains('.') { "\"$\"#,##0.00" } else { "\"$\"#,##0" })
    } else if percent {
        Some(if digits.contains('.') { "0.00%" } else { "0%" })
    } else if sci {
        Some("0.00E+00")
    } else if has_sep {
        Some(if digits.contains('.') { "#,##0.00" } else { "#,##0" })
    } else {
        None
    };
    Some((n, fmt))
}

/// A plain ASCII number: digits, with an optional `.digits` fraction when `frac` is set. Rejects
/// `nan`, `inf`, signs and exponents that `f64::from_str` would accept, and digits too many for a
/// finite number (#2163).
fn plain_number(s: &str, frac: bool) -> Option<f64> {
    let (int, dec) = match s.split_once('.') {
        Some((i, d)) if frac => (i, Some(d)),
        _ => (s, None),
    };
    let digits = |x: &str| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit());
    if !digits(int) || dec.is_some_and(|d| !digits(d)) {
        return None;
    }
    s.parse().ok().filter(|x: &f64| x.is_finite())
}

/// `1/2` (only with a whole part, else it's a date), `1 1/2`, `0 3/4`. Exactly one space parts
/// the whole number from the fraction: `1  1/2` is not a number.
fn parse_fraction(t: &str) -> Option<f64> {
    let (whole, frac) = t.split_once(' ')?;
    if frac.starts_with(' ') {
        return None;
    }
    let neg = whole.starts_with('-');
    let w = plain_number(whole.trim_start_matches('-'), false)?;
    let (a, b) = frac.trim().split_once('/')?;
    let a = plain_number(a, false)?;
    let b = plain_number(b, false)?;
    if b == 0.0 || !w.is_finite() {
        return None;
    }
    let v = w + a / b;
    if !v.is_finite() {
        return None;
    }
    Some(if neg { -v } else { v })
}

fn month_from_name(s: &str) -> Option<u32> {
    let l = s.to_ascii_lowercase();
    if l.len() < 3 {
        return None;
    }
    MONTHS.iter().position(|m| m.to_ascii_lowercase().starts_with(&l)).map(|i| i as u32 + 1)
}

/// Time part: `h:mm`, `h:mm:ss`, `h:mm:ss.000`, `h AM`, with optional AM/PM. Formula text needs a
/// space before AM/PM (`10PM` is no time) and ignores one trailing colon (`1:30:` is 1:30).
fn parse_time(t: &str, mode: ParseMode) -> Option<(f64, bool, bool)> {
    let t = t.trim();
    let mut lower = t.to_ascii_lowercase();
    if mode == ParseMode::Formula
        && let Some(b) = lower.strip_suffix(':')
        && b.contains(':')
        && !b.ends_with(':')
    {
        lower.truncate(b.len());
    }
    let formula = mode == ParseMode::Formula;
    let spaced = |b: &str| !formula || b.ends_with(char::is_whitespace);
    let single_suffix = |suffix| lower.strip_suffix(suffix).filter(|b| b.contains(':') || b.ends_with(char::is_whitespace));
    let (body, ampm) = if let Some(b) = lower.strip_suffix("am").or_else(|| single_suffix('a')) {
        if !spaced(b) {
            return None;
        }
        (b.trim().to_string(), Some(false))
    } else if let Some(b) = lower.strip_suffix("pm").or_else(|| single_suffix('p')) {
        if !spaced(b) {
            return None;
        }
        (b.trim().to_string(), Some(true))
    } else {
        (lower.clone(), None)
    };
    let parts: Vec<&str> = body.split(':').collect();
    if parts.len() == 1 && ampm.is_none() {
        return None;
    }
    if parts.len() > 3 || parts.iter().any(|p| p.starts_with('+')) {
        return None;
    }
    // Two fields with a seconds fraction ("59:59.5") are minutes:seconds, not hours:minutes.
    let min_sec = parts.len() == 2 && ampm.is_none() && parts.get(1).is_some_and(|p| p.contains('.'));
    let (mut h, m, s) = if min_sec {
        let m = match parts.first() {
            Some(p) if p.len() <= 4 => plain_number(p, false)?,
            _ => return None,
        };
        (0.0, m, seconds_field(parts.get(1)?)?)
    } else {
        let h = plain_number(parts.first()?, false)?;
        // Only h: permits an empty field. Minute and second integer fields have at most four digits.
        let m = match parts.get(1) {
            Some(&"") if parts.len() == 2 => 0.0,
            Some(p) if p.len() <= 4 => plain_number(p, false)?,
            None => 0.0,
            _ => return None,
        };
        let s = match parts.get(2) {
            Some(p) => seconds_field(p)?,
            None => 0.0,
        };
        (h, m, s)
    };
    // Below hour 24, minutes and seconds carry ("0:120" is 2:00, "0:0:3600" is 1:00); from hour 24
    // on both must stay under 60 ("25:61" and "25:59:60" are no time). With AM/PM minutes never carry.
    if (ampm.is_some() || h >= 24.0) && m >= 60.0 || h >= 24.0 && s >= 60.0 || h < 0.0 || m < 0.0 || s < 0.0 {
        return None;
    }
    if let Some(pm) = ampm {
        if !(0.0..=12.0).contains(&h) {
            return None;
        }
        if h == 12.0 {
            h = 0.0;
        }
        if pm {
            h += 12.0;
        }
    } else if h >= 10000.0 {
        return None;
    }
    Some((time_fraction(h, m, s), parts.len() == 3 || min_sec, ampm.is_some()))
}

/// A seconds field of time text: up to four integer digits and an optional fraction, which is
/// rounded half up to whole milliseconds as Excel does (`0.4995` is `0.5`, `0.00049` is `0`). The
/// rounding is decimal, on the digits as written, so it doesn't depend on binary representation.
fn seconds_field(p: &str) -> Option<f64> {
    let (int, dec) = p.split_once('.').map_or((p, None), |(i, d)| (i, Some(d)));
    if int.len() > 4 {
        return None;
    }
    let whole = plain_number(int, false)?;
    let Some(dec) = dec else { return Some(whole) };
    if dec.is_empty() || !dec.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let digit = |i: usize| dec.as_bytes().get(i).map_or(0, |b| u32::from(b - b'0'));
    let ms = digit(0) * 100 + digit(1) * 10 + digit(2) + u32::from(digit(3) >= 5);
    Some((whole * 1000.0 + f64::from(ms)) / 1000.0)
}

fn parse_date(t: &str, sys: DateSystem, mode: ParseMode) -> Option<(f64, &'static str)> {
    let t = t.trim().trim_end_matches(',');
    let num = |s: &str| {
        let s = s.trim();
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        s.parse::<i64>().ok()
    };
    // ISO yyyy-mm-dd or yyyy/mm/dd. Dots separate a typed date only; formula text (en-US) reads
    // `2024.1.5` as no date.
    let seps: &[char] = if mode == ParseMode::Formula { &['/', '-'] } else { &['/', '-', '.'] };
    let parts: Vec<&str> = t.split(seps).collect();
    if parts.len() == 3 {
        let (a, b, c) = (parts.first()?.trim(), parts.get(1)?.trim(), parts.get(2)?.trim());
        // Dots separate a date only around a four-digit year ("1.2.3" is no date).
        if t.contains('.') && a.len() != 4 && c.len() != 4 {
            return None;
        }
        if a.len() == 4
            && let (Some(y), Some(m), Some(d)) = (num(a), num(b), num(c))
        {
            return valid_ymd(sys, y, m, d).map(|s| (s, "yyyy-mm-dd"));
        }
        if let (Some(m), Some(d), Some(y)) = (num(a), num(b), num(c)) {
            let y = if c.len() <= 2 { if y < 30 { 2000 + y } else { 1900 + y } } else { y };
            return valid_ymd(sys, y, m, d).map(|s| (s, "m/d/yyyy"));
        }
    }
    if parts.len() == 2 {
        let (a, b) = (parts[0].trim(), parts[1].trim());
        // m/d in the current year is ambiguous without a clock; use month/day of 2026? Excel uses
        // the current year. We accept d-mmm / mmm-d only with month names, and m/d → current year.
        if let (Some(m), Some(d)) = (num(a), num(b)) {
            let y = current_year();
            if (1..=12).contains(&m) && (1..=31).contains(&d) {
                return valid_ymd(sys, y, m, d).map(|s| (s, "d-mmm"));
            }
            // m/yyyy
            if (1..=12).contains(&m) && b.len() == 4 {
                return valid_ymd(sys, d, m, 1).map(|s| (s, "mmm-yy"));
            }
        }
    }
    month_name_date(t, sys, mode)
}

/// Where a part of month-name date text sits against the part before it.
#[derive(Clone, Copy, PartialEq)]
enum Sep {
    /// Touching the previous part, or only spaces between them.
    Plain,
    /// A `-` or `/` (spaces around it allowed).
    Dash,
    /// A `,` without a following space.
    Comma,
    /// A `,` followed by at least one space.
    CommaSpace,
}

/// Date text with a month name, as Excel reads it: day first (`1Jan`, `15 Mar`, `1-Jan-2021`,
/// `15Mar2024`) or month first (`Jan1`, `Mar 15`, `March 2024`, `Jan 1, 2021`). Parts touch or are
/// separated by spaces, `-` or `/`; a comma only goes before the year of `month day, year`. A missing
/// day is the 1st and a missing year the current year. A month name then one or two digits is a day
/// when that day exists in the current year, otherwise a two-digit year (`Jan 32` is January 1932).
fn month_name_date(t: &str, sys: DateSystem, mode: ParseMode) -> Option<(f64, &'static str)> {
    // At most three parts of at most nine characters ("September"), so long text stops early.
    let mut parts: [(Sep, &str); 3] = [(Sep::Plain, ""); 3];
    let mut n = 0usize;
    let mut sep = Sep::Plain;
    let mut seen_sep = false;
    let mut chars = t.char_indices().peekable();
    while let Some((start, c)) = chars.next() {
        match c {
            ' ' => {
                if sep == Sep::Comma {
                    sep = Sep::CommaSpace;
                }
                continue;
            }
            '-' | '/' | ',' => {
                if seen_sep || n == 0 {
                    return None;
                }
                seen_sep = true;
                sep = if c == ',' { Sep::Comma } else { Sep::Dash };
                continue;
            }
            _ if c.is_ascii_alphanumeric() => {}
            _ => return None,
        }
        let digit = c.is_ascii_digit();
        let mut end = start + 1;
        while let Some(&(i, c)) = chars.peek() {
            if !c.is_ascii_alphanumeric() || c.is_ascii_digit() != digit {
                break;
            }
            if i + 1 - start > 9 {
                return None;
            }
            end = i + 1;
            chars.next();
        }
        *parts.get_mut(n)? = (sep, t.get(start..end)?);
        n += 1;
        sep = Sep::Plain;
        seen_sep = false;
    }
    if seen_sep {
        return None;
    }
    let parts = parts.get(..n)?;
    let is_num = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let num = |s: &str| if is_num(s) && s.len() <= 4 { s.parse::<i64>().ok() } else { None };
    // Two-digit years: 00-29 are 20xx, 30-99 are 19xx.
    let year = |s: &str| {
        let y = num(s)?;
        match s.len() {
            1 | 2 => Some(if y < 30 { 2000 + y } else { 1900 + y }),
            4 => Some(y),
            _ => None,
        }
    };
    let day = |s: &str| if s.len() <= 2 { num(s) } else { None };
    let comma_at = |k: usize| parts.get(k).is_some_and(|(s, _)| matches!(s, Sep::Comma | Sep::CommaSpace));
    match *parts {
        // 1Jan, 15-Mar, 2 March
        [(_, d), (_, m)] if is_num(d) => {
            if comma_at(1) {
                return None;
            }
            let (d, m) = (day(d)?, month_from_name(m)?);
            valid_ymd(sys, current_year(), m as i64, d).map(|s| (s, "d-mmm"))
        }
        // 1Jan21, 1 Jan 2021, 1-Jan-2021
        [(_, d), (_, m), (_, y)] if is_num(d) => {
            if comma_at(1) || comma_at(2) {
                return None;
            }
            let (d, m, y) = (day(d)?, month_from_name(m)?, year(y)?);
            valid_ymd(sys, y, m as i64, d).map(|s| (s, "d-mmm-yy"))
        }
        // Jan1, Mar 15, Jan-21, Jan 32, March 2024
        [(_, m), (_, v)] => {
            if comma_at(1) {
                return None;
            }
            let m = month_from_name(m)?;
            let d = num(v)?;
            if v.len() <= 2 {
                let y = current_year();
                let max = crate::date::days_in_month(y as i32, m) as i64;
                if (1..=max).contains(&d) {
                    return valid_ymd(sys, y, m as i64, d).map(|s| (s, "d-mmm"));
                }
            }
            valid_ymd(sys, year(v)?, m as i64, 1).map(|s| (s, "mmm-yy"))
        }
        // Jan 1, 2021 / March 4 26
        [(_, m), (_, d), (year_sep, y)] => {
            // Formula conversion requires a comma followed by a space before the year.
            if comma_at(1) || mode == ParseMode::Formula && year_sep != Sep::CommaSpace {
                return None;
            }
            let (m, d, y) = (month_from_name(m)?, day(d)?, year(y)?);
            valid_ymd(sys, y, m as i64, d).map(|s| (s, "d-mmm-yy"))
        }
        _ => None,
    }
}

fn valid_ymd(sys: DateSystem, y: i64, m: i64, d: i64) -> Option<f64> {
    // Dates before 1900 stay text (`DATE()` would add 1900 to such a year).
    if !(1..=12).contains(&m) || d < 1 || y < 1900 {
        return None;
    }
    let max = crate::date::days_in_month_in(sys, y as i32, m as u32) as i64;
    if d > max {
        return None;
    }
    serial_from_ymd(sys, y, m, d)
}

/// The year used for dates typed without one, from the computer's local date (browser clock on
/// wasm). Falls back to 2026 only when no clock is available.
pub fn current_year() -> i64 {
    if let Some(ms) = crate::date::unix_now_ms() {
        let days = ((ms + crate::date::local_offset_ms(ms)) / 86_400_000.0).floor() as i64;
        return crate::date::civil_from_days(days).0 as i64;
    }
    2026
}

fn parse_datetime(t: &str, sys: DateSystem, mode: ParseMode) -> Option<(f64, Option<&'static str>)> {
    if let Some((tf, secs, ampm)) = parse_time(t, mode) {
        let f = match (secs, ampm) {
            // 24 hours or more: elapsed hours, so 25:00 shows as 25:00:00, not 1:00.
            _ if tf >= 1.0 => "[h]:mm:ss",
            (false, false) => "h:mm",
            (true, false) => "h:mm:ss",
            (false, true) => "h:mm AM/PM",
            (true, true) => "h:mm:ss AM/PM",
        };
        return Some((tf, Some(f)));
    }
    if let Some((d, f)) = parse_date(t, sys, mode) {
        return Some((d, Some(f)));
    }
    // date + time: split at the last space(s) before a time-looking tail. Only splits where the
    // tail could be a time are tried: a long tail can't parse, so this stays linear in the text
    // instead of reparsing every prefix for every space (one long text field quadratic). Formula
    // text also takes an hour with AM/PM (`1/15/2024 10 PM`) but no comma before the time.
    let formula = mode == ParseMode::Formula;
    let ampm_tail = |b: &str| {
        let l = b.to_ascii_lowercase();
        l.ends_with(" am") || l.ends_with(" pm")
    };
    for (i, _) in t.match_indices(' ') {
        let Some(b) = t.get(i + 1..) else { continue };
        let bytes = b.as_bytes();
        if b.len() > 36 || !bytes.first().is_some_and(u8::is_ascii_digit) || !(b.contains(':') || formula && ampm_tail(b)) {
            continue;
        }
        let Some(a) = t.get(..i) else { continue };
        if formula && a.trim_end().ends_with(',') {
            continue;
        }
        if let (Some((d, _)), Some((tf, _, _))) = (parse_date(a, sys, mode), parse_time(b, mode)) {
            return Some((d + tf, Some("m/d/yyyy h:mm")));
        }
    }
    // Formula text also reads the time before the date (`10:30 2024-01-15`, `1:30 PM 1/15/2024`).
    // Only heads short enough to be a time are tried, so this too stays linear.
    if formula {
        for (i, _) in t.match_indices(' ') {
            if i > 36 {
                break;
            }
            let (Some(a), Some(b)) = (t.get(..i), t.get(i + 1..)) else { continue };
            if !a.as_bytes().first().is_some_and(u8::is_ascii_digit) {
                break;
            }
            if let Some((tf, _, _)) = parse_time(a, mode)
                && let Some((d, _)) = parse_date(b, sys, mode)
            {
                return Some((d + tf, Some("m/d/yyyy h:mm")));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A seconds fraction rounds half up to whole milliseconds on its written digits; two fields
    /// read as minutes:seconds only with a fraction.
    #[test]
    fn time_text_seconds_fraction_rounds_to_milliseconds() {
        let secs = |t: &str| parse_number_text(t).map(|v| v * 86400.0);
        let near = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 1e-6);
        assert!(near(secs("0:0:0.4995"), 0.5));
        assert!(near(secs("0:0:0.4994"), 0.499));
        assert!(near(secs("0:0:0.00049"), 0.0));
        assert!(near(secs("59:59.5"), 3599.5));
        assert!(near(secs("1:30"), 5400.0));
        assert!(secs("0:0:.5").is_none());
    }

    fn p(s: &str) -> Parsed {
        parse_input(s, DateSystem::D1900)
    }

    /// "Automatically insert a decimal point" shifts only plain whole numbers, and the shifted text
    /// reads as the number typing it would give.
    #[test]
    fn fixed_decimal_shifts_whole_numbers_only() {
        for (entry, places, want) in
            [("2834", 2, "28.34"), ("-5", 2, "-0.05"), ("1,234", 2, "12.34"), ("2834", -2, "283400"), ("+7", 1, "0.7"), ("007", 2, "0.07")]
        {
            let got = fixed_decimal(entry, places);
            assert_eq!(got.as_deref(), Some(want), "{entry} {places}");
            assert_eq!(p(want).value, p(got.as_deref().unwrap_or_default()).value);
            assert_eq!(p(want).format, None, "{want}: no automatic format");
        }
        for (entry, places) in [
            ("28.5", 2),
            ("1e3", 2),
            ("50%", 2),
            ("$5", 2),
            ("(5)", 2),
            ("=A1", 2),
            ("1/2", 2),
            ("3/4/2026", 2),
            ("10:30", 2),
            ("abc", 2),
            ("", 2),
            ("-", 2),
            ("12,34", 2),
            ("2834", 0),
            ("2834", 101),
            ("2834", -101),
            ("2834", i32::MIN),
        ] {
            assert_eq!(fixed_decimal(entry, places), None, "{entry} {places}");
        }
        assert_eq!(fixed_decimal(&"9".repeat(300), -100), None, "too large for a number");
        assert!(fixed_decimal("1", 100).is_some_and(|t| p(&t).value == Value::Number(1e-100)));
    }

    /// Typed numbers keep 15 significant digits; a fraction left with no digits loses its point too.
    #[test]
    fn keep_15_digits_cuts_without_rounding() {
        assert_eq!(keep_15_digits("1234567890123456.7"), "1234567890123450");
        assert_eq!(keep_15_digits("$1234567890123456.79"), "$1234567890123450");
        assert_eq!(keep_15_digits("1234567890123456.7%"), "1234567890123450%");
        assert_eq!(keep_15_digits("0.0000999999999999999999E-5"), "0.0000999999999999999E-5");
        assert_eq!(keep_15_digits("12.5"), "12.5");
    }

    /// Coerced text keeps 15 significant digits with its sign, currency and percent, and a subnormal from
    /// 1E-309 up reads as 0 while one that underflows is not a number.
    #[test]
    fn coerced_text_keeps_15_digits_within_range() {
        assert_eq!(parse_number_text("0.12345678901234567"), Some(0.123456789012345));
        assert_eq!(parse_number_text("-$1234567890123456"), Some(-1234567890123450.0));
        assert_eq!(parse_number_text("1,234,567,890,123,456"), Some(1234567890123450.0));
        assert_eq!(parse_number_text("-1E-309"), Some(0.0));
        assert_eq!(parse_number_text("0E-400"), Some(0.0));
        assert_eq!(parse_number_text("-1E-400"), None);
        assert_eq!(parse_number_text("9.99999999999999E+307"), Some(9.99999999999999e307));
        assert_eq!(parse_number_text("9.999999999999999E+307"), Some(9.99999999999999e307));
        assert_eq!(parse_number_text("-1E+308"), None);
        assert_eq!(parse_number_text("12:00 AM"), Some(0.0));
    }

    /// #2163: digits too many for a finite number don't make one (∞/∞ was NaN).
    #[test]
    fn overlong_digits_stay_text() {
        let big = "9".repeat(400);
        for s in [format!("1 {big}/{big}"), format!("1 {big}/2"), format!("1 1/{big}0"), format!("{big}:00"), format!("1:00:{big}.5")] {
            assert_eq!(p(&s).value, Value::text(s.as_str()), "{s}");
            assert_eq!(parse_number_text(&s), None, "{s}");
        }
        assert_eq!(parse_number_text("1 1/2"), Some(1.5));
    }

    #[test]
    fn overlong_time_fields_stay_text() {
        // #2168: all-digit field lengths are gated before allocation/derivation,
        // so hostile strings never spin the time-derivation machinery.
        let big = "9".repeat(500);
        for s in [format!("{big}:00"), format!("1:00:{big}"), format!("{big}:{big}:{big}"), format!("1:0{big}"), format!("00:00:{big}.1")] {
            assert_eq!(p(&s).value, Value::text(s.as_str()), "{s}");
            assert_eq!(parse_number_text(&s), None, "{s}");
        }
        // Within the gate, times still work.
        assert_eq!(p("01:02:03").value, Value::number(3.0 / 86_400.0 + 1.0 / 24.0 + 2.0 / 1440.0));
        assert_eq!(parse_number_text("13:14:15"), Some(0.5515625));
    }

    #[test]
    fn seconds_of_sixty_or_more_carry_over() {
        assert_eq!(parse_number_text("0:0:90"), Some(90.0 / 86_400.0));
        // Without AM/PM, minutes carry into hours just as seconds carry into minutes.
        assert_eq!(parse_number_text("0:60:00"), parse_number_text("1:00:00"));
        assert_eq!(p("0:60:00").value, p("1:00:00").value);
        assert_eq!(parse_number_text("0:60:00 AM"), None);
        assert_eq!(parse_number_text("0:60:00 PM"), None);
        assert_eq!(parse_number_text("25:61"), None);
        assert_eq!(parse_number_text("25:59"), Some(25.0 / 24.0 + 59.0 / 1440.0));
        // Fields of up to four digits carry below hour 24 ("0:120" is 2:00, measured); from 24 on
        // seconds must stay under 60 too.
        assert_eq!(parse_number_text("0:100:00"), parse_number_text("1:40:00"));
        assert_eq!(parse_number_text("0:0:3600"), parse_number_text("1:00:00"));
        assert_eq!(parse_number_text("25:59:60"), None);
        for text in ["0:0:86400", "1::2", ":30"] {
            assert_eq!(parse_number_text(text), None, "{text}");
            assert_eq!(p(text).value, Value::text(text), "{text}");
        }
        // A trailing colon stays text when typed; formula text ignores it (`1:30:` is 1:30, measured).
        assert_eq!(p("1:2:").value, Value::text("1:2:"));
        assert_eq!(parse_number_text("1:2:"), parse_number_text("1:2"));
    }

    #[test]
    fn non_digit_time_and_fraction_parts_stay_text() {
        for s in ["1:nan", "nan:30", "1:30:NaN", "1 nan/2", "1 1/nan", "inf:00", "1e1:00", "+5:00"] {
            assert_eq!(p(s).value, Value::text(s), "{s}");
        }
    }

    #[test]
    fn signed_date_parts_stay_text() {
        for s in ["+3/4/2026", "3/+4/2026", "3/4/+2026", "1/1/2020 +5:00"] {
            assert_eq!(p(s).value, Value::text(s), "{s}");
        }
        assert_eq!(p("3/4/2026").value, Value::Number(46085.0));
    }

    #[test]
    fn month_name_short_year() {
        for s in ["Mar 4, 26", "Mar 4 26", "March 4 26", "4 March 26", "Mar 4, 2026"] {
            assert_eq!(p(s).value, Value::Number(46085.0), "{s}");
        }
        assert_eq!(p("Mar 4, 99").value, p("Mar 4, 1999").value);
        assert_eq!(p("Mar 4, 1776").value, Value::text("Mar 4, 1776"));
        assert_eq!(p("Feb 30, 26").value, Value::text("Feb 30, 26"));
    }

    /// The formula-only date-time rules (no dotted dates, AM/PM needs a space, time before date,
    /// no comma before the time, trailing colon) leave typed entry as it was.
    #[test]
    fn formula_date_time_shapes_leave_typed_entry() {
        let sys = DateSystem::D1900;
        let num = |s: &str, mode| matches!(parse_input_with(s, sys, mode).value, Value::Number(_));
        for s in ["2024.1.5", "10PM", "10:30PM", "1/15/2024, 10:30"] {
            assert!(num(s, ParseMode::Typed), "{s}");
            assert!(!num(s, ParseMode::Formula), "{s}");
        }
        for s in ["10:30 2024-01-15", "1/15/2024 10 PM", "1:30:"] {
            assert!(!num(s, ParseMode::Typed), "{s}");
            assert!(num(s, ParseMode::Formula), "{s}");
        }
    }

    /// #1342: month-name date text, touching or separated, read as Excel 365 reads it.
    #[test]
    fn month_name_dates_without_separators() {
        let ymd = |y: i64, m: i64, d: i64| Value::Number(serial_from_ymd(DateSystem::D1900, y, m, d).unwrap_or(f64::NAN));
        let y = current_year();
        for (s, want) in [
            ("1Jan", ymd(y, 1, 1)),
            ("Jan1", ymd(y, 1, 1)),
            ("Sept 5", ymd(y, 9, 5)),
            ("Jan2021", ymd(2021, 1, 1)),
            ("15Mar2024", ymd(2024, 3, 15)),
            ("Jan 32", ymd(1932, 1, 1)),
        ] {
            assert_eq!(p(s).value, want, "{s}");
        }
        for s in ["32Jan", "0Jan", "001Jan", "Jan", "Jan 123", "2021Jan", "Jan.21", "1Jan, 2021", "4.Mar.2026", "4 Mar, 2026", "Ja 5"] {
            assert_eq!(p(s).value, Value::text(s), "{s}");
        }
        // The 1904 system counts from its own epoch.
        assert_eq!(parse_input("15Mar2024", DateSystem::D1904).value, Value::Number(45366.0 - 1462.0));
        // Long text stops at the first over-long run instead of scanning it all.
        let long = format!("1Jan{}", "9".repeat(10_000));
        assert_eq!(p(&long).value, Value::text(long.as_str()));
    }

    #[test]
    fn formula_month_first_year_separator_preserves_typed_entry() {
        for sys in [DateSystem::D1900, DateSystem::D1904] {
            for text in ["Mar 4 26", "March 4 26", "Mar 4,2026", "Mar-4-2026", "Mar 4 2026 10:30"] {
                assert!(matches!(parse_input(text, sys).value, Value::Number(_)), "{text}");
                assert_eq!(parse_input_with(text, sys, ParseMode::Formula).value, Value::text(text));
                assert_eq!(parse_number_text_in(text, sys), None);
            }
            for text in ["Mar 4, 2026", "Mar 4,  2026", "Mar 4, 2026 10:30", "4 Mar 2026", "Mar 15", "March 2024", "Jan1"] {
                let typed = parse_input(text, sys);
                assert!(matches!(typed.value, Value::Number(_)), "{text}");
                assert_eq!(parse_input_with(text, sys, ParseMode::Formula), typed, "{text}");
            }
        }
    }

    #[test]
    fn numbers() {
        assert_eq!(p("42").value, Value::Number(42.0));
        assert_eq!(p("-3.5").value, Value::Number(-3.5));
        assert_eq!(p("1,234").format, Some("#,##0"));
        assert_eq!(p("1,234").value, Value::Number(1234.0));
        assert_eq!(p("1,23").value, Value::text("1,23"));
        assert_eq!(p("12%").value, Value::Number(0.12));
        assert_eq!(p("$1,200.50").value, Value::Number(1200.5));
        assert_eq!(p("$1,200.50").format, Some("\"$\"#,##0.00"));
        assert_eq!(p("(100)").value, Value::Number(-100.0));
        assert_eq!(p("1e3").value, Value::Number(1000.0));
        assert_eq!(p("1 1/2").value, Value::Number(1.5));
        assert_eq!(p(".5").value, Value::Number(0.5));
    }

    /// Observed in Excel 365 (en-US): typed entry, VALUE and `--"text"` agree.
    #[test]
    fn accounting_parentheses() {
        let accepted: [(&str, f64, Option<&str>); 22] = [
            ("$(5)", -5.0, Some("\"$\"#,##0")),
            ("$ (5)", -5.0, Some("\"$\"#,##0")),
            ("$( 5 )", -5.0, Some("\"$\"#,##0")),
            ("$ ( 1,234 )", -1234.0, Some("\"$\"#,##0")),
            ("$(1,234)", -1234.0, Some("\"$\"#,##0")),
            ("$(1,000.50)", -1000.5, Some("\"$\"#,##0.00")),
            ("$(1,234.)", -1234.0, Some("\"$\"#,##0.00")),
            ("$(.5)", -0.5, Some("\"$\"#,##0.00")),
            ("$(0)", 0.0, Some("\"$\"#,##0")),
            (" $(5) ", -5.0, Some("\"$\"#,##0")),
            ("($5)", -5.0, Some("\"$\"#,##0")),
            ("( $ 1,234 )", -1234.0, Some("\"$\"#,##0")),
            ("(5)", -5.0, None),
            ("( 5 )", -5.0, None),
            ("(1,234.5)", -1234.5, Some("#,##0.00")),
            ("(1e-3)", -0.001, Some("0.00E+00")),
            ("(5)%", -0.05, Some("0%")),
            ("( 5 ) %", -0.05, Some("0%")),
            ("(5%)", -0.05, Some("0%")),
            ("(5.)%", -0.05, Some("0.00%")),
            ("(1,234)%", -12.34, Some("0%")),
            ("(1 1/2)", -1.5, Some("# ?/?")),
        ];
        for (s, n, f) in accepted {
            assert_eq!(p(s), Parsed { value: Value::Number(n), format: f }, "{s}");
            assert_eq!(parse_number_text(s), Some(n), "{s}");
        }
        for s in [
            "$5%",
            "$(5%)",
            "$(5)%",
            "($5%)",
            "($5)%",
            "$ ( 5 ) %",
            "(5)%%",
            "(5%)%",
            "((5))",
            "(-5)",
            "(+5)",
            "($-5)",
            "($ -5)",
            "($+5)",
            "(-$5)",
            "$(-5)",
            "$ (-5)",
            "$(+5)",
            "-(5)",
            "-$(5)",
            "+$(5)",
            "$+(5)",
            "$$(5)",
            "$ $(5)",
            "$((5))",
            "($(5))",
            "(-1 1/2)",
            "()",
            "$()",
            "(5)$",
            "$(5)$",
            "(5)(5)",
            "$(5)0",
            "(5)e3",
            "(5)-",
            "(5-)",
            "$(5-)",
            "$(5",
            "$5)",
            "(5",
            "$(1,23)",
            "$(,5)",
            "(5e)",
            "(1/2)",
            "$(1/2)",
            "(3/4/2026)",
            "$(3/4/2026)",
            "(10:30)",
            "$(10:30)",
        ] {
            assert_eq!(p(s).value, Value::text(s), "{s}");
            assert_eq!(parse_number_text(s), None, "{s}");
        }
    }

    #[test]
    fn deeply_nested_parentheses_do_not_overflow() {
        // #2180: coercion used to recurse once per parenthesis and overflow the stack. Excel reads
        // one pair only, so nesting is text now, and it is rejected without recursing.
        let depth = 100_000;
        let s = format!("{}1{}", "(".repeat(depth), ")".repeat(depth));
        assert_eq!(parse_number_text(&s), None);
        assert_eq!(p(&s).value, Value::text(s.as_str()));
        let odd = format!("{}1{}", "(".repeat(depth + 1), ")".repeat(depth + 1));
        assert_eq!(parse_number_text(&odd), None);
        let unbalanced = format!("{}1{}", "(".repeat(depth), ")".repeat(depth - 1));
        assert_eq!(parse_number_text(&unbalanced), None);
        // A single pair still reads.
        assert_eq!(parse_number_text("(100)"), Some(-100.0));
        assert_eq!(parse_number_text("( $1,200.50 )"), Some(-1200.5));
        assert_eq!(parse_number_text("()"), None);
    }

    #[test]
    fn texts_and_specials() {
        assert_eq!(p("hello").value, Value::text("hello"));
        assert_eq!(p("'123").value, Value::text("123"));
        assert_eq!(p("true").value, Value::Bool(true));
        assert_eq!(p("#N/A").value, Value::Error(CellError::NA));
        assert_eq!(p("e").value, Value::text("e"));
        assert_eq!(p("-").value, Value::text("-"));
        assert_eq!(p("1.2.3.4").value, Value::text("1.2.3.4"));
    }

    #[test]
    fn a_leading_sign_starts_a_formula_unless_the_entry_is_a_number() {
        // #2023: Excel reads `+5+4` as `=+5+4`, as Lotus 1-2-3 did.
        for s in ["=1", "=", "+5+4", "-5+4", "--5", "+-5", "-.5*2", "-3/4", "+A1", "-SUM(1,2)", "+(5+4)", "-abc", "--", "-1:30", "+1/30", "-1/30"] {
            assert!(starts_formula(s), "{s}");
        }
        // Signed numbers, percentages and currency stay numbers; a lone sign, a leading space or
        // apostrophe, `+` before a time and other text stay text.
        for s in ["+5", "-5", "+5%", "-$5", "-1e3", "+.5", "-1,234.5", "+", "-", " +5+4", "'+5+4", "5+4", "", "a-b", "+1:30", "+0:30:15"] {
            assert!(!starts_formula(s), "{s}");
        }
    }

    #[test]
    fn dates_and_times() {
        assert_eq!(p("10/7/2026").value, Value::Number(46302.0));
        assert_eq!(p("2026-10-07").value, Value::Number(46302.0));
        assert_eq!(p("7-Oct-2026").value, Value::Number(46302.0));
        assert_eq!(p("Oct 7, 2026").value, Value::Number(46302.0));
        assert_eq!(p("2/30/2026").value, Value::text("2/30/2026"));
        assert_eq!(p("7/4/1776").value, Value::text("7/4/1776"));
        assert_eq!(p("1776-07-04").value, Value::text("1776-07-04"));
        assert_eq!(p("4-Jul-1776").value, Value::text("4-Jul-1776"));
        assert_eq!(p("12/31/1899").value, Value::text("12/31/1899"));
        assert_eq!(p("1/1/1900").value, Value::Number(1.0));
        assert_eq!(p("12:00").value, Value::Number(0.5));
        assert_eq!(p("6:00 PM").value, Value::Number(0.75));
        assert_eq!(p("12:00 AM").value, Value::Number(0.0));
        assert_eq!(p("10/7/2026 18:00").value, Value::Number(46302.75));
        assert_eq!(p("25:00").value, Value::Number(25.0 / 24.0));
        assert_eq!(p("25:00").format, Some("[h]:mm:ss"));
        assert_eq!(p("23:59").format, Some("h:mm"));
    }

    #[test]
    fn fictitious_1900_02_29() {
        // Excel accepts 29 February 1900 (serial 60) and keeps 1 March 1900 at 61.
        assert_eq!(p("2/29/1900").value, Value::Number(60.0));
        assert_eq!(p("1900-02-29").value, Value::Number(60.0));
        assert_eq!(p("29-Feb-1900").value, Value::Number(60.0));
        assert_eq!(p("2/28/1900").value, Value::Number(59.0));
        assert_eq!(p("3/1/1900").value, Value::Number(61.0));
        assert_eq!(p("2/29/1901").value, Value::text("2/29/1901"));
        assert_eq!(p("2/30/1900").value, Value::text("2/30/1900"));
        // The 1904 system starts after it.
        assert_eq!(parse_input("2/29/1900", DateSystem::D1904).value, Value::text("2/29/1900"));
        assert_eq!(parse_input("2/29/1904", DateSystem::D1904).value, Value::Number(59.0));
    }

    #[test]
    fn numbers_stored_as_text() {
        for (text, n) in [
            ("123", 123.0),
            (" 42 ", 42.0),
            ("-1,000.5", -1000.5),
            ("$3", 3.0),
            ("50%", 0.5),
            ("1E3", 1000.0),
            ("(100)", -100.0),
            ("$(5)", -5.0),
            ("(5)%", -0.05),
        ] {
            assert_eq!(number_stored_as_text(text), Some(n), "{text}");
        }
        // Dates, times, fractions, words and blanks are not flagged.
        for text in ["3/4/2026", "10:30", "1 1/2", "abc", "12abc", "", "  ", "TRUE", "#N/A", "((1))", "(-5)", "$(5)%", "(1/2)"] {
            assert_eq!(number_stored_as_text(text), None, "{text}");
        }
    }
}
