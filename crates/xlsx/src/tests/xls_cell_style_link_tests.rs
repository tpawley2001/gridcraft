//! Legacy `.xls` (BIFF8): a cell XF's ixfParent ([MS-XLS] 2.4.353, bits 4-15 of the third u16)
//! names the style XF it is based on; with a Style record (2.4.269) naming that XF, the cell keeps
//! the named cell style (`Style::cell_style`), also after saving as `.xlsx`. Every workbook is
//! assembled here from the [MS-XLS] structures; no Excel-produced file is used.

use super::xls_style_tests::{CELL, STYLE, default_fonts, number, plain, rec, style_at, u16s, workbook, xf};
use super::xls_tests::compound;
use crate::{read_xls, read_xlsx, write_xlsx};

/// A cell XF (locked, fStyle = 0) whose ixfParent is `parent`.
fn cell_with_parent(parent: u16) -> u16 {
    CELL | (parent << 4)
}

fn builtin_style(ixf: u16, id: u8) -> Vec<u8> {
    rec(0x0293, &[&u16s(&[0x8000 | ixf])[..], &[id, 0xFF][..]].concat())
}

fn user_style(ixf: u16, name: &str) -> Vec<u8> {
    rec(0x0293, &[&u16s(&[ixf, name.len() as u16])[..], &[0u8][..], name.as_bytes()].concat())
}

fn book() -> Vec<u8> {
    let mut f = default_fonts();
    // XF 0: Normal; XF 1: the user style "Fancy"; XF 2: built-in Heading 1 (16).
    f.push(xf(0, 0, STYLE, plain()));
    f.push(xf(1, 0, STYLE, plain()));
    f.push(xf(1, 0, STYLE, plain()));
    // XF 3..6: cell XFs based on Normal, Fancy, Heading 1 and (wrongly) on cell XF 3.
    f.push(xf(0, 0, cell_with_parent(0), plain()));
    f.push(xf(1, 0, cell_with_parent(1), plain()));
    f.push(xf(1, 0, cell_with_parent(2), plain()));
    f.push(xf(1, 0, cell_with_parent(3), plain()));
    // XF 7: the built-in Comma style (3), which no cell uses.
    f.push(xf(0, 0, STYLE, plain()));
    // XF 8: parent 0xFFF (no parent); XF 9: parent 900, past the end.
    f.push(xf(1, 0, cell_with_parent(0x0FFF), plain()));
    f.push(xf(1, 0, cell_with_parent(900), plain()));
    f.push(builtin_style(0, 0));
    f.push(user_style(1, "Fancy"));
    f.push(builtin_style(2, 16));
    f.push(builtin_style(7, 3));
    let cells = [number(0, 0, 3, 1.0), number(1, 0, 4, 2.0), number(2, 0, 5, 3.0), number(3, 0, 6, 4.0), number(4, 0, 8, 5.0), number(5, 0, 9, 6.0)];
    compound("Workbook", &workbook(&f, &cells))
}

const EXPECTED: [(&str, Option<&str>); 6] =
    [("A1", None), ("A2", Some("Fancy")), ("A3", Some("Heading 1")), ("A4", None), ("A5", None), ("A6", None)];

#[test]
fn xls_cells_keep_the_named_style_their_xf_is_based_on() {
    let (wb, _) = read_xls(&book()).unwrap();
    for (a1, want) in EXPECTED {
        assert_eq!(style_at(&wb, a1).cell_style.as_deref(), want, "{a1}");
    }
}

#[test]
fn only_linked_builtin_styles_join_the_workbook_styles() {
    let (wb, _) = read_xls(&book()).unwrap();
    let mut names: Vec<&str> = wb.cell_styles.iter().map(|(n, _)| n.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["Fancy", "Heading 1"], "Comma is not linked by any cell, so it stays out");
}

#[test]
fn xls_cell_style_links_survive_saving_as_xlsx() {
    let (wb, _) = read_xls(&book()).unwrap();
    let (back, _) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    for (a1, want) in EXPECTED {
        assert_eq!(style_at(&back, a1).cell_style.as_deref(), want, "{a1} after .xlsx save");
    }
    let names: Vec<&str> = back.cell_styles.iter().map(|(n, _)| n.as_str()).collect();
    assert!(names.contains(&"Heading 1") && names.contains(&"Fancy"), "{names:?}");
}
