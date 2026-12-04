//! Fixed lookup tables: built-in number formats, the legacy indexed colour palette, paper sizes,
//! functions that need the `_xlfn.` prefix in files, and unit conversions.

/// Built-in number format codes (en-US) by id. The locale-specific ids 27–36 and 50–81
/// (ECMA-376 Part 1 §18.8.30) read as the en-US built-in Excel shows them as (`locale_builtin`);
/// other ids not listed read as General.
const BUILTIN_FORMATS: [(u32, &str); 36] = [
    (0, "General"),
    (1, "0"),
    (2, "0.00"),
    (3, "#,##0"),
    (4, "#,##0.00"),
    (5, "\"$\"#,##0_);\\(\"$\"#,##0\\)"),
    (6, "\"$\"#,##0_);[Red]\\(\"$\"#,##0\\)"),
    (7, "\"$\"#,##0.00_);\\(\"$\"#,##0.00\\)"),
    (8, "\"$\"#,##0.00_);[Red]\\(\"$\"#,##0.00\\)"),
    (9, "0%"),
    (10, "0.00%"),
    (11, "0.00E+00"),
    (12, "# ?/?"),
    (13, "# ??/??"),
    (14, "m/d/yyyy"),
    (15, "d-mmm-yy"),
    (16, "d-mmm"),
    (17, "mmm-yy"),
    (18, "h:mm AM/PM"),
    (19, "h:mm:ss AM/PM"),
    (20, "h:mm"),
    (21, "h:mm:ss"),
    (22, "m/d/yyyy h:mm"),
    (37, "#,##0 ;(#,##0)"),
    (38, "#,##0 ;[Red](#,##0)"),
    (39, "#,##0.00;(#,##0.00)"),
    (40, "#,##0.00;[Red](#,##0.00)"),
    (41, "_(* #,##0_);_(* \\(#,##0\\);_(* \"-\"_);_(@_)"),
    (42, "_(\"$\"* #,##0_);_(\"$\"* \\(#,##0\\);_(\"$\"* \"-\"_);_(@_)"),
    (43, "_(* #,##0.00_);_(* \\(#,##0.00\\);_(* \"-\"??_);_(@_)"),
    (44, "_(\"$\"* #,##0.00_);_(\"$\"* \\(#,##0.00\\);_(\"$\"* \"-\"??_);_(@_)"),
    (45, "mm:ss"),
    (46, "[h]:mm:ss"),
    (47, "mmss.0"),
    (48, "##0.0E+0"),
    (49, "@"),
];

pub fn builtin_format(id: u32) -> Option<&'static str> {
    BUILTIN_FORMATS.iter().find(|(i, _)| *i == id).map(|(_, c)| *c)
}

/// The en-US built-in id Excel shows a locale-specific built-in id (27–36, 50–81) as when the file
/// has no `<numFmt>` for it: their dates show as the short date (14), their times as `h:mm:ss` (21).
/// Never used for writing, so a format read through one of these ids is saved as the id it shows as.
pub fn locale_builtin(id: u32) -> Option<u32> {
    Some(match id {
        27..=31 | 36 | 50..=58 | 71 | 72 => 14,
        32..=35 | 77 => 21,
        59..=68 => id - 58,
        69 => 12,
        70 => 13,
        73..=75 => id - 58,
        76 => 20,
        78 => 22,
        79..=81 => id - 34,
        _ => return None,
    })
}

/// Id to write for a format code when it is a locale-independent built-in. The currency formats
/// 5–8 and the accounting formats with a currency, 42 and 44, are written as custom formats because
/// their meaning depends on the reader's locale.
pub fn builtin_id(code: &str) -> Option<u32> {
    BUILTIN_FORMATS.iter().find(|(i, c)| *c == code && !matches!(i, 5..=8 | 42 | 44)).map(|(i, _)| *i)
}

pub use gridcraft_core::color::INDEXED;

/// The legacy colour index of the system background (ECMA-376 Part 1 §18.8.27; [MS-XLS] icv
/// 0x41), which Excel draws with the default window background, white.
pub const SYSTEM_BACKGROUND: usize = 65;

/// A legacy colour index as a colour: 0-63 from `palette`, the system background as white, and
/// the system foreground (64) and anything else as automatic.
pub fn indexed_color(palette: &[u32], index: usize) -> gridcraft_model::Color {
    use gridcraft_model::Color;
    match palette.get(index) {
        Some(&rgb) => Color::Rgb(rgb),
        None if index == SYSTEM_BACKGROUND => Color::Rgb(0xFF_FFFF),
        None => Color::Auto,
    }
}

/// Paper sizes (`pageSetup paperSize`, ECMA-376 Part 1 §18.3.1.63) we name. ID 12/13 are the JIS
/// B4/B5 that `pageLayout.pageSetup` calls `B4`/`B5`; 42 is ISO B4, and 43–88 are the Japanese
/// postcards, envelopes and B6. Same-sized papers (10 and 9, 17 and 3) keep distinct names so
/// their ids survive a save. The sizes of the shared ones are in `gridcraft_model::paper`, under
/// the same names; the engine's `known_paper` sizes the rest. 34 is ECMA-376's "B5 envelope
/// (176 mm by 250 mm)": the ISO B5 size, so it reads as `B5 (ISO)`.
const PAPERS: [(u32, &str); 37] = [
    (1, "Letter"),
    (2, "Letter Small"),
    (3, "Tabloid"),
    (4, "Ledger"),
    (5, "Legal"),
    (6, "Statement"),
    (7, "Executive"),
    (8, "A3"),
    (9, "A4"),
    (10, "A4 Small"),
    (11, "A5"),
    (12, "B4"),
    (13, "B5"),
    (14, "Folio"),
    (15, "Quarto"),
    (16, "10x14"),
    (17, "11x17"),
    (18, "Note"),
    (20, "Envelope #10"),
    (24, "C Sheet"),
    (25, "D Sheet"),
    (26, "E Sheet"),
    (27, "Envelope DL"),
    (28, "Envelope C5"),
    (30, "Envelope C4"),
    (31, "Envelope C6"),
    (34, "B5 (ISO)"),
    (42, "B4 (ISO)"),
    (43, "Japanese Postcard"),
    (66, "A2"),
    (69, "Japanese Double Postcard"),
    (70, "A6"),
    (71, "Japanese Envelope Kaku #2"),
    (72, "Japanese Envelope Kaku #3"),
    (73, "Japanese Envelope #3"),
    (74, "Japanese Envelope #4"),
    (88, "B6"),
];

/// The prefix of the name kept for a paper id we have no name for, e.g. `Paper 256` for a
/// printer-specific size: it prints on Letter but is written back with its own id.
const UNNAMED_PAPER: &str = "Paper ";

/// The paper name for a file id. Id 0 is "not stated" (`None`); an id without a name in
/// [`PAPERS`] is kept as `Paper N` so [`paper_id`] gives it back on save.
pub fn paper_name(id: u32) -> Option<String> {
    if id == 0 {
        return None;
    }
    Some(PAPERS.iter().find(|(i, _)| *i == id).map_or_else(|| format!("{UNNAMED_PAPER}{id}"), |(_, n)| (*n).to_string()))
}

/// The file ID for a paper name, spelled any way [`gridcraft_model::paper::canonical`] takes.
pub fn paper_id(name: &str) -> Option<u32> {
    let norm = |s: &str| s.trim().to_ascii_lowercase().replace([' ', '-', '_', '(', ')'], "");
    let key = norm(name);
    // This table's own names first (same-sized papers such as `11x17` keep their own id), then
    // the shared table's spellings and aliases.
    PAPERS
        .iter()
        .find(|(_, n)| norm(n) == key)
        .or_else(|| gridcraft_model::paper::canonical(name).and_then(|c| PAPERS.iter().find(|(_, n)| *n == c)))
        .map(|(i, _)| *i)
        .or_else(|| {
            // `Paper N`, the name [`paper_name`] keeps for an id without a name.
            name.trim().strip_prefix(UNNAMED_PAPER).and_then(|n| n.parse::<u32>().ok()).filter(|&id| id != 0)
        })
}

/// SpreadsheetML paper dimensions carry an explicit unit. Return points for known units.
pub fn paper_dimension_pt(value: &str) -> Option<f32> {
    let value = value.trim();
    let split = value.find(|c: char| c.is_ascii_alphabetic())?;
    let n: f32 = value.get(..split)?.trim().parse().ok()?;
    let factor = match value.get(split..)?.trim() {
        "mm" => 72.0 / 25.4,
        "cm" => 72.0 / 2.54,
        "in" => 72.0,
        "pt" => 1.0,
        "pc" | "pi" => 12.0,
        _ => return None,
    };
    (n.is_finite() && n > 0.0).then_some(n * factor)
}

/// Functions introduced after Excel 2007 that files store with the `_xlfn.` prefix. Entries with
/// `_xlws.` get `_xlfn._xlws.`.
/// NETWORKDAYS.INTL and WORKDAY.INTL are in the file format's own function list, so they're saved without `_xlfn.` (#3517).
const FUTURE_FUNCTIONS: &[&str] = &[
    "ACOT",
    "ACOTH",
    "AGGREGATE",
    "ANCHORARRAY",
    "ARABIC",
    "ARRAYTOTEXT",
    "BASE",
    "BETA.DIST",
    "BETA.INV",
    "BINOM.DIST",
    "BINOM.DIST.RANGE",
    "BINOM.INV",
    "BITAND",
    "BITLSHIFT",
    "BITOR",
    "BITRSHIFT",
    "BITXOR",
    "BYCOL",
    "BYROW",
    "CEILING.MATH",
    "CEILING.PRECISE",
    "CHISQ.DIST",
    "CHISQ.DIST.RT",
    "CHISQ.INV",
    "CHISQ.INV.RT",
    "CHISQ.TEST",
    "CHOOSECOLS",
    "CHOOSEROWS",
    "COMBINA",
    "CONCAT",
    "CONFIDENCE.NORM",
    "CONFIDENCE.T",
    "COT",
    "COTH",
    "COVARIANCE.P",
    "COVARIANCE.S",
    "CSC",
    "CSCH",
    "DAYS",
    "DECIMAL",
    "DETECTLANGUAGE",
    "DROP",
    "ENCODEURL",
    "ERF.PRECISE",
    "ERFC.PRECISE",
    "EXPAND",
    "EXPON.DIST",
    "F.DIST",
    "F.DIST.RT",
    "F.INV",
    "F.INV.RT",
    "F.TEST",
    "FIELDVALUE",
    "FILTERXML",
    "FLOOR.MATH",
    "FLOOR.PRECISE",
    "FORECAST.ETS",
    "FORECAST.ETS.CONFINT",
    "FORECAST.ETS.SEASONALITY",
    "FORECAST.ETS.STAT",
    "FORECAST.LINEAR",
    "FORMULATEXT",
    "GAMMA",
    "GAMMA.DIST",
    "GAMMA.INV",
    "GAMMALN.PRECISE",
    "GAUSS",
    "GROUPBY",
    "HSTACK",
    "HYPGEOM.DIST",
    "IFNA",
    "IFS",
    "IMAGE",
    "IMCOSH",
    "IMCOT",
    "IMCSC",
    "IMCSCH",
    "IMSEC",
    "IMSECH",
    "IMSINH",
    "IMTAN",
    "ISFORMULA",
    "ISOMITTED",
    "ISOWEEKNUM",
    "LAMBDA",
    "LET",
    "LOGNORM.DIST",
    "LOGNORM.INV",
    "MAKEARRAY",
    "MAP",
    "MAXIFS",
    "MINIFS",
    "MODE.MULT",
    "MODE.SNGL",
    "MUNIT",
    "NEGBINOM.DIST",
    "NORM.DIST",
    "NORM.INV",
    "NORM.S.DIST",
    "NORM.S.INV",
    "NUMBERVALUE",
    "PDURATION",
    "PERCENTILE.EXC",
    "PERCENTILE.INC",
    "PERCENTOF",
    "PERCENTRANK.EXC",
    "PERCENTRANK.INC",
    "PERMUTATIONA",
    "PHI",
    "PIVOTBY",
    "POISSON.DIST",
    "QUARTILE.EXC",
    "QUARTILE.INC",
    "RANDARRAY",
    "RANK.AVG",
    "RANK.EQ",
    "REDUCE",
    "REGEXEXTRACT",
    "REGEXREPLACE",
    "REGEXTEST",
    "RRI",
    "SCAN",
    "SEC",
    "SECH",
    "SEQUENCE",
    "SHEET",
    "SHEETS",
    "SINGLE",
    "SKEW.P",
    "SORTBY",
    "STDEV.P",
    "STDEV.S",
    "STOCKHISTORY",
    "SWITCH",
    "T.DIST",
    "T.DIST.2T",
    "T.DIST.RT",
    "T.INV",
    "T.INV.2T",
    "T.TEST",
    "TAKE",
    "TEXTAFTER",
    "TEXTBEFORE",
    "TEXTJOIN",
    "TEXTSPLIT",
    "TOCOL",
    "TOROW",
    "TRANSLATE",
    "TRIMRANGE",
    "UNICHAR",
    "UNICODE",
    "UNIQUE",
    "VALUETOTEXT",
    "VAR.P",
    "VAR.S",
    "VSTACK",
    "WEBSERVICE",
    "WEIBULL.DIST",
    "WRAPCOLS",
    "WRAPROWS",
    "XLOOKUP",
    "XMATCH",
    "XOR",
    "Z.TEST",
    "_xlws.FILTER",
    "_xlws.SORT",
];

/// The name to write for a function (`XLOOKUP` → `_xlfn.XLOOKUP`, `FILTER` → `_xlfn._xlws.FILTER`).
pub fn file_function_name(name: &str) -> Option<String> {
    let u = name.to_ascii_uppercase();
    for f in FUTURE_FUNCTIONS {
        if let Some(ws) = f.strip_prefix("_xlws.") {
            if ws == u {
                return Some(format!("_xlfn._xlws.{u}"));
            }
        } else if *f == u {
            return Some(format!("_xlfn.{u}"));
        }
    }
    None
}

// ---------------------------------------------------------------- units

/// Column width as stored in a file (characters of the digit width `dw`, including padding) →
/// model width (px). `dw` is the workbook's [`gridcraft_model::Workbook::digit_width`].
pub fn col_width_to_px(w: f64, dw: f64) -> f32 {
    if !w.is_finite() || w <= 0.0 {
        return 0.0;
    }
    let dw = if dw.is_finite() && dw >= 1.0 { dw } else { gridcraft_model::DEFAULT_DIGIT_WIDTH };
    let w = w.min(255.0);
    (((256.0 * w + (128.0 / dw).trunc()) / 256.0) * dw).trunc() as f32
}

/// Model width (px) → stored column width, in characters of the digit width `dw`.
pub fn px_to_col_width(px: f32, dw: f64) -> f64 {
    let dw = if dw.is_finite() && dw >= 1.0 { dw } else { gridcraft_model::DEFAULT_DIGIT_WIDTH };
    // The widest column a file can hold: 255 characters at this digit width.
    let px = (px.max(0.0) as f64).round().min(f64::from(col_width_to_px(255.0, dw)));
    let back = |w: f64| col_width_to_px(w, dw) as f64;
    let chars = if px > dw + 5.0 { ((px - 5.0) / dw * 100.0 + 0.5).trunc() / 100.0 } else { px / (dw + 5.0) };
    // Never above Excel's 255 characters, which the rounding can pass by 1/256 at the widest.
    let w = (((chars * dw + 5.0) / dw * 256.0).trunc() / 256.0).min(255.0);
    if back(w) == px {
        return w;
    }
    // Smallest stored width that reads back as `px`.
    let s = (px * 256.0 / dw - (128.0 / dw).trunc()).ceil().max(0.0);
    s / 256.0
}

/// Row height in typographic points → model px.
pub fn pt_to_px(pt: f64) -> f32 {
    if !pt.is_finite() || pt <= 0.0 { 0.0 } else { (pt.min(409.5) * 4.0 / 3.0) as f32 }
}

pub fn px_to_pt(px: f32) -> f64 {
    ((px.max(0.0) as f64) * 0.75 * 100.0).round() / 100.0
}

/// EMU per px at 96 dpi.
pub const EMU_PER_PX: f64 = 9525.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// Papers without an XLSX id are written with custom paper dimensions.
    #[test]
    fn every_shared_paper_has_an_xlsx_id() {
        for (name, _, _) in gridcraft_model::paper::PAPERS {
            let id = paper_id(name);
            if matches!(name, "B6 (ISO)" | "A0" | "A1") {
                assert_eq!(id, None);
                let (w, h) = gridcraft_model::paper::size_pt(name).unwrap();
                assert_eq!(gridcraft_model::paper::for_size(w, h), Some(name));
            } else {
                assert_eq!(id.and_then(paper_name).as_deref(), Some(name), "{name}");
            }
        }
    }

    #[test]
    fn widths() {
        assert_eq!(col_width_to_px(9.140625, 7.0), 64.0);
        assert_eq!(px_to_col_width(64.0, 7.0), 9.140625);
        // Calibri 12 workbooks measure in 8 px digits: 9.71 characters are 78 px, not 68.
        assert_eq!(col_width_to_px(9.7109375, 7.0), 68.0);
        assert_eq!(col_width_to_px(9.7109375, 8.0), 78.0);
        for dw in [6.0, 7.0, 8.0, 9.0, 12.0] {
            for px in 0..400 {
                assert_eq!(col_width_to_px(px_to_col_width(px as f32, dw), dw), px as f32, "px {px} at {dw} px digits");
            }
        }
        // The widest column, 255 characters, survives a save at every digit width.
        for dw in [7.0, 8.0, 12.0] {
            let widest = col_width_to_px(255.0, dw);
            assert_eq!(col_width_to_px(px_to_col_width(widest, dw), dw), widest, "255 characters at {dw} px digits");
            assert!(px_to_col_width(widest, dw) <= 255.0, "stored within Excel's 255 characters at {dw} px digits");
            // A `baseColWidth` of 255 reads no wider than that, so a save keeps it.
            let base = gridcraft_model::base_col_width(255.0, dw);
            assert!(base <= widest, "baseColWidth 255 at {dw} px digits: {base} > {widest}");
            assert_eq!(col_width_to_px(px_to_col_width(base, dw), dw), base, "baseColWidth 255 round trip at {dw} px digits");
        }
        // A broken digit width falls back to 7 px instead of dividing by zero.
        assert_eq!(col_width_to_px(9.140625, 0.0), 64.0);
        assert_eq!(col_width_to_px(9.140625, f64::NAN), 64.0);
        assert_eq!(pt_to_px(15.0), 20.0);
        assert_eq!(px_to_pt(20.0), 15.0);
    }

    #[test]
    fn builtin_format_ids() {
        // The one table of built-in formats (gridcraft-numfmt has none: file formats do not depend on it).
        assert_eq!((0..=60).filter(|&id| builtin_format(id).is_some()).count(), 36);
        assert_eq!(builtin_format(0), Some("General"));
        assert_eq!(builtin_format(22), Some("m/d/yyyy h:mm"));
        assert_eq!(builtin_format(49), Some("@"));
        // 23-36 are locale formats, above 49 is custom.
        assert_eq!((23..=36).find_map(builtin_format), None);
        assert_eq!(builtin_format(50), None);
        // Writing: an exact (case-sensitive) code gives its id, except the locale-dependent currency and accounting formats 5-8, 42 and 44.
        assert_eq!(builtin_id("General"), Some(0));
        assert_eq!(builtin_id("GENERAL"), None);
        assert_eq!(builtin_id("[H]:MM:SS"), None);
        assert_eq!(builtin_id("[h]:mm:ss"), Some(46));
        assert_eq!(builtin_id("#,##0.00_);(#,##0.00)"), None);
        for id in 0..=60 {
            let Some(code) = builtin_format(id) else { continue };
            let expected = if matches!(id, 5..=8 | 42 | 44) { None } else { Some(id) };
            assert_eq!(builtin_id(code), expected, "id {id}");
        }
    }

    #[test]
    fn paper_ids_round_trip() {
        // Every id round-trips; one without a name is kept as `Paper N`; 0 is unstated.
        for id in [1, 2, 10, 14, 15, 16, 17, 18, 24, 25, 26, 28, 30, 31, 66, 102, 256, u32::MAX] {
            assert_eq!(paper_name(id).and_then(|n| paper_id(&n)), Some(id), "{id}");
        }
        assert_eq!(paper_name(185).as_deref(), Some("Paper 185"));
        assert_eq!(paper_name(0), None);
        assert_eq!(paper_id("Paper 0"), None);
        assert_eq!(paper_id("Paper x"), None);
    }

    #[test]
    fn functions() {
        assert_eq!(file_function_name("xlookup").as_deref(), Some("_xlfn.XLOOKUP"));
        assert_eq!(file_function_name("forecast.ets.confint").as_deref(), Some("_xlfn.FORECAST.ETS.CONFINT"));
        assert_eq!(file_function_name("FILTER").as_deref(), Some("_xlfn._xlws.FILTER"));
        assert_eq!(file_function_name("PERCENTOF").as_deref(), Some("_xlfn.PERCENTOF"));
        assert_eq!(file_function_name("TRIMRANGE").as_deref(), Some("_xlfn.TRIMRANGE"));
        assert_eq!(file_function_name("stockhistory").as_deref(), Some("_xlfn.STOCKHISTORY"));
        assert_eq!(file_function_name("TRANSLATE").as_deref(), Some("_xlfn.TRANSLATE"));
        assert_eq!(file_function_name("DETECTLANGUAGE").as_deref(), Some("_xlfn.DETECTLANGUAGE"));
        assert_eq!(file_function_name("NETWORKDAYS.INTL"), None);
        assert_eq!(file_function_name("WORKDAY.INTL"), None);
        // Excel 16.0 build 20527 saves COPILOT as plain `COPILOT(...)` (it does not know the name yet).
        assert_eq!(file_function_name("COPILOT"), None);
        assert_eq!(file_function_name("SUM"), None);
        assert_eq!(builtin_format(14), Some("m/d/yyyy"));
        assert_eq!(builtin_id("0.00%"), Some(10));
        assert_eq!(builtin_id(builtin_format(5).unwrap()), None);
        assert_eq!(paper_name(9).as_deref(), Some("A4"));
        assert_eq!(paper_id("a4"), Some(9));
        // 12/13 are the JIS B4/B5 Japanese Excel uses; 42 is ISO B4.
        assert_eq!(paper_name(12).as_deref(), Some("B4"));
        assert_eq!(paper_id("b5"), Some(13));
        assert_eq!(paper_id("B5 (JIS)"), Some(13));
        assert_eq!(paper_id("B4 (ISO)"), Some(42));
        assert_eq!(paper_id("A2"), Some(66));
        assert_eq!(paper_name(66).as_deref(), Some("A2"));
        // The Japanese papers page setup names.
        assert_eq!(paper_name(43).as_deref(), Some("Japanese Postcard"));
        assert_eq!(paper_name(88).as_deref(), Some("B6"));
        for (name, id) in [
            ("Japanese Postcard", 43),
            ("japanese double postcard", 69),
            ("A6", 70),
            ("Japanese Envelope Kaku #2", 71),
            ("kaku #3", 72),
            ("Japanese Envelope #3", 73),
            ("chou #4", 74),
            ("B6 (JIS)", 88),
        ] {
            assert_eq!(paper_id(name), Some(id), "{name}");
        }
        assert_eq!(paper_id("Napkin"), None);
    }
}
