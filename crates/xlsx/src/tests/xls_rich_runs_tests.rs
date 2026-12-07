//! `.xls` import: rich-text runs. A BIFF8 shared string ([MS-XLS] 2.4.265 SST, 2.5.293
//! XLUnicodeRichExtendedString with fRichSt) and an RString cell record (2.4.218) carry FormatRun
//! entries (2.5.132: `ich` = first UTF-16 unit of the run, `ifnt` = a FontIndex, 2.5.129: below 4 a
//! zero-based Font record index, above 4 one-based, 4 never used). Excel shows those pieces of the
//! cell's text in their own font and keeps them when it saves the file as `.xlsx`.

use super::xls_tests::{bof, cat, cell, compound, eof, rec};
use crate::{read_xls, read_xlsx, write_xlsx};
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Run, Workbook};

/// A BIFF8 Font record ([MS-XLS] 2.4.122): height in twips, italic, colour index, weight, then
/// sss (2 bytes), uls, bFamily, bCharSet and one unused byte (all zero here), and the name.
fn font(twips: u16, italic: bool, icv: u16, bls: u16, name: &str) -> Vec<u8> {
    let grbit: u16 = if italic { 0x0002 } else { 0 };
    let head = cat(&[&twips.to_le_bytes(), &grbit.to_le_bytes(), &icv.to_le_bytes(), &bls.to_le_bytes(), &[0, 0, 0, 0, 0, 0]]);
    rec(0x0031, &cat(&[&head, &[name.len() as u8, 0], name.as_bytes()]))
}

/// The four required fonts (Arial 10), then ifnt 5 = Arial 14 bold red (icv 10), ifnt 6 = Times 10 italic.
fn fonts() -> Vec<u8> {
    let base = font(200, false, 0x7FFF, 400, "Arial");
    cat(&[&base, &base, &base, &base, &font(280, false, 10, 700, "Arial"), &font(200, true, 0x7FFF, 400, "Times New Roman")])
}

/// One shared string: UTF-16 when `wide`, with FormatRun (ich, ifnt) pairs (none = a plain string).
fn sst_item(s: &str, wide: bool, runs: &[(u16, u16)]) -> Vec<u8> {
    let units: Vec<u16> = s.encode_utf16().collect();
    let mut out = (units.len() as u16).to_le_bytes().to_vec();
    out.push(u8::from(wide) | if runs.is_empty() { 0 } else { 0x08 });
    if !runs.is_empty() {
        out.extend_from_slice(&(runs.len() as u16).to_le_bytes());
    }
    for u in &units {
        if wide {
            out.extend_from_slice(&u.to_le_bytes());
        } else {
            out.push(*u as u8);
        }
    }
    for (ich, ifnt) in runs {
        out.extend_from_slice(&ich.to_le_bytes());
        out.extend_from_slice(&ifnt.to_le_bytes());
    }
    out
}

/// An RString cell record ([MS-XLS] 2.4.218): cell, XLUnicodeString (8-bit), then the runs.
fn rstring(r: u16, c: u16, s: &str, runs: &[(u16, u16)]) -> Vec<u8> {
    let mut p = cat(&[&cell(r, c, 0), &(s.len() as u16).to_le_bytes(), &[0], s.as_bytes(), &(runs.len() as u16).to_le_bytes()]);
    for (ich, ifnt) in runs {
        p.extend_from_slice(&ich.to_le_bytes());
        p.extend_from_slice(&ifnt.to_le_bytes());
    }
    rec(0x00D6, &p)
}

/// A one-sheet workbook: column A holds the shared strings in order (LabelSst), then `extra`
/// sheet records.
fn book(items: &[Vec<u8>], extra: &[u8]) -> Vec<u8> {
    let n = items.len() as u32;
    let sst = rec(0x00FC, &cat(&[&n.to_le_bytes(), &n.to_le_bytes(), &items.concat()]));
    let globals = |pos: u32| cat(&[&bof(0x0005), &fonts(), &rec(0x0085, &cat(&[&pos.to_le_bytes(), &[0, 0, 6, 0], b"Sheet1"])), &sst, &eof()]);
    let mut sheet = bof(0x0010);
    for i in 0..items.len() {
        sheet.extend_from_slice(&rec(0x00FD, &cat(&[&cell(i as u16, 0, 0), &(i as u32).to_le_bytes()])));
    }
    sheet.extend_from_slice(extra);
    sheet.extend_from_slice(&eof());
    compound("Workbook", &cat(&[&globals(globals(0).len() as u32), &sheet]))
}

fn runs(wb: &Workbook, a1: &str) -> Option<Vec<Run>> {
    let b = a1.as_bytes();
    let at = CellRef::new(u32::from(b[1] - b'1'), u32::from(b[0] - b'A'));
    wb.sheets[0].cell_runs.get(&at).cloned()
}

fn lens(r: &[Run]) -> Vec<u32> {
    r.iter().map(|r| r.len).collect()
}

/// The run that covers UTF-8 byte offset `at` of the cell's text.
fn run_at(r: &[Run], at: u32) -> &Run {
    let mut end = 0;
    r.iter()
        .find(|r| {
            end += r.len;
            at < end
        })
        .unwrap()
}

fn assert_bold_red_14(r: &Run, what: &str) {
    assert_eq!(r.font.bold, Some(true), "{what}: bold");
    assert_eq!(r.font.size, Some(14.0), "{what}: 14 pt");
    assert_eq!(r.font.name.as_deref(), Some("Arial"), "{what}: name");
    assert!(r.font.color.is_some(), "{what}: the font's colour (icv 10) is kept");
}

#[test]
fn xls_shared_string_runs_open_as_cell_runs() {
    // "Hello World": the text before the first run keeps the cell's font; ich 6 starts ifnt 5.
    let (wb, _) = read_xls(&book(&[sst_item("Hello World", false, &[(6, 5)])], &[])).unwrap();
    let r = runs(&wb, "A1").expect("A1 keeps its runs");
    assert_eq!(lens(&r), vec![6, 5]);
    assert_ne!(r[0].font.bold, Some(true), "the leading text is not bold");
    assert_bold_red_14(&r[1], "World");
}

#[test]
fn xls_run_offsets_are_utf16_units_and_runs_measure_utf8_bytes() {
    // "é€x😀y": é = 1 unit / 2 bytes, € = 1 / 3, x = 1 / 1, 😀 = 2 / 4, y = 1 / 1.
    // ich 2 (at x) -> ifnt 6 italic; ich 3 (at 😀) -> ifnt 5; ich 5 (at y) -> ifnt 0 (default).
    let (wb, _) = read_xls(&book(&[sst_item("é€x😀y", true, &[(2, 6), (3, 5), (5, 0)])], &[])).unwrap();
    let r = runs(&wb, "A1").expect("A1 keeps its runs");
    assert_eq!(lens(&r), vec![5, 1, 4, 1]);
    assert_eq!(r[1].font.italic, Some(true));
    assert_eq!(r[1].font.name.as_deref(), Some("Times New Roman"));
    assert_bold_red_14(&r[2], "emoji");
    assert_ne!(r[3].font.bold, Some(true), "ifnt 0 is the default font, not bold");
}

#[test]
fn xls_font_index_skips_four() {
    // ifnt 1 is the second Font record (zero-based below 4); ifnt 5 the fifth (one-based above 4).
    let (wb, _) = read_xls(&book(&[sst_item("abcd", false, &[(1, 1), (2, 5)])], &[])).unwrap();
    let r = runs(&wb, "A1").expect("A1 keeps its runs");
    assert_eq!(lens(&r), vec![1, 1, 2]);
    assert_ne!(r[1].font.bold, Some(true), "font 1 here is plain Arial 10 (the test's records)");
    assert_eq!(r[1].font.size.unwrap_or(10.0), 10.0);
    assert_bold_red_14(&r[2], "ifnt 5");
}

#[test]
fn xls_bad_runs_are_ignored_and_the_text_is_kept() {
    let items = [
        // A run starting at the text's length is undefined and ignored (2.5.132): no runs left.
        sst_item("abc", false, &[(3, 5)]),
        // Not strictly increasing: the runs are dropped, the text stays.
        sst_item("abcdef", false, &[(4, 5), (2, 6)]),
        // A FontIndex of 4 or past the last Font record: the runs are dropped, the text stays.
        sst_item("abcdef", false, &[(2, 4)]),
        sst_item("abcdef", false, &[(2, 99)]),
        // A plain string next to them still has no runs.
        sst_item("plain", false, &[]),
    ];
    let (wb, _) = read_xls(&book(&items, &[])).unwrap();
    for a1 in ["A1", "A2", "A3", "A4", "A5"] {
        assert!(runs(&wb, a1).is_none_or(|r| r.len() <= 1), "{a1}: no split runs, got {:?}", runs(&wb, a1));
    }
    let texts: Vec<Value> = ["A1", "A2", "A5"].iter().map(|a| super::xls_tests::v(&wb, 0, a)).collect();
    assert_eq!(texts, vec![Value::text("abc"), Value::text("abcdef"), Value::text("plain")]);
}

#[test]
fn xls_rstring_cell_runs_open_as_cell_runs() {
    let (wb, _) = read_xls(&book(&[sst_item("x", false, &[])], &rstring(1, 1, "Total due", &[(6, 5)]))).unwrap();
    let r = runs(&wb, "B2").expect("B2 (an RString record) keeps its runs");
    assert_eq!(lens(&r), vec![6, 3]);
    assert_bold_red_14(&r[1], "due");
}

#[test]
fn xls_runs_survive_save_as_xlsx() {
    let (wb, _) = read_xls(&book(&[sst_item("Hello World", false, &[(6, 5)]), sst_item("abc", false, &[(1, 6)])], &[])).unwrap();
    let bytes = write_xlsx(&wb).unwrap();
    let (back, _) = read_xlsx(&bytes).unwrap();
    let r = runs(&back, "A1").expect("A1 keeps its runs through .xlsx");
    assert_eq!(lens(&r), vec![6, 5]);
    assert_bold_red_14(run_at(&r, 6), "World after save");
    let r2 = runs(&back, "A2").expect("A2 keeps its runs through .xlsx");
    assert_eq!(run_at(&r2, 1).font.italic, Some(true));
    assert_eq!(run_at(&r2, 1).font.name.as_deref(), Some("Times New Roman"));
}
