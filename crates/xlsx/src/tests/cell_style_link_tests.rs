//! Cells keep the named cell style they are based on (Home > Cell Styles): a cell format's
//! `xfId` (ECMA-376 Part 1 §18.8.45 `xf`, inside `cellXfs`) points at a `cellStyleXfs` entry,
//! which `cellStyles/cellStyle` (§18.8.7) names. The link survives open + save, is read into
//! `Style::cell_style`, and the saved `xfId` points at the style of the same name.
//! Packages are built in code.

use std::io::Read;

use gridcraft_core::CellRef;
use gridcraft_model::{Style, Workbook};

use super::make_zip;
use crate::xml::{self, El};
use crate::{read_xlsx, write_xlsx};

const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const CT: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml";

/// cellStyleXfs: 0 Normal; 1 Heading 1 (bold 15 pt); 2 Good (green fill); 3 unnamed (no cellStyle).
/// cellXfs: 0 Normal; 1 Heading 1; 2 Good; 3 Heading 1 + red fill (direct formatting on top);
/// 4 xfId 3 (a style XF no cellStyle names: Normal); cellStyles lists Good before Heading 1.
const STYLES: &str = r#"<?xml version="1.0"?><styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="2"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="15"/><name val="Calibri"/></font></fonts><fills count="4"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FFC6EFCE"/></patternFill></fill><fill><patternFill patternType="solid"><fgColor rgb="FFFF0000"/></patternFill></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="4"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/><xf numFmtId="0" fontId="1" fillId="0" borderId="0"/><xf numFmtId="0" fontId="0" fillId="2" borderId="0"/><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="5"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="1" fillId="0" borderId="0" xfId="1"/><xf numFmtId="0" fontId="0" fillId="2" borderId="0" xfId="2"/><xf numFmtId="0" fontId="1" fillId="3" borderId="0" xfId="1" applyFill="1"/><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="3"/></cellXfs><cellStyles count="3"><cellStyle name="Normal" xfId="0" builtinId="0"/><cellStyle name="Good" xfId="2" builtinId="26"/><cellStyle name="Heading 1" xfId="1" builtinId="16"/></cellStyles></styleSheet>"#;

fn rels(items: &[(&str, &str, &str)]) -> String {
    let mut s = String::from(r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#);
    for (id, ty, target) in items {
        s.push_str(&format!(r#"<Relationship Id="{id}" Type="{NS_R}/{ty}" Target="{target}"/>"#));
    }
    s.push_str("</Relationships>");
    s
}

/// A1..A5 hold text in cellXfs 0..4 (see `STYLES`).
fn package() -> Vec<u8> {
    let types = format!(
        r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.xml" ContentType="{CT}.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="{CT}.worksheet+xml"/><Override PartName="/xl/styles.xml" ContentType="{CT}.styles+xml"/></Types>"#
    );
    let workbook = format!(
        r#"<?xml version="1.0"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    );
    let cell = |r: &str, s: u32, t: &str| format!(r#"<row r="{0}"><c r="A{0}" s="{s}" t="inlineStr"><is><t>{t}</t></is></c></row>"#, r);
    let sheet = format!(
        r#"<?xml version="1.0"?><worksheet xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheetData>{}{}{}{}{}</sheetData></worksheet>"#,
        cell("1", 0, "normal"),
        cell("2", 1, "heading"),
        cell("3", 2, "good"),
        cell("4", 3, "heading, red fill on top"),
        cell("5", 4, "points at a style with no name"),
    );
    let root_rels = rels(&[("rId1", "officeDocument", "xl/workbook.xml")]);
    let wb_rels = rels(&[("rId1", "worksheet", "worksheets/sheet1.xml"), ("rId2", "styles", "styles.xml")]);
    make_zip(&[
        ("[Content_Types].xml", types.as_bytes()),
        ("_rels/.rels", root_rels.as_bytes()),
        ("xl/workbook.xml", workbook.as_bytes()),
        ("xl/_rels/workbook.xml.rels", wb_rels.as_bytes()),
        ("xl/styles.xml", STYLES.as_bytes()),
        ("xl/worksheets/sheet1.xml", sheet.as_bytes()),
    ])
}

fn part(z: &mut zip::ZipArchive<std::io::Cursor<Vec<u8>>>, name: &str) -> El {
    let mut s = String::new();
    z.by_name(name).unwrap().read_to_string(&mut s).unwrap();
    xml::parse(s.as_bytes()).unwrap()
}

/// Open + save once: the saved package, its sheet root and its styles root.
fn round_trip(pkg: &[u8]) -> (Vec<u8>, El, El) {
    let out = write_xlsx(&read_xlsx(pkg).unwrap().0).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(out.clone())).unwrap();
    let name = z.file_names().filter_map(Result::ok).find(|n| n.starts_with("xl/worksheets/sheet")).unwrap().to_string();
    let (sh, st) = (part(&mut z, &name), part(&mut z, "xl/styles.xml"));
    (out, sh, st)
}

/// The cell style name the saved file gives cell `a1`: its cellXfs entry's `xfId`, looked up in
/// `cellStyles`. `None` when no cellStyle names that style XF.
fn saved_style_name(a1: &str, sheet: &El, styles: &El) -> Option<String> {
    let cell = sheet
        .child("sheetData")
        .expect("sheetData")
        .kids("row")
        .flat_map(|r| r.kids("c"))
        .find(|c| c.attr("r") == Some(a1))
        .unwrap_or_else(|| panic!("no cell {a1}"));
    let s = cell.attr_u32("s").unwrap_or(0) as usize;
    let xfs: Vec<&El> = styles.child("cellXfs").expect("cellXfs").kids("xf").collect();
    let xf = xfs.get(s).unwrap_or_else(|| panic!("{a1}: s={s} out of range"));
    let xf_id = xf.attr_u32("xfId").unwrap_or(0);
    let n_style_xfs = styles.child("cellStyleXfs").expect("cellStyleXfs").kids("xf").count() as u32;
    assert!(xf_id < n_style_xfs, "{a1}: xfId {xf_id} past cellStyleXfs ({n_style_xfs})");
    styles
        .child("cellStyles")
        .expect("cellStyles")
        .kids("cellStyle")
        .find(|c| c.attr_u32("xfId") == Some(xf_id))
        .and_then(|c| c.attr("name"))
        .map(str::to_string)
}

fn style_at(wb: &Workbook, row: u32) -> &Style {
    let sheet = &wb.sheets[0];
    wb.styles.get(sheet.cell(CellRef::new(row, 0)).expect("cell").style)
}

/// (cell, the named style it is based on after open, saved name)
const EXPECTED: [(&str, Option<&str>, &str); 5] = [
    ("A1", None, "Normal"),
    ("A2", Some("Heading 1"), "Heading 1"),
    ("A3", Some("Good"), "Good"),
    ("A4", Some("Heading 1"), "Heading 1"),
    ("A5", None, "Normal"),
];

#[test]
fn cells_read_the_named_style_they_are_based_on() {
    let (wb, _) = read_xlsx(&package()).unwrap();
    for (row, (a1, name, _)) in EXPECTED.iter().enumerate() {
        assert_eq!(style_at(&wb, row as u32).cell_style.as_deref(), *name, "{a1}");
    }
    // Direct formatting on top of the style is kept as before.
    assert!(style_at(&wb, 3).font.bold, "A4 keeps Heading 1's bold font");
    assert_ne!(style_at(&wb, 3).fill, style_at(&wb, 1).fill, "A4 keeps its own red fill");
}

#[test]
fn cell_style_links_survive_a_round_trip() {
    let (_, sheet, styles) = round_trip(&package());
    for (a1, _, saved) in EXPECTED {
        assert_eq!(saved_style_name(a1, &sheet, &styles).as_deref(), Some(saved), "{a1}");
    }
}

#[test]
fn cell_style_links_are_stable_over_a_second_save() {
    let (once, _, _) = round_trip(&package());
    let (_, sheet, styles) = round_trip(&once);
    for (a1, _, saved) in EXPECTED {
        assert_eq!(saved_style_name(a1, &sheet, &styles).as_deref(), Some(saved), "{a1}");
    }
}

#[test]
fn same_look_different_style_stays_two_formats() {
    // A cell styled Good and a cell with the identical fill typed by hand: two cell formats,
    // because only one of them is based on Good.
    let (mut wb, _) = read_xlsx(&package()).unwrap();
    let good = style_at(&wb, 2).clone();
    let by_hand = Style { cell_style: None, ..good.clone() };
    let id = wb.styles.intern(by_hand);
    wb.sheet_mut(0).unwrap().set_style(CellRef::new(5, 0), id);
    let out = write_xlsx(&wb).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(out)).unwrap();
    let name = z.file_names().filter_map(Result::ok).find(|n| n.starts_with("xl/worksheets/sheet")).unwrap().to_string();
    let (sheet, styles) = (part(&mut z, &name), part(&mut z, "xl/styles.xml"));
    assert_eq!(saved_style_name("A3", &sheet, &styles).as_deref(), Some("Good"));
    assert_eq!(saved_style_name("A6", &sheet, &styles).as_deref(), Some("Normal"));
}

#[test]
fn unknown_style_name_saves_as_normal() {
    // A link to a name the workbook has no cell style for (e.g. the style was deleted) saves
    // with xfId 0 instead of pointing past cellStyleXfs.
    let (mut wb, _) = read_xlsx(&package()).unwrap();
    let st = Style { cell_style: Some("No Such Style".into()), ..Style::default() };
    let id = wb.styles.intern(st);
    wb.sheet_mut(0).unwrap().set_style(CellRef::new(5, 0), id);
    let out = write_xlsx(&wb).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(out)).unwrap();
    let name = z.file_names().filter_map(Result::ok).find(|n| n.starts_with("xl/worksheets/sheet")).unwrap().to_string();
    let (sheet, styles) = (part(&mut z, &name), part(&mut z, "xl/styles.xml"));
    assert_eq!(saved_style_name("A6", &sheet, &styles).as_deref(), Some("Normal"));
}
