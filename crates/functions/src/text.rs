//! Text functions.

use std::collections::HashMap;

use gridcraft_core::parse::parse_number_text_in;
use gridcraft_core::{CellError, Value, number_to_text};

use crate::criteria::wildcard_find;
use crate::util::{
    A, I32_SPAN, MAX_CELLS, MAX_TEXT, R, S, arg, array_val, as_array, boolean, excel_i32_digits, has, num, num_val, opt_bool, opt_int, opt_num,
    round_half_away, scalar, text, text_val, to_int, whole_i32,
};
use crate::{Arg, Ctx, FnSpec, VAR};

const TJ: &[bool] = &[false, true, false];
const TB: &[bool] = &[true, false, true, true, true, false];
const TS: &[bool] = &[true, false, false, true, true, false];
const ATT: &[bool] = &[false, true];

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn over_cap(s: &str) -> bool {
    s.len() > MAX_TEXT && s.encode_utf16().count() > MAX_TEXT
}

/// `s` as a value, or `#VALUE!` when it is longer than the cell limit (in UTF-16 code units).
fn check_len(s: String) -> R<Value> {
    if over_cap(&s) {
        return Err(CellError::Value);
    }
    text_val(s)
}

/// `s` as a value, or `#CALC!` (CONCAT, TEXTJOIN, VALUETOTEXT, ARRAYTOTEXT) when it is longer than the cell limit.
fn check_calc(s: String) -> R<Value> {
    if over_cap(&s) {
        return Err(CellError::Calc);
    }
    text_val(s)
}

/// Pushes `piece` onto `out`, failing with `over` once the result is surely past the cell limit.
fn push_capped(out: &mut String, piece: &str, over: CellError) -> R<()> {
    // Checked before copying, so one oversized piece is refused without being appended.
    if out.len().saturating_add(piece.len()) > MAX_TEXT * 4 {
        return Err(over);
    }
    out.push_str(piece);
    Ok(())
}

/// `v.to_text()` without copying text values.
fn piece(v: &Value) -> R<std::borrow::Cow<'_, str>> {
    match v {
        Value::Text(t) => Ok(std::borrow::Cow::Borrowed(t)),
        Value::Array(a) => a.data.first().map_or(Ok(std::borrow::Cow::Borrowed("")), piece),
        _ => v.to_text().map(std::borrow::Cow::Owned),
    }
}

/// CONCATENATE cuts at the cell limit like `&`; CONCAT and TEXTJOIN give `#CALC!` past it.
fn concatenate(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let mut out = String::new();
    let mut units = 0usize;
    let mut overflow = false;
    for x in a {
        // Still convert later arguments so their errors propagate after the cap.
        let v = scalar(x);
        let p = piece(&v)?;
        for ch in p.chars() {
            units = units.saturating_add(ch.len_utf16());
            if units > MAX_TEXT {
                overflow = true;
                break;
            }
            out.push(ch);
        }
    }
    if overflow {
        c.note_capped_text();
    }
    text_val(out)
}

fn concat(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let mut out = String::new();
    for x in a {
        for v in as_array(&x.value).iter() {
            push_capped(&mut out, &piece(v)?, CellError::Calc)?;
        }
    }
    check_calc(out)
}

/// The error `v.to_text()` would give, found without building any text.
fn text_error(v: &Value) -> Option<CellError> {
    match v {
        Value::Error(e) => Some(*e),
        Value::Array(a) => a.data.first().and_then(text_error),
        _ => None,
    }
}

fn textjoin(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // Errors are found first, in argument order, so they win as before; text is then built one
    // piece at a time into the capped output, so many references to one long text (or a long
    // delimiter list) stop at the cap instead of first copying every piece.
    let delims = as_array(&arg(a, 0)?.value);
    if let Some(e) = delims.iter().find_map(text_error) {
        return Err(e);
    }
    // An empty ignore_empty slot (`TEXTJOIN("|",,...)`) means TRUE, as in Excel; a blank cell
    // reference there still reads as FALSE.
    let ignore = if has(a, 1) { boolean(a, 1)? } else { true };
    let items: Vec<_> = a.iter().skip(2).map(|x| as_array(&x.value)).collect();
    if let Some(e) = items.iter().flat_map(|x| x.iter()).find_map(text_error) {
        return Err(e);
    }
    let mut out = String::new();
    let mut joined = 0usize;
    for v in items.iter().flat_map(|x| x.iter()) {
        let s = piece(v)?;
        if ignore && s.is_empty() {
            continue;
        }
        if joined > 0
            && !delims.data.is_empty()
            && let Some(d) = delims.data.get((joined - 1) % delims.data.len())
        {
            push_capped(&mut out, &piece(d)?, CellError::Calc)?;
        }
        push_capped(&mut out, &s, CellError::Calc)?;
        joined += 1;
    }
    check_calc(out)
}

fn count_arg(a: &[Arg], i: usize, default: f64) -> R<usize> {
    let n = opt_num(a, i, default)?;
    if n < 0.0 || n.is_nan() {
        return Err(CellError::Value);
    }
    Ok(if n > 1e9 { 1_000_000_000 } else { n.trunc() as usize })
}

fn left(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = text(a, 0)?;
    let n = count_arg(a, 1, 1.0)?;
    text_val(s.chars().take(n).collect::<String>())
}

fn right(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = chars(&text(a, 0)?);
    let n = count_arg(a, 1, 1.0)?.min(s.len());
    text_val(s[s.len() - n..].iter().collect::<String>())
}

fn mid(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = text(a, 0)?;
    let start = num(a, 1)?;
    if start.is_nan() || start < 1.0 {
        return Err(CellError::Value);
    }
    let start = start.trunc();
    // Measured: MID accepts a start up to 2^32-2 (past the text, so ""); 2^32-1 and beyond are #VALUE!.
    if start >= 2.0 * I32_SPAN - 1.0 {
        return Err(CellError::Value);
    }
    if opt_num(a, 2, 0.0)? >= I32_SPAN {
        return Err(CellError::Value);
    }
    let n = count_arg(a, 2, 0.0)?;
    let start = if start > 1e9 { 1_000_000_000 } else { start as usize };
    if !has_astral(&s) {
        return text_val(s.chars().skip(start - 1).take(n).collect::<String>());
    }
    // Positions count UTF-16 code units, as Excel does; half a surrogate pair becomes U+FFFD.
    let units: Vec<u16> = s.encode_utf16().collect();
    let from = (start - 1).min(units.len());
    let to = from.saturating_add(n).min(units.len());
    text_val(String::from_utf16_lossy(units.get(from..to).unwrap_or_default()))
}

/// MIDB reads its start as a 32-bit signed integer: past 2^31-1 it is `#VALUE!` (measured), where MID
/// still accepts it. Otherwise it is MID.
fn midb(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    if num(a, 1)?.trunc() >= I32_SPAN {
        return Err(CellError::Value);
    }
    mid(a, c)
}

/// True when `s` holds a character outside the Basic Multilingual Plane (two UTF-16 code units).
/// Without one, UTF-16 positions equal character positions.
fn has_astral(s: &str) -> bool {
    s.chars().any(|c| c.len_utf16() > 1)
}

fn len(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // Excel counts UTF-16 code units: a character outside the Basic Multilingual Plane counts 2.
    num_val(text(a, 0)?.encode_utf16().count() as f64)
}

/// Characters Excel's case table leaves alone in LOWER, UPPER and PROPER, though Unicode maps them
/// (measured): everything outside the Basic Multilingual Plane, Roman numerals, Cherokee, Georgian
/// Nuskhuri, Mkhedruli and Mtavruli, and a few later additions to Latin, Greek and Cyrillic.
fn excel_no_case(ch: char) -> bool {
    ch as u32 > 0xFFFF
        || matches!(
            ch,
            '\u{B5}'
                | '\u{10D0}'..='\u{10FF}'
                | '\u{13A0}'..='\u{13FD}'
                | '\u{1C80}'..='\u{1C88}'
                | '\u{1C90}'..='\u{1CBF}'
                | '\u{1E9E}'
                | '\u{1FBC}'
                | '\u{1FCC}'
                | '\u{1FFC}'
                | '\u{2160}'..='\u{217F}'
                | '\u{2C6D}'..='\u{2C70}'
                | '\u{2C7E}'..='\u{2C7F}'
                | '\u{2D00}'..='\u{2D2D}'
                | '\u{AB70}'..='\u{ABBF}'
        )
}

/// Georgian Asomtavruli capitals, which Excel lower-cases to Mkhedruli (not to Nuskhuri).
fn is_asomtavruli(ch: char) -> bool {
    matches!(ch, '\u{10A0}'..='\u{10C5}')
}

/// Circled Latin letters: LOWER and UPPER map between them, PROPER only lower-cases them.
fn is_circled_letter(ch: char) -> bool {
    matches!(ch, '\u{24B6}'..='\u{24E9}')
}

fn lower_char(ch: char) -> char {
    if excel_no_case(ch) {
        return ch;
    }
    if is_asomtavruli(ch) {
        return char::from_u32(ch as u32 + 0x30).unwrap_or(ch);
    }
    match ch.to_lowercase().next() {
        Some(lower) => lower,
        None => ch,
    }
}

fn upper_char(ch: char) -> char {
    match ch {
        // Excel's table has single-character capitals for these; Unicode has none.
        '\u{390}' => return '\u{3AA}',
        '\u{3B0}' => return '\u{3AB}',
        _ if excel_no_case(ch) => return ch,
        _ => {}
    }
    let mut uppercase = ch.to_uppercase();
    match uppercase.next() {
        Some(upper) if uppercase.next().is_none() => upper,
        _ => ch,
    }
}

/// Case PROPER gives the first letter of a word. Excel lower-cases before it upper-cases, so a
/// letter whose capital is itself in Excel's table (Asomtavruli) comes out lower case.
fn proper_upper_char(ch: char) -> char {
    if ch == '\u{130}' {
        'I'
    } else if is_circled_letter(ch) || is_asomtavruli(ch) {
        lower_char(ch)
    } else {
        upper_char(ch)
    }
}

/// Lowercase of capital sigma: final `ς` unless the next character is a letter or digit (Excel looks
/// only ahead, so a lone `Σ` gives `ς` and `ΑΣ1` gives `ασ1`).
fn lower_sigma(next: Option<char>) -> char {
    if next.is_some_and(char::is_alphanumeric) { '\u{3C3}' } else { '\u{3C2}' }
}

fn lower(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // Dotted capital I maps to plain `i`, not to `i` plus a combining dot.
    let s = text(a, 0)?;
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\u{3A3}' => out.push(lower_sigma(chars.peek().copied())),
            '\u{130}' => out.push('i'),
            _ => out.push(lower_char(ch)),
        }
    }
    text_val(out)
}

fn upper(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    text_val(text(a, 0)?.chars().map(upper_char).collect::<String>())
}

fn proper(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = text(a, 0)?;
    let mut out = String::with_capacity(s.len());
    let mut prev_letter = false;
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        // Excel reads UTF-16 units, so a character outside the BMP is never a letter.
        if ch.is_alphabetic() && ch.len_utf16() == 1 {
            if prev_letter && ch == '\u{3A3}' {
                out.push(lower_sigma(chars.peek().copied()));
            } else if prev_letter {
                out.push(lower_char(ch));
            } else {
                out.push(proper_upper_char(ch));
            }
            prev_letter = true;
        } else {
            out.push(ch);
            prev_letter = false;
        }
    }
    text_val(out)
}

fn trim(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = text(a, 0)?;
    text_val(s.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "))
}

fn clean(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // C0 and C1 controls (U+0000..U+001F, U+0080..U+009F) go; DEL and NBSP stay (measured).
    let removed = |c: char| (c as u32) < 32 || ('\u{80}'..='\u{9f}').contains(&c);
    text_val(text(a, 0)?.chars().filter(|c| !removed(*c)).collect::<String>())
}

fn substitute(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = text(a, 0)?;
    let old = text(a, 1)?;
    let new = text(a, 2)?;
    if old.is_empty() {
        return text_val(s);
    }
    if has(a, 3) {
        // A logical instance number read from a cell is refused (measured); a typed one is not.
        if a.get(3).is_some_and(|x| x.from_ref && matches!(x.value, Value::Bool(_))) {
            return Err(CellError::Value);
        }
        let inst = num(a, 3)?;
        // Excel refuses instances from 2^31-1 up (measured), as well as those below 1.
        if inst.is_nan() || inst < 1.0 || inst >= I32_SPAN - 1.0 {
            return Err(CellError::Value);
        }
        let inst = inst.trunc() as usize;
        // Excel counts occurrences at every start position, so they may overlap ("aa" occurs 3 times in "aaaa").
        let found = s.char_indices().filter(|&(pos, _)| s.get(pos..).is_some_and(|rest| rest.starts_with(old.as_str()))).nth(inst - 1);
        match found.and_then(|(pos, _)| Some((s.get(..pos)?, s.get(pos + old.len()..)?))) {
            Some((head, tail)) => {
                let mut out = String::with_capacity(s.len() + new.len());
                out.push_str(head);
                out.push_str(&new);
                out.push_str(tail);
                check_len(out)
            }
            None => text_val(s),
        }
    } else {
        let count = s.matches(old.as_str()).count();
        if new.len() > old.len() && s.len() + count.saturating_mul(new.len() - old.len()) > MAX_TEXT * 4 {
            return Err(CellError::Value);
        }
        check_len(s.replace(old.as_str(), &new))
    }
}

fn replace(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let old = text(a, 0)?;
    let start = num(a, 1)?;
    // Positions and counts past the 32,767-character cell text limit are refused.
    if start.is_nan() || !(1.0..32768.0).contains(&start) {
        return Err(CellError::Value);
    }
    let n = count_arg(a, 2, 0.0)?;
    if n > 32767 {
        return Err(CellError::Value);
    }
    let new = text(a, 3)?;
    let start = start as usize - 1;
    if has_astral(&old) {
        // Positions count UTF-16 code units, as Excel does; half a surrogate pair becomes U+FFFD.
        let units: Vec<u16> = old.encode_utf16().collect();
        let start = start.min(units.len());
        let end = start.saturating_add(n).min(units.len());
        let mut out = String::from_utf16_lossy(units.get(..start).unwrap_or_default());
        out.push_str(&new);
        out.push_str(&String::from_utf16_lossy(units.get(end..).unwrap_or_default()));
        return check_len(out);
    }
    let s = chars(&old);
    let start = start.min(s.len());
    let end = start.saturating_add(n).min(s.len());
    let mut out: String = s.get(..start).unwrap_or_default().iter().collect();
    out.push_str(&new);
    out.extend(s.get(end..).unwrap_or_default().iter());
    check_len(out)
}

fn rept(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = text(a, 0)?;
    let n = num(a, 1)?;
    if n.is_nan() || n < 0.0 {
        return Err(CellError::Value);
    }
    let n = n.trunc();
    let total = s.encode_utf16().count() as f64 * n;
    if total > MAX_TEXT as f64 {
        return Err(CellError::Value);
    }
    text_val(s.repeat(n as usize))
}

fn find_impl(a: &[Arg], wild: bool) -> R<Value> {
    let needle = text(a, 0)?;
    let hay = text(a, 1)?;
    let start = opt_num(a, 2, 1.0)?;
    let hc = chars(&hay);
    // Positions count UTF-16 code units, as Excel does: `unit_at[i]` is where character `i` starts.
    let unit_at: Option<Vec<usize>> = has_astral(&hay).then(|| {
        hc.iter()
            .scan(0usize, |u, c| {
                let at = *u;
                *u += c.len_utf16();
                Some(at)
            })
            .collect()
    });
    let units = if unit_at.is_some() { hay.encode_utf16().count() } else { hc.len() };
    // The start is truncated first; FIND may start one character past the end (an empty
    // find_text then returns it), SEARCH only on a character of within_text.
    let start = start.trunc();
    let last = if wild { units } else { units.max(hc.len() + 1) };
    if start.is_nan() || start < 1.0 || start > last as f64 {
        return Err(CellError::Value);
    }
    let start = start as usize - 1;
    if needle.is_empty() {
        return num_val((start + 1) as f64);
    }
    // A start inside a surrogate pair begins at the next character: half a pair matches nothing.
    let start_unit = start;
    let start = match &unit_at {
        Some(at) => at.partition_point(|&u| u < start_unit),
        None => start,
    };
    let pos = if wild {
        wildcard_find(&needle, &hay, start)
    } else {
        let nc = chars(&needle);
        (start..hc.len()).find(|&i| hc.get(i..i + nc.len()).is_some_and(|w| w == nc.as_slice()))
    };
    let pos = match (&unit_at, pos) {
        (Some(at), Some(p)) => Some(at.get(p).copied().unwrap_or(units)),
        (_, pos) => pos,
    };
    match pos {
        Some(p) => num_val((p + 1) as f64),
        None => Err(CellError::Value),
    }
}

fn find(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    find_impl(a, false)
}

fn search(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    find_impl(a, true)
}

fn exact(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    Ok(Value::Bool(text(a, 0)? == text(a, 1)?))
}

/// Windows-1252 code points 128–159.
const CP1252: [u32; 32] = [
    0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019,
    0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
];

fn char_fn(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let n = num(a, 0)?.trunc();
    if !(1.0..=255.0).contains(&n) {
        return Err(CellError::Value);
    }
    let n = n as u32;
    let cp = if (128..160).contains(&n) { CP1252[(n - 128) as usize] } else { n };
    text_val(char::from_u32(cp).map(String::from).unwrap_or_default())
}

fn code(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = text(a, 0)?;
    let ch = s.chars().next().ok_or(CellError::Value)?;
    let cp = ch as u32;
    // A C1 control gives its own code point, as do Latin-1 characters (measured).
    let code = if cp < 256 && !CP1252.contains(&cp) {
        cp
    } else if let Some(i) = CP1252.iter().position(|&x| x == cp) {
        128 + i as u32
    } else {
        63
    };
    num_val(code as f64)
}

fn unichar(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let n = num(a, 0)?.trunc();
    // A whole number in the 32-bit range whose low 16 bits are FFFE or FFFF is a noncharacter pattern,
    // `#N/A` even past U+10FFFF (measured: 2^31-1); other values past U+10FFFF are `#VALUE!`.
    if n > 1_114_111.0 && whole_i32(n).is_some_and(|v| v & 0xFFFE == 0xFFFE) {
        return Err(CellError::NA);
    }
    if !(1.0..=1_114_111.0).contains(&n) {
        return Err(CellError::Value);
    }
    let cp = n as u32;
    if (0xFDD0..=0xFDEF).contains(&cp) || cp & 0xFFFE == 0xFFFE {
        return Err(CellError::NA);
    }
    match char::from_u32(cp) {
        Some(c) => text_val(c.to_string()),
        None => Err(CellError::NA),
    }
}

fn unicode(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = text(a, 0)?;
    let ch = s.chars().next().ok_or(CellError::Value)?;
    num_val(ch as u32 as f64)
}

/// VALUE: a blank cell reads as 0, but empty or blank text is not a number (observed:
/// `VALUE("")` is `#VALUE!`). Text past the number range is refused and a subnormal reads as 0, as
/// every text-to-number coercion does ([`parse_number_text_in`]).
fn value(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    match scalar(arg(a, 0)?) {
        Value::Number(n) => num_val(n),
        Value::Empty => num_val(0.0),
        Value::Error(e) => Err(e),
        Value::Text(t) => parse_number_text_in(&t, c.date_system()).ok_or(CellError::Value).and_then(num_val),
        _ => Err(CellError::Value),
    }
}

fn numbervalue(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let s = text(a, 0)?;
    let dec = if a.len() > 1 { text(a, 1)?.chars().next().ok_or(CellError::Value)? } else { '.' };
    // An explicit group separator equal to the decimal one is refused; the default one gives way
    // to the decimal separator (NUMBERVALUE("1,2",",") is 1.2).
    let grp = if a.len() > 2 {
        let g = text(a, 2)?.chars().next().ok_or(CellError::Value)?;
        if g == dec {
            return Err(CellError::Value);
        }
        Some(g)
    } else {
        Some(',').filter(|&g| g != dec)
    };
    // Only ordinary spaces are removed: a no-break or en space inside the number is #VALUE!.
    let mut body: String = s.chars().filter(|c| *c != ' ').collect();
    if body.is_empty() {
        return num_val(0.0);
    }
    // A time is read, but not one with AM/PM (`1:30 PM` is #VALUE!).
    let lower = body.to_ascii_lowercase();
    if lower.contains(':') && (lower.ends_with("am") || lower.ends_with("pm") || lower.ends_with(['a', 'p'])) {
        return Err(CellError::Value);
    }
    // Count the trailing percent signs and cut them off in place: copying the rest once per sign
    // made a long run of them quadratic.
    let kept = body.trim_end_matches('%').len();
    let pct = body.len() - kept;
    body.truncate(kept);
    let mut seen_dec = false;
    let mut out = String::new();
    for c in body.chars() {
        if c == dec {
            if seen_dec {
                return Err(CellError::Value);
            }
            seen_dec = true;
            out.push('.');
        } else if Some(c) == grp {
            if seen_dec {
                return Err(CellError::Value);
            }
        } else if c == '.' || c == ',' {
            return Err(CellError::Value);
        } else {
            out.push(c);
        }
    }
    // Only separators and percent signs, no digits: read as 0.
    if out.is_empty() {
        return num_val(0.0);
    }
    let mut n = parse_number_text_in(&out, c.date_system()).ok_or(CellError::Value)?;
    for _ in 0..pct {
        n /= 100.0;
    }
    num_val(n)
}

/// Formats `x` (already rounded) with `decimals` places and optional thousands separators.
fn format_fixed(x: f64, decimals: i64, commas: bool) -> String {
    let d = decimals.max(0) as usize;
    let s = x.abs().to_string();
    let (int_part, frac) = match s.split_once('.') {
        Some((i, f)) => (i, f),
        None => (s.as_str(), ""),
    };
    let int_part = if commas {
        let b = int_part.as_bytes();
        let mut o = String::new();
        for (i, ch) in b.iter().enumerate() {
            if i > 0 && (b.len() - i) % 3 == 0 {
                o.push(',');
            }
            o.push(char::from(*ch));
        }
        o
    } else {
        int_part.to_string()
    };
    let mut out = int_part;
    if d > 0 {
        let frac_len = frac.len().min(d);
        out.push('.');
        out.push_str(&frac[..frac_len]);
        out.extend(std::iter::repeat_n('0', d - frac_len));
    }
    out
}

/// `x` rounded to `decimals` (FIXED's and DOLLAR's arguments, already read) and the digit count used; a
/// rounded value too large to write out is `#VALUE!` for both.
fn rounded(x: f64, decimals: f64) -> R<(f64, i64)> {
    let raw = decimals.trunc();
    if raw > 127.0 {
        return Err(CellError::Value);
    }
    // Negative decimals in the 32-bit band are reduced as in ROUND's digits (-2^31-1 acts as -1); one that is
    // still enormous after the reduction is #VALUE! (measured: -2^32+2), while one past the band stays 0.
    let d = excel_i32_digits(raw);
    if d != raw && d < -308.0 {
        return Err(CellError::Value);
    }
    let d = d.max(-308.0) as i64;
    let r = round_half_away(x, d as i32);
    if !r.is_finite() || r.abs() >= 1e300 {
        return Err(CellError::Value);
    }
    Ok((r, d))
}

fn fixed(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // A decimals argument written but left empty (`FIXED(x,,TRUE)`) is the default 2, as Excel.
    let x = num(a, 0)?;
    let decimals = if has(a, 1) { num(a, 1)? } else { 2.0 };
    let (r, d) = rounded(x, decimals)?;
    let no_commas = opt_bool(a, 2, false)?;
    let body = format_fixed(r, d, !no_commas);
    if body.len() + if r < 0.0 { 1 } else { 0 } > 255 {
        return Err(CellError::Value);
    }
    text_val(if r < 0.0 { format!("-{body}") } else { body })
}

fn dollar(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let x = num(a, 0)?;
    let (r, d) = rounded(x, opt_num(a, 1, 2.0)?)?;
    let negative = r < 0.0 || (r == 0.0 && d >= 0 && x < 0.0);
    let body = format_fixed(r, d, true);
    let out = if negative { format!("(${body})") } else { format!("${body}") };
    if out.len() > 254 {
        return Err(CellError::Value);
    }
    text_val(out)
}

// ---------------------------------------------------------------------------------------------
// BAHTTEXT

const THAI_DIGITS: [&str; 10] = ["ศูนย์", "หนึ่ง", "สอง", "สาม", "สี่", "ห้า", "หก", "เจ็ด", "แปด", "เก้า"];
/// Units, tens, hundreds, thousands, ten thousands, hundred thousands.
const THAI_PLACES: [&str; 6] = ["", "สิบ", "ร้อย", "พัน", "หมื่น", "แสน"];

/// Thai words for a group of up to six decimal digits (most significant first); empty for zero.
/// One in the tens is สิบ, two is ยี่สิบ, and a final one after higher digits is เอ็ด; `after`
/// says the number already has a non-zero digit in a higher group (so 1,000,001 ends in เอ็ด).
fn thai_group(digits: &[u8], after: bool) -> String {
    let n = digits.len();
    let higher = after || digits.iter().take(n.saturating_sub(1)).any(|d| *d != 0);
    let mut out = String::new();
    for (i, &d) in digits.iter().enumerate() {
        let place = n - 1 - i;
        match (place, d) {
            (_, 0) => {}
            (0, 1) if higher => out.push_str("เอ็ด"),
            (1, 1) => out.push_str("สิบ"),
            (1, 2) => out.push_str("ยี่สิบ"),
            _ => {
                out.push_str(THAI_DIGITS.get(d as usize).copied().unwrap_or_default());
                out.push_str(THAI_PLACES.get(place).copied().unwrap_or_default());
            }
        }
    }
    out
}

/// Thai words for a whole number written in decimal digits: groups of six digits, each but the
/// last followed by ล้าน (so 10^12 is หนึ่งล้านล้าน).
fn thai_number(digits: &str) -> String {
    let d: Vec<u8> = digits.bytes().filter(u8::is_ascii_digit).map(|b| b - b'0').skip_while(|x| *x == 0).collect();
    if d.is_empty() {
        return "ศูนย์".to_string();
    }
    let first = match d.len() % 6 {
        0 => 6,
        r => r,
    };
    let mut out = String::new();
    let mut start = 0;
    let mut len = first;
    while let Some(group) = d.get(start..start + len) {
        out.push_str(&thai_group(group, start > 0));
        start += len;
        len = 6;
        if start < d.len() {
            out.push_str("ล้าน");
        }
    }
    out
}

/// BAHTTEXT(number): the amount in Thai words with บาท, rounded to satang (สตางค์); a whole
/// number of baht ends in ถ้วน and a negative amount starts with ลบ.
fn bahttext(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let x = round_half_away(num(a, 0)?, 2);
    if !x.is_finite() {
        return Err(CellError::Num);
    }
    let fixed = format!("{:.2}", x.abs());
    let (whole, frac) = fixed.split_once('.').unwrap_or((fixed.as_str(), "00"));
    let baht = whole.bytes().any(|b| b != b'0');
    let satang = frac.bytes().any(|b| b != b'0');
    let mut out = String::new();
    if x < 0.0 && (baht || satang) {
        out.push_str("ลบ");
    }
    if baht || !satang {
        out.push_str(&thai_number(whole));
        out.push_str("บาท");
    }
    if satang {
        out.push_str(&thai_number(frac));
        out.push_str("สตางค์");
    } else {
        out.push_str("ถ้วน");
    }
    text_val(out)
}

fn t_fn(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    match scalar(arg(a, 0)?) {
        Value::Text(t) => Ok(Value::Text(t)),
        Value::Error(e) => Err(e),
        _ => text_val(""),
    }
}

/// PHONETIC: text comes back unchanged; a number has no phonetic text, so it is #N/A.
fn phonetic(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    match scalar(arg(a, 0)?) {
        Value::Number(_) => Err(CellError::NA),
        _ => identity(a, c),
    }
}

fn identity(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    text_val(text(a, 0)?)
}

/// Lower-cased char sequence with one char per input char (keeps positions aligned).
fn fold(c: &[char]) -> Vec<char> {
    c.iter().map(|&ch| gridcraft_core::value::fold_case_char(ch)).collect()
}

/// Delimiter list from a scalar or array argument.
fn delimiters(v: &Value) -> R<Vec<Vec<char>>> {
    as_array(v).iter().map(|d| d.to_text().map(|s| chars(&s))).collect()
}

/// Most delimiter characters compared in one search: text length × delimiters is the formula's
/// to choose, so the search gives up with `#VALUE!` rather than run on.
const MAX_MATCH_WORK: u64 = 100_000_000;

/// Non-overlapping delimiter matches (start, end) in char positions, in ascending order. Scans left
/// to right preferring the longest delimiter starting at each position, or (`from_end`) start
/// positions right to left taking the first delimiter of the list that matches there and ends
/// before the match found last. Empty delimiters are ignored unless all delimiters are empty, in
/// which case every position matches with zero length. Repeated delimiters are tried once, and only
/// those whose first character is the one at hand; a search past [`MAX_MATCH_WORK`] is `#VALUE!`.
fn find_matches(text: &[char], delims: &[Vec<char>], insensitive: bool, from_end: bool) -> R<Vec<(usize, usize)>> {
    let t = if insensitive { fold(text) } else { text.to_vec() };
    let mut ds: Vec<Vec<char>> = delims.iter().filter(|d| !d.is_empty()).map(|d| if insensitive { fold(d) } else { d.clone() }).collect();
    if ds.is_empty() {
        return Ok((0..=t.len()).map(|i| (i, i)).collect());
    }
    if from_end {
        return find_matches_from_end(&t, &ds);
    }
    ds.sort_unstable();
    ds.dedup();
    // Delimiters by the character a match is anchored on.
    let mut by_char: HashMap<char, Vec<&[char]>> = HashMap::new();
    for d in &ds {
        if let Some(&c) = d.first() {
            by_char.entry(c).or_default().push(d);
        }
    }
    let mut work = 0u64;
    let mut longest = |candidates: Option<&Vec<&[char]>>, fits: &dyn Fn(&[char]) -> bool| -> R<Option<usize>> {
        let mut best = None;
        for d in candidates.into_iter().flatten() {
            work = work.saturating_add(d.len() as u64);
            if work > MAX_MATCH_WORK {
                return Err(CellError::Value);
            }
            if fits(d) {
                best = best.max(Some(d.len()));
            }
        }
        Ok(best)
    };
    let mut out = Vec::new();
    let mut i = 0;
    while i < t.len() {
        let at = t.get(i).and_then(|c| by_char.get(c));
        match longest(at, &|d| t.get(i..i + d.len()).is_some_and(|w| w == d))? {
            Some(l) => {
                out.push((i, i + l));
                i += l;
            }
            None => i += 1,
        }
    }
    Ok(out)
}

/// Right-to-left half of [`find_matches`] for non-empty (already case-folded) delimiters: start
/// positions are visited from the end, and at each the first delimiter in list order that matches
/// and ends at or before the previous match's start counts.
fn find_matches_from_end(t: &[char], ds: &[Vec<char>]) -> R<Vec<(usize, usize)>> {
    // Delimiters by first character, keeping list order; a repeated delimiter is tried once.
    let mut by_char: HashMap<char, Vec<&[char]>> = HashMap::new();
    for d in ds {
        if let Some(&c) = d.first() {
            let list = by_char.entry(c).or_default();
            if !list.contains(&d.as_slice()) {
                list.push(d);
            }
        }
    }
    let mut work = 0u64;
    let mut out = Vec::new();
    let mut bound = t.len();
    for i in (0..t.len()).rev() {
        let Some(candidates) = t.get(i).and_then(|c| by_char.get(c)) else { continue };
        for d in candidates {
            work = work.saturating_add(d.len() as u64);
            if work > MAX_MATCH_WORK {
                return Err(CellError::Value);
            }
            let end = i + d.len();
            if end <= bound && t.get(i..end).is_some_and(|w| w == *d) {
                out.push((i, end));
                bound = i;
                break;
            }
        }
    }
    out.reverse();
    Ok(out)
}

fn text_before_after(a: &[Arg], before: bool) -> R<Value> {
    let s = chars(&text(a, 0)?);
    let delims = delimiters(&arg(a, 1)?.value)?;
    // The instance number is floored (-1.9 is the second match from the end), not truncated.
    let inst = if has(a, 2) { to_int(num(a, 2)?.floor())? } else { 1 };
    let mode = opt_int(a, 3, 0)?;
    let match_end = match opt_int(a, 4, 0)? {
        0 => false,
        1 => true,
        _ => return Err(CellError::Value),
    };
    // An instance given explicitly may not pass the text length, even for empty text; only all-empty
    // delimiters (which match at every position) and an omitted instance let empty text through.
    let all_empty = delims.iter().all(|d| d.is_empty());
    let limit = if has(a, 2) && !all_empty { s.len() } else { s.len().max(1) };
    if !(0..=1).contains(&mode) || inst == 0 || inst.unsigned_abs() as usize > limit {
        return Err(CellError::Value);
    }
    // An empty delimiter matches at the start of the text for every positive instance and at the
    // end for every negative one, whatever the instance number.
    if all_empty {
        let at = if inst > 0 { 0 } else { s.len() };
        return text_val(if before { s[..at].iter().collect::<String>() } else { s[at..].iter().collect::<String>() });
    }
    let mut m = find_matches(&s, &delims, mode == 1, inst < 0)?;
    if match_end {
        if inst > 0 {
            if m.last().is_none_or(|x| x.0 != s.len()) {
                m.push((s.len(), s.len()));
            }
        } else if m.first().is_none_or(|x| x.0 != 0) {
            m.insert(0, (0, 0));
        }
    }
    let k = inst.unsigned_abs() as usize;
    let hit = if inst > 0 { m.get(k - 1) } else { m.len().checked_sub(k).and_then(|i| m.get(i)) };
    match hit {
        Some(&(st, en)) => text_val(if before { s[..st].iter().collect::<String>() } else { s[en..].iter().collect::<String>() }),
        None => match a.get(5) {
            // A blank cell given as if_not_found returns empty text, not 0.
            Some(x) if matches!(x.value, Value::Empty) => text_val(""),
            Some(x) => Ok(scalar(x)),
            None => Err(CellError::NA),
        },
    }
}

fn textbefore(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    text_before_after(a, true)
}

fn textafter(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    text_before_after(a, false)
}

fn split_by(s: &[char], delims: &[Vec<char>], insensitive: bool) -> R<Vec<Vec<char>>> {
    if delims.iter().all(Vec::is_empty) {
        return Ok(vec![s.to_vec()]);
    }
    let mut out = Vec::new();
    let mut last = 0;
    for (st, en) in find_matches(s, delims, insensitive, false)? {
        out.push(s[last..st].to_vec());
        last = en;
    }
    out.push(s[last..].to_vec());
    Ok(out)
}

fn textsplit(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = chars(&text(a, 0)?);
    let col_d = if has(a, 1) { delimiters(&arg(a, 1)?.value)? } else { vec![] };
    let row_d = if has(a, 2) { delimiters(&arg(a, 2)?.value)? } else { vec![] };
    if col_d.iter().all(|d| d.is_empty()) && row_d.iter().all(|d| d.is_empty()) {
        return Err(CellError::Value);
    }
    // An empty string given as a delimiter (alone or among several) is an error, not a delimiter
    // that is skipped.
    if [&col_d, &row_d].iter().any(|ds| ds.iter().any(Vec::is_empty)) {
        return Err(CellError::Value);
    }
    let ignore = opt_bool(a, 3, false)?;
    let mode = opt_int(a, 4, 0)?;
    if !(0..=1).contains(&mode) {
        return Err(CellError::Value);
    }
    // A row delimiter that is also a column delimiter splits columns: the column delimiter wins.
    let key = |d: &Vec<char>| if mode == 1 { fold(d) } else { d.clone() };
    let col_keys: Vec<Vec<char>> = col_d.iter().map(key).collect();
    let row_d: Vec<Vec<char>> = row_d.into_iter().filter(|d| !col_keys.contains(&key(d))).collect();
    // Empty source text has nothing to split: #VALUE!, as Excel.
    if s.is_empty() {
        return Err(CellError::Value);
    }
    let pad = if has(a, 5) { scalar(arg(a, 5)?) } else { Value::Error(CellError::NA) };
    let mut rows: Vec<Vec<String>> = Vec::new();
    for r in split_by(&s, &row_d, mode == 1)? {
        if ignore && r.is_empty() {
            continue;
        }
        let cells: Vec<String> =
            split_by(&r, &col_d, mode == 1)?.into_iter().filter(|c| !(ignore && c.is_empty())).map(|c| c.into_iter().collect()).collect();
        if ignore && cells.is_empty() {
            continue;
        }
        rows.push(cells);
    }
    if rows.is_empty() {
        return Err(CellError::Calc);
    }
    let ncols = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
    let nrows = rows.len();
    if nrows.saturating_mul(ncols) > MAX_CELLS {
        return Err(CellError::Num);
    }
    let mut data = Vec::with_capacity(nrows * ncols);
    for r in rows {
        let n = r.len();
        data.extend(r.into_iter().map(Value::from));
        data.extend(std::iter::repeat_n(pad.clone(), ncols - n));
    }
    array_val(nrows, ncols, data)
}

fn value_text(v: &Value, strict: bool) -> String {
    match v {
        Value::Text(t) if strict => format!("\"{}\"", t.replace('"', "\"\"")),
        Value::Text(t) => t.to_string(),
        Value::Error(e) => e.as_str().to_string(),
        Value::Number(n) => number_to_text(*n),
        other => other.to_text().unwrap_or_default(),
    }
}

fn format_arg(a: &[Arg], i: usize) -> R<bool> {
    match opt_int(a, i, 0)? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(CellError::Value),
    }
}

fn valuetotext(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let strict = format_arg(a, 1)?;
    // Excel gives #CALC! (not #VALUE!) when the text would pass the cell limit (measured).
    check_calc(value_text(&scalar(arg(a, 0)?), strict))
}

fn arraytotext(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let strict = format_arg(a, 1)?;
    let first = arg(a, 0)?;
    // A first argument that reaches here as one error, computed (a failing TEXTSPLIT, FILTER or
    // HSTACK) or read from a single-cell reference, returns that error; errors inside an array
    // value (even 1x1) or a multi-cell reference are written as text.
    if let Value::Error(e) = &first.value {
        return Err(*e);
    }
    // A single blank cell has no array to write, nor has a union (`IF(TRUE,(A1:A2,B5))`): #VALUE!
    // (VALUETOTEXT gives empty text for a blank).
    if matches!(first.value, Value::Empty) || first.multi_area {
        return Err(CellError::Value);
    }
    let arr = as_array(&first.value);
    let mut out = String::new();
    if strict {
        out.push('{');
    }
    for r in 0..arr.rows {
        for c in 0..arr.cols {
            if r > 0 && c == 0 {
                out.push_str(if strict { ";" } else { ", " });
            } else if c > 0 {
                out.push_str(if strict { "," } else { ", " });
            }
            push_capped(&mut out, &value_text(arr.get(r, c).unwrap_or(&Value::Empty), strict), CellError::Calc)?;
        }
    }
    if strict {
        out.push('}');
    }
    check_calc(out)
}

/// A compiled REGEX pattern. The `regex` crate compiles every pattern it can parse; the PCRE2-only
/// syntax it refuses (lookaround, backreferences, atomic groups) is compiled by `fancy-regex`, a
/// backtracking engine. Byte offsets from either engine index the same UTF-8 text.
enum Re {
    Std(regex::Regex),
    Fancy(Box<fancy_regex::Regex>),
}

/// Steps a backtracking match may take before giving up (#VALUE!), so a pattern like `(a+)+\1`
/// cannot run away on a long text.
const BACKTRACK_LIMIT: usize = 1_000_000;

/// PCRE2's horizontal (`\h`) and vertical (`\v`) whitespace, as class contents.
const HSPACE: &str = r"\t\x20\xA0\x{1680}\x{180E}\x{2000}-\x{200A}\x{202F}\x{205F}\x{3000}";
const VSPACE: &str = r"\n\x0B\x0C\r\x{85}\x{2028}\x{2029}";

/// PCRE2's `\X`, one extended grapheme cluster (UAX #29) built from the Grapheme_Cluster_Break
/// property: CR LF, a control, or optional prepends, then a regional-indicator pair, a Hangul
/// syllable, an emoji ZWJ sequence or any other character, then its extending marks. The longer
/// readings come first, as both engines prefer the first branch that matches.
const GRAPHEME: &str = concat!(
    r"(?:\r\n|[\p{gcb=CR}\p{gcb=LF}\p{gcb=Control}]|\p{gcb=Prepend}*(?:",
    r"\p{gcb=RI}\p{gcb=RI}",
    r"|\p{gcb=L}*(?:\p{gcb=V}+|\p{gcb=LV}\p{gcb=V}*|\p{gcb=LVT})\p{gcb=T}*|\p{gcb=L}+|\p{gcb=T}+",
    r"|\p{Extended_Pictographic}(?:\p{gcb=Extend}*\p{gcb=ZWJ}\p{Extended_Pictographic})*",
    r"|[^\p{gcb=CR}\p{gcb=LF}\p{gcb=Control}]",
    r")[\p{gcb=Extend}\p{gcb=ZWJ}\p{gcb=SpacingMark}]*)"
);

/// Brackets a call into a group (`(?1)`, `(?R)`) in the translated pattern until it is inlined.
/// Pattern text with these characters is written as `\x{..}` escapes, so they never clash.
const CALL_OPEN: char = '\u{E000}';
const CALL_CLOSE: char = '\u{E001}';

/// How deep a call into a group is inlined, tried in turn until the pattern compiles; a match that
/// needs more nesting fails there.
const CALL_DEPTHS: [usize; 4] = [24, 12, 6, 3];

/// The largest pattern inlining may produce.
const CALL_BUDGET: usize = 1 << 16;

/// A PCRE2 pattern rewritten in the syntax the two engines read: `\Q..\E`, `\h`, `\v`, `\R`,
/// `\Z`, `\N`, `\e`, `\cX`, octal escapes, possessive quantifiers, Unicode POSIX classes, `$`
/// before a final newline, and calls into groups (marked, inlined by `render`).
struct Pcre {
    out: String,
    /// Capture groups in the whole pattern (from a first pass): `\12` is a backreference when
    /// there are at least 12, otherwise octal.
    total: usize,
    /// Group names from the first pass, so a call may name a group defined later.
    names: Vec<(String, usize)>,
    first_pass: bool,
    ncaps: usize,
    found_names: Vec<(String, usize)>,
    /// Each capture group's opener start, body start and end (after its `)`) in `out`.
    groups: Vec<(usize, usize, Option<usize>)>,
    /// Open groups: their start in `out` and capture number.
    stack: Vec<(usize, Option<usize>)>,
    /// Where the item a quantifier would repeat starts in `out`.
    atom: Option<usize>,
    recursive: bool,
}

fn starts(c: &[char], i: usize, s: &str) -> bool {
    s.chars().enumerate().all(|(k, ch)| c.get(i + k) == Some(&ch))
}

fn push_hex(out: &mut String, v: u32) {
    out.push_str(&format!("\\x{{{v:X}}}"));
}

/// A pattern character as itself, except the call markers.
fn push_char(out: &mut String, ch: char) {
    if ch == CALL_OPEN || ch == CALL_CLOSE {
        push_hex(out, u32::from(ch));
    } else {
        out.push(ch);
    }
}

/// A character matched literally, whatever flags are on.
fn push_lit(out: &mut String, ch: char) {
    if ch.is_whitespace() || ch.is_control() || ch == CALL_OPEN || ch == CALL_CLOSE {
        push_hex(out, u32::from(ch));
    } else {
        out.push_str(&regex::escape(ch.encode_utf8(&mut [0; 4])));
    }
}

/// Up to three octal digits from `from`, as one character; returns where they end.
fn push_octal(out: &mut String, c: &[char], from: usize) -> usize {
    let mut v = 0;
    let mut j = from;
    while j < from + 3 {
        match c.get(j).and_then(|ch| ch.to_digit(8)) {
            Some(d) => v = v * 8 + d,
            None => break,
        }
        j += 1;
    }
    push_hex(out, v);
    j
}

/// The `[:name:]` POSIX class at `j` (inside a class), matching Unicode as PCRE2 does with
/// Unicode properties on; returns its text and where it ends.
fn posix_class(c: &[char], j: usize) -> Option<(String, usize)> {
    let neg = c.get(j + 2) == Some(&'^');
    let from = j + 2 + usize::from(neg);
    let mut k = from;
    while c.get(k).is_some_and(char::is_ascii_alphabetic) {
        k += 1;
    }
    if !starts(c, k, ":]") {
        return None;
    }
    let name: String = c.get(from..k)?.iter().collect();
    let (yes, no) = match name.as_str() {
        "alpha" => (r"\p{L}", r"\P{L}"),
        "lower" => (r"\p{Ll}", r"\P{Ll}"),
        "upper" => (r"\p{Lu}", r"\P{Lu}"),
        "digit" => (r"\p{Nd}", r"\P{Nd}"),
        "alnum" => (r"\p{L}\p{Nd}", r"[^\p{L}\p{Nd}]"),
        "space" => (r"\s", r"\S"),
        "word" => (r"\w", r"\W"),
        _ => return Some((c.get(j..k + 2)?.iter().collect(), k + 2)),
    };
    Some((if neg { no } else { yes }.to_string(), k + 2))
}

impl Pcre {
    fn translate(p: &str) -> R<Pcre> {
        let first = Pcre::run(p, 0, Vec::new(), true)?;
        Pcre::run(p, first.ncaps, first.found_names, false)
    }

    fn run(p: &str, total: usize, names: Vec<(String, usize)>, first_pass: bool) -> R<Pcre> {
        let c: Vec<char> = p.chars().collect();
        let mut t = Pcre {
            out: String::with_capacity(p.len() + 16),
            total,
            names,
            first_pass,
            ncaps: 0,
            found_names: Vec::new(),
            groups: Vec::new(),
            stack: Vec::new(),
            atom: None,
            recursive: false,
        };
        let mut i = 0;
        while let Some(&ch) = c.get(i) {
            i = match ch {
                '\\' => t.escape(&c, i)?,
                '[' => t.class(&c, i)?,
                '(' => t.open(&c, i)?,
                ')' => {
                    t.close();
                    i + 1
                }
                '*' | '+' | '?' => t.quantifier(&c, i, i + 1),
                '{' => match counted_end(&c, i) {
                    Some(end) => t.quantifier(&c, i, end),
                    // Not a count: PCRE2 reads the brace as itself.
                    None => {
                        t.atom = Some(t.out.len());
                        t.out.push_str(r"\{");
                        i + 1
                    }
                },
                // Without the multiline flag PCRE2's `$` also matches before a final newline.
                '$' => {
                    t.atom = Some(t.out.len());
                    t.out.push_str(r"(?:$|(?=\r?\n\z))");
                    i + 1
                }
                '|' | '^' => {
                    t.atom = None;
                    t.out.push(ch);
                    i + 1
                }
                _ => {
                    t.atom = Some(t.out.len());
                    push_char(&mut t.out, ch);
                    i + 1
                }
            };
        }
        Ok(t)
    }

    /// A quantifier `c[i..end]`, lazy or possessive (`a++` is the atomic group `(?>a+)`).
    fn quantifier(&mut self, c: &[char], i: usize, end: usize) -> usize {
        let q: String = c.get(i..end).unwrap_or_default().iter().collect();
        let atom = self.atom.take();
        match (c.get(end), atom) {
            (Some('+'), Some(a)) => {
                let tail = self.out.split_off(a);
                self.out.push_str("(?>");
                self.out.push_str(&tail);
                self.out.push_str(&q);
                self.out.push(')');
                for g in &mut self.groups {
                    for p in [&mut g.0, &mut g.1] {
                        if *p >= a {
                            *p += 3;
                        }
                    }
                    if let Some(e) = g.2.as_mut().filter(|e| **e >= a) {
                        *e += 3;
                    }
                }
                end + 1
            }
            (Some('?'), _) => {
                self.out.push_str(&q);
                self.out.push('?');
                end + 1
            }
            _ => {
                self.out.push_str(&q);
                end
            }
        }
    }

    fn escape(&mut self, c: &[char], i: usize) -> R<usize> {
        let prev = self.atom;
        let start = self.out.len();
        self.atom = Some(start);
        let Some(&e) = c.get(i + 1) else {
            // The engine reports the trailing backslash.
            self.out.push('\\');
            return Ok(i + 1);
        };
        let next = i + 2;
        match e {
            'Q' => {
                let (end, last) = self.quoted(c, next);
                self.atom = last.or(prev);
                return Ok(end);
            }
            'E' => self.atom = prev,
            'h' => self.out.push_str(&format!("[{HSPACE}]")),
            'H' => self.out.push_str(&format!("[^{HSPACE}]")),
            'v' => self.out.push_str(&format!("[{VSPACE}]")),
            'V' => self.out.push_str(&format!("[^{VSPACE}]")),
            'R' => self.out.push_str(&format!(r"(?>\r\n|[{VSPACE}])")),
            'X' => self.out.push_str(GRAPHEME),
            'Z' => self.out.push_str(r"(?=(?:\r?\n)?\z)"),
            'N' if c.get(next) != Some(&'{') => self.out.push_str(r"[^\n]"),
            // PCRE2 has no `\u`, `\U`, `\L`, `\l` or `\N{name}`.
            'u' | 'U' | 'L' | 'l' | 'N' => return Err(CellError::Value),
            'k' if c.get(next) == Some(&'{') => {
                let close = (next..c.len()).find(|&j| c.get(j) == Some(&'}')).ok_or(CellError::Value)?;
                let name: String = c.get(next + 1..close).unwrap_or_default().iter().collect();
                self.out.push_str(&format!(r"\k<{name}>"));
                return Ok(close + 1);
            }
            '1'..='9' => {
                let mut j = i + 1;
                while c.get(j).is_some_and(char::is_ascii_digit) {
                    j += 1;
                }
                let digits: String = c.get(i + 1..j).unwrap_or_default().iter().collect();
                let num = digits.parse::<usize>().unwrap_or(usize::MAX);
                if num < 10 || matches!(e, '8' | '9') || num <= self.total {
                    self.out.push('\\');
                    self.out.push_str(&digits);
                    return Ok(j);
                }
                return Ok(push_octal(&mut self.out, c, i + 1));
            }
            _ => return self.shared_escape(c, i, e),
        }
        Ok(next)
    }

    /// The text after `\Q` up to `\E` (or the end) as literals; returns where it ends and where
    /// its last character starts in `out`.
    fn quoted(&mut self, c: &[char], from: usize) -> (usize, Option<usize>) {
        let mut j = from;
        let mut last = None;
        while let Some(&ch) = c.get(j) {
            if ch == '\\' && c.get(j + 1) == Some(&'E') {
                return (j + 2, last);
            }
            last = Some(self.out.len());
            push_lit(&mut self.out, ch);
            j += 1;
        }
        (j, last)
    }

    /// Escapes read the same inside and outside a class; `e` follows the backslash at `i`.
    fn shared_escape(&mut self, c: &[char], i: usize, e: char) -> R<usize> {
        let next = i + 2;
        match e {
            'e' => push_hex(&mut self.out, 0x1B),
            'c' => {
                let x = c.get(next).filter(|x| x.is_ascii()).ok_or(CellError::Value)?;
                push_hex(&mut self.out, u32::from(x.to_ascii_uppercase()) ^ 0x40);
                return Ok(next + 1);
            }
            'o' => {
                let close = (next..c.len()).find(|&j| c.get(j) == Some(&'}')).filter(|_| c.get(next) == Some(&'{'));
                let close = close.ok_or(CellError::Value)?;
                let digits: String = c.get(next + 1..close).unwrap_or_default().iter().collect();
                let v = u32::from_str_radix(&digits, 8).map_err(|_| CellError::Value)?;
                push_hex(&mut self.out, v);
                return Ok(close + 1);
            }
            '0' => return Ok(push_octal(&mut self.out, c, i + 1)),
            'x' if c.get(next) != Some(&'{') => {
                // PCRE2 reads up to two hex digits; `regex` wants exactly two.
                let mut v = 0;
                let mut j = next;
                while j < next + 2 {
                    match c.get(j).and_then(|ch| ch.to_digit(16)) {
                        Some(d) => v = v * 16 + d,
                        None => break,
                    }
                    j += 1;
                }
                push_hex(&mut self.out, v);
                return Ok(j);
            }
            'x' | 'p' | 'P' if c.get(next) == Some(&'{') => {
                let close = (next..c.len()).find(|&j| c.get(j) == Some(&'}')).unwrap_or(c.len());
                self.out.extend(c.get(i..=close).unwrap_or_default().iter());
                return Ok(close + 1);
            }
            'p' | 'P' => {
                self.out.extend(c.get(i..next + 1).unwrap_or_default().iter());
                return Ok(next + 1);
            }
            _ => {
                self.out.push('\\');
                push_char(&mut self.out, e);
            }
        }
        Ok(next)
    }

    fn class(&mut self, c: &[char], i: usize) -> R<usize> {
        self.atom = Some(self.out.len());
        self.out.push('[');
        let mut j = i + 1;
        if c.get(j) == Some(&'^') {
            self.out.push('^');
            j += 1;
        }
        if c.get(j) == Some(&']') {
            self.out.push_str(r"\]");
            j += 1;
        }
        while let Some(&ch) = c.get(j) {
            j = match ch {
                ']' => {
                    self.out.push(']');
                    return Ok(j + 1);
                }
                '\\' => self.class_escape(c, j)?,
                '[' if c.get(j + 1) == Some(&':') => match posix_class(c, j) {
                    Some((text, end)) => {
                        self.out.push_str(&text);
                        end
                    }
                    None => {
                        self.out.push_str(r"\[");
                        j + 1
                    }
                },
                // A literal in PCRE2; nesting or a set operation in `regex`.
                '[' | '&' | '~' => {
                    push_lit(&mut self.out, ch);
                    j + 1
                }
                '-' if c.get(j + 1) == Some(&'-') => {
                    self.out.push_str(r"\-");
                    j + 1
                }
                _ => {
                    push_char(&mut self.out, ch);
                    j + 1
                }
            };
        }
        // Unclosed: the engine reports it.
        Ok(j)
    }

    fn class_escape(&mut self, c: &[char], j: usize) -> R<usize> {
        let Some(&e) = c.get(j + 1) else {
            self.out.push('\\');
            return Ok(j + 1);
        };
        match e {
            'h' => self.out.push_str(HSPACE),
            'v' => self.out.push_str(VSPACE),
            'H' => self.out.push_str(&format!("[^{HSPACE}]")),
            'V' => self.out.push_str(&format!("[^{VSPACE}]")),
            'Q' => return Ok(self.quoted(c, j + 2).0),
            'E' => {}
            'b' => push_hex(&mut self.out, 8),
            '1'..='7' => return Ok(push_octal(&mut self.out, c, j + 1)),
            '8' | '9' => self.out.push(e),
            'u' | 'U' | 'L' | 'l' | 'N' | 'R' => return Err(CellError::Value),
            _ => return self.shared_escape(c, j, e),
        }
        Ok(j + 2)
    }

    fn capture(&mut self, start: usize) {
        self.ncaps += 1;
        self.groups.push((start, self.out.len(), None));
        self.stack.push((start, Some(self.ncaps)));
    }

    fn open(&mut self, c: &[char], i: usize) -> R<usize> {
        let start = self.out.len();
        self.atom = None;
        if starts(c, i, "(?#") {
            let close = (i..c.len()).find(|&j| c.get(j) == Some(&')')).ok_or(CellError::Value)?;
            return Ok(close + 1);
        }
        if let Some((n, end)) = self.call(c, i)? {
            self.recursive = true;
            self.atom = Some(start);
            self.out.push(CALL_OPEN);
            self.out.push_str(&n.to_string());
            self.out.push(CALL_CLOSE);
            return Ok(end);
        }
        let named = if starts(c, i, "(?P<") {
            Some((i + 4, '>'))
        } else if starts(c, i, "(?<") && !matches!(c.get(i + 3), Some('=' | '!')) {
            Some((i + 3, '>'))
        } else if starts(c, i, "(?'") {
            Some((i + 3, '\''))
        } else {
            None
        };
        if let Some((from, close)) = named {
            let end = (from..c.len()).find(|&j| c.get(j) == Some(&close)).ok_or(CellError::Value)?;
            let name: String = c.get(from..end).unwrap_or_default().iter().collect();
            self.out.push_str(&format!("(?P<{name}>"));
            self.found_names.push((name, self.ncaps + 1));
            self.capture(start);
            return Ok(end + 1);
        }
        if starts(c, i, "(?") {
            let mut j = i + 2;
            while c.get(j).is_some_and(|ch| ch.is_ascii_alphabetic() || matches!(ch, '-' | '^')) {
                j += 1;
            }
            let len = match c.get(j) {
                // Flags for the rest of the group: no group of their own.
                Some(')') => {
                    self.out.extend(c.get(i..=j).unwrap_or_default().iter());
                    return Ok(j + 1);
                }
                Some(':') => j + 1 - i,
                _ if starts(c, i, "(?<=") || starts(c, i, "(?<!") => 4,
                _ => 3,
            };
            self.out.extend(c.get(i..i + len).unwrap_or_default().iter());
            self.stack.push((start, None));
            return Ok(i + len);
        }
        self.out.push('(');
        if starts(c, i, "(*") {
            self.stack.push((start, None));
        } else {
            self.capture(start);
        }
        Ok(i + 1)
    }

    /// A call into a group at `i` (`(?R)`, `(?1)`, `(?-1)`, `(?+1)`, `(?&name)`, `(?P>name)`):
    /// the group's number and where the call ends.
    fn call(&self, c: &[char], i: usize) -> R<Option<(usize, usize)>> {
        if !starts(c, i, "(?") {
            return Ok(None);
        }
        let j = i + 2;
        if starts(c, j, "R)") {
            return Ok(Some((0, j + 2)));
        }
        let (sign, from) = match c.get(j) {
            Some('+') => (1, j + 1),
            Some('-') => (-1, j + 1),
            _ => (0, j),
        };
        let mut k = from;
        while c.get(k).is_some_and(char::is_ascii_digit) {
            k += 1;
        }
        if k > from && c.get(k) == Some(&')') {
            let digits: String = c.get(from..k).unwrap_or_default().iter().collect();
            let n: usize = digits.parse().map_err(|_| CellError::Value)?;
            let n = match sign {
                0 => Some(n),
                1 => self.ncaps.checked_add(n),
                _ => (self.ncaps + 1).checked_sub(n).filter(|&m| m > 0),
            };
            return Ok(Some((n.ok_or(CellError::Value)?, k + 1)));
        }
        let from = if starts(c, j, "&") {
            j + 1
        } else if starts(c, j, "P>") {
            j + 2
        } else {
            return Ok(None);
        };
        let end = (from..c.len()).find(|&k| c.get(k) == Some(&')')).ok_or(CellError::Value)?;
        let name: String = c.get(from..end).unwrap_or_default().iter().collect();
        match self.names.iter().find(|(n, _)| *n == name) {
            Some(&(_, n)) => Ok(Some((n, end + 1))),
            None if self.first_pass => Ok(Some((0, end + 1))),
            None => Err(CellError::Value),
        }
    }

    fn close(&mut self) {
        let here = self.out.len();
        self.out.push(')');
        match self.stack.pop() {
            Some((start, cap)) => {
                if let Some(g) = cap.and_then(|n| self.groups.get_mut(n - 1)) {
                    g.2 = Some(self.out.len());
                }
                self.atom = Some(start);
            }
            None => self.atom = Some(here),
        }
    }

    /// The pattern with each call inlined `depth` levels deep (then failing to match); the copies
    /// capture nothing, as a PCRE2 call leaves the groups as they were.
    fn render(&self, depth: usize) -> R<String> {
        let openers: HashMap<usize, usize> = self.groups.iter().map(|g| (g.0, g.1)).collect();
        let mut out = String::new();
        self.expand(0, self.out.len(), depth, false, &openers, &mut out)?;
        Ok(out)
    }

    fn expand(&self, from: usize, to: usize, depth: usize, inner: bool, openers: &HashMap<usize, usize>, out: &mut String) -> R<()> {
        let text = self.out.get(from..to).ok_or(CellError::Value)?;
        let mut skip = 0;
        for (k, ch) in text.char_indices() {
            if k < skip {
                continue;
            }
            if let Some(&body) = openers.get(&(from + k)).filter(|_| inner) {
                out.push_str("(?:");
                skip = body - from;
                continue;
            }
            if ch != CALL_OPEN {
                out.push(ch);
                continue;
            }
            let rest = text.get(k + ch.len_utf8()..).unwrap_or_default();
            let close = rest.find(CALL_CLOSE).ok_or(CellError::Value)?;
            let n: usize = rest.get(..close).unwrap_or_default().parse().map_err(|_| CellError::Value)?;
            skip = k + ch.len_utf8() + close + CALL_CLOSE.len_utf8();
            if depth == 0 {
                out.push_str(r"[^\s\S]");
                continue;
            }
            let (a, b) = match n.checked_sub(1) {
                None => (0, self.out.len()),
                Some(g) => {
                    let &(_, body, end) = self.groups.get(g).ok_or(CellError::Value)?;
                    (body, end.ok_or(CellError::Value)? - 1)
                }
            };
            out.push_str("(?:");
            self.expand(a, b, depth - 1, true, openers, out)?;
            out.push(')');
            if out.len() > CALL_BUDGET {
                return Err(CellError::Value);
            }
        }
        Ok(())
    }
}

/// Where a counted quantifier `{n}`, `{n,}` or `{n,m}` at `i` ends, if it is one.
fn counted_end(c: &[char], i: usize) -> Option<usize> {
    let mut j = i + 1;
    let digits = |j: &mut usize| {
        let from = *j;
        while c.get(*j).is_some_and(char::is_ascii_digit) {
            *j += 1;
        }
        *j > from
    };
    if !digits(&mut j) {
        return None;
    }
    if c.get(j) == Some(&',') {
        j += 1;
        digits(&mut j);
    }
    (c.get(j) == Some(&'}')).then_some(j + 1)
}

/// A group open while scanning for left recursion: its capture number (0 the whole pattern),
/// whether its current branch can still match empty, and whether every closed branch consumed.
struct Frame {
    group: Option<usize>,
    looks: bool,
    empty: bool,
    all_consume: bool,
}

/// Whether `pattern` calls a group (`(?R)`, `(?1)`, `(?&name)`, ..) from inside that group before
/// anything in it consumed a character. PCRE2 stops such a match with a recursion-loop error, which
/// Excel shows as #VALUE!; the inlining in [`Pcre::render`] would instead quietly match nothing.
/// An approximation: it looks at each branch's leading items, not at what a match actually tries.
fn left_recursive(pattern: &str, names: &[(String, usize)]) -> bool {
    let c: Vec<char> = pattern.chars().collect();
    let mut stack = vec![Frame { group: Some(0), looks: false, empty: true, all_consume: true }];
    let mut ncaps = 0;
    // Whether the last item consumes a character, until a quantifier or the next item settles it.
    let mut pending: Option<bool> = None;
    let commit = |stack: &mut Vec<Frame>, pending: &mut Option<bool>| {
        if let (Some(true), Some(f)) = (pending.take(), stack.last_mut()) {
            f.empty = false;
        }
    };
    let mut i = 0;
    while let Some(&ch) = c.get(i) {
        match ch {
            '\\' => {
                commit(&mut stack, &mut pending);
                let (end, consumes) = scan_escape(&c, i);
                if consumes.is_some() {
                    pending = consumes;
                }
                i = end;
            }
            '[' => {
                commit(&mut stack, &mut pending);
                pending = Some(true);
                i = class_end(&c, i);
            }
            '(' => {
                commit(&mut stack, &mut pending);
                if starts(&c, i, "(?#") || starts(&c, i, "(*") {
                    i = (i..c.len()).find(|&j| c.get(j) == Some(&')')).map_or(c.len(), |j| j + 1);
                    continue;
                }
                if let Some((target, end)) = call_target(&c, i, ncaps, names) {
                    if calls_own_start(&stack, target) {
                        return true;
                    }
                    pending = Some(true);
                    i = end;
                    continue;
                }
                match group_opener(&c, i) {
                    Opener::Flags(end) => i = end,
                    Opener::Group { capture, looks, body } => {
                        let group = capture.then(|| {
                            ncaps += 1;
                            ncaps
                        });
                        stack.push(Frame { group, looks, empty: true, all_consume: true });
                        i = body;
                    }
                }
            }
            ')' => {
                commit(&mut stack, &mut pending);
                if stack.len() > 1
                    && let Some(f) = stack.pop()
                {
                    pending = Some(!f.looks && f.all_consume && !f.empty);
                }
                i += 1;
            }
            '|' => {
                commit(&mut stack, &mut pending);
                if let Some(f) = stack.last_mut() {
                    f.all_consume &= !f.empty;
                    f.empty = true;
                }
                i += 1;
            }
            '?' | '*' => {
                pending = None;
                i += 1;
                if matches!(c.get(i), Some('?' | '+')) {
                    i += 1;
                }
            }
            '+' => {
                i += 1;
                if matches!(c.get(i), Some('?' | '+')) {
                    i += 1;
                }
            }
            '{' => match counted_end(&c, i) {
                Some(end) => {
                    if c.get(i + 1) == Some(&'0') {
                        pending = None;
                    }
                    i = end;
                    if matches!(c.get(i), Some('?' | '+')) {
                        i += 1;
                    }
                }
                None => {
                    commit(&mut stack, &mut pending);
                    pending = Some(true);
                    i += 1;
                }
            },
            '^' | '$' => {
                commit(&mut stack, &mut pending);
                pending = Some(false);
                i += 1;
            }
            _ => {
                commit(&mut stack, &mut pending);
                pending = Some(true);
                i += 1;
            }
        }
    }
    false
}

/// Whether a call into group `target` here comes before anything in that group consumed.
fn calls_own_start(stack: &[Frame], target: usize) -> bool {
    for f in stack.iter().rev() {
        if !f.empty || f.looks {
            return false;
        }
        if f.group == Some(target) {
            return true;
        }
    }
    false
}

/// Where the escape at `i` ends and whether it consumes a character (`None` for `\Q\E` quoting
/// nothing).
fn scan_escape(c: &[char], i: usize) -> (usize, Option<bool>) {
    let e = c.get(i + 1).copied();
    if e == Some('Q') {
        let mut j = i + 2;
        while j < c.len() && !starts(c, j, r"\E") {
            j += 1;
        }
        return (j + 2, (j > i + 2).then_some(true));
    }
    let consumes = !matches!(e, Some('b' | 'B' | 'A' | 'z' | 'Z' | 'G' | 'K' | 'E'));
    let mut end = i + 2;
    if c.get(end) == Some(&'{') && matches!(e, Some('x' | 'p' | 'P' | 'o' | 'N' | 'k' | 'g')) {
        end = (end..c.len()).find(|&j| c.get(j) == Some(&'}')).map_or(c.len(), |j| j + 1);
    }
    (end, Some(consumes))
}

/// Where the character class at `i` ends.
fn class_end(c: &[char], i: usize) -> usize {
    let mut j = i + 1;
    if c.get(j) == Some(&'^') {
        j += 1;
    }
    if c.get(j) == Some(&']') {
        j += 1;
    }
    while let Some(&x) = c.get(j) {
        match x {
            ']' => break,
            '\\' => j += 2,
            '[' if c.get(j + 1) == Some(&':') => {
                j = (j + 2..c.len()).find(|&k| starts(c, k, ":]")).map_or(j + 1, |k| k + 2);
            }
            _ => j += 1,
        }
    }
    j + 1
}

/// What an opening parenthesis starts.
enum Opener {
    /// Inline flags (`(?i)`), ending at the given index.
    Flags(usize),
    /// A group: whether it captures, whether it is a lookaround, and where its body starts.
    Group { capture: bool, looks: bool, body: usize },
}

fn group_opener(c: &[char], i: usize) -> Opener {
    let named = starts(c, i, "(?P<") || starts(c, i, "(?'") || (starts(c, i, "(?<") && !matches!(c.get(i + 3), Some('=' | '!')));
    if !starts(c, i, "(?") {
        return Opener::Group { capture: true, looks: false, body: i + 1 };
    }
    if named {
        let close = if c.get(i + 2) == Some(&'\'') { '\'' } else { '>' };
        let body = (i + 3..c.len()).find(|&j| c.get(j) == Some(&close)).map_or(c.len(), |j| j + 1);
        return Opener::Group { capture: true, looks: false, body };
    }
    if ["(?=", "(?!", "(?<=", "(?<!"].iter().any(|p| starts(c, i, p)) {
        let body = i + if c.get(i + 2) == Some(&'<') { 4 } else { 3 };
        return Opener::Group { capture: false, looks: true, body };
    }
    let mut j = i + 2;
    while c.get(j).is_some_and(|x| x.is_ascii_alphabetic() || matches!(x, '-' | '^')) {
        j += 1;
    }
    match c.get(j) {
        Some(')') => Opener::Flags(j + 1),
        Some(':') => Opener::Group { capture: false, looks: false, body: j + 1 },
        _ => Opener::Group { capture: false, looks: false, body: i + 3 },
    }
}

/// The group a call at `i` names (0 the whole pattern) and where the call ends; `ncaps` groups
/// opened before it.
fn call_target(c: &[char], i: usize, ncaps: usize, names: &[(String, usize)]) -> Option<(usize, usize)> {
    let j = i + 2;
    if !starts(c, i, "(?") {
        return None;
    }
    if starts(c, j, "R)") {
        return Some((0, j + 2));
    }
    let (sign, from) = match c.get(j) {
        Some('+') => (1, j + 1),
        Some('-') => (-1, j + 1),
        _ => (0, j),
    };
    let mut k = from;
    while c.get(k).is_some_and(char::is_ascii_digit) {
        k += 1;
    }
    if k > from && c.get(k) == Some(&')') {
        let n: usize = c.get(from..k)?.iter().collect::<String>().parse().ok()?;
        let n = match sign {
            0 => Some(n),
            1 => ncaps.checked_add(n),
            _ => (ncaps + 1).checked_sub(n),
        }?;
        return Some((n, k + 1));
    }
    let from = if starts(c, j, "&") {
        j + 1
    } else if starts(c, j, "P>") {
        j + 2
    } else {
        return None;
    };
    let end = (from..c.len()).find(|&k| c.get(k) == Some(&')'))?;
    let name: String = c.get(from..end)?.iter().collect();
    names.iter().find(|(n, _)| *n == name).map(|&(_, n)| (n, end + 1))
}

fn build_regex(pattern: &str, insensitive: bool) -> R<Re> {
    if pattern.len() > MAX_TEXT {
        return Err(CellError::Value);
    }
    let pcre = Pcre::translate(pattern)?;
    if !pcre.recursive {
        return compile_regex(&pcre.out, insensitive);
    }
    if left_recursive(pattern, &pcre.names) {
        return Err(CellError::Value);
    }
    let mut last = Err(CellError::Value);
    for depth in CALL_DEPTHS {
        last = pcre.render(depth).and_then(|p| compile_regex(&p, insensitive));
        if last.is_ok() {
            break;
        }
    }
    last
}

fn compile_regex(pattern: &str, insensitive: bool) -> R<Re> {
    let err =
        match regex::RegexBuilder::new(pattern).case_insensitive(insensitive).size_limit(1 << 22).dfa_size_limit(1 << 22).nest_limit(100).build() {
            Ok(re) => return Ok(Re::Std(re)),
            Err(e) => e,
        };
    // Only a pattern `regex` cannot parse goes to the backtracking engine; one that parsed but
    // compiled too big stays an error.
    if !matches!(err, regex::Error::Syntax(_)) {
        return Err(CellError::Value);
    }
    // The flag goes inline: fancy-regex's builder flag does not reach the parts it hands to
    // `regex`, such as a lookahead's body (`(?=b)` would miss "B").
    let inline;
    let pattern = if insensitive {
        inline = format!("(?i){pattern}");
        inline.as_str()
    } else {
        pattern
    };
    fancy_regex::RegexBuilder::new(pattern)
        .backtrack_limit(BACKTRACK_LIMIT)
        .delegate_size_limit(1 << 22)
        .delegate_dfa_size_limit(1 << 22)
        .build()
        .map(|re| Re::Fancy(Box::new(re)))
        .map_err(|_| CellError::Value)
}

/// The capture groups of one match, whichever engine found it.
enum Caps<'h> {
    Std(regex::Captures<'h>),
    Fancy(fancy_regex::Captures<'h>),
}

impl<'h> Caps<'h> {
    /// Group `i`'s byte range and text.
    fn group(&self, i: usize) -> Option<(usize, usize, &'h str)> {
        match self {
            Caps::Std(c) => c.get(i).map(|m| (m.start(), m.end(), m.as_str())),
            Caps::Fancy(c) => c.get(i).map(|m| (m.start(), m.end(), m.as_str())),
        }
    }

    /// The named group's text.
    fn named(&self, name: &str) -> Option<&'h str> {
        match self {
            Caps::Std(c) => c.name(name).map(|m| m.as_str()),
            Caps::Fancy(c) => c.name(name).map(|m| m.as_str()),
        }
    }
}

/// Every match from the front, stepping as PCRE2's global matching does: after a match that is
/// not empty, an empty match where it ended still counts.
struct Matches<'r, 'h> {
    re: &'r Re,
    s: &'h str,
    pos: usize,
    done: bool,
}

impl<'h> Iterator for Matches<'_, 'h> {
    type Item = R<Caps<'h>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let cap = match self.re.captures_at(self.s, self.pos) {
            Ok(Some(cap)) => cap,
            other => {
                self.done = true;
                return other.transpose();
            }
        };
        let (start, end, _) = cap.group(0)?;
        if start == end {
            match self.s.get(end..).and_then(|r| r.chars().next()) {
                Some(ch) => self.pos = end + ch.len_utf8(),
                None => self.done = true,
            }
        } else {
            self.pos = end;
        }
        Some(Ok(cap))
    }
}

impl Re {
    fn is_match(&self, s: &str) -> R<bool> {
        match self {
            Re::Std(re) => Ok(re.is_match(s)),
            Re::Fancy(re) => re.is_match(s).map_err(|_| CellError::Value),
        }
    }

    fn find<'h>(&self, s: &'h str) -> R<Option<&'h str>> {
        match self {
            Re::Std(re) => Ok(re.find(s).map(|m| m.as_str())),
            Re::Fancy(re) => re.find(s).map(|m| m.map(|m| m.as_str())).map_err(|_| CellError::Value),
        }
    }

    fn captures_at<'h>(&self, s: &'h str, pos: usize) -> R<Option<Caps<'h>>> {
        match self {
            Re::Std(re) => Ok(re.captures_at(s, pos).map(Caps::Std)),
            Re::Fancy(re) => re.captures_from_pos(s, pos).map(|c| c.map(Caps::Fancy)).map_err(|_| CellError::Value),
        }
    }

    fn matches<'r, 'h>(&'r self, s: &'h str) -> Matches<'r, 'h> {
        Matches { re: self, s, pos: 0, done: false }
    }

    /// The number of groups, the whole match included.
    fn group_count(&self) -> usize {
        match self {
            Re::Std(re) => re.captures_len(),
            Re::Fancy(re) => re.captures_len(),
        }
    }

    fn has_group(&self, name: &str) -> bool {
        match self {
            Re::Std(re) => re.capture_names().any(|n| n == Some(name)),
            Re::Fancy(re) => re.capture_names().any(|n| n == Some(name)),
        }
    }

    /// REGEXEXTRACT mode 2: the first match's capture groups as a row (#N/A for a group that took
    /// no part); #VALUE! when the pattern has no groups, matched or not, and #N/A when it has
    /// groups but nothing matches.
    fn first_groups(&self, s: &str) -> R<Value> {
        let n = self.group_count();
        if n <= 1 {
            return Err(CellError::Value);
        }
        let cap = self.captures_at(s, 0)?.ok_or(CellError::NA)?;
        let groups: Vec<Value> = (1..n).map(|i| cap.group(i).map_or(Value::Error(CellError::NA), |m| Value::from(m.2))).collect();
        array_val(1, groups.len(), groups)
    }
}

fn case_arg(a: &[Arg], i: usize) -> R<bool> {
    match opt_int(a, i, 0)? {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(CellError::Value),
    }
}

fn regextest(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = text(a, 0)?;
    let re = build_regex(&text(a, 1)?, case_arg(a, 2)?)?;
    Ok(Value::Bool(re.is_match(&s)?))
}

fn regexextract(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = text(a, 0)?;
    let mode = opt_int(a, 2, 0)?;
    let re = build_regex(&text(a, 1)?, case_arg(a, 3)?)?;
    match mode {
        0 => re.find(&s)?.map(Value::from).ok_or(CellError::NA),
        // Every match, in one row.
        1 => {
            let all = re.matches(&s).take(1_000_000).map(|c| c.map(|c| Value::from(c.group(0).map_or("", |m| m.2)))).collect::<R<Vec<Value>>>()?;
            if all.is_empty() {
                return Err(CellError::NA);
            }
            array_val(1, all.len(), all)
        }
        2 => re.first_groups(&s),
        _ => Err(CellError::Value),
    }
}

/// A piece of a replacement.
#[derive(Debug, PartialEq)]
enum Piece {
    Text(String),
    /// A group by number, 0 the whole match.
    Index(usize),
    Name(String),
    /// The text before the match.
    Before,
    /// The text after the match.
    After,
    /// A case change for what follows: `\u`, `\l`, `\U`, `\L` or `\E`.
    Case(char),
}

/// Upper- or lower-cases `ch` onto `out`.
fn push_cased(out: &mut String, ch: char, upper: bool) {
    if upper {
        out.extend(ch.to_uppercase());
    } else {
        out.extend(ch.to_lowercase());
    }
}

/// The digits from `first` on, as a group number (one too large for `usize` names no group).
fn group_number(first: char, it: &mut std::iter::Peekable<std::str::Chars>) -> R<usize> {
    let mut n = first.to_digit(10).map_or(0, |d| d as usize);
    while let Some(d) = it.peek().and_then(|c| c.to_digit(10)) {
        it.next();
        n = n.checked_mul(10).and_then(|n| n.checked_add(d as usize)).ok_or(CellError::Value)?;
    }
    Ok(n)
}

fn is_name_char(c: char) -> bool {
    c == '_' || c.is_ascii_alphanumeric()
}

/// A replacement split into pieces: `$n`, `${n}` and `\n` (digits) a group, `${name}` and
/// `$name` a named group, `$&` the match, `` $` `` and `$'` the text before and after it, `$$`
/// a `$`, `\n` a line feed and `\\` a backslash. `\u` and `\l` upper- or lower-case the next
/// character, `\U` and `\L` everything up to `\E` (PCRE2's extended substitution). Any other `$`
/// is #VALUE!.
fn template(rep: &str) -> R<Vec<Piece>> {
    let mut out = Vec::new();
    let mut lit = String::new();
    let mut it = rep.chars().peekable();
    while let Some(ch) = it.next() {
        let piece = match ch {
            '$' => match it.next() {
                Some('$') => {
                    lit.push('$');
                    continue;
                }
                Some('&') => Piece::Index(0),
                Some('`') => Piece::Before,
                Some('\'') => Piece::After,
                Some(d) if d.is_ascii_digit() => Piece::Index(group_number(d, &mut it)?),
                Some('{') => {
                    let mut name = String::new();
                    loop {
                        match it.next() {
                            Some('}') => break,
                            Some(c) if is_name_char(c) => name.push(c),
                            _ => return Err(CellError::Value),
                        }
                    }
                    if name.is_empty() {
                        return Err(CellError::Value);
                    }
                    match name.parse::<usize>() {
                        Ok(n) => Piece::Index(n),
                        Err(_) if name.chars().all(|c| c.is_ascii_digit()) => return Err(CellError::Value),
                        Err(_) => Piece::Name(name),
                    }
                }
                Some(c) if c == '_' || c.is_ascii_alphabetic() => {
                    let mut name = String::from(c);
                    while let Some(&c) = it.peek().filter(|c| is_name_char(**c)) {
                        name.push(c);
                        it.next();
                    }
                    Piece::Name(name)
                }
                _ => return Err(CellError::Value),
            },
            '\\' => match it.peek().copied() {
                Some(d) if d.is_ascii_digit() => {
                    it.next();
                    Piece::Index(group_number(d, &mut it)?)
                }
                Some(c @ ('n' | '\\')) => {
                    it.next();
                    lit.push(if c == 'n' { '\n' } else { '\\' });
                    continue;
                }
                Some(c @ ('u' | 'l' | 'U' | 'L' | 'E')) => {
                    it.next();
                    Piece::Case(c)
                }
                _ => {
                    lit.push('\\');
                    continue;
                }
            },
            _ => {
                lit.push(ch);
                continue;
            }
        };
        if !lit.is_empty() {
            out.push(Piece::Text(std::mem::take(&mut lit)));
        }
        out.push(piece);
    }
    if !lit.is_empty() {
        out.push(Piece::Text(lit));
    }
    Ok(out)
}

/// Append a match's replacement to `out`, piece by piece; #VALUE! for a group the pattern does not
/// have, or once `out` would pass `limit` bytes, before anything that long is built (#2162).
fn expand_capped(re: &Re, cap: &Caps, pieces: &[Piece], s: &str, out: &mut String, limit: usize) -> R<()> {
    let (start, end, _) = cap.group(0).ok_or(CellError::Value)?;
    // The case in force (`\U`, `\L`) and a one-character change waiting (`\u`, `\l`).
    let mut span: Option<bool> = None;
    let mut next: Option<bool> = None;
    for p in pieces {
        let piece = match p {
            Piece::Case(c) => {
                match c {
                    'u' | 'l' => next = Some(*c == 'u'),
                    'U' | 'L' => span = Some(*c == 'U'),
                    _ => span = None,
                }
                continue;
            }
            Piece::Text(t) => t.as_str(),
            Piece::Index(i) if *i < re.group_count() => cap.group(*i).map_or("", |m| m.2),
            Piece::Name(n) if re.has_group(n) => cap.named(n).unwrap_or(""),
            Piece::Index(_) | Piece::Name(_) => return Err(CellError::Value),
            Piece::Before => s.get(..start).unwrap_or_default(),
            Piece::After => s.get(end..).unwrap_or_default(),
        };
        if out.len().saturating_add(piece.len()) > limit {
            return Err(CellError::Value);
        }
        if span.is_none() && (next.is_none() || piece.is_empty()) {
            out.push_str(piece);
            continue;
        }
        let mut chars = piece.chars();
        if let Some(upper) = next.take()
            && let Some(ch) = chars.next()
        {
            push_cased(out, ch, upper);
        }
        match span {
            Some(upper) => chars.for_each(|ch| push_cased(out, ch, upper)),
            None => out.push_str(chars.as_str()),
        }
        // Case mapping can lengthen text (`ß` is `SS`).
        if out.len() > limit {
            return Err(CellError::Value);
        }
    }
    Ok(())
}

/// The longest REGEXREPLACE result built, in bytes: four times the cell limit of four-byte
/// characters. Past it the result is #VALUE!.
const LONG_TEXT: usize = MAX_TEXT * 4 * 4;

fn regexreplace(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let s = text(a, 0)?;
    // A malformed replacement is an error only once a match uses it.
    let rep = template(&text(a, 2)?);
    let occ = opt_int(a, 3, 0)?;
    let re = build_regex(&text(a, 1)?, case_arg(a, 4)?)?;
    replace_matches(&s, &re, &rep, occ)
}

/// Replaces every match (`occ` 0), the `occ`-th from the front, or the `-occ`-th from the back.
fn replace_matches(s: &str, re: &Re, rep: &R<Vec<Piece>>, occ: i64) -> R<Value> {
    // Built match by match within a memory bound, instead of building every replacement first
    // (#2162). The result may pass the cell limit: a formula can still measure or cut it
    // (`LEN(REGEXREPLACE(..))`), and a cell holding it applies its own rule.
    let limit = LONG_TEXT;
    let expand = |cap: &Caps, out: &mut String| expand_capped(re, cap, rep.as_ref().map_err(|e| *e)?, s, out, limit);
    let mut caps = re.matches(s);
    let mut out = String::new();
    if occ == 0 {
        let mut last = 0;
        for cap in caps {
            let cap = cap?;
            let Some((start, end, _)) = cap.group(0) else { continue };
            out.push_str(s.get(last..start).unwrap_or_default());
            expand(&cap, &mut out)?;
            last = end;
        }
        out.push_str(s.get(last..).unwrap_or_default());
        return text_val(out);
    }
    // An occurrence past what `usize` holds (32-bit targets) names no match: the text is returned as it was.
    let Ok(k) = usize::try_from(occ.unsigned_abs()) else { return text_val(s) };
    // Keeps only the wanted match's captures: the nth from the front, or a window of the last `k`.
    let cap = if occ > 0 {
        caps.nth(k - 1).transpose()?
    } else {
        let mut last = std::collections::VecDeque::new();
        for cap in caps {
            if last.len() == k {
                last.pop_front();
            }
            last.push_back(cap?);
        }
        if last.len() == k { last.pop_front() } else { None }
    };
    let Some(cap) = cap else { return text_val(s) };
    let Some((start, end, _)) = cap.group(0) else { return text_val(s) };
    out.push_str(s.get(..start).unwrap_or_default());
    expand(&cap, &mut out)?;
    out.push_str(s.get(end..).unwrap_or_default());
    text_val(out)
}

pub(crate) fn specs() -> Vec<FnSpec> {
    vec![
        f!("CONCATENATE", 1, VAR, Text, S, "CONCATENATE(text1, [text2], ...)", "Joins several text values into one.", concatenate),
        f!("CONCAT", 1, VAR, Text, A, "CONCAT(text1, [text2], ...)", "Joins text from values and every cell of ranges, without a separator.", concat),
        f!(
            "TEXTJOIN",
            3,
            VAR,
            Text,
            TJ,
            "TEXTJOIN(delimiter, ignore_empty, text1, [text2], ...)",
            "Joins text from values and ranges with a delimiter, optionally skipping empty items.",
            textjoin
        ),
        f!("LEFT", 1, 2, Text, S, "LEFT(text, [num_chars])", "Returns the first characters of a text.", left),
        f!("LEFTB", 1, 2, Text, S, "LEFTB(text, [num_bytes])", "Byte version of LEFT (same as LEFT for single-byte text).", left),
        f!("RIGHT", 1, 2, Text, S, "RIGHT(text, [num_chars])", "Returns the last characters of a text.", right),
        f!("RIGHTB", 1, 2, Text, S, "RIGHTB(text, [num_bytes])", "Byte version of RIGHT (same as RIGHT for single-byte text).", right),
        f!("MID", 3, 3, Text, S, "MID(text, start_num, num_chars)", "Returns characters from the middle of a text.", mid),
        f!("MIDB", 3, 3, Text, S, "MIDB(text, start_num, num_bytes)", "Byte version of MID (same as MID for single-byte text).", midb),
        f!("LEN", 1, 1, Text, S, "LEN(text)", "Counts the characters in a text.", len),
        f!("LENB", 1, 1, Text, S, "LENB(text)", "Byte version of LEN (same as LEN for single-byte text).", len),
        f!("LOWER", 1, 1, Text, S, "LOWER(text)", "Converts text to lower case.", lower),
        f!("UPPER", 1, 1, Text, S, "UPPER(text)", "Converts text to upper case.", upper),
        f!("PROPER", 1, 1, Text, S, "PROPER(text)", "Capitalises the first letter of each word and lower-cases the rest.", proper),
        f!("TRIM", 1, 1, Text, S, "TRIM(text)", "Removes leading and trailing spaces and collapses runs of spaces to one.", trim),
        f!("CLEAN", 1, 1, Text, S, "CLEAN(text)", "Removes non-printable control characters from text.", clean),
        f!(
            "SUBSTITUTE",
            3,
            4,
            Text,
            S,
            "SUBSTITUTE(text, old_text, new_text, [instance_num])",
            "Replaces occurrences of one text with another, optionally only a given occurrence.",
            substitute
        ),
        f!("REPLACE", 4, 4, Text, S, "REPLACE(old_text, start_num, num_chars, new_text)", "Replaces part of a text by position.", replace),
        f!("REPLACEB", 4, 4, Text, S, "REPLACEB(old_text, start_num, num_bytes, new_text)", "Byte version of REPLACE.", replace),
        f!("REPT", 2, 2, Text, S, "REPT(text, number_times)", "Repeats a text a given number of times.", rept),
        f!("FIND", 2, 3, Text, S, "FIND(find_text, within_text, [start_num])", "Finds the position of one text in another (case-sensitive).", find),
        f!("FINDB", 2, 3, Text, S, "FINDB(find_text, within_text, [start_num])", "Byte version of FIND.", find),
        f!(
            "SEARCH",
            2,
            3,
            Text,
            S,
            "SEARCH(find_text, within_text, [start_num])",
            "Finds the position of one text in another, ignoring case and allowing wildcards.",
            search
        ),
        f!("SEARCHB", 2, 3, Text, S, "SEARCHB(find_text, within_text, [start_num])", "Byte version of SEARCH.", search),
        f!("EXACT", 2, 2, Text, S, "EXACT(text1, text2)", "TRUE when two texts are identical, including case.", exact),
        f!("CHAR", 1, 1, Text, S, "CHAR(number)", "Returns the character for a code from the Windows-1252 character set.", char_fn),
        f!("CODE", 1, 1, Text, S, "CODE(text)", "Returns the Windows-1252 code of the first character of a text.", code),
        f!("UNICHAR", 1, 1, Text, S, "UNICHAR(number)", "Returns the character for a Unicode code point.", unichar),
        f!("UNICODE", 1, 1, Text, S, "UNICODE(text)", "Returns the Unicode code point of the first character of a text.", unicode),
        f!("VALUE", 1, 1, Text, S, "VALUE(text)", "Converts text that looks like a number, date or time into a number.", value),
        f!(
            "NUMBERVALUE",
            1,
            3,
            Text,
            S,
            "NUMBERVALUE(text, [decimal_separator], [group_separator])",
            "Converts text to a number using the given decimal and group separators.",
            numbervalue
        ),
        f!(
            "FIXED",
            1,
            3,
            Text,
            S,
            "FIXED(number, [decimals], [no_commas])",
            "Rounds a number and formats it as text with fixed decimals and optional thousands separators.",
            fixed
        ),
        f!("DOLLAR", 1, 2, Text, S, "DOLLAR(number, [decimals])", "Formats a number as currency text.", dollar),
        f!("USDOLLAR", 1, 2, Compatibility, S, "USDOLLAR(number, [decimals])", "Formats a number as currency text, like DOLLAR.", dollar),
        f!("BAHTTEXT", 1, 1, Text, S, "BAHTTEXT(number)", "Spells out a number in Thai words with Baht.", bahttext),
        f!("T", 1, 1, Text, S, "T(value)", "Returns the value if it is text, otherwise empty text.", t_fn),
        f!(
            "TEXTBEFORE",
            2,
            6,
            Text,
            TB,
            "TEXTBEFORE(text, delimiter, [instance_num], [match_mode], [match_end], [if_not_found])",
            "Returns the text that comes before a delimiter.",
            textbefore
        ),
        f!(
            "TEXTAFTER",
            2,
            6,
            Text,
            TB,
            "TEXTAFTER(text, delimiter, [instance_num], [match_mode], [match_end], [if_not_found])",
            "Returns the text that comes after a delimiter.",
            textafter
        ),
        f!(
            "TEXTSPLIT",
            2,
            6,
            Text,
            TS,
            "TEXTSPLIT(text, col_delimiter, [row_delimiter], [ignore_empty], [match_mode], [pad_with])",
            "Splits text into a grid of columns and rows at the given delimiters.",
            textsplit
        ),
        f!(
            "VALUETOTEXT",
            1,
            2,
            Text,
            S,
            "VALUETOTEXT(value, [format])",
            "Converts any value to text, optionally in strict (quoted) form.",
            valuetotext
        ),
        f!(
            "ARRAYTOTEXT",
            1,
            2,
            Text,
            ATT,
            "ARRAYTOTEXT(array, [format])",
            "Converts an array to text, either as a comma list or as a strict array constant.",
            arraytotext
        ),
        f!(
            "REGEXTEST",
            2,
            3,
            Text,
            S,
            "REGEXTEST(text, pattern, [case_sensitivity])",
            "TRUE when a regular expression matches somewhere in the text.",
            regextest
        ),
        f!(
            "REGEXEXTRACT",
            2,
            4,
            Text,
            S,
            "REGEXEXTRACT(text, pattern, [return_mode], [case_sensitivity])",
            "Extracts the first match, all matches or the capture groups of a regular expression.",
            regexextract
        ),
        f!(
            long_text;
            "REGEXREPLACE",
            3,
            5,
            Text,
            S,
            "REGEXREPLACE(text, pattern, replacement, [occurrence], [case_sensitivity])",
            "Replaces matches of a regular expression, all of them or a chosen occurrence.",
            regexreplace
        ),
        f!("ASC", 1, 1, Text, S, "ASC(text)", "Converts full-width characters to half-width (no change for single-byte text).", identity),
        f!("DBCS", 1, 1, Text, S, "DBCS(text)", "Converts half-width characters to full-width (no change in this locale).", identity),
        f!("JIS", 1, 1, Text, S, "JIS(text)", "Converts half-width characters to full-width (no change in this locale).", identity),
        f!("PHONETIC", 1, 1, Text, S, "PHONETIC(reference)", "Returns the phonetic (furigana) text; here the text itself.", phonetic),
    ]
}

#[cfg(test)]
mod excel_edge_1123_tests;

#[cfg(test)]
mod tests {
    use gridcraft_core::{CellError, Value};

    /// Replacement tokens: group references by number, name, `\\n` and `${..}`; the match and the
    /// text around it; `$$`; and a reference to a group the pattern lacks, or a stray `$`, is #VALUE!.
    #[test]
    fn replacement_tokens() {
        let re = super::build_regex(r"(?<y>\d+)-(\d+)", false).unwrap();
        let s = "x 2026-10 y";
        let Ok(Some(cap)) = re.captures_at(s, 0) else { panic!("no match") };
        let expand = |rep: &str| {
            let mut out = String::new();
            super::template(rep).and_then(|p| super::expand_capped(&re, &cap, &p, s, &mut out, usize::MAX)).map(|()| out)
        };
        for (rep, want) in [
            ("$1a", "2026a"),
            ("${1}a", "2026a"),
            ("$y!${y}", "2026!2026"),
            ("$$1", "$1"),
            ("\\2/\\1", "10/2026"),
            ("[$&]", "[2026-10]"),
            ("[$`|$']", "[x | y]"),
            ("a\\nb", "a\nb"),
            ("\\\\", "\\"),
            ("$0|$2", "2026-10|10"),
            ("€$1€", "€2026€"),
            ("", ""),
        ] {
            assert_eq!(expand(rep), Ok(want.to_string()), "{rep:?}");
        }
        for rep in ["$3", "\\3", "$10", "${z}", "${}", "${y", "$", "a$", "$-1", "$}", "$99999999999999999999999"] {
            assert_eq!(expand(rep), Err(CellError::Value), "{rep:?}");
        }
    }

    /// Syntax PCRE2 reads that neither engine does, translated.
    #[test]
    fn pcre_syntax_translated() {
        let test = |s: &str, p: &str| ev("REGEXTEST", vec![t(s), t(p)]);
        assert_eq!(test("a+b", r"^\Qa+\Eb$"), Value::Bool(true));
        assert_eq!(test("aab", r"^[\Qa+\E]+b$"), Value::Bool(true));
        assert_eq!(test("x\u{A0}y", r"x\hy"), Value::Bool(true));
        assert_eq!(test("x\u{2028}y", r"x\vy"), Value::Bool(true));
        assert_eq!(test("x\r\ny", r"^x\Ry$"), Value::Bool(true));
        assert_eq!(test("x\r\ny", r"^x\R\ny$"), Value::Bool(false));
        assert_eq!(test("ab", r"^\o{141}\x62$"), Value::Bool(true));
        assert_eq!(test("aab", r"^a*+b"), Value::Bool(true));
        assert_eq!(test("aaa", r"^(?:a|b)++a"), Value::Bool(false));
        assert_eq!(test("aaa", r"^a{2,}+a"), Value::Bool(false));
        assert_eq!(test("((a))", r"^(?<p>\((?:a|(?&p))\))$"), Value::Bool(true));
        assert_eq!(test("((a)", r"^(\((?:a|(?1))\))$"), Value::Bool(false));
        assert_eq!(test("aXa", r"^(a)X(?-1)$"), Value::Bool(true));
        assert_eq!(test("ab", r"^a(?#note)b$"), Value::Bool(true));
        assert_eq!(test("a&b", r"^a[&~]b$"), Value::Bool(true));
        assert_eq!(test("a{b", r"^a{b$"), Value::Bool(true));
        assert_eq!(test("a\u{E000}", "a\u{E000}"), Value::Bool(true));
        // Groups after a call keep their numbers.
        is_text(ev("REGEXREPLACE", vec![t("(a)b"), t(r"^(\((?:a|(?1))\))(b)$"), t("$2")]), "b");
        assert_eq!(test("aa", r"^(?1)(a)$"), Value::Bool(true));
        assert_eq!(test("a", r"(?3)(a)"), Value::Error(CellError::Value));
        // PCRE2 has no `\u` escape.
        assert_eq!(test("a", r"\u0061"), Value::Error(CellError::Value));
        assert_eq!(test("a", r"[\u0061]"), Value::Error(CellError::Value));
    }

    /// `\X` takes a whole grapheme cluster; a call into a group before the group consumed
    /// anything is refused, a call after it still recurses.
    #[test]
    fn graphemes_and_left_recursion() {
        let test = |s: &str, p: &str| ev("REGEXTEST", vec![t(s), t(p)]);
        assert_eq!(test("e\u{301}", r"^\X$"), Value::Bool(true));
        assert_eq!(test("\r\n", r"^\X$"), Value::Bool(true));
        assert_eq!(test("ab", r"^\X$"), Value::Bool(false));
        assert_eq!(test("\u{1F1EB}\u{1F1F7}", r"^\X$"), Value::Bool(true));
        for p in [r"(?R)", r"a|(?R)b", r"((?1)a|b)", r"(?<n>(?:x|(?&n))y)"] {
            assert_eq!(test("ab", p), Value::Error(CellError::Value), "{p}");
        }
        assert_eq!(test("(())", r"^(\((?1)*\))$"), Value::Bool(true));
        assert_eq!(test("aab", r"^(a(?1)?b?)$"), Value::Bool(true));
    }

    /// `\u`, `\l`, `\U`, `\L` and `\E` in a replacement change the case of literal text and groups.
    #[test]
    fn replacement_case_conversion() {
        let rep = |s: &str, p: &str, r: &str| ev("REGEXREPLACE", vec![t(s), t(p), t(r)]);
        is_text(rep("ab cd", r"(\w+) (\w+)", r"\U$1\E $2"), "AB cd");
        is_text(rep("AB CD", r"(\w+) (\w+)", r"\l$1 \L$2x\Ey"), "aB cdxy");
        is_text(rep("ab", r"(x)?(ab)", r"\u$1$2"), "Ab");
        is_text(rep("ab", "ab", r"\uxy\Uz"), "XyZ");
    }

    /// A replacement past the cell limit is a value a formula can measure; a far longer one is
    /// still refused.
    #[test]
    fn long_replacement_is_kept() {
        let long = "a".repeat(super::MAX_TEXT);
        let v = ev("REGEXREPLACE", vec![t(&long), t("a"), t("bb")]);
        assert!(matches!(&v, Value::Text(s) if s.len() > super::MAX_TEXT), "{v:?}");
        let v = ev("REGEXREPLACE", vec![t(&long), t("a"), t(&"b".repeat(100))]);
        assert_eq!(v, Value::Error(CellError::Value));
    }

    use crate::util::testutil::*;

    /// Patterns only the backtracking engine parses work in all three functions, case-insensitive
    /// lookaround included; a runaway backtrack is #VALUE!, not a hang.
    #[test]
    fn pcre_only_patterns_fall_back() {
        assert_eq!(ev("REGEXTEST", vec![t("xABCx"), t("(?<=a)b(?=C)"), n(1.0)]), Value::Bool(true));
        assert_eq!(ev("REGEXTEST", vec![t("xABCx"), t("(?<=a)b(?=C)")]), Value::Bool(false));
        is_text(ev("REGEXREPLACE", vec![t("a-b-c"), t("(?<=-)\\w"), t("[$0]"), n(-1.0)]), "a-b-[c]");
        let long = format!("{}b", "a".repeat(40));
        assert_eq!(ev("REGEXTEST", vec![t(&long), t("^(a+)+\\1$")]), Value::Error(CellError::Value));
    }

    /// Trailing percent signs each divide by 100, and a long run of them is cut off in one pass.
    #[test]
    fn numbervalue_percent_signs() {
        close(ev("NUMBERVALUE", vec![t("5%%")]), 0.0005);
        close(ev("NUMBERVALUE", vec![t("1,5%"), t(","), t(".")]), 0.015);
        let many = format!("1{}", "%".repeat(32_000));
        close(ev("NUMBERVALUE", vec![t(&many)]), 0.0);
    }

    /// FIND/SEARCH take and return UTF-16 positions, so a result passed back as start_num finds the
    /// next match; a start inside a surrogate pair skips to the next character; bounds count units.
    #[test]
    fn find_positions_count_utf16_units() {
        close(ev("FIND", vec![t("b"), t("😀b😀b"), n(2.0)]), 3.0);
        close(ev("FIND", vec![t("b"), t("😀b😀b"), n(5.0)]), 6.0);
        close(ev("SEARCH", vec![t("B"), t("😀b😀b"), n(4.0)]), 6.0);
        close(ev("FIND", vec![t("😀"), t("a😀"), n(2.0)]), 2.0);
        close(ev("FIND", vec![t(""), t("a😀"), n(3.0)]), 3.0);
        close(ev("SEARCH", vec![t("?b"), t("a😀b"), n(2.0)]), 2.0);
        assert_eq!(ev("FIND", vec![t("😀"), t("a😀"), n(3.0)]), Value::Error(CellError::Value));
        assert_eq!(ev("FIND", vec![t(""), t("a😀"), n(4.0)]), Value::Error(CellError::Value));
        is_text(ev("MID", vec![t("😀😀"), n(2.0), n(2.0)]), "\u{FFFD}\u{FFFD}");
        is_text(ev("MID", vec![t("a😀"), n(9.0), n(2.0)]), "");
        is_text(ev("REPLACE", vec![t("a😀"), n(9.0), n(1.0), t("x")]), "a😀x");
    }

    #[test]
    fn bahttext() {
        let bt = |x: f64| ev("BAHTTEXT", vec![n(x)]);
        // Microsoft's example.
        is_text(bt(1234.0), "หนึ่งพันสองร้อยสามสิบสี่บาทถ้วน");
        // Tens, เอ็ด, satang, millions and beyond, sign and rounding to satang.
        is_text(bt(0.0), "ศูนย์บาทถ้วน");
        is_text(bt(21.25), "ยี่สิบเอ็ดบาทยี่สิบห้าสตางค์");
        is_text(bt(0.5), "ห้าสิบสตางค์");
        is_text(bt(101.0), "หนึ่งร้อยเอ็ดบาทถ้วน");
        is_text(bt(1_000_000.0), "หนึ่งล้านบาทถ้วน");
        is_text(bt(11_000_000.0), "สิบเอ็ดล้านบาทถ้วน");
        is_text(bt(2_000_005_000_000.0), "สองล้านห้าล้านบาทถ้วน");
        is_text(bt(1e12), "หนึ่งล้านล้านบาทถ้วน");
        is_text(bt(-15.5), "ลบสิบห้าบาทห้าสิบสตางค์");
        is_text(bt(1.999), "สองบาทถ้วน");
        is_text(bt(0.005), "หนึ่งสตางค์");
        is_text(bt(-0.001), "ศูนย์บาทถ้วน");
        // A final one is เอ็ด after higher digits in any group, millions included (#1234).
        is_text(bt(21_000_001.0), "ยี่สิบเอ็ดล้านเอ็ดบาทถ้วน");
        is_text(bt(1_000_001.0), "หนึ่งล้านเอ็ดบาทถ้วน");
        is_text(bt(1_000_001_000_000.0), "หนึ่งล้านเอ็ดล้านบาทถ้วน");
        is_text(bt(1001.0), "หนึ่งพันเอ็ดบาทถ้วน");
        is_text(bt(11.0), "สิบเอ็ดบาทถ้วน");
        is_text(bt(1.0), "หนึ่งบาทถ้วน");
        is_text(bt(0.01), "หนึ่งสตางค์");
        is_text(bt(0.21), "ยี่สิบเอ็ดสตางค์");
        is_text(bt(1250.5), "หนึ่งพันสองร้อยห้าสิบบาทห้าสิบสตางค์");
        is_text(bt(0.25), "ยี่สิบห้าสตางค์");
        is_err(ev("BAHTTEXT", vec![t("abc")]), CellError::Value);
        // Huge numbers give text (or #NUM! where rounding overflows), never a panic.
        assert!(matches!(bt(-1e300), Value::Text(_)));
        assert!(matches!(bt(f64::MAX), Value::Text(_) | Value::Error(CellError::Num)));
    }

    #[test]
    fn concat_family() {
        is_text(ev("CONCATENATE", vec![t("a"), n(1.5), b(true)]), "a1.5TRUE");
        is_text(ev("CONCAT", vec![av(arr(vec![vec![tv("a"), tv("b")], vec![nv(1.0), Value::Empty]])), t("!")]), "ab1!");
        is_text(ev("TEXTJOIN", vec![t("-"), b(true), av(arr(vec![vec![tv("a"), tv(""), tv("b")]])), t("c")]), "a-b-c");
        is_text(ev("TEXTJOIN", vec![t("-"), b(false), av(arr(vec![vec![tv("a"), tv(""), tv("b")]]))]), "a--b");
        is_text(ev("TEXTJOIN", vec![av(row_t(&[",", ";"])), b(true), t("a"), t("b"), t("c")]), "a,b;c");
        is_err(ev("CONCAT", vec![t("a"), e(CellError::NA)]), CellError::NA);
        // Past 32,767 characters: CONCAT and TEXTJOIN are #CALC!, CONCATENATE cuts like `&`
        // (checked in Excel: LEN(...) is #CALC!, #CALC! and 32767).
        let x = || t(&"x".repeat(20_000));
        is_err(ev("CONCAT", vec![x(), x()]), CellError::Calc);
        is_err(ev("TEXTJOIN", vec![t(","), b(false), x(), x()]), CellError::Calc);
        assert_eq!(ev("CONCATENATE", vec![x(), x()]), Value::text("x".repeat(32_767)));
        assert_eq!(ev("CONCAT", vec![x()]), Value::text("x".repeat(20_000)));
        // An error after the cut still propagates.
        let big = || t(&"x".repeat(32_767));
        is_err(ev("CONCATENATE", vec![big(), big(), big(), big(), big(), e(CellError::NA)]), CellError::NA);
        let emoji = "😀";
        is_err(ev("CONCAT", vec![t(&emoji.repeat(16_384))]), CellError::Calc);
        is_err(ev("TEXTJOIN", vec![t(""), b(false), t(&emoji.repeat(16_384))]), CellError::Calc);
        assert_eq!(ev("CONCATENATE", vec![t(&emoji.repeat(16_384))]), Value::text(emoji.repeat(16_383)));
        is_err(ev("REPT", vec![t(emoji), n(16_384.0)]), CellError::Value);
        assert_eq!(ev("REPT", vec![t(emoji), n(16_383.0)]), Value::text(emoji.repeat(16_383)));
        // Lifting: CONCATENATE over an array.
        assert_eq!(rows_of(&ev("CONCATENATE", vec![av(row_t(&["a", "b"])), t("x")])), vec![vec![tv("ax"), tv("bx")]]);
    }

    /// Security: TEXTJOIN builds its result piece by piece and stops at the text cap, rather
    /// than first copying every input (100,000 references to one 32,767-character text were
    /// 3 GB of copies), giving `#CALC!` there as past the cell limit. Errors among the inputs still
    /// win, in argument order.
    #[test]
    fn textjoin_stops_at_the_text_cap() {
        use gridcraft_core::Array;
        let long = tv(&"x".repeat(32_767));
        let many = || av(Array::filled(100_000, 1, long.clone()).into());
        is_err(ev("TEXTJOIN", vec![t(","), b(true), many()]), CellError::Calc);
        is_err(ev("TEXTJOIN", vec![av(Array::filled(1, 100_000, long.clone()).into()), b(false), t("a"), t("b")]), CellError::Calc);
        is_err(ev("TEXTJOIN", vec![t(","), b(true), many(), e(CellError::Div0)]), CellError::Div0);
        is_err(ev("TEXTJOIN", vec![av(arr(vec![vec![tv(","), Value::Error(CellError::NA)]])), b(true), t("a")]), CellError::NA);
        // Delimiters cycle and are converted only where used.
        is_text(ev("TEXTJOIN", vec![av(arr(vec![vec![nv(1.0), tv(";")]])), b(false), t("a"), t("b"), t("c"), t("d")]), "a1b;c1d");
        // An empty ignore_empty slot skips empty texts; a blank reference there keeps them.
        is_text(ev("TEXTJOIN", vec![t("-"), empty(), t("a"), t(""), t("b")]), "a-b");
        is_text(ev("TEXTJOIN", vec![t("-"), crate::Arg::reference(Value::Empty), t("a"), t(""), t("b")]), "a--b");
    }

    fn row_t(xs: &[&str]) -> Value {
        arr(vec![xs.iter().map(|x| tv(x)).collect()])
    }

    #[test]
    fn slicing() {
        is_text(ev("LEFT", vec![t("Hello")]), "H");
        is_text(ev("LEFT", vec![t("Hello"), n(3.0)]), "Hel");
        is_text(ev("LEFT", vec![t("Hello"), n(99.0)]), "Hello");
        is_err(ev("LEFT", vec![t("Hello"), n(-1.0)]), CellError::Value);
        is_text(ev("RIGHT", vec![t("Hello"), n(2.0)]), "lo");
        is_text(ev("RIGHT", vec![t("héllo"), n(4.0)]), "éllo");
        is_text(ev("MID", vec![t("Hello"), n(2.0), n(3.0)]), "ell");
        is_text(ev("MID", vec![t("Hello"), n(10.0), n(3.0)]), "");
        is_err(ev("MID", vec![t("Hello"), n(0.0), n(3.0)]), CellError::Value);
        close(ev("LEN", vec![t("héllo")]), 5.0);
        close(ev("LEN", vec![n(123.45)]), 6.0);
        close(ev("LEN", vec![empty()]), 0.0);
        close(ev("LEN", vec![t("\u{1F600}")]), 2.0);
        is_text(ev("LEFT", vec![n(12345.0), n(2.0)]), "12");
    }

    #[test]
    fn case_and_cleanup() {
        is_text(ev("UPPER", vec![t("abc")]), "ABC");
        is_text(ev("LOWER", vec![t("ABC")]), "abc");
        is_text(ev("LOWER", vec![t("\u{3A3}\u{391}\u{3A3} \u{3A3}")]), "\u{3C3}\u{3B1}\u{3C2} \u{3C2}");
        is_text(ev("UPPER", vec![t("Straße")]), "STRAßE");
        is_text(ev("LOWER", vec![t("İ")]), "i");
        is_text(ev("PROPER", vec![t("İSTANBUL")]), "Istanbul");
        is_text(ev("PROPER", vec![t("ß")]), "ß");
        is_text(ev("PROPER", vec![t("ÉCOLE")]), "École");
        let proper = ev("PROPER", vec![t("İSTANBUL Straße")]);
        is_text(proper.clone(), "Istanbul Straße");
        assert_eq!(
            match proper {
                Value::Text(s) => s.chars().count(),
                _ => 0,
            },
            "Istanbul Straße".chars().count()
        );
        is_text(ev("PROPER", vec![t("this is a TITLE")]), "This Is A Title");
        is_text(ev("PROPER", vec![t("2-way street's")]), "2-Way Street'S");
        is_text(ev("TRIM", vec![t("  a   b  c ")]), "a b c");
        is_text(ev("CLEAN", vec![t("a\u{7}b\nc")]), "abc");
    }

    #[test]
    fn substitute_replace_rept() {
        is_text(ev("SUBSTITUTE", vec![t("a-b-c"), t("-"), t("+")]), "a+b+c");
        is_text(ev("SUBSTITUTE", vec![t("a-b-c"), t("-"), t("+"), n(2.0)]), "a-b+c");
        is_text(ev("SUBSTITUTE", vec![t("a-b-c"), t("-"), t("+"), n(5.0)]), "a-b-c");
        is_err(ev("SUBSTITUTE", vec![t("a"), t("a"), t("b"), n(0.0)]), CellError::Value);
        is_text(ev("SUBSTITUTE", vec![t("abc"), t(""), t("x")]), "abc");
        is_text(ev("SUBSTITUTE", vec![t("aaaa"), t("aa"), t("b"), n(2.0)]), "aba");
        is_text(ev("SUBSTITUTE", vec![t("aaaa"), t("aa"), t("b"), n(3.0)]), "aab");
        is_text(ev("SUBSTITUTE", vec![t("aaaa"), t("aa"), t("b"), n(4.0)]), "aaaa");
        is_text(ev("SUBSTITUTE", vec![t("aaaa"), t("aa"), t("b")]), "bb");
        is_text(ev("REPLACE", vec![t("abcdef"), n(2.0), n(3.0), t("XY")]), "aXYef");
        is_text(ev("REPLACE", vec![t("abc"), n(10.0), n(1.0), t("Z")]), "abcZ");
        is_text(ev("REPT", vec![t("ab"), n(3.0)]), "ababab");
        is_text(ev("REPT", vec![t("ab"), n(0.0)]), "");
        is_err(ev("REPT", vec![t("ab"), n(-1.0)]), CellError::Value);
        is_err(ev("REPT", vec![t("ab"), n(20000.0)]), CellError::Value);
        is_err(ev("REPT", vec![t("ab"), n(1e300)]), CellError::Value);
    }

    #[test]
    fn find_search() {
        close(ev("FIND", vec![t("b"), t("abcb")]), 2.0);
        close(ev("FIND", vec![t("b"), t("abcb"), n(3.0)]), 4.0);
        is_err(ev("FIND", vec![t("B"), t("abc")]), CellError::Value);
        close(ev("FIND", vec![t(""), t("abc")]), 1.0);
        is_err(ev("FIND", vec![t("a"), t("abc"), n(0.0)]), CellError::Value);
        close(ev("SEARCH", vec![t("B"), t("abc")]), 2.0);
        close(ev("SEARCH", vec![t("c*"), t("abcd")]), 3.0);
        close(ev("SEARCH", vec![t("?d"), t("abcd")]), 3.0);
        close(ev("SEARCH", vec![t("~*"), t("a*b")]), 2.0);
        is_err(ev("SEARCH", vec![t("z"), t("abc")]), CellError::Value);
        is_err(ev("SEARCH", vec![t("a"), t("abc"), n(5.0)]), CellError::Value);
        close(ev("SEARCH", vec![t("b"), t("\u{130}b")]), 2.0);
        close(ev("SEARCH", vec![t("B"), t("\u{130}b")]), 2.0);
        close(ev("SEARCH", vec![t("b?"), t("a\u{130}bc")]), 3.0);
        // İ does not fold to i (measured).
        is_err(ev("SEARCH", vec![t("i"), t("a\u{130}bc")]), CellError::Value);
        is_err(ev("SEARCH", vec![t("b"), t("a\u{130}bc"), n(4.0)]), CellError::Value);
        for f in ["FIND", "SEARCH"] {
            close(ev(f, vec![t(""), t("abc"), n(3.0)]), 3.0);
        }
        assert_eq!(ev("EXACT", vec![t("a"), t("A")]), Value::Bool(false));
        assert_eq!(ev("EXACT", vec![t("a"), t("a")]), Value::Bool(true));
    }

    #[test]
    fn codes() {
        is_text(ev("CHAR", vec![n(65.0)]), "A");
        is_text(ev("CHAR", vec![n(128.0)]), "€");
        is_err(ev("CHAR", vec![n(0.0)]), CellError::Value);
        is_err(ev("CHAR", vec![n(256.0)]), CellError::Value);
        close(ev("CODE", vec![t("A")]), 65.0);
        close(ev("CODE", vec![t("€")]), 128.0);
        is_err(ev("CODE", vec![t("")]), CellError::Value);
        is_text(ev("UNICHAR", vec![n(9731.0)]), "☃");
        for cp in [0xFDD0, 0xFDEF, 0xFFFE, 0xFFFF, 0x1FFFE, 0x1FFFF, 0x10FFFE, 0x10FFFF] {
            is_err(ev("UNICHAR", vec![n(f64::from(cp))]), CellError::NA);
        }
        for (cp, expected) in [(0xFDCF, "\u{FDCF}"), (0xFDF0, "\u{FDF0}"), (0xFFFD, "\u{FFFD}"), (0x1FFFD, "\u{1FFFD}")] {
            is_text(ev("UNICHAR", vec![n(f64::from(cp))]), expected);
        }
        close(ev("UNICODE", vec![t("☃")]), 9731.0);
        is_err(ev("UNICHAR", vec![n(0.0)]), CellError::Value);
        is_err(ev("UNICHAR", vec![n(1_114_112.0)]), CellError::Value);
        is_err(ev("UNICHAR", vec![n(55296.0)]), CellError::NA);
    }

    /// VALUE cases observed in Excel (ValueFunctionOfBlank, FormulaEvalTestData); a blank cell
    /// still reads as 0.
    #[test]
    fn value_observed() {
        let cases: Vec<(crate::Arg, Result<f64, CellError>)> = vec![
            (t(""), Err(CellError::Value)),
            (t("ABC"), Err(CellError::Value)),
            (t("0.33"), Ok(0.33)),
            (t("$1,000"), Ok(1000.0)),
            (rf(Value::Empty), Ok(0.0)),
        ];
        for (arg, want) in cases {
            match want {
                Ok(x) => close(ev("VALUE", vec![arg]), x),
                Err(err) => is_err(ev("VALUE", vec![arg]), err),
            }
        }
    }

    #[test]
    fn numbers_from_text() {
        close(ev("VALUE", vec![t("1,234.5")]), 1234.5);
        close(ev("VALUE", vec![t("50%")]), 0.5);
        close(ev("VALUE", vec![t("$10")]), 10.0);
        close(ev("VALUE", vec![t("12:00")]), 0.5);
        close(ev("VALUE", vec![t("2020-01-01")]), 43831.0);
        is_err(ev("VALUE", vec![t("abc")]), CellError::Value);
        // Accounting negatives, as Excel 365 reads them.
        close(ev("VALUE", vec![t("$(5)")]), -5.0);
        close(ev("VALUE", vec![t("$ (1,000.50)")]), -1000.5);
        close(ev("VALUE", vec![t("(5)%")]), -0.05);
        for s in ["$(5)%", "$(5%)", "$5%", "(-5)", "((5))", "$(-5)", "(1/2)"] {
            is_err(ev("VALUE", vec![t(s)]), CellError::Value);
        }
        close(ev("NUMBERVALUE", vec![t("2.500,27"), t(","), t(".")]), 2500.27);
        close(ev("NUMBERVALUE", vec![t("3.5%")]), 0.035);
        close(ev("NUMBERVALUE", vec![t(" 1 000 ")]), 1000.0);
        close(ev("NUMBERVALUE", vec![t("")]), 0.0);
        is_err(ev("NUMBERVALUE", vec![t("1.2.3")]), CellError::Value);
        is_err(ev("NUMBERVALUE", vec![t("1.5"), t(","), t(" ")]), CellError::Value);
        is_err(ev("NUMBERVALUE", vec![t("1,5"), t("."), t(" ")]), CellError::Value);
        is_text(ev("FIXED", vec![n(1234.567), n(1.0)]), "1,234.6");
        is_text(ev("FIXED", vec![n(1234.567), n(-1.0)]), "1,230");
        is_text(ev("FIXED", vec![n(-1234.567), n(1.0), b(true)]), "-1234.6");
        is_text(ev("FIXED", vec![n(44.332)]), "44.33");
        is_text(ev("FIXED", vec![n(2.675), n(2.0)]), "2.68");
        is_text(ev("DOLLAR", vec![n(1234.567)]), "$1,234.57");
        is_text(ev("DOLLAR", vec![n(-1234.567), n(1.0)]), "($1,234.6)");
        is_text(ev("DOLLAR", vec![n(0.5), n(0.0)]), "$1");
        is_text(ev("USDOLLAR", vec![n(1.0)]), "$1.00");
        is_text(ev("USDOLLAR", vec![n(-1234.567), n(1.0)]), "($1,234.6)");
        let fixed_16 = format!("1.1{}", "0".repeat(15));
        let dollar_16 = format!("$1.1{}", "0".repeat(15));
        let fixed_20 = format!("1.005{}", "0".repeat(17));
        let dollar_20 = format!("$1.005{}", "0".repeat(17));
        let fixed_127 = format!("1.1{}", "0".repeat(126));
        let dollar_127 = format!("$1.1{}", "0".repeat(126));
        is_text(ev("FIXED", vec![n(1.1), n(16.0)]), &fixed_16);
        is_text(ev("DOLLAR", vec![n(1.1), n(16.0)]), &dollar_16);
        is_text(ev("FIXED", vec![n(1.005), n(20.0)]), &fixed_20);
        is_text(ev("DOLLAR", vec![n(1.005), n(20.0)]), &dollar_20);
        is_text(ev("FIXED", vec![n(1.1), n(127.0)]), &fixed_127);
        is_text(ev("DOLLAR", vec![n(1.1), n(127.0)]), &dollar_127);
        is_text(ev("T", vec![t("x")]), "x");
        is_text(ev("T", vec![n(1.0)]), "");
    }

    #[test]
    fn fixed_and_dollar_output_limits() {
        assert!(matches!(ev("FIXED", vec![n(1e191), n(0.0)]), Value::Text(ref s) if s.len() == 255));
        is_err(ev("FIXED", vec![n(1e192), n(0.0)]), CellError::Value);
        assert!(matches!(ev("FIXED", vec![n(-1e253), n(0.0), b(true)]), Value::Text(ref s) if s.starts_with('-')));
        is_err(ev("FIXED", vec![n(-1e191), n(0.0)]), CellError::Value);
        assert!(matches!(ev("FIXED", vec![n(1e189), n(1.0)]), Value::Text(ref s) if s.len() == 255));
        is_err(ev("FIXED", vec![n(1e190), n(1.0)]), CellError::Value);

        assert!(matches!(ev("DOLLAR", vec![n(1e189), n(0.0)]), Value::Text(ref s) if s.len() == 254));
        is_err(ev("DOLLAR", vec![n(1e190), n(0.0)]), CellError::Value);
        assert!(matches!(ev("DOLLAR", vec![n(-1e188), n(0.0)]), Value::Text(ref s) if s.len() == 254));
        is_err(ev("DOLLAR", vec![n(-1e189), n(0.0)]), CellError::Value);
        assert!(matches!(ev("DOLLAR", vec![n(1.23456789e187), n(2.0)]), Value::Text(ref s) if s.len() == 254));
        is_err(ev("DOLLAR", vec![n(1.23456789e188), n(2.0)]), CellError::Value);
        is_err(ev("DOLLAR", vec![n(-1.23456789e186), n(2.0)]), CellError::Value);
        assert!(matches!(ev("DOLLAR", vec![n(1e189), n(-1.0)]), Value::Text(ref s) if s.len() == 254));
        is_err(ev("DOLLAR", vec![n(1e190), n(-1.0)]), CellError::Value);
    }

    #[test]
    fn dollar_keeps_negative_sign_when_nonnegative_precision_rounds_to_zero() {
        is_text(ev("DOLLAR", vec![n(-0.0001), n(0.0)]), "($0)");
        is_text(ev("DOLLAR", vec![n(-0.0001), n(2.0)]), "($0.00)");
        is_text(ev("DOLLAR", vec![n(0.0), n(0.0)]), "$0");
        is_text(ev("DOLLAR", vec![n(-0.0), n(0.0)]), "$0");
        is_text(ev("DOLLAR", vec![n(0.0001), n(0.0)]), "$0");
        is_text(ev("DOLLAR", vec![n(-0.0001), n(-1.0)]), "$0");
        is_text(ev("DOLLAR", vec![n(-4.0), n(-1.0)]), "$0");
        is_text(ev("DOLLAR", vec![n(-5.0), n(-1.0)]), "($10)");
        is_text(ev("DOLLAR", vec![n(-0.4), n(0.0)]), "($0)");
        is_text(ev("DOLLAR", vec![n(-0.5), n(0.0)]), "($1)");
        is_text(ev("FIXED", vec![n(-0.0001), n(0.0)]), "0");
    }

    #[test]
    fn before_after() {
        is_text(ev("TEXTBEFORE", vec![t("Red riding hood"), t(" ")]), "Red");
        is_text(ev("TEXTBEFORE", vec![t("Red riding hood"), t(" "), n(2.0)]), "Red riding");
        is_text(ev("TEXTBEFORE", vec![t("Red riding hood"), t(" "), n(-1.0)]), "Red riding");
        is_text(ev("TEXTAFTER", vec![t("Red riding hood"), t(" ")]), "riding hood");
        is_text(ev("TEXTAFTER", vec![t("Red riding hood"), t(" "), n(-1.0)]), "hood");
        is_err(ev("TEXTAFTER", vec![t("abc"), t("x")]), CellError::NA);
        is_text(ev("TEXTAFTER", vec![t("abc"), t("x"), n(1.0), n(0.0), n(0.0), t("none")]), "none");
        is_text(ev("TEXTAFTER", vec![t("aXb"), t("x"), n(1.0), n(1.0)]), "b");
        is_err(ev("TEXTAFTER", vec![t("aXb"), t("x")]), CellError::NA);
        is_text(ev("TEXTBEFORE", vec![t("abc"), t("x"), n(1.0), n(0.0), n(1.0)]), "abc");
        is_text(ev("TEXTAFTER", vec![t("a-b+c"), av(row_t(&["+", "-"]))]), "b+c");
        is_err(ev("TEXTBEFORE", vec![t("abc"), t("b"), n(0.0)]), CellError::Value);
        is_text(ev("TEXTBEFORE", vec![t("abc"), t("")]), "");
        is_text(ev("TEXTAFTER", vec![t("abc"), t("")]), "abc");
        // Negative instances search from the end, so overlapping delimiters match differently.
        is_text(ev("TEXTBEFORE", vec![t("aaa"), t("aa"), n(-1.0)]), "a");
        is_text(ev("TEXTAFTER", vec![t("aaa"), t("aa"), n(-1.0)]), "");
        is_text(ev("TEXTBEFORE", vec![t("aaaa"), t("aa"), n(-2.0)]), "");
        is_text(ev("TEXTBEFORE", vec![t("AaA"), t("aa"), n(-1.0), n(1.0)]), "A");
        is_text(ev("TEXTAFTER", vec![t("aaa"), t("aa"), n(1.0)]), "a");
    }

    /// Thousands of copies of one delimiter are tried once; delimiters that can't start where the
    /// scan stands aren't compared; a search over a budget of comparisons is `#VALUE!`.
    #[test]
    fn delimiter_matching_stays_bounded() {
        let text = "ab,".repeat(10_000);
        let same: Vec<&str> = vec![","; 50_000];
        let v = ev("TEXTSPLIT", vec![t(&text), av(row_t(&same))]);
        assert_eq!(rows_of(&v).first().map(Vec::len), Some(10_001));
        // Distinct long delimiters that start and end like every position: refused, not run.
        let long: Vec<String> = (0..5_000).map(|i| format!("a{i}{}", "a".repeat(1_000))).collect();
        let long: Vec<&str> = long.iter().map(String::as_str).collect();
        is_err(ev("TEXTSPLIT", vec![t(&"a".repeat(30_000)), av(row_t(&long))]), CellError::Value);
        is_err(ev("TEXTBEFORE", vec![t(&"a".repeat(30_000)), av(row_t(&long)), n(-1.0)]), CellError::Value);
        // Longest match wins at a position, from either end.
        is_text(ev("TEXTBEFORE", vec![t("x--y-z"), av(row_t(&["-", "--"]))]), "x");
        is_text(ev("TEXTAFTER", vec![t("x--y-z"), av(row_t(&["-", "--"])), n(-1.0)]), "z");
    }

    #[test]
    fn split() {
        let v = ev("TEXTSPLIT", vec![t("a,b;c,d"), t(","), t(";")]);
        assert_eq!(rows_of(&v), vec![vec![tv("a"), tv("b")], vec![tv("c"), tv("d")]]);
        let v = ev("TEXTSPLIT", vec![t("a,b;c"), t(","), t(";")]);
        assert_eq!(rows_of(&v), vec![vec![tv("a"), tv("b")], vec![tv("c"), Value::Error(CellError::NA)]]);
        let v = ev("TEXTSPLIT", vec![t("a,,b"), t(","), empty(), b(true)]);
        assert_eq!(rows_of(&v), vec![vec![tv("a"), tv("b")]]);
        let v = ev("TEXTSPLIT", vec![t("a,,b"), t(",")]);
        assert_eq!(rows_of(&v), vec![vec![tv("a"), tv(""), tv("b")]]);
        let v = ev("TEXTSPLIT", vec![t("a b-c"), av(row_t(&[" ", "-"]))]);
        assert_eq!(rows_of(&v), vec![vec![tv("a"), tv("b"), tv("c")]]);
        let v = ev("TEXTSPLIT", vec![t("1;2"), empty(), t(";")]);
        assert_eq!(rows_of(&v), vec![vec![tv("1")], vec![tv("2")]]);
        let v = ev("TEXTSPLIT", vec![t("aXbxc"), t("x"), empty(), b(false), n(1.0)]);
        assert_eq!(rows_of(&v), vec![vec![tv("a"), tv("b"), tv("c")]]);
        let v = ev("TEXTSPLIT", vec![t("a,b;c"), t(","), t(";"), b(false), n(0.0), t("-")]);
        assert_eq!(rows_of(&v)[1], vec![tv("c"), tv("-")]);
    }

    #[test]
    fn split_rejects_oversized_padded_grid() {
        // One row of 8000 columns followed by 8000 one-cell rows: the text is under the cell-text limit, the padded grid is not.
        let text = format!("{}{}", "a,".repeat(8000), "b;".repeat(8000));
        is_err(ev("TEXTSPLIT", vec![t(&text), t(","), t(";")]), CellError::Num);
    }

    #[test]
    fn to_text() {
        is_text(ev("VALUETOTEXT", vec![t("a\"b")]), "a\"b");
        is_text(ev("VALUETOTEXT", vec![t("ab"), n(1.0)]), "\"ab\"");
        is_text(ev("VALUETOTEXT", vec![n(1.5), n(1.0)]), "1.5");
        is_text(ev("VALUETOTEXT", vec![e(CellError::Div0)]), "#DIV/0!");
        is_err(ev("VALUETOTEXT", vec![n(1.0), n(2.0)]), CellError::Value);
        let a = av(arr(vec![vec![nv(1.0), tv("a")], vec![Value::Bool(true), Value::Error(CellError::NA)]]));
        is_text(ev("ARRAYTOTEXT", vec![a.clone()]), "1, a, TRUE, #N/A");
        is_text(ev("ARRAYTOTEXT", vec![a, n(1.0)]), "{1,\"a\";TRUE,#N/A}");
    }

    #[test]
    fn regex() {
        assert_eq!(ev("REGEXTEST", vec![t("abc123"), t("[0-9]+")]), Value::Bool(true));
        assert_eq!(ev("REGEXTEST", vec![t("ABC"), t("abc")]), Value::Bool(false));
        assert_eq!(ev("REGEXTEST", vec![t("ABC"), t("abc"), n(1.0)]), Value::Bool(true));
        is_err(ev("REGEXTEST", vec![t("a"), t("(")]), CellError::Value);
        is_text(ev("REGEXEXTRACT", vec![t("tel 555-1234 or 555-9876"), t("[0-9]{3}-[0-9]{4}")]), "555-1234");
        let v = ev("REGEXEXTRACT", vec![t("tel 555-1234 or 555-9876"), t("[0-9]{3}-[0-9]{4}"), n(1.0)]);
        assert_eq!(rows_of(&v), vec![vec![tv("555-1234"), tv("555-9876")]]);
        let v = ev("REGEXEXTRACT", vec![t("John Smith"), t("(\\w+) (\\w+)"), n(2.0)]);
        assert_eq!(rows_of(&v), vec![vec![tv("John"), tv("Smith")]]);
        is_err(ev("REGEXEXTRACT", vec![t("abc"), t("z")]), CellError::NA);
        is_text(ev("REGEXREPLACE", vec![t("a1b22c"), t("[0-9]+"), t("#")]), "a#b#c");
        is_text(ev("REGEXREPLACE", vec![t("a1b22c"), t("[0-9]+"), t("#"), n(2.0)]), "a1b#c");
        is_text(ev("REGEXREPLACE", vec![t("a1b22c"), t("[0-9]+"), t("#"), n(-2.0)]), "a#b22c");
        is_text(ev("REGEXREPLACE", vec![t("John Smith"), t("(\\w+) (\\w+)"), t("$2, $1")]), "Smith, John");
        is_text(ev("REGEXREPLACE", vec![t("ab"), t("(a)"), t("$1x")]), "axb");
    }
}
