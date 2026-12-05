//! The short format codes the CELL worksheet function reports for a number format
//! (`CELL("format")`, `CELL("color")`), worked out from the parsed sections.

use crate::NumberFormat;
use crate::parse::{DatePart, SecKind, Section, Tok};

impl NumberFormat {
    /// The code `CELL("format", ref)` returns for this format: `G` General (and every shape with
    /// no code of its own: fractions, text, elapsed time, year-first dates, the system long date
    /// and time tags `[$-F800]`/`[$-F400]`), `Fn` fixed, `,n` with a thousands separator, `Cn`
    /// currency (only a quoted `"$"`: a bare `$` or `€` reads as a literal like an escaped `\$`),
    /// `Pn` percent, `Sn` scientific (n = decimals shown, at most 15, for scientific those of the
    /// mantissa), `D1`-`D9` dates and times, and `H` when every section is empty (`;;;`). A
    /// trailing `-` marks a colour on negative numbers, then `()` a `(` in the first section.
    pub fn cell_format_code(&self) -> String {
        if self.is_general() {
            return "G".into();
        }
        let secs = &self.inner.sections;
        if !secs.is_empty() && secs.iter().all(|s| s.toks.is_empty()) {
            return "H".into();
        }
        let base = match self.num_sections().first() {
            Some(s) => section_code(s),
            None => "G".into(),
        };
        let color = if self.negative_color() { "-" } else { "" };
        let parens = if self.parentheses() { "()" } else { "" };
        format!("{base}{color}{parens}")
    }

    /// What `CELL("color", ref)` reports as 1: a format with at least two number sections whose
    /// first or second section carries a `[Color]` tag. A colour on a single-section format such
    /// as `[Red]0.00` applies to every number, so it does not count.
    pub fn negative_color(&self) -> bool {
        let secs = self.num_sections();
        !self.is_general() && secs.len() >= 2 && secs.iter().take(2).any(|s| s.color.is_some())
    }

    /// What `CELL("parentheses", ref)` reports as 1 (and what adds `()` to `CELL("format")`): the
    /// first section is a number, General or date section (not text) and holds a `(`, bare or
    /// escaped. A quoted `"("`, the `_(` padding and the `*(` fill do not count, nor a `(` in a
    /// later section.
    pub fn parentheses(&self) -> bool {
        if self.is_general() || self.inner.sections.first().is_none_or(|s| s.kind == SecKind::Text) {
            return false;
        }
        first_section_has_paren(&self.inner.code)
    }
}

/// Scans the raw text of the first section of `code` for a `(` or `\(`, skipping quoted text, `[...]`
/// tags and the character after `_` or `*`.
fn first_section_has_paren(code: &str) -> bool {
    let mut chars = code.chars();
    while let Some(ch) = chars.next() {
        match ch {
            ';' => return false,
            '(' => return true,
            '\\' => {
                if chars.next() == Some('(') {
                    return true;
                }
            }
            '_' | '*' => {
                chars.next();
            }
            '"' => {
                for q in chars.by_ref() {
                    if q == '"' {
                        break;
                    }
                }
            }
            '[' => {
                for q in chars.by_ref() {
                    if q == ']' {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    false
}

fn section_code(s: &Section) -> String {
    match s.kind {
        SecKind::General | SecKind::Text => "G".into(),
        _ if s.system_lcid => "G".into(),
        SecKind::Date => date_code(s).into(),
        SecKind::Number => {
            if s.fraction || !s.has_digits {
                return "G".into();
            }
            let decimals = s
                .toks
                .iter()
                .skip_while(|t| !matches!(t, Tok::Point))
                .skip(1)
                .take_while(|t| !matches!(t, Tok::Exp { .. }))
                .filter(|t| matches!(t, Tok::Digit(_)))
                .count()
                .min(15);
            let letter = if s.exp {
                "S"
            } else if s.percent > 0 {
                "P"
            } else if s.quoted_dollar {
                "C"
            } else if s.thousands {
                ","
            } else {
                "F"
            };
            format!("{letter}{decimals}")
        }
    }
}

/// The date code from which parts a date or time section shows and in what order. The calendar
/// part decides when there is one (a trailing time is ignored): day before month with a year is
/// D1, a numeric month before the day D4, a month name before the day (with or without a year) and a
/// day with a month but no year D2, month and year D3. Times of day: D6 h:mm:ss and D7 h:mm with
/// AM/PM, D8 h:mm:ss and D9 h:mm on the 24-hour clock. Anything else, including year-first dates,
/// elapsed times and minutes without hours, has no code of its own and reads G.
fn date_code(s: &Section) -> &'static str {
    let parts: Vec<DatePart> = s.toks.iter().filter_map(|t| if let Tok::Date(d) = t { Some(*d) } else { None }).collect();
    if parts.iter().any(|d| d.is_elapsed()) {
        return "G";
    }
    let pos = |f: fn(&DatePart) -> bool| parts.iter().position(f);
    let year = pos(|d| matches!(d, DatePart::Year(_) | DatePart::BuddhistYear(_)));
    let month = pos(|d| matches!(d, DatePart::Month(_)));
    let day = pos(|d| matches!(d, DatePart::Day(_)));
    let month_name = parts.iter().any(|d| matches!(d, DatePart::Month(n) if *n >= 3));
    let first_calendar = parts.iter().find(|d| d.is_calendar());
    if first_calendar.is_some() {
        if matches!(first_calendar, Some(DatePart::Year(_) | DatePart::BuddhistYear(_))) {
            return "G";
        }
        return match (day, month, year) {
            (Some(d), Some(m), Some(_)) if d < m => "D1",
            (Some(_), Some(_), Some(_)) if !month_name => "D4",
            (Some(_), Some(_), _) => "D2",
            (None, Some(_), Some(_)) => "D3",
            _ => "G",
        };
    }
    let hour = parts.iter().any(|d| matches!(d, DatePart::Hour(_)));
    let minute = parts.iter().any(|d| matches!(d, DatePart::Minute(_)));
    let second = parts.iter().any(|d| matches!(d, DatePart::Second(_)));
    if !(hour && minute) {
        return "G";
    }
    match (s.ampm, second) {
        (true, true) => "D6",
        (true, false) => "D7",
        (false, true) => "D8",
        (false, false) => "D9",
    }
}
