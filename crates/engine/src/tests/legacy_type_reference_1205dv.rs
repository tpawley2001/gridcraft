//! Legacy (no dynamic-array metadata) TYPE of a multi-cell reference: Excel intersects the reference.
//! Measured in Microsoft 365 Excel (en-US, CalculateFull) with P2:P5 = 1, "x", TRUE, =NA() and the formula
//! saved without `cm`: `TYPE(P2:P5)` and `TYPE((P2:P5))` are 2 in row 3 and 16 in row 20 (64 with `cm`);
//! `TYPE(P2:P5+0)` is 64 either way, and an array constant is never intersected (`TYPE({1,2})` is 64).
//! Uses the engine's real function facts (`XLSX_FUNCTIONS`), as opening and saving a file does.

use std::io::{Read, Write};

use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

use crate::io::XLSX_FUNCTIONS;

/// Legacy Excel intersects the reference: saved with dynamic-array metadata, read back with `@`.
const INTERSECTED: [&str; 3] = ["TYPE(P2:P5)", "TYPE((P2:P5))", "TYPE(P2:P5)&\"\""];

/// Legacy Excel gives the dynamic-array answer: no `@` on read, no `cm` on save.
const SAME_AS_DYNAMIC: [&str; 3] = ["TYPE(P3)", "TYPE({1,2})", "ISREF(P2:P5)"];

/// P2:P5 = 1, "x", TRUE, NA(); formula `i` goes in B(i + 1) and again in B(i + 20).
fn book(formulas: &[&str]) -> Workbook {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    s.cells.set(CellRef::new(1, 15), Cell::value(Value::Number(1.0)));
    s.cells.set(CellRef::new(2, 15), Cell::value(Value::Text("x".into())));
    s.cells.set(CellRef::new(3, 15), Cell::value(Value::Bool(true)));
    s.cells.set(CellRef::new(4, 15), Cell::formula(Formula::new("NA()")));
    for (i, f) in formulas.iter().enumerate() {
        s.cells.set(CellRef::new(i as u32, 1), Cell::formula(Formula::new(f)));
        s.cells.set(CellRef::new(i as u32 + 19, 1), Cell::formula(Formula::new(f)));
    }
    wb
}

fn saved(formulas: &[&str]) -> Vec<u8> {
    gridcraft_xlsx::write_xlsx_with(&book(formulas), gridcraft_xlsx::XlsxKind::Workbook, XLSX_FUNCTIONS).unwrap()
}

fn read(bytes: &[u8]) -> Workbook {
    gridcraft_xlsx::read_xlsx_with(bytes, (XLSX_FUNCTIONS, &gridcraft_calc::is_known_function as &dyn Fn(&str) -> bool)).unwrap().0
}

fn sheet_xml(bytes: &[u8]) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut xml = String::new();
    z.by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut xml).unwrap();
    xml
}

/// The `<c ...>` start tag of a cell.
fn cell_tag(xml: &str, at: &str) -> String {
    let start = xml.find(&format!("<c r=\"{at}\"")).unwrap_or_else(|| panic!("no cell {at}"));
    let tag = &xml[start..];
    tag[..tag.find('>').unwrap()].to_string()
}

fn has_cm(xml: &str, at: &str) -> bool {
    cell_tag(xml, at).contains(" cm=\"")
}

/// The same package with every cell's dynamic-array marker removed: a file from pre-dynamic-array Excel.
fn as_legacy_file(bytes: &[u8]) -> Vec<u8> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for i in 0..archive.len() {
        let mut part = archive.by_index(i).unwrap();
        let name = part.name().unwrap().to_string();
        let mut body = Vec::new();
        part.read_to_end(&mut body).unwrap();
        if name == "xl/worksheets/sheet1.xml" {
            // A dynamic-array formula is saved as a one-cell `<f t="array" ref="..">` with `cm="1"`;
            // a legacy (pre-dynamic-array) file has a plain `<f>` there instead.
            let mut xml = String::from_utf8(body).unwrap().replace(" cm=\"1\"", "");
            while let Some(start) = xml.find("<f t=\"array\"") {
                let end = start + xml[start..].find('>').unwrap();
                xml.replace_range(start..=end, "<f>");
            }
            body = xml.into_bytes();
        }
        z.start_file(name, o).unwrap();
        z.write_all(&body).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn formula_text(wb: &Workbook, row: u32) -> String {
    wb.sheet(0).unwrap().cell(CellRef::new(row, 1)).and_then(|c| c.formula.as_ref()).map(|f| f.text.clone()).unwrap_or_default()
}

#[test]
fn type_of_a_multi_cell_range_is_saved_with_dynamic_array_metadata() {
    let xml = sheet_xml(&saved(&INTERSECTED));
    let bad: Vec<_> = INTERSECTED.iter().enumerate().filter(|(i, _)| !has_cm(&xml, &format!("B{}", i + 1))).map(|(_, f)| *f).collect();
    assert!(bad.is_empty(), "saved as a legacy formula, but legacy Excel intersects TYPE's reference (2 / 16, not 64): {bad:?}");
}

#[test]
fn a_legacy_type_of_a_multi_cell_range_reads_with_implicit_intersection() {
    let back = read(&as_legacy_file(&saved(&INTERSECTED)));
    let mut bad = Vec::new();
    for (i, f) in INTERSECTED.iter().enumerate() {
        for row in [i as u32, i as u32 + 19] {
            let text = formula_text(&back, row);
            if !text.contains('@') {
                bad.push(format!("{f} (row {}): read back as {text} (no intersection)", row + 1));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn single_cells_array_constants_and_other_functions_stay_legacy() {
    let bytes = saved(&SAME_AS_DYNAMIC);
    let xml = sheet_xml(&bytes);
    let back = read(&as_legacy_file(&bytes));
    let mut bad = Vec::new();
    for (i, f) in SAME_AS_DYNAMIC.iter().enumerate() {
        if has_cm(&xml, &format!("B{}", i + 1)) {
            bad.push(format!("{f}: saved with cm, must stay legacy"));
        }
        let text = formula_text(&back, i as u32);
        if text.contains('@') {
            bad.push(format!("{f}: read back as {text}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
