//! `.xls` sheets whose empty rows are hidden by default ([MS-XLS] 2.4.87 DefaultRowHeight fDyZero):
//! Excel saves "hide all rows, unhide a few" as that flag plus a ROW record ([MS-XLS] 2.4.221) with
//! fDyZero clear for each unhidden row, and reopens it with every other row hidden
//! (storytold/gridcraft issue #4533).

use super::xls_tests::{bof, cat, cell, compound, eof, rec, u16s};
use crate::{read_xls, write_xlsx};

/// A ROW record for 0-based row `r` with columns 0..1, the given height (twips) and flags dword.
fn row(r: u16, twips: u16, flags: u32) -> Vec<u8> {
    rec(0x0208, &cat(&[&u16s(&[r, 0, 1, twips, 0, 0]), &flags.to_le_bytes()]))
}

/// ROW flags: reserved3 = 1 (bit 8, as Excel writes it), plus fDyZero (0x20) when `hidden`.
fn row_flags(hidden: bool) -> u32 {
    0x0100 | if hidden { 0x20 } else { 0 }
}

/// One worksheet "Sheet1" with DefaultRowHeight (`flags`, 255 twips), visible ROW records with a
/// number in rows 0-3 and 119, and a hidden ROW record with a number in row 8.
fn book(default_flags: u16) -> Vec<u8> {
    let boundsheet = |pos: u32| rec(0x0085, &cat(&[&pos.to_le_bytes(), &[0, 0, 6, 0], b"Sheet1"]));
    let globals = |pos: u32| cat(&[&bof(0x0005), &boundsheet(pos), &eof()]);
    let mut sheet = bof(0x0010);
    sheet.extend_from_slice(&rec(0x0225, &u16s(&[default_flags, 255])));
    let visible: [u16; 5] = [0, 1, 2, 3, 119];
    for r in visible {
        sheet.extend_from_slice(&row(r, 255, row_flags(false)));
    }
    sheet.extend_from_slice(&row(8, 255, row_flags(true)));
    for r in visible.iter().copied().chain([8]) {
        sheet.extend_from_slice(&rec(0x0203, &cat(&[&cell(r, 0, 0), &f64::from(r + 1).to_le_bytes()])));
    }
    sheet.extend_from_slice(&eof());
    let pos = globals(0).len() as u32;
    compound("Workbook", &cat(&[&globals(pos), &sheet]))
}

const HIDDEN_BY_DEFAULT: u16 = 0x0002;

#[test]
fn rows_hidden_by_default_stay_hidden_and_unhidden_rows_stay_visible() {
    let (wb, _) = read_xls(&book(HIDDEN_BY_DEFAULT)).unwrap();
    let sh = &wb.sheets[0];
    assert_eq!(sh.default_rows_hidden, Some(true));
    for r in [0, 1, 2, 3, 119] {
        assert!(!sh.is_row_hidden(r), "row {} was unhidden in Excel", r + 1);
    }
    assert!(sh.is_row_hidden(8), "row 9 is hidden explicitly");
    for r in [4, 7, 9, 50, 118, 120, 5000] {
        assert!(sh.is_row_hidden(r), "row {} has no ROW record: hidden by default", r + 1);
    }
    // miyRwHidden: the height an unhidden empty row gets, 255 twips = 12.75 pt.
    assert!((sh.default_row_height * 0.75 - 12.75).abs() < 0.01, "{} pt", sh.default_row_height * 0.75);
}

#[test]
fn rows_hidden_by_default_are_saved_as_zero_height_in_xlsx() {
    let (wb, _) = read_xls(&book(HIDDEN_BY_DEFAULT)).unwrap();
    let bytes = write_xlsx(&wb).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    std::io::Read::read_to_string(&mut z.by_name("xl/worksheets/sheet1.xml").unwrap(), &mut xml).unwrap();
    let fmt_at = xml.find("<sheetFormatPr").expect("sheetFormatPr");
    let fmt = &xml[fmt_at..fmt_at + xml[fmt_at..].find('>').unwrap()];
    assert!(fmt.contains("zeroHeight=\"1\""), "{fmt}");
    let row_el = |n: u32| {
        let at = xml.find(&format!("<row r=\"{n}\"")).unwrap_or_else(|| panic!("row {n} missing: {xml}"));
        xml[at..at + xml[at..].find('>').unwrap()].to_string()
    };
    for n in [1, 2, 3, 4, 120] {
        let el = row_el(n);
        assert!(!el.contains("hidden=\"1\""), "row {n} stays visible: {el}");
    }
    assert!(row_el(9).contains("hidden=\"1\""), "{}", row_el(9));
}

#[test]
fn rows_not_hidden_by_default_stay_visible() {
    let (wb, _) = read_xls(&book(0)).unwrap();
    let sh = &wb.sheets[0];
    assert_ne!(sh.default_rows_hidden, Some(true));
    assert!(!sh.is_row_hidden(50));
    assert!(!sh.is_row_hidden(0));
    assert!(sh.is_row_hidden(8));
}
