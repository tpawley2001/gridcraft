//! `.xls` built-in Print_Area (0x06) and Print_Titles (0x07) names ([MS-XLS] 2.4.150 Lbl) whose
//! 3-D reference goes through an XTI ([MS-XLS] 2.4.105) of an external SupBook (2.4.271) point into
//! another workbook. When the sheet also has its own (self SupBook) name of the same kind, the own
//! name wins whatever the order in the file. A sheet with only an external one keeps today's reading
//! (its cell range is applied to the sheet): files like that already print as many pages as Excel.
use gridcraft_core::RangeRef;

use super::xls_tests::{bof, cat, compound, eof, rec, u16s, xlstr};
use crate::read_xls;

/// XTI 0 = the external workbook's sheet `Data`, XTI 1 = this workbook's Sheet1.
const EXTERNAL: u16 = 0;
const LOCAL: u16 = 1;

/// PtgArea3d (reference class, absolute) through `ixti`: rows `r1..=r2`, columns `c1..=c2`.
fn area3d(ixti: u16, r1: u16, r2: u16, c1: u16, c2: u16) -> Vec<u8> {
    cat(&[&[0x3B], &u16s(&[ixti, r1, r2, c1, c2])])
}

/// Built-in Lbl `builtin` (6 Print_Area, 7 Print_Titles) scoped to Sheet1 (itab 1).
fn builtin_name(builtin: u8, rgce: &[u8]) -> Vec<u8> {
    rec(0x0018, &cat(&[&u16s(&[0x0020]), &[0, 1], &u16s(&[rgce.len() as u16, 0, 1]), &[0; 4], &[0, builtin], rgce]))
}

/// Sheet1 with one number cell, preceded by globals holding `names`.
fn workbook(names: &[Vec<u8>]) -> Vec<u8> {
    let boundsheet = |pos: u32| rec(0x0085, &cat(&[&pos.to_le_bytes(), &[0, 0, 6, 0], b"Sheet1"]));
    let external = cat(&[&u16s(&[1, 9]), &[0], b"other.xls", &xlstr("Data")]);
    let globals = |pos: u32| {
        let mut g = vec![bof(0x0005), boundsheet(pos), rec(0x01AE, &external), rec(0x01AE, &u16s(&[1, 0x0401]))];
        // EXTERNSHEET: XTI 0 -> SupBook 0 (external) sheet 0, XTI 1 -> SupBook 1 (self) sheet 0.
        g.push(rec(0x0017, &u16s(&[2, 0, 0, 0, 1, 0, 0])));
        g.extend(names.iter().cloned());
        g.push(eof());
        g.concat()
    };
    let sheet = cat(&[&bof(0x0010), &rec(0x0203, &cat(&[&u16s(&[0, 0, 0]), &1.0f64.to_le_bytes()])), &eof()]);
    let len = globals(0).len() as u32;
    compound("Workbook", &cat(&[&globals(len), &sheet]))
}

fn local_area() -> Vec<u8> {
    builtin_name(6, &area3d(LOCAL, 0, 159, 0, 23)) // Sheet1!$A$1:$X$160
}

fn external_area() -> Vec<u8> {
    builtin_name(6, &area3d(EXTERNAL, 0, 81, 0, 21)) // [1]Data!$A$1:$V$82
}

fn print_area(names: &[Vec<u8>]) -> Option<RangeRef> {
    let (wb, _) = read_xls(&workbook(names)).expect("workbook opens");
    wb.sheets[0].print.print_area
}

#[test]
fn local_print_area_wins_over_a_later_external_one() {
    assert_eq!(print_area(&[local_area(), external_area()]), RangeRef::parse("A1:X160"));
}

#[test]
fn local_print_area_wins_over_an_earlier_external_one() {
    assert_eq!(print_area(&[external_area(), local_area()]), RangeRef::parse("A1:X160"));
}

#[test]
fn only_an_external_print_area_keeps_todays_reading() {
    assert_eq!(print_area(&[external_area()]), RangeRef::parse("A1:V82"));
}

#[test]
fn local_print_titles_win_over_external_ones() {
    // Full-width row areas (columns 0..=255): Sheet1!$1:$2 and [1]Data!$5:$6.
    let local = builtin_name(7, &area3d(LOCAL, 0, 1, 0, 255));
    let external = builtin_name(7, &area3d(EXTERNAL, 4, 5, 0, 255));
    for names in [vec![local.clone(), external.clone()], vec![external, local]] {
        let (wb, _) = read_xls(&workbook(&names)).expect("workbook opens");
        assert_eq!(wb.sheets[0].print.title_rows, Some((0, 1)));
    }
}
