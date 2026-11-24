//! Advance widths of the standard 14 PDF fonts, in 1/1000 em, for the printable ASCII range.
//!
//! Source: the glyph advance widths ("WX" values) of Adobe's Core 14 AFM font metrics files
//! (Helvetica, Helvetica-Bold, Times-Roman, Times-Bold, Courier). Adobe distributes those metrics
//! files with permission to use, copy and distribute them for any purpose ("This file and the 14
//! PostScript(R) AFM files it accompanies may be used, copied, and distributed for any purpose and
//! without charge, with or without modification, provided that all copyright notices are retained;
//! that the AFM files are not distributed without this file; that all modifications to this file
//! or any of the AFM files are prominently noted in the modified file(s); and that this paragraph
//! is not modified."). Only the numeric widths are reproduced here, typed in from the public
//! metrics; no AFM file is included. Oblique/italic faces reuse the upright widths (an
//! approximation that is exact for Helvetica and close for Times), and characters outside ASCII
//! are approximated by their base letter.

/// Helvetica and Helvetica-Oblique, chars 32..=126.
pub(crate) const HELVETICA: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, // ' '..'/'
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, // '0'..'9'
    278, 278, 584, 584, 584, 556, 1015, // ':'..'@'
    667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, // 'A'..'M'
    722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, // 'N'..'Z'
    278, 278, 278, 469, 556, 333, // '['..'`'
    556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, // 'a'..'m'
    556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, // 'n'..'z'
    334, 260, 334, 584, // '{'..'~'
];

/// Helvetica-Bold and Helvetica-BoldOblique, chars 32..=126.
pub(crate) const HELVETICA_BOLD: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, // ' '..'/'
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, // '0'..'9'
    333, 333, 584, 584, 584, 611, 975, // ':'..'@'
    722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833, // 'A'..'M'
    722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, // 'N'..'Z'
    333, 278, 333, 584, 556, 333, // '['..'`'
    556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556, 278, 889, // 'a'..'m'
    611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, // 'n'..'z'
    389, 280, 389, 584, // '{'..'~'
];

/// Times-Roman and Times-Italic (approximation), chars 32..=126.
pub(crate) const TIMES: [u16; 95] = [
    250, 333, 408, 500, 500, 833, 778, 180, 333, 333, 500, 564, 250, 333, 250, 278, // ' '..'/'
    500, 500, 500, 500, 500, 500, 500, 500, 500, 500, // '0'..'9'
    278, 278, 564, 564, 564, 444, 921, // ':'..'@'
    722, 667, 667, 722, 611, 556, 722, 722, 333, 389, 722, 611, 889, // 'A'..'M'
    722, 722, 556, 722, 667, 556, 611, 722, 722, 944, 722, 722, 611, // 'N'..'Z'
    333, 278, 333, 469, 500, 333, // '['..'`'
    444, 500, 444, 500, 444, 333, 500, 500, 278, 278, 500, 278, 778, // 'a'..'m'
    500, 500, 500, 500, 333, 389, 278, 500, 500, 722, 500, 500, 444, // 'n'..'z'
    480, 200, 480, 541, // '{'..'~'
];

/// Times-Bold and Times-BoldItalic (approximation), chars 32..=126.
pub(crate) const TIMES_BOLD: [u16; 95] = [
    250, 333, 555, 500, 500, 1000, 833, 278, 333, 333, 500, 570, 250, 333, 250, 278, // ' '..'/'
    500, 500, 500, 500, 500, 500, 500, 500, 500, 500, // '0'..'9'
    333, 333, 570, 570, 570, 500, 930, // ':'..'@'
    722, 667, 722, 722, 667, 611, 778, 778, 389, 500, 778, 667, 944, // 'A'..'M'
    722, 778, 611, 778, 722, 556, 667, 722, 722, 1000, 722, 722, 667, // 'N'..'Z'
    333, 278, 333, 581, 500, 333, // '['..'`'
    500, 556, 444, 556, 444, 333, 500, 556, 278, 333, 556, 278, 833, // 'a'..'m'
    556, 500, 556, 556, 444, 389, 333, 556, 500, 722, 500, 500, 444, // 'n'..'z'
    394, 220, 394, 520, // '{'..'~'
];

/// Latin Extended-A (U+0100..=U+017F) in code point order: each letter's Adobe glyph name, as
/// used in a `/Differences` encoding, and an ASCII character of similar width for measuring.
pub(crate) const LATIN_EXT_A: [(&str, char); 128] = [
    ("Amacron", 'A'),       // U+0100 Ā
    ("amacron", 'a'),       // U+0101 ā
    ("Abreve", 'A'),        // U+0102 Ă
    ("abreve", 'a'),        // U+0103 ă
    ("Aogonek", 'A'),       // U+0104 Ą
    ("aogonek", 'a'),       // U+0105 ą
    ("Cacute", 'C'),        // U+0106 Ć
    ("cacute", 'c'),        // U+0107 ć
    ("Ccircumflex", 'C'),   // U+0108 Ĉ
    ("ccircumflex", 'c'),   // U+0109 ĉ
    ("Cdotaccent", 'C'),    // U+010A Ċ
    ("cdotaccent", 'c'),    // U+010B ċ
    ("Ccaron", 'C'),        // U+010C Č
    ("ccaron", 'c'),        // U+010D č
    ("Dcaron", 'D'),        // U+010E Ď
    ("dcaron", 'd'),        // U+010F ď
    ("Dcroat", 'D'),        // U+0110 Đ
    ("dcroat", 'd'),        // U+0111 đ
    ("Emacron", 'E'),       // U+0112 Ē
    ("emacron", 'e'),       // U+0113 ē
    ("Ebreve", 'E'),        // U+0114 Ĕ
    ("ebreve", 'e'),        // U+0115 ĕ
    ("Edotaccent", 'E'),    // U+0116 Ė
    ("edotaccent", 'e'),    // U+0117 ė
    ("Eogonek", 'E'),       // U+0118 Ę
    ("eogonek", 'e'),       // U+0119 ę
    ("Ecaron", 'E'),        // U+011A Ě
    ("ecaron", 'e'),        // U+011B ě
    ("Gcircumflex", 'G'),   // U+011C Ĝ
    ("gcircumflex", 'g'),   // U+011D ĝ
    ("Gbreve", 'G'),        // U+011E Ğ
    ("gbreve", 'g'),        // U+011F ğ
    ("Gdotaccent", 'G'),    // U+0120 Ġ
    ("gdotaccent", 'g'),    // U+0121 ġ
    ("Gcommaaccent", 'G'),  // U+0122 Ģ
    ("gcommaaccent", 'g'),  // U+0123 ģ
    ("Hcircumflex", 'H'),   // U+0124 Ĥ
    ("hcircumflex", 'h'),   // U+0125 ĥ
    ("Hbar", 'H'),          // U+0126 Ħ
    ("hbar", 'h'),          // U+0127 ħ
    ("Itilde", 'I'),        // U+0128 Ĩ
    ("itilde", 'i'),        // U+0129 ĩ
    ("Imacron", 'I'),       // U+012A Ī
    ("imacron", 'i'),       // U+012B ī
    ("Ibreve", 'I'),        // U+012C Ĭ
    ("ibreve", 'i'),        // U+012D ĭ
    ("Iogonek", 'I'),       // U+012E Į
    ("iogonek", 'i'),       // U+012F į
    ("Idotaccent", 'I'),    // U+0130 İ
    ("dotlessi", 'i'),      // U+0131 ı
    ("IJ", 'N'),            // U+0132 Ĳ
    ("ij", 'x'),            // U+0133 ĳ
    ("Jcircumflex", 'J'),   // U+0134 Ĵ
    ("jcircumflex", 'j'),   // U+0135 ĵ
    ("Kcommaaccent", 'K'),  // U+0136 Ķ
    ("kcommaaccent", 'k'),  // U+0137 ķ
    ("kgreenlandic", 'k'),  // U+0138 ĸ
    ("Lacute", 'L'),        // U+0139 Ĺ
    ("lacute", 'l'),        // U+013A ĺ
    ("Lcommaaccent", 'L'),  // U+013B Ļ
    ("lcommaaccent", 'l'),  // U+013C ļ
    ("Lcaron", 'L'),        // U+013D Ľ
    ("lcaron", 'l'),        // U+013E ľ
    ("Ldot", 'L'),          // U+013F Ŀ
    ("ldot", 'l'),          // U+0140 ŀ
    ("Lslash", 'L'),        // U+0141 Ł
    ("lslash", 'l'),        // U+0142 ł
    ("Nacute", 'N'),        // U+0143 Ń
    ("nacute", 'n'),        // U+0144 ń
    ("Ncommaaccent", 'N'),  // U+0145 Ņ
    ("ncommaaccent", 'n'),  // U+0146 ņ
    ("Ncaron", 'N'),        // U+0147 Ň
    ("ncaron", 'n'),        // U+0148 ň
    ("napostrophe", 'n'),   // U+0149 ŉ
    ("Eng", 'N'),           // U+014A Ŋ
    ("eng", 'n'),           // U+014B ŋ
    ("Omacron", 'O'),       // U+014C Ō
    ("omacron", 'o'),       // U+014D ō
    ("Obreve", 'O'),        // U+014E Ŏ
    ("obreve", 'o'),        // U+014F ŏ
    ("Ohungarumlaut", 'O'), // U+0150 Ő
    ("ohungarumlaut", 'o'), // U+0151 ő
    ("OE", 'W'),            // U+0152 Œ
    ("oe", 'm'),            // U+0153 œ
    ("Racute", 'R'),        // U+0154 Ŕ
    ("racute", 'r'),        // U+0155 ŕ
    ("Rcommaaccent", 'R'),  // U+0156 Ŗ
    ("rcommaaccent", 'r'),  // U+0157 ŗ
    ("Rcaron", 'R'),        // U+0158 Ř
    ("rcaron", 'r'),        // U+0159 ř
    ("Sacute", 'S'),        // U+015A Ś
    ("sacute", 's'),        // U+015B ś
    ("Scircumflex", 'S'),   // U+015C Ŝ
    ("scircumflex", 's'),   // U+015D ŝ
    ("Scedilla", 'S'),      // U+015E Ş
    ("scedilla", 's'),      // U+015F ş
    ("Scaron", 'S'),        // U+0160 Š
    ("scaron", 's'),        // U+0161 š
    ("Tcommaaccent", 'T'),  // U+0162 Ţ
    ("tcommaaccent", 't'),  // U+0163 ţ
    ("Tcaron", 'T'),        // U+0164 Ť
    ("tcaron", 't'),        // U+0165 ť
    ("Tbar", 'T'),          // U+0166 Ŧ
    ("tbar", 't'),          // U+0167 ŧ
    ("Utilde", 'U'),        // U+0168 Ũ
    ("utilde", 'u'),        // U+0169 ũ
    ("Umacron", 'U'),       // U+016A Ū
    ("umacron", 'u'),       // U+016B ū
    ("Ubreve", 'U'),        // U+016C Ŭ
    ("ubreve", 'u'),        // U+016D ŭ
    ("Uring", 'U'),         // U+016E Ů
    ("uring", 'u'),         // U+016F ů
    ("Uhungarumlaut", 'U'), // U+0170 Ű
    ("uhungarumlaut", 'u'), // U+0171 ű
    ("Uogonek", 'U'),       // U+0172 Ų
    ("uogonek", 'u'),       // U+0173 ų
    ("Wcircumflex", 'W'),   // U+0174 Ŵ
    ("wcircumflex", 'w'),   // U+0175 ŵ
    ("Ycircumflex", 'Y'),   // U+0176 Ŷ
    ("ycircumflex", 'y'),   // U+0177 ŷ
    ("Ydieresis", 'Y'),     // U+0178 Ÿ
    ("Zacute", 'Z'),        // U+0179 Ź
    ("zacute", 'z'),        // U+017A ź
    ("Zdotaccent", 'Z'),    // U+017B Ż
    ("zdotaccent", 'z'),    // U+017C ż
    ("Zcaron", 'Z'),        // U+017D Ž
    ("zcaron", 'z'),        // U+017E ž
    ("longs", 'f'),         // U+017F ſ
];

/// Glyph name and ASCII width stand-in of a Latin Extended-A letter.
pub(crate) fn latin_ext_a(c: char) -> Option<(&'static str, char)> {
    let i = (c as u32).checked_sub(0x100)?;
    LATIN_EXT_A.get(usize::try_from(i).ok()?).copied()
}

/// Maps a non-ASCII character to an ASCII character of similar width, or `None` to use the
/// font's default width.
pub(crate) fn fold(c: char) -> Option<char> {
    Some(match c {
        'À'..='Å' => 'A',
        'Æ' => 'W',
        'Ç' => 'C',
        'È'..='Ë' => 'E',
        'Ì'..='Ï' => 'I',
        'Ð' => 'D',
        'Ñ' => 'N',
        'Ò'..='Ö' | 'Ø' => 'O',
        '×' => '+',
        'Ù'..='Ü' => 'U',
        'Ý' | 'Ÿ' => 'Y',
        'Þ' => 'P',
        'ß' => 'b',
        'à'..='å' => 'a',
        'æ' => 'm',
        'ç' => 'c',
        'è'..='ë' => 'e',
        'ì'..='ï' => 'i',
        'ð' => 'o',
        'ñ' => 'n',
        'ò'..='ö' | 'ø' => 'o',
        '÷' => '+',
        'ù'..='ü' => 'u',
        'ý' | 'ÿ' => 'y',
        'þ' => 'p',
        'Š' => 'S',
        'š' => 's',
        'Ž' => 'Z',
        'ž' => 'z',
        'Œ' => 'W',
        'œ' => 'm',
        '‘'..='‚' => '\'',
        '“'..='„' => '"',
        '–' | '€' | '£' | '¥' | '¢' | '¤' => '0',
        '\u{a0}' => ' ',
        '·' | '•' => '.',
        '«' | '»' | '‹' | '›' => '<',
        '¡' => '!',
        '¿' => '?',
        '¦' => '|',
        '°' | '¹' | '²' | '³' | 'ª' | 'º' => '*',
        _ => return latin_ext_a(c).map(|(_, ascii)| ascii),
    })
}
