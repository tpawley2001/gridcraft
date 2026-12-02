//! `.xls` SupBook ([MS-XLS] 2.4.271) with `ctab == 0` and an encoded file path
//! (VirtualPath 2.5.277: `\x01\x01C\x03data\x03Book.xls`) is a link to another workbook whose
//! formulas only use its defined names, not a DDE/OLE source: an ole-link path never starts with
//! U+0001 (a path-character is never below U+0020). The link is kept with its names, formulas keep
//! `[n]!Name` and the links after it keep their positions.
use gridcraft_core::{CellRef, Value};

use super::xls_tests::{bof, cat, cell, compound, eof, rec, u16s, xlstr};
use crate::{read_xls, read_xlsx, write_xlsx};

const DDE_WARNING: &str = "links to other programs (DDE or OLE) were not read; formulas using them keep their saved values";

/// (encoded virtPath, a piece of the decoded path the saved relationship target must hold)
const PATHS: [(&str, &str); 3] =
    [("\x01\x01C\x03data\x03Book.xls", "data"), ("\x01\x01@srv\x03share\x03Book.xls", "share"), ("\x01\x02data\x03Book.xls", "data")];

fn at(a: &str) -> CellRef {
    CellRef::parse(a).unwrap()
}

fn supbook(path: &str, sheets: &[&str]) -> Vec<u8> {
    let mut p = cat(&[&u16s(&[sheets.len() as u16, path.len() as u16]), &[0], path.as_bytes()]);
    for s in sheets {
        p.extend(xlstr(s));
    }
    rec(0x01AE, &p)
}

/// EXTERNNAME, ExternDocName body (2.5.106): flags 0, ixals 0 (workbook level), reserved,
/// extName (8-bit ShortXLUnicodeString), nameDefinition with cce 0.
fn doc_name(name: &str) -> Vec<u8> {
    rec(0x0023, &cat(&[&u16s(&[0, 0, 0]), &[name.len() as u8, 0], name.as_bytes(), &0u16.to_le_bytes()]))
}

/// DDE item (ExternOleDdeLink 2.5.107, fWantAdvise, no saved values), for the guard.
fn dde_item(name: &str) -> Vec<u8> {
    rec(0x0023, &cat(&[&2u16.to_le_bytes(), &0u32.to_le_bytes(), &[name.len() as u8, 0], name.as_bytes()]))
}

/// PtgNameX, value class.
fn namex(ixti: u16, index: u32) -> Vec<u8> {
    cat(&[&[0x59], &ixti.to_le_bytes(), &index.to_le_bytes()])
}

/// PtgRef3d, reference class, relative row and column.
fn ref3d(ixti: u16, r: u16, c: u16) -> Vec<u8> {
    cat(&[&[0x3A], &u16s(&[ixti, r, c | 0xC000])])
}

fn formula(r: u16, c: u16, cached: f64, rgce: &[u8]) -> Vec<u8> {
    rec(0x0006, &cat(&[&cell(r, c, 0), &cached.to_le_bytes(), &[0; 6], &(rgce.len() as u16).to_le_bytes(), rgce]))
}

/// SupBooks: 0 = this workbook, 1 = `link` (ctab 0) + `names`, 2 = `other.xls` (sheet Data, B2
/// cached 42). XTI 0 = Sheet1, 1 = link (workbook level), 2 = [other]Data.
/// Sheet1: A1 = name 1 of the link (saved 85.33) when `use_name`, C1 = [other]Data!B2 (saved 42).
fn file(link: &str, names: &[Vec<u8>], use_name: bool) -> Vec<u8> {
    let globals = |pos: u32| {
        let mut g = cat(&[
            &bof(0x0005),
            &rec(0x0085, &cat(&[&pos.to_le_bytes(), &[0, 0, 6, 0], b"Sheet1"])),
            &rec(0x01AE, &u16s(&[1, 0x0401])),
            &supbook(link, &[]),
        ]);
        for n in names {
            g.extend_from_slice(n);
        }
        g.extend(cat(&[
            &supbook("other.xls", &["Data"]),
            &rec(0x0059, &u16s(&[1, 0])),
            &rec(0x005A, &cat(&[&[1, 1], &1u16.to_le_bytes(), &cat(&[&[0x01], &42.0f64.to_le_bytes()])])),
            &rec(0x0017, &cat(&[&u16s(&[3]), &u16s(&[0, 0, 0]), &u16s(&[1, 0xFFFE, 0xFFFE]), &u16s(&[2, 0, 0])])),
            &eof(),
        ]));
        g
    };
    let mut sheet = bof(0x0010);
    if use_name {
        sheet.extend(formula(0, 0, 85.33, &namex(1, 1)));
    }
    sheet.extend(cat(&[&formula(0, 2, 42.0, &ref3d(2, 1, 1)), &eof()]));
    let pos = globals(0).len() as u32;
    compound("Workbook", &cat(&[&globals(pos), &sheet]))
}

fn ftext(wb: &gridcraft_model::Workbook, a1: &str) -> Option<String> {
    wb.sheets[0].cell(at(a1)).and_then(|c| c.formula.as_ref()).map(|f| f.text.clone())
}

fn link_parts(bytes: &[u8]) -> Vec<(String, String)> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut out = Vec::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let name = f.name().map(|n| n.to_string()).unwrap_or_default();
        if name.starts_with("xl/externalLinks/") {
            let mut s = String::new();
            std::io::Read::read_to_string(&mut f, &mut s).unwrap();
            out.push((name, s));
        }
    }
    out
}

#[test]
fn encoded_path_names_only_link_is_a_workbook_link() {
    for (path, piece) in PATHS {
        let (wb, report) = read_xls(&file(path, &[doc_name("Rate")], true)).unwrap();
        assert!(!report.warnings.iter().any(|w| w == DDE_WARNING), "{path:?}: {:?}", report.warnings);
        assert_eq!(ftext(&wb, "A1").as_deref(), Some("[1]!Rate"), "{path:?}: {:?}", report.warnings);
        assert_eq!(ftext(&wb, "C1").as_deref(), Some("[2]Data!B2"), "{path:?}");
        assert_eq!(wb.sheets[0].value(at("A1")), Value::Number(85.33), "{path:?}");
        assert_eq!(wb.sheets[0].value(at("C1")), Value::Number(42.0), "{path:?}");
        assert_eq!(wb.external_books.len(), 2, "{path:?}: {:?}", wb.external_books);
        assert_eq!(wb.external_books[1].sheet_index("Data"), Some(0), "{path:?}");

        let saved = write_xlsx(&wb).unwrap();
        let parts = link_parts(&saved);
        assert!(!parts.iter().any(|(_, s)| s.contains("<ddeLink") || s.contains("<oleLink")), "{path:?}: {parts:?}");
        let books: Vec<_> = parts.iter().filter(|(n, s)| !n.contains("_rels") && s.contains("<externalBook")).collect();
        assert_eq!(books.len(), 2, "{path:?}: {parts:?}");
        assert!(parts.iter().any(|(_, s)| s.contains(r#"<definedName name="Rate""#)), "{path:?}: {parts:?}");
        assert!(parts.iter().any(|(n, s)| n.contains("_rels") && s.contains("Book.xls") && s.contains(piece)), "{path:?}: {parts:?}");

        let (back, report) = read_xlsx(&saved).unwrap();
        assert_eq!(ftext(&back, "A1").as_deref(), Some("[1]!Rate"), "{path:?}: {:?}", report.warnings);
        assert_eq!(ftext(&back, "C1").as_deref(), Some("[2]Data!B2"), "{path:?}");
        assert_eq!(back.sheets[0].value(at("C1")), Value::Number(42.0), "{path:?}");
    }
}

/// A names-only link no formula uses, with no EXTERNNAME at all: kept in its place, no DDE
/// warning, the link after it stays `[2]`.
#[test]
fn encoded_path_link_without_names_keeps_its_place() {
    for (path, _) in PATHS {
        let (wb, report) = read_xls(&file(path, &[], false)).unwrap();
        assert!(!report.warnings.iter().any(|w| w == DDE_WARNING), "{path:?}: {:?}", report.warnings);
        assert_eq!(ftext(&wb, "C1").as_deref(), Some("[2]Data!B2"), "{path:?}: {:?}", report.warnings);
        assert_eq!(wb.sheets[0].value(at("C1")), Value::Number(42.0));
        let saved = write_xlsx(&wb).unwrap();
        assert!(!link_parts(&saved).iter().any(|(_, s)| s.contains("<ddeLink")), "{path:?}");
        let (back, _) = read_xlsx(&saved).unwrap();
        assert_eq!(ftext(&back, "C1").as_deref(), Some("[2]Data!B2"), "{path:?}");
    }
}

/// Guard: a plain `service \x03 topic` path is still a DDE source.
#[test]
fn plain_service_topic_path_is_still_a_dde_link() {
    let (wb, report) = read_xls(&file("REUTER\x03IDN", &[dde_item("ENE")], true)).unwrap();
    assert!(!report.warnings.iter().any(|w| w == DDE_WARNING), "{:?}", report.warnings);
    assert_eq!(ftext(&wb, "A1").as_deref(), Some("[1]!ENE"));
    assert!(link_parts(&write_xlsx(&wb).unwrap()).iter().any(|(_, s)| s.contains(r#"<ddeLink ddeService="REUTER" ddeTopic="IDN""#)));
}
