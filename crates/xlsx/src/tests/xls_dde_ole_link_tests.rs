//! `.xls` links to other programs ([MS-XLS] SupBook 2.4.271 whose virtPath is `service \x03 topic`
//! (DDE) or `progId \x03 path` (OLE), with EXTERNNAME 2.4.105 items whose body is an
//! ExternOleDdeLink 2.5.107 or ExternDdeLinkNoOper 2.5.105): formulas keep their text as
//! `[n]!Item` with their saved results, the link is kept on Save As `.xlsx` as an `externalLink`
//! part holding a `ddeLink` (ECMA-376 Part 1 §18.14.4) or `oleLink` (§18.14.11), and the links
//! after it keep their positions. The linked program or file is never contacted.
use gridcraft_core::{Array, CellError, CellRef, Value};

use super::xls_tests::{bof, cat, cell, compound, eof, rec, u16s, xlstr};
use crate::{read_xls, read_xlsx, write_xlsx};

const DDE_WARNING: &str = "links to other programs (DDE or OLE) were not read; formulas using them keep their saved values";

fn at(a: &str) -> CellRef {
    CellRef::parse(a).unwrap()
}

/// SupBook with an 8-bit `path` and sheet names (none for a DDE/OLE source).
fn supbook(path: &str, sheets: &[&str]) -> Vec<u8> {
    let mut p = cat(&[&u16s(&[sheets.len() as u16, path.len() as u16]), &[0], path.as_bytes()]);
    for s in sheets {
        p.extend(xlstr(s));
    }
    rec(0x01AE, &p)
}

/// ShortXLUnicodeString, 8-bit.
fn short_str(s: &str) -> Vec<u8> {
    cat(&[&[s.len() as u8, 0], s.as_bytes()])
}

const ADVISE: u16 = 0x0002;
const PICT: u16 = 0x0004;
const OLE: u16 = 0x0008;
const OLE_LINK: u16 = 0x0010;

/// EXTERNNAME with an ExternOleDdeLink body: flags, lStgName, linkName, then the MOper bytes
/// (empty = no saved values).
fn dde_item(flags: u16, stg: u32, name: &str, moper: &[u8]) -> Vec<u8> {
    rec(0x0023, &cat(&[&flags.to_le_bytes(), &stg.to_le_bytes(), &short_str(name), moper]))
}

/// EXTERNNAME with an ExternDdeLinkNoOper body (fOle = 1): reserved, `StdDocumentName`.
fn std_document_name() -> Vec<u8> {
    rec(0x0023, &cat(&[&OLE.to_le_bytes(), &[0; 4], &short_str("StdDocumentName")]))
}

/// MOper: colLast, rowLast, then the SerAr values row-major.
fn moper(rows: u16, cols: u8, values: &[Vec<u8>]) -> Vec<u8> {
    cat(&[&[cols - 1], &(rows - 1).to_le_bytes(), &values.concat()])
}

fn ser_num(x: f64) -> Vec<u8> {
    cat(&[&[0x01], &x.to_le_bytes()])
}
fn ser_str(s: &str) -> Vec<u8> {
    cat(&[&[0x02], &xlstr(s)])
}
fn ser_bool(b: bool) -> Vec<u8> {
    cat(&[&[0x04, u8::from(b)], &[0; 7]])
}
fn ser_err(e: u8) -> Vec<u8> {
    cat(&[&[0x10, e], &[0; 7]])
}

/// PtgNameX, value class: XTI index and 1-based EXTERNNAME index.
fn namex(ixti: u16, index: u32) -> Vec<u8> {
    cat(&[&[0x59], &ixti.to_le_bytes(), &index.to_le_bytes()])
}

/// PtgRef3d (reference class), relative row and column.
fn ref3d(ixti: u16, r: u16, c: u16) -> Vec<u8> {
    cat(&[&[0x3A], &u16s(&[ixti, r, c | 0xC000])])
}

/// FORMULA record with a numeric cached result.
fn formula(r: u16, c: u16, cached: f64, rgce: &[u8]) -> Vec<u8> {
    rec(0x0006, &cat(&[&cell(r, c, 0), &cached.to_le_bytes(), &[0; 6], &(rgce.len() as u16).to_le_bytes(), rgce]))
}

/// Workbook with SupBooks 0 = this workbook, 1 = `link` + its `items`, 2 = `other.xls` (sheet
/// Data, B2 cached as 42). XTI 0 = Sheet1, 1 = the link (workbook level), 2 = [other]Data.
/// Sheet1: A1 = item 1 (saved 85.33), B1 = item 2 (saved 1), C1 = [other]Data!B2 (saved 42).
fn file(link: &str, items: &[Vec<u8>]) -> Vec<u8> {
    let globals = |pos: u32| {
        let mut g = cat(&[
            &bof(0x0005),
            &rec(0x0085, &cat(&[&pos.to_le_bytes(), &[0, 0, 6, 0], b"Sheet1"])),
            &rec(0x01AE, &u16s(&[1, 0x0401])),
            &supbook(link, &[]),
        ]);
        for i in items {
            g.extend_from_slice(i);
        }
        g.extend(cat(&[
            &supbook("other.xls", &["Data"]),
            &rec(0x0059, &u16s(&[1, 0])),
            &rec(0x005A, &cat(&[&[1, 1], &1u16.to_le_bytes(), &ser_num(42.0)])),
            &rec(0x0017, &cat(&[&u16s(&[3]), &u16s(&[0, 0, 0]), &u16s(&[1, 0xFFFE, 0xFFFE]), &u16s(&[2, 0, 0])])),
            &eof(),
        ]));
        g
    };
    let sheet =
        cat(&[&bof(0x0010), &formula(0, 0, 85.33, &namex(1, 1)), &formula(0, 1, 1.0, &namex(1, 2)), &formula(0, 2, 42.0, &ref3d(2, 1, 1)), &eof()]);
    let pos = globals(0).len() as u32;
    compound("Workbook", &cat(&[&globals(pos), &sheet]))
}

/// `REUTER|IDN`: ENE (automatic, one number), Bid (automatic, 1 x 2: 1 and "x"), StdDocumentName
/// (fOle, no values), Flags (manual, picture format, 2 x 2: TRUE, #N/A, -2.5, "").
fn dde_file() -> Vec<u8> {
    file(
        "REUTER\x03IDN",
        &[
            dde_item(ADVISE, 0, "ENE", &moper(1, 1, &[ser_num(85.33)])),
            dde_item(ADVISE, 0, "Bid", &moper(1, 2, &[ser_num(1.0), ser_str("x")])),
            std_document_name(),
            dde_item(PICT, 0, "Flags", &moper(2, 2, &[ser_bool(true), ser_err(0x2A), ser_num(-2.5), ser_str("")])),
        ],
    )
}

fn ftext(wb: &gridcraft_model::Workbook, a1: &str) -> Option<String> {
    wb.sheets[0].cell(at(a1)).and_then(|c| c.formula.as_ref()).map(|f| f.text.clone())
}

fn parts(bytes: &[u8]) -> Vec<(String, String)> {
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

fn part_with<'a>(parts: &'a [(String, String)], needle: &str) -> &'a (String, String) {
    parts.iter().find(|(n, s)| !n.contains("_rels") && s.contains(needle)).unwrap_or_else(|| panic!("no part with {needle}: {parts:?}"))
}

#[test]
fn dde_formulas_keep_their_text_results_and_the_links_after_them() {
    let (wb, report) = read_xls(&dde_file()).unwrap();
    assert!(!report.warnings.iter().any(|w| w == DDE_WARNING), "{:?}", report.warnings);
    assert_eq!(ftext(&wb, "A1").as_deref(), Some("[1]!ENE"), "{:?}", report.warnings);
    assert_eq!(ftext(&wb, "B1").as_deref(), Some("[1]!Bid"));
    assert_eq!(ftext(&wb, "C1").as_deref(), Some("[2]Data!B2"));
    assert_eq!(wb.sheets[0].value(at("A1")), Value::Number(85.33));
    assert_eq!(wb.sheets[0].value(at("C1")), Value::Number(42.0));
    let books = &wb.external_books;
    assert_eq!(books.len(), 2, "{books:?}");
    assert!(books[0].opaque);
    assert_eq!(books[0].item("ENE"), Some(&Value::Number(85.33)));
    assert_eq!(books[1].sheet_index("Data"), Some(0));
}

#[test]
fn dde_link_saves_as_a_dde_link_part_with_its_items_and_values() {
    let (wb, _) = read_xls(&dde_file()).unwrap();
    let saved = write_xlsx(&wb).unwrap();
    let parts = parts(&saved);
    let (_, dde) = part_with(&parts, "<ddeLink");
    assert!(dde.contains(r#"ddeService="REUTER""#) && dde.contains(r#"ddeTopic="IDN""#), "{dde}");
    assert!(dde.contains(r#"<ddeItem name="ENE" advise="1"><values><value><val>85.33</val></value></values></ddeItem>"#), "{dde}");
    assert!(dde.contains(r#"<ddeItem name="Bid" advise="1"><values rows="1" cols="2"><value><val>1</val></value><value t="str"><val>x</val></value></values></ddeItem>"#), "{dde}");
    assert!(dde.contains(r#"<ddeItem name="StdDocumentName" ole="1"/>"#), "{dde}");
    assert!(dde.contains(r#"<ddeItem name="Flags" preferPic="1"><values rows="2" cols="2">"#), "{dde}");
    assert!(
        dde.contains(
            r#"<value t="b"><val>1</val></value><value t="e"><val>#N/A</val></value><value><val>-2.5</val></value><value t="str"><val></val></value>"#
        ),
        "{dde}"
    );
    // The workbook link after it is still written, as the second link.
    part_with(&parts, "<externalBook");
}

#[test]
fn saved_dde_link_reads_back_and_formulas_still_use_it() {
    let (wb, _) = read_xls(&dde_file()).unwrap();
    let (back, report) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    assert_eq!(ftext(&back, "A1").as_deref(), Some("[1]!ENE"), "{:?}", report.warnings);
    assert_eq!(ftext(&back, "C1").as_deref(), Some("[2]Data!B2"));
    let books = &back.external_books;
    assert_eq!(books.len(), 2, "{books:?}");
    assert!(books[0].opaque);
    let bid = Value::from(Array::new(1, 2, vec![Value::Number(1.0), Value::text("x")]).unwrap());
    assert_eq!(books[0].item("ENE"), Some(&Value::Number(85.33)));
    assert_eq!(books[0].item("Bid"), Some(&bid));
    let flags = Value::from(Array::new(2, 2, vec![Value::Bool(true), Value::Error(CellError::NA), Value::Number(-2.5), Value::text("")]).unwrap());
    assert_eq!(books[0].item("Flags"), Some(&flags));
    assert_eq!(books[1].sheet_index("Data"), Some(0));
    assert_eq!(back.sheets[0].value(at("A1")), Value::Number(85.33));
}

#[test]
fn ole_link_saves_as_an_ole_link_part_with_an_external_relationship() {
    let file =
        file("Word.Document.8\x03C:\\docs\\memo.doc", &[dde_item(ADVISE | OLE_LINK, 1, "!OLE_LINK1", &[]), dde_item(OLE_LINK, 2, "!OLE_LINK2", &[])]);
    let (wb, report) = read_xls(&file).unwrap();
    assert!(!report.warnings.iter().any(|w| w == DDE_WARNING), "{:?}", report.warnings);
    let a1 = ftext(&wb, "A1").unwrap_or_default();
    assert!(a1.starts_with("[1]!") && a1.contains("!OLE_LINK1"), "{a1}");
    assert_eq!(ftext(&wb, "C1").as_deref(), Some("[2]Data!B2"));
    assert_eq!(wb.sheets[0].value(at("A1")), Value::Number(85.33));
    let saved = write_xlsx(&wb).unwrap();
    let parts = parts(&saved);
    let (name, ole) = part_with(&parts, "<oleLink");
    assert!(ole.contains(r#"progId="Word.Document.8""#), "{ole}");
    assert!(ole.contains(r#"<oleItem name="!OLE_LINK1" advise="1"/>"#), "{ole}");
    assert!(ole.contains(r#"<oleItem name="!OLE_LINK2"/>"#), "{ole}");
    let rels_name = format!("xl/externalLinks/_rels/{}.rels", name.rsplit('/').next().unwrap());
    let (_, rels) = parts.iter().find(|(n, _)| *n == rels_name).unwrap_or_else(|| panic!("{rels_name} missing: {parts:?}"));
    assert!(rels.contains(r#"/relationships/oleObject""#) && rels.contains(r#"TargetMode="External""#), "{rels}");
    assert!(rels.contains("memo.doc"), "{rels}");
    let (back, _) = read_xlsx(&saved).unwrap();
    assert_eq!(back.external_books.len(), 2);
    assert!(back.external_books[0].opaque);
    assert_eq!(back.sheets[0].value(at("A1")), Value::Number(85.33));
}

/// Guard: a DDE source Excel can't hold (empty service; or service + topic over Office's 255
/// limit) is still dropped with the existing warning, writes no `ddeLink`, and the cells keep
/// their saved values.
#[test]
fn dde_sources_outside_office_limits_are_still_dropped() {
    let long = format!("SVC\x03{}", "T".repeat(260));
    for link in ["\x03IDN", long.as_str()] {
        let (wb, report) = read_xls(&file(link, &[dde_item(ADVISE, 0, "ENE", &moper(1, 1, &[ser_num(85.33)]))])).unwrap();
        assert!(report.warnings.iter().any(|w| w == DDE_WARNING), "{link:?}: {:?}", report.warnings);
        assert_eq!(wb.sheets[0].value(at("A1")), Value::Number(85.33));
        let parts = parts(&write_xlsx(&wb).unwrap());
        assert!(!parts.iter().any(|(_, s)| s.contains("<ddeLink")), "{link:?}: {parts:?}");
    }
}

/// Guard: an item whose MOper is cut short keeps the item (no values) instead of failing the file.
#[test]
fn a_truncated_saved_value_keeps_the_item_without_values() {
    let cut = &moper(1, 2, &[ser_num(1.0), ser_num(2.0)])[..12];
    let (wb, _) = read_xls(&file("REUTER\x03IDN", &[dde_item(ADVISE, 0, "ENE", cut), dde_item(ADVISE, 0, "Bid", &[])])).unwrap();
    assert_eq!(ftext(&wb, "A1").as_deref(), Some("[1]!ENE"));
    assert_eq!(wb.sheets[0].value(at("A1")), Value::Number(85.33));
    let parts = parts(&write_xlsx(&wb).unwrap());
    let (_, dde) = part_with(&parts, "<ddeLink");
    assert!(dde.contains(r#"<ddeItem name="Bid" advise="1"/>"#), "{dde}");
}

/// `REUTER|IDN` whose first two items differ only in letter case (`DGATE.SON` = 5, `dgate.SON` = 7),
/// then `Other` = 1. A1 uses item 1 and B1 item 2.
fn case_duplicate_file() -> Vec<u8> {
    file(
        "REUTER\x03IDN",
        &[
            dde_item(ADVISE, 0, "DGATE.SON", &moper(1, 1, &[ser_num(5.0)])),
            dde_item(ADVISE, 0, "dgate.SON", &moper(1, 1, &[ser_num(7.0)])),
            dde_item(ADVISE, 0, "Other", &moper(1, 1, &[ser_num(1.0)])),
        ],
    )
}

/// Excel repairs a file whose `ddeLink` has two items with the same name ignoring case
/// (measured): only the first of them is saved, with its own values.
#[test]
fn case_duplicate_dde_items_save_only_the_first() {
    let (wb, report) = read_xls(&case_duplicate_file()).unwrap();
    assert_eq!(ftext(&wb, "A1").as_deref(), Some("[1]!DGATE.SON"), "{:?}", report.warnings);
    assert_eq!(ftext(&wb, "B1").as_deref(), Some("[1]!dgate.SON"));
    let saved = write_xlsx(&wb).unwrap();
    let parts = parts(&saved);
    let (_, dde) = part_with(&parts, "<ddeLink");
    assert_eq!(dde.matches("<ddeItem ").count(), 2, "{dde}");
    assert!(dde.contains(r#"<ddeItem name="DGATE.SON" advise="1"><values><value><val>5</val></value></values></ddeItem>"#), "{dde}");
    assert!(!dde.contains(r#"name="dgate.SON""#), "{dde}");
    assert!(dde.contains(r#"<ddeItem name="Other" advise="1">"#), "{dde}");
}

/// Formulas keep the item name as written: Excel matches `[1]!dgate.SON` to `DGATE.SON`.
#[test]
fn case_duplicate_dde_formulas_keep_their_text_after_save() {
    let (wb, _) = read_xls(&case_duplicate_file()).unwrap();
    let (back, report) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    assert_eq!(ftext(&back, "A1").as_deref(), Some("[1]!DGATE.SON"), "{:?}", report.warnings);
    assert_eq!(ftext(&back, "B1").as_deref(), Some("[1]!dgate.SON"));
    assert_eq!(back.sheets[0].value(at("B1")), Value::Number(1.0));
    assert_eq!(ftext(&back, "C1").as_deref(), Some("[2]Data!B2"));
    assert!(back.external_books[0].opaque);
}
