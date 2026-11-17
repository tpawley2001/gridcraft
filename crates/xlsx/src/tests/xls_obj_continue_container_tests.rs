//! `.xls` drawing data in the CONTINUE records after an Obj ([MS-XLS] 2.4.58 Continue, 2.4.181 Obj,
//! 2.4.168 MsoDrawing; [MS-ODRAW] 2.2.14 OfficeArtSpContainer): Excel may write the NEXT shape's
//! OfficeArtSpContainer there, either with its trailing OfficeArtClientTextbox atom left for the
//! MsoDrawing record after that shape's own Obj, or split over several CONTINUE records. The next
//! shape must still open at its anchor.

use gridcraft_model::{ShapeKind, Sheet};

use crate::read_xls;

use super::xls_chart_tests::{bof, cat, cells, eof, obj, rec, u16s};
use super::xls_tests::compound;

const OT_LINE: u16 = 0x0001;
const OT_RECTANGLE: u16 = 0x0002;
const OT_OVAL: u16 = 0x0003;
const OT_TEXT_BOX: u16 = 0x0006;

const SPT_RECTANGLE: u16 = 1;
const SPT_ELLIPSE: u16 = 3;
const SPT_LINE: u16 = 20;
const SPT_TEXT_BOX: u16 = 202;

const F_HAVE_ANCHOR: u32 = 0x0200;
const F_HAVE_SPT: u32 = 0x0800;

const SHAPES_WARNING: &str = "Shapes in .xls files are not imported yet";

const LINE: (u16, u16, u16, u16) = (0, 0, 2, 1);
const BOX: (u16, u16, u16, u16) = (1, 3, 4, 6);
const OVAL: (u16, u16, u16, u16) = (5, 0, 7, 2);
const RECT: (u16, u16, u16, u16) = (6, 3, 8, 5);

fn art(ver: u16, inst: u16, ty: u16, b: &[u8]) -> Vec<u8> {
    cat(&[&u16s(&[ver | (inst << 4), ty]), &(b.len() as u32).to_le_bytes(), b])
}

fn fsp(spt: u16, flags: u32) -> Vec<u8> {
    art(2, spt, 0xF00A, &cat(&[&1025u32.to_le_bytes(), &flags.to_le_bytes()]))
}

fn client_anchor(a: (u16, u16, u16, u16)) -> Vec<u8> {
    art(0, 0, 0xF010, &u16s(&[0, a.0, 0, a.1, 0, a.2, 0, a.3, 0]))
}

/// A top-level shape's OfficeArtSpContainer: shape record, client anchor, client data.
fn sp(spt: u16, a: (u16, u16, u16, u16)) -> Vec<u8> {
    art(15, 0, 0xF004, &cat(&[&fsp(spt, F_HAVE_ANCHOR | F_HAVE_SPT), &client_anchor(a), &art(0, 0, 0xF011, &[])]))
}

/// A text box's OfficeArtSpContainer whose length includes the trailing 8-byte
/// OfficeArtClientTextbox atom (0xF00D, empty body).
fn text_box_sp(a: (u16, u16, u16, u16)) -> Vec<u8> {
    art(15, 0, 0xF004, &cat(&[&fsp(SPT_TEXT_BOX, F_HAVE_ANCHOR | F_HAVE_SPT), &client_anchor(a), &art(0, 0, 0xF011, &[]), &art(0, 0, 0xF00D, &[])]))
}

/// A TxO holding `text` (8-bit characters) with one terminating run: TxO, chars CONTINUE,
/// runs CONTINUE.
fn txo(text: &str) -> Vec<u8> {
    let cch = text.len() as u16;
    let mut t = vec![0u8; 18];
    t[10..12].copy_from_slice(&cch.to_le_bytes());
    t[12..14].copy_from_slice(&16u16.to_le_bytes());
    let mut chars = vec![0u8];
    chars.extend(text.as_bytes());
    let mut runs = vec![0u8; 16];
    runs[8..10].copy_from_slice(&cch.to_le_bytes());
    cat(&[&rec(0x01B6, &t), &rec(0x003C, &chars), &rec(0x003C, &runs)])
}

fn xls(records: &[u8]) -> Vec<u8> {
    let sheet = cat(&[&bof(0x0010), &cells(), records, &eof()]);
    let globals = |pos: u32| cat(&[&bof(0x0005), &rec(0x0085, &cat(&[&pos.to_le_bytes(), &[0, 0, 6, 0], b"Sheet1"])), &eof()]);
    compound("Workbook", &cat(&[&globals(globals(0).len() as u32), &sheet]))
}

fn open(records: &[u8]) -> (Sheet, Vec<String>) {
    let (wb, report) = read_xls(&xls(records)).unwrap();
    (wb.sheet(0).unwrap().clone(), report.warnings.clone())
}

/// The anchor a shape gets when written the ordinary way (its own MsoDrawing record).
fn plain_anchor(records: &[u8], kind: ShapeKind) -> gridcraft_model::Anchor {
    let (sheet, warnings) = open(records);
    sheet.shapes.iter().find(|s| s.kind == kind).unwrap_or_else(|| panic!("plain {kind:?}: {warnings:?}")).anchor.clone()
}

#[test]
fn a_text_box_whose_container_ends_in_the_next_msodrawing_opens() {
    // Line (own MsoDrawing) -> line Obj + CONTINUE holding the text box's SpContainer minus its
    // last 8 bytes (the ClientTextbox atom) -> text box Obj -> MsoDrawing with that atom -> TxO.
    let tb = text_box_sp(BOX);
    let (head, tail) = tb.split_at(tb.len() - 8);
    let records = cat(&[&rec(0x00EC, &sp(SPT_LINE, LINE)), &obj(OT_LINE), &rec(0x003C, head), &obj(OT_TEXT_BOX), &rec(0x00EC, tail), &txo("Note")]);
    let (sheet, warnings) = open(&records);
    assert!(!warnings.iter().any(|w| w.contains(SHAPES_WARNING)), "{warnings:?}");
    assert_eq!(sheet.shapes.len(), 2, "{warnings:?}");
    assert!(sheet.shapes.iter().any(|s| s.kind == ShapeKind::Line), "{:?}", sheet.shapes);
    let text_box = sheet.shapes.iter().find(|s| s.kind == ShapeKind::TextBox).expect("the text box");
    assert_eq!(text_box.text, "Note");
    let plain = cat(&[&rec(0x00EC, &text_box_sp(BOX)), &obj(OT_TEXT_BOX), &txo("Note")]);
    assert_eq!(text_box.anchor, plain_anchor(&plain, ShapeKind::TextBox));
}

#[test]
fn a_shape_container_split_over_two_continues_after_an_obj_opens() {
    // Oval (own MsoDrawing) -> oval Obj + two CONTINUEs that together hold the rectangle's
    // SpContainer -> rectangle Obj.
    let full = sp(SPT_RECTANGLE, RECT);
    let (a, b) = full.split_at(full.len() / 2);
    let records = cat(&[&rec(0x00EC, &sp(SPT_ELLIPSE, OVAL)), &obj(OT_OVAL), &rec(0x003C, a), &rec(0x003C, b), &obj(OT_RECTANGLE)]);
    let (sheet, warnings) = open(&records);
    assert!(!warnings.iter().any(|w| w.contains(SHAPES_WARNING)), "{warnings:?}");
    assert_eq!(sheet.shapes.len(), 2, "{warnings:?}");
    assert!(sheet.shapes.iter().any(|s| s.kind == ShapeKind::Ellipse), "{:?}", sheet.shapes);
    let rect = sheet.shapes.iter().find(|s| s.kind == ShapeKind::Rectangle).expect("the rectangle");
    let plain = cat(&[&rec(0x00EC, &sp(SPT_RECTANGLE, RECT)), &obj(OT_RECTANGLE)]);
    assert_eq!(rect.anchor, plain_anchor(&plain, ShapeKind::Rectangle));
}

#[test]
fn a_container_header_without_a_valid_first_child_is_not_read_as_a_shape() {
    // Guard: a CONTINUE that starts like an SpContainer (huge length) but whose first child is not
    // an OfficeArt record stays part of the Obj; the rectangle opens as before and nothing else.
    let junk = cat(&[&u16s(&[0x000F, 0xF004]), &u32::MAX.to_le_bytes(), &[0u8; 16]]);
    let records = cat(&[&rec(0x00EC, &sp(SPT_RECTANGLE, RECT)), &obj(OT_RECTANGLE), &rec(0x003C, &junk)]);
    let (sheet, warnings) = open(&records);
    assert_eq!(sheet.shapes.len(), 1, "{warnings:?}");
    assert_eq!(sheet.shapes[0].kind, ShapeKind::Rectangle);
}
