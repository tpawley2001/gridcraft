//! A NAME (Lbl) formula whose reference goes through a same-sheet SupBook (virtPath one U+0000,
//! [MS-XLS] 2.4.271) means "the sheet where the name is used". [MS-XLSX] 2.2.2.5 does not allow a
//! sheetless cell reference in a definedName; the bang form `!$A$1` is how such a name is written.
//! A bare `$G$28:$G$60` in a definedName makes Excel repair the file. Every workbook is assembled
//! here byte by byte; no Excel-produced file is used.

use super::xls_tests::{bof, cat, compound, eof, rec, u16s};
use crate::{read_xls, read_xlsx, write_xlsx};

/// Same-sheet SupBook: ctab 0, cch 1, 8-bit, one U+0000.
fn nul_supbook() -> Vec<u8> {
    rec(0x01AE, &cat(&[&u16s(&[0, 1]), &[0, 0]]))
}

/// PtgRef3d (reference class), absolute row and column.
fn ref3d_abs(ixti: u16, r: u16, c: u16) -> Vec<u8> {
    cat(&[&[0x3A], &u16s(&[ixti, r, c])])
}

/// PtgArea3d (reference class), absolute rows and columns.
fn area3d(ixti: u16, r0: u16, r1: u16, c0: u16, c1: u16) -> Vec<u8> {
    cat(&[&[0x3B], &u16s(&[ixti, r0, r1, c0, c1])])
}

/// PtgRefErr3d (reference class).
fn referr3d(ixti: u16) -> Vec<u8> {
    cat(&[&[0x3C], &u16s(&[ixti, 0, 0])])
}

/// NAME (Lbl) record: grbit, chKey, cch, cce, reserved, itab, 4 reserved bytes, the 8-bit name, `rgce`.
fn lbl(name: &str, itab: u16, rgce: &[u8]) -> Vec<u8> {
    rec(0x0018, &cat(&[&u16s(&[0]), &[0, name.len() as u8], &u16s(&[rgce.len() as u16, 0, itab]), &[0; 4], &[0], name.as_bytes(), rgce]))
}

/// SupBooks: 0 = this workbook, 1 = same-sheet (NUL). XTI 0 = Sheet1, 1 = the same-sheet link.
/// Names: Here = $G$28:$G$60, Cell = $B$2, Gone = #REF!, all through the same-sheet link;
/// Fixed = Sheet1!$A$1 (control, through XTI 0).
fn file() -> Vec<u8> {
    let globals = |pos: u32| {
        cat(&[
            &bof(0x0005),
            &rec(0x0085, &cat(&[&pos.to_le_bytes(), &[0, 0, 6, 0], b"Sheet1"])),
            &rec(0x01AE, &u16s(&[1, 0x0401])),
            &nul_supbook(),
            &rec(0x0017, &cat(&[&u16s(&[2]), &u16s(&[0, 0, 0]), &u16s(&[1, 0, 0])])),
            &lbl("Here", 0, &area3d(1, 27, 59, 6, 6)),
            &lbl("Cell", 0, &ref3d_abs(1, 1, 1)),
            &lbl("Gone", 0, &referr3d(1)),
            &lbl("Fixed", 0, &ref3d_abs(0, 0, 0)),
            &eof(),
        ])
    };
    let sheet = cat(&[&bof(0x0010), &eof()]);
    let pos = globals(0).len() as u32;
    compound("Workbook", &cat(&[&globals(pos), &sheet]))
}

fn name(wb: &gridcraft_model::Workbook, n: &str) -> Option<String> {
    wb.names.iter().find(|d| d.name == n).map(|d| d.formula.clone())
}

/// The text of every `<definedName>` in the saved workbook.xml, by name.
fn saved_names(bytes: &[u8]) -> Vec<(String, String)> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    std::io::Read::read_to_string(&mut z.by_name("xl/workbook.xml").unwrap(), &mut xml).unwrap();
    let mut out = Vec::new();
    for part in xml.split("<definedName ").skip(1) {
        let name = part.split("name=\"").nth(1).and_then(|s| s.split('"').next()).unwrap_or("").to_string();
        let text = part.split('>').nth(1).and_then(|s| s.split("</definedName").next()).unwrap_or("").to_string();
        out.push((name, text));
    }
    out
}

#[test]
fn xls_same_sheet_name_bang_read() {
    let (wb, report) = read_xls(&file()).unwrap();
    assert_eq!(name(&wb, "Here").as_deref(), Some("!$G$28:$G$60"), "{:?}", report.warnings);
    assert_eq!(name(&wb, "Cell").as_deref(), Some("!$B$2"), "{:?}", report.warnings);
    assert_eq!(name(&wb, "Gone").as_deref(), Some("!#REF!"), "{:?}", report.warnings);
    assert_eq!(name(&wb, "Fixed").as_deref(), Some("Sheet1!$A$1"), "{:?}", report.warnings);
}

#[test]
fn xls_same_sheet_name_bang_saved_xlsx_has_no_sheetless_reference() {
    let (wb, _) = read_xls(&file()).unwrap();
    let saved = write_xlsx(&wb).unwrap();
    let names = saved_names(&saved);
    let get = |n: &str| names.iter().find(|(k, _)| k == n).map(|(_, v)| v.as_str());
    assert_eq!(get("Here"), Some("!$G$28:$G$60"), "{names:?}");
    assert_eq!(get("Cell"), Some("!$B$2"), "{names:?}");
    assert_eq!(get("Gone"), Some("!#REF!"), "{names:?}");
    assert_eq!(get("Fixed"), Some("Sheet1!$A$1"), "{names:?}");
}

#[test]
fn xls_same_sheet_name_bang_survives_xlsx_round_trip() {
    let (wb, _) = read_xls(&file()).unwrap();
    let (back, report) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    assert_eq!(name(&back, "Here").as_deref(), Some("!$G$28:$G$60"), "{:?}", report.warnings);
    assert_eq!(name(&back, "Cell").as_deref(), Some("!$B$2"), "{:?}", report.warnings);
}
