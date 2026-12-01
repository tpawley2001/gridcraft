//! BIFF8 .xls chart series whose BRAI references point into another workbook (an external SupBook):
//! they keep their `[n]Sheet!$A$1` reference, as cell formulas do, instead of being dropped with a
//! warning. Every workbook is assembled here byte by byte; no Excel-produced file is used.

use gridcraft_model::{Chart, Workbook};

use super::xls_chart_tests::{bof, cat, chart, eof, obj, rec, u16s};
use super::xls_tests::compound;
use crate::{read_xls, read_xlsx, write_xlsx};

fn xlstr(s: &str) -> Vec<u8> {
    cat(&[&(s.len() as u16).to_le_bytes(), &[0], s.as_bytes()])
}

/// External SupBook: `path` (XLUnicodeStringNoCch, 8-bit) then the sheet names.
fn supbook(path: &str, sheets: &[&str]) -> Vec<u8> {
    let mut p = cat(&[&u16s(&[sheets.len() as u16, path.len() as u16]), &[0], path.as_bytes()]);
    for s in sheets {
        p.extend(xlstr(s));
    }
    rec(0x01AE, &p)
}

fn begin() -> Vec<u8> {
    rec(0x1033, &[])
}

fn end() -> Vec<u8> {
    rec(0x1034, &[])
}

/// PtgArea3d through `ixti`, absolute: rows and columns zero-based.
fn area(ixti: u16, r1: u16, r2: u16, c1: u16, c2: u16) -> Vec<u8> {
    cat(&[&[0x3B], &u16s(&[ixti, r1, r2, c1, c2])])
}

/// PtgRef3d through `ixti`, absolute.
fn cell3d(ixti: u16, r: u16, c: u16) -> Vec<u8> {
    cat(&[&[0x3A], &u16s(&[ixti, r, c])])
}

/// BRAI: `id` (0 name, 1 values, 2 categories) referring to `rgce`.
fn brai(id: u8, rgce: &[u8]) -> Vec<u8> {
    let rt = if rgce.is_empty() { 1 } else { 2 };
    rec(0x1051, &cat(&[&[id, rt], &u16s(&[0, 0, rgce.len() as u16]), rgce]))
}

/// One series: name Sheet1!A1 (own book), values `[1]Data!B2:B5`, categories `[1]Data!A2:A5`.
fn series() -> Vec<u8> {
    cat(&[
        &rec(0x1003, &u16s(&[1, 1, 4, 4, 1, 0])),
        &begin(),
        &brai(0, &cell3d(0, 0, 0)),
        &brai(1, &area(1, 1, 4, 1, 1)),
        &brai(2, &area(1, 1, 4, 0, 0)),
        &brai(3, &[]),
        &rec(0x1045, &u16s(&[0])),
        &end(),
    ])
}

/// MsoDrawing holding one shape anchored from (col 4, row 1) to (col 10, row 15).
fn drawing() -> Vec<u8> {
    let mut atom = vec![0x00, 0x00, 0x10, 0xF0, 18, 0, 0, 0];
    atom.extend(u16s(&[0, 4, 0, 1, 0, 10, 0, 15, 0]));
    let mut sp = vec![0x0F, 0x00, 0x04, 0xF0];
    sp.extend((atom.len() as u32).to_le_bytes());
    sp.extend(atom);
    rec(0x00EC, &sp)
}

/// Sheet1 with one embedded bar chart; SupBook 0 is this workbook, SupBook 1 `C:\data\src.xls`
/// (sheet `Data`); EXTERNSHEET XTI 0 = Sheet1, XTI 1 = `[1]Data`.
fn workbook() -> Vec<u8> {
    let bar = rec(0x1017, &u16s(&[0, 150, 0]));
    let sheet = cat(&[&bof(0x0010), &drawing(), &obj(5), &chart(&series(), &bar, &[]), &eof()]);
    let globals = |pos: u32| {
        cat(&[
            &bof(0x0005),
            &rec(0x0085, &cat(&[&pos.to_le_bytes(), &[0, 0, 6, 0], b"Sheet1"])),
            &rec(0x01AE, &u16s(&[1, 0x0401])),
            &supbook("C:\\data\\src.xls", &["Data"]),
            &rec(0x0017, &cat(&[&u16s(&[2]), &u16s(&[0, 0, 0]), &u16s(&[1, 0, 0])])),
            &eof(),
        ])
    };
    let pos = globals(0).len() as u32;
    compound("Workbook", &cat(&[&globals(pos), &sheet]))
}

fn only_chart(wb: &Workbook, warnings: &[String]) -> Chart {
    let [chart] = wb.sheets[0].charts.as_slice() else { panic!("one chart: {warnings:?}") };
    chart.clone()
}

#[test]
fn xls_chart_series_into_other_workbook_keeps_reference() {
    let (wb, report) = read_xls(&workbook()).unwrap();
    let ch = only_chart(&wb, &report.warnings);
    let [s] = ch.series.as_slice() else { panic!("one series: {:?}", ch.series) };
    assert_eq!(s.values, "[1]Data!$B$2:$B$5");
    assert_eq!(s.categories.as_deref(), Some("[1]Data!$A$2:$A$5"));
    assert_eq!(s.name.as_deref(), Some("Sheet1!$A$1"));
    assert!(!report.warnings.iter().any(|w| w.contains("can't be imported")), "{:?}", report.warnings);
}

#[test]
fn xls_chart_external_series_survives_xlsx_save() {
    let (wb, _) = read_xls(&workbook()).unwrap();
    assert!(!wb.external_books.is_empty());
    let back = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap().0;
    let ch = only_chart(&back, &[]);
    assert_eq!(ch.series.first().map(|s| s.values.as_str()), Some("[1]Data!$B$2:$B$5"));
    assert_eq!(back.external_books.len(), 1, "the external link is kept");
}
