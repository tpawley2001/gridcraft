//! A BIFF8 SupBook whose virtPath is a single NUL character is a "same-sheet" supporting link, not a
//! link to another workbook: reading it must not drop the file's real external links. Every
//! workbook is assembled here byte by byte; no Excel-produced file is used.
use gridcraft_core::{CellRef, Value};

use super::xls_tests::{bof, cat, cell, compound, eof, rec, u16s, xlstr};
use crate::{read_xls, read_xlsx, write_xlsx};

/// External SupBook: `path` (XLUnicodeStringNoCch, 8-bit) then the sheet names.
fn supbook(path: &str, sheets: &[&str]) -> Vec<u8> {
    let mut p = cat(&[&u16s(&[sheets.len() as u16, path.len() as u16]), &[0], path.as_bytes()]);
    for s in sheets {
        p.extend(xlstr(s));
    }
    rec(0x01AE, &p)
}

/// Same-sheet SupBook: ctab 0, cch 1, 8-bit, one U+0000.
fn nul_supbook() -> Vec<u8> {
    rec(0x01AE, &cat(&[&u16s(&[0, 1]), &[0, 0]]))
}

/// PtgRef3d (reference class), relative row and column.
fn ref3d(ixti: u16, r: u16, c: u16) -> Vec<u8> {
    cat(&[&[0x3A], &u16s(&[ixti, r, c | 0xC000])])
}

/// PtgArea3d (reference class), absolute rows and columns.
fn area3d(ixti: u16, r0: u16, r1: u16, c0: u16, c1: u16) -> Vec<u8> {
    cat(&[&[0x3B], &u16s(&[ixti, r0, r1, c0, c1])])
}

/// NAME (Lbl) record: grbit, chKey, cch, cce, reserved, itab, 4 reserved bytes, the 8-bit name, `rgce`.
fn lbl(name: &str, itab: u16, rgce: &[u8]) -> Vec<u8> {
    rec(0x0018, &cat(&[&u16s(&[0]), &[0, name.len() as u8], &u16s(&[rgce.len() as u16, 0, itab]), &[0; 4], &[0], name.as_bytes(), rgce]))
}

/// FORMULA record with a numeric cached result.
fn formula(r: u16, c: u16, cached: f64, rgce: &[u8]) -> Vec<u8> {
    rec(0x0006, &cat(&[&cell(r, c, 0), &cached.to_le_bytes(), &[0; 6], &(rgce.len() as u16).to_le_bytes(), rgce]))
}

/// SupBooks: 0 = this workbook, 1 = same-sheet (NUL), 2 = `C:\data\src.xls` with sheet Data.
/// XTI 0 = Sheet1, 1 = [1]Data, 2 = the same-sheet link. Sheet1!A1 = [1]Data!B2 (5),
/// B1 = B2 through the same-sheet link (7); name Src = [1]Data!$A$1:$A$3.
fn file() -> Vec<u8> {
    let globals = |pos: u32| {
        cat(&[
            &bof(0x0005),
            &rec(0x0085, &cat(&[&pos.to_le_bytes(), &[0, 0, 6, 0], b"Sheet1"])),
            &rec(0x01AE, &u16s(&[1, 0x0401])),
            &nul_supbook(),
            &supbook("C:\\data\\src.xls", &["Data"]),
            &rec(0x0017, &cat(&[&u16s(&[3]), &u16s(&[0, 0, 0]), &u16s(&[2, 0, 0]), &u16s(&[1, 0, 0])])),
            &lbl("Src", 0, &area3d(1, 0, 2, 0, 0)),
            &eof(),
        ])
    };
    let sheet = cat(&[&bof(0x0010), &formula(0, 0, 5.0, &ref3d(1, 1, 1)), &formula(0, 1, 7.0, &ref3d(2, 1, 1)), &eof()]);
    let pos = globals(0).len() as u32;
    compound("Workbook", &cat(&[&globals(pos), &sheet]))
}

fn ftext(wb: &gridcraft_model::Workbook, a1: &str) -> Option<String> {
    wb.sheets[0].cell(CellRef::parse(a1).unwrap()).and_then(|c| c.formula.as_ref()).map(|f| f.text.clone())
}

fn name(wb: &gridcraft_model::Workbook, n: &str) -> Option<String> {
    wb.names.iter().find(|d| d.name == n).map(|d| d.formula.clone())
}

fn link_parts(bytes: &[u8]) -> usize {
    let z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    z.file_names().filter_map(Result::ok).filter(|f| f.starts_with("xl/externalLinks/externalLink") && f.ends_with(".xml")).count()
}

#[test]
fn nul_supbook_does_not_drop_other_external_links() {
    let (wb, report) = read_xls(&file()).unwrap();
    assert!(!report.warnings.iter().any(|w| w.contains("dropped")), "{:?}", report.warnings);
    assert_eq!(ftext(&wb, "A1").as_deref(), Some("[1]Data!B2"), "{:?}", report.warnings);
    assert_eq!(wb.sheets[0].value(CellRef::new(0, 0)), Value::Number(5.0));
    assert_eq!(name(&wb, "Src").as_deref(), Some("[1]Data!$A$1:$A$3"), "{:?}", report.warnings);
    let [book] = wb.external_books.as_slice() else { panic!("one linked workbook: {:?}", wb.external_books) };
    assert!(book.path.ends_with("src.xls"), "{}", book.path);
}

#[test]
fn a_reference_through_the_nul_supbook_names_the_formulas_own_sheet() {
    let (wb, report) = read_xls(&file()).unwrap();
    assert_eq!(ftext(&wb, "B1").as_deref(), Some("B2"), "{:?}", report.warnings);
}

#[test]
fn nul_supbook_survives_xlsx_save() {
    let (wb, _) = read_xls(&file()).unwrap();
    let saved = write_xlsx(&wb).unwrap();
    assert_eq!(link_parts(&saved), 1);
    let (back, report) = read_xlsx(&saved).unwrap();
    assert_eq!(ftext(&back, "A1").as_deref(), Some("[1]Data!B2"), "{:?}", report.warnings);
    assert_eq!(name(&back, "Src").as_deref(), Some("[1]Data!$A$1:$A$3"), "{:?}", report.warnings);
    assert_eq!(back.external_books.len(), 1);
}
