//! `.xlsb` import: rich-text runs. A RichStr ([MS-XLSB] 2.5.122) with fRichStr carries StrRun entries
//! (`ich` = first UTF-16 unit of the run, `ifnt` = index into the styles part's BrtFont list), in
//! shared strings (BrtSSTItem) and in inline rich cells (BrtCellRichSt). Excel shows those pieces
//! of the cell's text in their own font and keeps them when it saves the file as `.xlsx`.

use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Run, Workbook};

use super::make_zip;
use super::xlsb_cell_style_tests::styles_part;
use super::xlsb_tests::{RELS, ROOT, TYPES, book, record, row, wide, worksheet};
use crate::{read_xlsb, read_xlsx, write_xlsx};

/// A RichStr: flags (fRichStr when there are runs), the text, then dwSizeStrRun and the StrRuns.
fn rich_str(text: &str, runs: &[(u16, u16)]) -> Vec<u8> {
    let mut out = vec![u8::from(!runs.is_empty())];
    out.extend(wide(text));
    if !runs.is_empty() {
        out.extend((runs.len() as u32).to_le_bytes());
        for (ich, ifnt) in runs {
            out.extend(ich.to_le_bytes());
            out.extend(ifnt.to_le_bytes());
        }
    }
    out
}

fn cell(id: u16, col: u32, value: &[u8]) -> Vec<u8> {
    let mut data = col.to_le_bytes().to_vec();
    data.extend([0; 4]);
    data.extend(value);
    record(id, &data)
}

/// Shared strings `items` go to A1, A2, ... (BrtCellIsst); `inline` strings to B1, B2, ...
/// (BrtCellRichSt). Fonts (styles_part): 0 plain Calibri 11, 1 bold, 2 green.
fn file(items: &[Vec<u8>], inline: &[Vec<u8>]) -> Vec<u8> {
    let n = items.len() as u32;
    let mut strings = record(159, &[n.to_le_bytes(), n.to_le_bytes()].concat());
    for it in items {
        strings.extend(record(19, it));
    }
    strings.extend(record(160, &[]));
    let mut data = Vec::new();
    for r in 0..items.len().max(inline.len()) {
        data.extend(row(r as u32));
        if r < items.len() {
            data.extend(cell(7, 0, &(r as u32).to_le_bytes()));
        }
        if let Some(s) = inline.get(r) {
            data.extend(cell(62, 1, s));
        }
    }
    let rels = RELS.replace(
        "</Relationships>",
        r#"<Relationship Id="styles" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="../text/styles.bin"/></Relationships>"#,
    );
    let types = TYPES.replace("</Types>", r#"<Override PartName="/text/styles.bin" ContentType="application/vnd.ms-excel.styles"/></Types>"#);
    let (book, sheet, two, styles) = (book(false), worksheet(&data, &[]), worksheet(&[], &[]), styles_part(&[], &[]));
    make_zip(&[
        ("[Content_Types].xml", types.as_bytes()),
        ("_rels/.rels", ROOT.as_bytes()),
        ("records/book.bin", &book),
        ("records/_rels/book.bin.rels", rels.as_bytes()),
        ("data/one.bin", &sheet),
        ("data/two.bin", &two),
        ("text/strings.bin", &strings),
        ("text/styles.bin", &styles),
    ])
}

fn runs(wb: &Workbook, row: u32, col: u32) -> Option<Vec<Run>> {
    wb.sheets[0].cell_runs.get(&CellRef::new(row, col)).cloned()
}

fn lens(r: &[Run]) -> Vec<u32> {
    r.iter().map(|r| r.len).collect()
}

fn value(wb: &Workbook, row: u32, col: u32) -> Value {
    wb.sheets[0].cell(CellRef::new(row, col)).map(|c| c.value.clone()).unwrap_or(Value::Empty)
}

#[test]
fn xlsb_shared_string_runs_open_as_cell_runs() {
    let (wb, _) = read_xlsb(&file(&[rich_str("Hello World", &[(0, 0), (6, 1)])], &[])).unwrap();
    assert_eq!(value(&wb, 0, 0), Value::Text("Hello World".into()));
    let r = runs(&wb, 0, 0).expect("A1 keeps its runs");
    assert_eq!(lens(&r), vec![6, 5]);
    assert_ne!(r[0].font.bold, Some(true));
    assert_eq!(r[1].font.bold, Some(true), "font 1 is bold");
    assert_eq!(r[1].font.name.as_deref(), Some("Calibri"));
    assert_eq!(r[1].font.size, Some(11.0));
}

#[test]
fn xlsb_inline_rich_cell_runs_measure_utf8_bytes() {
    // "é😀ab": é = 1 unit / 2 bytes, 😀 = 2 / 4. ich 1 (😀) -> font 2 green, ich 4 (b: units é 0, 😀 1-2, a 3) -> font 1 bold.
    let (wb, _) = read_xlsb(&file(&[rich_str("x", &[])], &[rich_str("é😀ab", &[(1, 2), (4, 1)])])).unwrap();
    let r = runs(&wb, 0, 1).expect("B1 (BrtCellRichSt) keeps its runs");
    assert_eq!(lens(&r), vec![2, 5, 1]);
    assert!(r[1].font.color.is_some(), "font 2's colour is kept");
    assert_eq!(r[2].font.bold, Some(true));
}

#[test]
fn xlsb_bad_runs_are_dropped_and_the_text_kept() {
    let items = [
        rich_str("abcdef", &[(4, 1), (2, 2)]), // not increasing
        rich_str("abcdef", &[(2, 99)]),        // no such font
        rich_str("abc", &[(9, 1)]),            // past the text
        rich_str("plain", &[]),
    ];
    let (wb, _) = read_xlsb(&file(&items, &[])).unwrap();
    for r in 0..4 {
        assert!(runs(&wb, r, 0).is_none_or(|x| x.len() <= 1), "row {r}: no split runs, got {:?}", runs(&wb, r, 0));
    }
    assert_eq!(value(&wb, 0, 0), Value::Text("abcdef".into()));
    assert_eq!(value(&wb, 3, 0), Value::Text("plain".into()));
}

#[test]
fn xlsb_runs_survive_save_as_xlsx() {
    let (wb, _) = read_xlsb(&file(&[rich_str("Hello World", &[(0, 0), (6, 1)])], &[rich_str("abc", &[(1, 1)])])).unwrap();
    let (back, _) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    let r = runs(&back, 0, 0).expect("A1 keeps its runs through .xlsx");
    assert_eq!(lens(&r), vec![6, 5]);
    assert_eq!(r[1].font.bold, Some(true));
    let r = runs(&back, 0, 1).expect("B1 keeps its runs through .xlsx");
    assert_eq!(lens(&r), vec![1, 2]);
    assert_eq!(r[1].font.bold, Some(true));
}
