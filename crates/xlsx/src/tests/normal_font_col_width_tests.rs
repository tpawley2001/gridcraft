//! Column widths count digits of the workbook's Normal font, as Excel measures them (the
//! "maximum digit width"). Ported from storytold/gridcraft#1349 by DCM4711.
//!
//! Expected px from Excel's stored-width rule px = trunc(((256 w + trunc(128 / dw)) / 256) x dw),
//! with dw the Normal font's digit width at 96 dpi: Calibri 11 -> 7, Calibri 12 -> 8, Arial 10 -> 7,
//! Arial 12 -> 9. A sheet without a default width is 8 digits plus 5 px padding, rounded up to a
//! multiple of 8 px: 64 (Calibri 11), 72 (Calibri 12).

use super::minimal;
use crate::read_xlsx;

const RELS: &str =
    r#"<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>"#;

fn styles(font: &str, size: u32) -> String {
    format!(
        r#"<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
      <fonts count="1"><font><sz val="{size}"/><name val="{font}"/></font></fonts>
      <fills count="1"><fill><patternFill patternType="none"/></fill></fills>
      <borders count="1"><border/></borders>
      <cellXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellXfs>
    </styleSheet>"#
    )
}

/// A Calibri 12 workbook measures in 8 px digits: 9.71 characters are 78 px (68 with Calibri 11's
/// 7 px), and a sheet without a default width is 72 px. Widths read back unchanged after a save.
#[test]
fn column_widths_follow_the_normal_font() {
    let body = r#"<cols><col min="10" max="10" width="9.7109375" customWidth="1"/></cols><sheetData/>"#;
    let st = styles("Calibri", 12);
    let (wb, _) = read_xlsx(&minimal(body, &[("xl/styles.xml", &st)], RELS, "")).unwrap();
    let s = wb.sheet(0).unwrap();
    assert_eq!(s.col_width(9), 78.0);
    assert_eq!(s.default_col_width, 72.0);
    let (back, _) = read_xlsx(&crate::write_xlsx(&wb).unwrap()).unwrap();
    let b = back.sheet(0).unwrap();
    assert_eq!((b.col_width(9), b.default_col_width), (78.0, 72.0));

    // The same file with Calibri 11 keeps the usual 7 px digits.
    let st = styles("Calibri", 11);
    let (wb, _) = read_xlsx(&minimal(body, &[("xl/styles.xml", &st)], RELS, "")).unwrap();
    let s = wb.sheet(0).unwrap();
    assert_eq!((s.col_width(9), s.default_col_width), (68.0, 64.0));
}

/// Other Normal fonts measure in their own digits: Arial 10 has Calibri 11's 7 px digit and Arial
/// 12 a 9 px one, and a stored width reads back unchanged after a save at either.
#[test]
fn column_widths_round_trip_with_an_arial_normal_font() {
    let body = r#"<cols><col min="3" max="3" width="20.7109375" customWidth="1"/></cols><sheetData/>"#;
    for (size, px) in [(10, 145.0), (12, 186.0)] {
        let st = styles("Arial", size);
        let (wb, _) = read_xlsx(&minimal(body, &[("xl/styles.xml", &st)], RELS, "")).unwrap();
        let read = wb.sheet(0).unwrap().col_width(2);
        assert_eq!(read, px, "Arial {size}");
        let (back, _) = read_xlsx(&crate::write_xlsx(&wb).unwrap()).unwrap();
        assert_eq!(back.sheet(0).unwrap().col_width(2), read, "Arial {size} after a save");
    }
}
