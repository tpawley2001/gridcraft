//! SYLK (`.slk`) import. `craft_csv::sylk` reads the file (values, formulas rewritten from R1C1 to
//! A1, number formats, column widths); this module makes it a one-sheet workbook: formulas parsed
//! (a formula GridCraft can't parse is skipped and counted), error values recognised, formats
//! interned as styles and widths converted from characters.
//!
//! Before the reader sees the file, two things it skips are handled here: the options record
//! (`O;…;V4`) that marks a workbook using the 1904 date system, and the `ESC N` sequences (ISO/IEC
//! 6937 code extension) Excel writes for letters outside ASCII, which become Unicode text.

use std::collections::HashMap;
use std::sync::Arc;

use craft_csv::sylk;
use gridcraft_core::{CellError, CellRef, DateSystem, Value};
use gridcraft_model::{Cell, Formula, NumFmt, Sheet, Style, Workbook};

use crate::{EngineError, Result};

/// Reads a SYLK file into a one-sheet workbook. Returns the workbook and its warnings.
pub fn read(name: &str, bytes: &[u8]) -> Result<(Workbook, Vec<String>)> {
    let decoded = (bytes.len() <= sylk::MAX_BYTES).then(|| decode_text(bytes));
    let date_system = decoded.as_deref().map_or(DateSystem::D1900, date_system);
    let rewritten = decoded.as_deref().and_then(decode_escape_n).filter(|t| t.len() <= sylk::MAX_BYTES);
    let file = sylk::read(rewritten.as_deref().map_or(bytes, str::as_bytes)).map_err(|e| match e {
        sylk::Error::TooLarge => EngineError::Other(format!("We can't open '{name}': the SYLK file is larger than {} MB.", sylk::MAX_BYTES >> 20)),
        _ => EngineError::Other(format!("We can't open '{name}': it isn't a SYLK file (it doesn't start with an ID record).")),
    })?;
    let mut wb = Workbook::new();
    wb.date_system = date_system;
    let mut sheet = Sheet::new("Sheet1");
    let mut skipped = file.skipped;
    let mut styles = HashMap::new();
    for (&(row, col), c) in &file.cells {
        let value = match &c.value {
            sylk::Value::Number(n) => Value::Number(*n),
            sylk::Value::Text(s) => Value::Text(Arc::from(s.as_str())),
            sylk::Value::Bool(b) => Value::Bool(*b),
            sylk::Value::Error(s) => CellError::parse(s).map_or_else(|| Value::Text(Arc::from(s.as_str())), Value::Error),
            _ => Value::Empty,
        };
        let mut cell = Cell::value(value);
        if let Some(a1) = &c.formula {
            let f = Formula::new(a1);
            if f.expr.is_some() {
                cell.formula = Some(Arc::new(f));
            } else {
                skipped += 1;
            }
        }
        if let Some(code) = &c.format {
            cell.style = *styles
                .entry(code.as_str())
                .or_insert_with(|| wb.styles.intern(Style { num_fmt: NumFmt(Arc::from(code.as_str())), ..Style::default() }));
        }
        sheet.set_cell(CellRef::new(row, col), cell);
    }
    for w in &file.column_widths {
        let size = crate::cmd::format::chars_to_points(w.width, gridcraft_model::DEFAULT_DIGIT_WIDTH) as f32;
        for c in w.first..=w.last {
            sheet.cols.entry(c).or_default().size = Some(size);
        }
    }
    if let Some(first) = wb.sheet_mut(0) {
        sheet.name = std::mem::take(&mut first.name);
        *first = sheet;
    }
    let mut warnings = Vec::new();
    if skipped > 0 {
        warnings.push(format!("{name}: {skipped} SYLK records GridCraft couldn't read were skipped"));
    }
    Ok((wb, warnings))
}

/// The file as text, read the way the SYLK reader reads it: UTF-8, or else one Latin-1 character
/// per byte (older exports use a single-byte code page).
fn decode_text(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => bytes.iter().map(|&b| char::from(b)).collect(),
    }
}

/// The date system named by the file's first options record (`O`): bit 2 of its `V` field marks
/// the 1904 system (`V4`); anything else, or no record, is the 1900 system.
fn date_system(text: &str) -> DateSystem {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for line in text.lines() {
        let mut fields = line.trim_end_matches('\r').split(';');
        match fields.next() {
            Some("O") => {
                let v = fields.find_map(|f| f.strip_prefix('V')).and_then(|v| v.trim().parse::<u32>().ok());
                return if v.is_some_and(|v| v & 4 != 0) { DateSystem::D1904 } else { DateSystem::D1900 };
            }
            Some("E") => break,
            _ => {}
        }
    }
    DateSystem::D1900
}

/// ESC, the first byte of a code extension.
const ESC: char = '\u{1b}';

/// The text with its `ESC N` sequences decoded, or `None` when it has none.
///
/// `ESC N` is followed either by a non-spacing accent (the 7-bit form of ISO/IEC 6937's
/// 0xC1..0xCF) and the letter it goes on, or by one character standing for a whole symbol or
/// letter (0xA1..0xBF, 0xD0..0xFF). A sequence that names nothing is kept as written.
fn decode_escape_n(text: &str) -> Option<String> {
    if !text.contains("\u{1b}N") {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    for (i, line) in text.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        if line.contains("\u{1b}N") {
            decode_line(line, &mut out);
        } else {
            out.push_str(line);
        }
    }
    Some(out)
}

/// Decodes one record. A single `;` ends a field (`;;` is a literal semicolon), so a sequence never
/// runs into the next field.
fn decode_line(line: &str, out: &mut String) {
    let chars: Vec<char> = line.chars().collect();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        if chars.get(i) == Some(&';') {
            if chars.get(i + 1) == Some(&';') {
                i += 2;
                continue;
            }
            decode_field(chars.get(start..i).unwrap_or_default(), out);
            out.push(';');
            start = i + 1;
        }
        i += 1;
    }
    decode_field(chars.get(start..).unwrap_or_default(), out);
}

/// Decodes one field's sequences.
fn decode_field(chars: &[char], out: &mut String) {
    // Whether a quoted literal is open, counting only the quotes that are not a sequence's payload.
    let mut open = false;
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        if c == ESC && chars.get(i + 1) == Some(&'N') {
            let code = chars.get(i + 2).copied();
            let next = chars.get(i + 3).copied();
            let decoded = match code {
                // A quote is the cent sign only when that leaves the field's quotes balanced;
                // otherwise it closes a literal and the sequence has no payload.
                Some('"') => {
                    let later = chars.get(i + 3..).unwrap_or_default().iter().filter(|&&q| q == '"').count();
                    (open == (later % 2 == 1)).then(|| standalone('"')).flatten().map(|s| (Some(s), 3))
                }
                // A lone `;` ends the field; `;;` is the semicolon that stands for `»`.
                Some(';') => (next == Some(';')).then(|| standalone(';')).flatten().map(|s| (Some(s), 4)),
                Some(code @ 'A'..='O') => next.filter(char::is_ascii_alphabetic).and_then(|letter| accented(code, letter, out)).map(|()| (None, 4)),
                Some(code) => standalone(code).map(|s| (Some(s), 3)),
                None => None,
            };
            if let Some((letter, len)) = decoded {
                if let Some(letter) = letter {
                    out.push(letter);
                }
                i += len;
                continue;
            }
            out.push(ESC);
            out.push('N');
            i += 2;
            continue;
        }
        if c == '"' {
            open = !open;
        }
        out.push(c);
        i += 1;
    }
}

/// Writes `letter` with the accent `code` names (`A` grave … `O` caron): the precomposed letter
/// when Unicode has one, else the letter and the combining mark. `None` when `code` is no accent.
fn accented(code: char, letter: char, out: &mut String) -> Option<()> {
    // (accent code, combining mark, base letters, the same letters precomposed).
    const ACCENTS: [(char, char, &str, &str); 13] = [
        ('A', '\u{300}', "AEIOUaeiou", "ÀÈÌÒÙàèìòù"),
        ('B', '\u{301}', "AEIOUYaeiouyCcLlNnRrSsZzGg", "ÁÉÍÓÚÝáéíóúýĆćĹĺŃńŔŕŚśŹźǴǵ"),
        ('C', '\u{302}', "AEIOUaeiouCcGgHhJjSsWwYy", "ÂÊÎÔÛâêîôûĈĉĜĝĤĥĴĵŜŝŴŵŶŷ"),
        ('D', '\u{303}', "ANOanoIiUu", "ÃÑÕãñõĨĩŨũ"),
        ('E', '\u{304}', "AEIOUaeiou", "ĀĒĪŌŪāēīōū"),
        ('F', '\u{306}', "AaGgUuEeIiOo", "ĂăĞğŬŭĔĕĬĭŎŏ"),
        ('G', '\u{307}', "CcEeGgIZz", "ĊċĖėĠġİŻż"),
        ('H', '\u{308}', "AEIOUaeiouyY", "ÄËÏÖÜäëïöüÿŸ"),
        ('J', '\u{30a}', "AaUu", "ÅåŮů"),
        ('K', '\u{327}', "CcGgKkLlNnRrSsTt", "ÇçĢģĶķĻļŅņŖŗŞşŢţ"),
        ('M', '\u{30b}', "OoUu", "ŐőŰű"),
        ('N', '\u{328}', "AaEeIiUu", "ĄąĘęĮįŲų"),
        ('O', '\u{30c}', "CcDdEeLlNnRrSsTtZz", "ČčĎďĚěĽľŇňŘřŠšŤťŽž"),
    ];
    let &(_, mark, bases, composed) = ACCENTS.iter().find(|a| a.0 == code)?;
    match bases.chars().position(|b| b == letter).and_then(|n| composed.chars().nth(n)) {
        Some(c) => out.push(c),
        None => {
            out.push(letter);
            out.push(mark);
        }
    }
    Some(())
}

/// The character a one-character `ESC N` sequence stands for: ISO/IEC 6937's 0xA1..0xBF and
/// 0xD0..0xFF with the top bit cleared, or `None` for a code that names nothing.
fn standalone(code: char) -> Option<char> {
    const TABLE: &str = concat!(
        // 0x21..0x3F (0xA1..0xBF); `?` marks codes the standard leaves unassigned.
        "¡¢£?¥?§¤‘“«←↑→↓°±²³×µ¶·÷’”»¼½¾¿",
        // 0x50..0x5F (0xD0..0xDF).
        "―¹®©™♪¬¦????⅛⅜⅝⅞",
        // 0x60..0x7E (0xE0..0xFE).
        "ΩÆĐªĦ?ĲĿŁØŒºÞŦŊŉĸæđðħıĳŀłøœßþŧŋ",
    );
    let index = match code {
        '!'..='?' => code as usize - '!' as usize,
        'P'..='_' => 31 + code as usize - 'P' as usize,
        '`'..='~' => 47 + code as usize - '`' as usize,
        '\u{7f}' => return Some('\u{ad}'),
        _ => return None,
    };
    TABLE.chars().nth(index).filter(|&c| c != '?')
}
