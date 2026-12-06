//! A whole-table reference typed as a bare table name (`=COLUMNS(T)`) is written to the file as `T[]`:
//! in SpreadsheetML a table name alone is not a reference ([MS-XLSX] 2.2.2 structure-reference grammar,
//! whose empty intra-table reference is `[]`), so Excel reads a bare `T` as an undefined name and shows
//! #NAME?. And `[#Data],[#Totals]` on a table without a totals row is the data rows. Values measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on a synthetic workbook (probe 1205du).

use std::io::Read;

use gridcraft_core::{CellRef, Value};
use serde_json::json;

use super::s;
use crate::Session;

/// Table `T` on A1:D5: a = 1..4, b = 5..8, c = "x","y","","z", d = `[@a]+[@b]`; no totals row.
fn table() -> Session {
    let mut s = s();
    s.execute(
        "range.setValues",
        json!({"range": "A1:C5", "values": [["a", "b", "c"], [1, 5, "x"], [2, 6, "y"], [3, 7, ""], [4, 8, "z"]], "parse": false}),
    )
    .unwrap();
    s.execute("range.setValues", json!({"range": "D1", "values": [["d"]], "parse": false})).unwrap();
    s.execute("insert.table", json!({"range": "A1:D5", "header": true, "name": "T"})).unwrap();
    for r in 2..=5 {
        s.execute("range.setValues", json!({"range": format!("D{r}"), "values": [["=[@a]+[@b]"]], "parse": true})).unwrap();
    }
    s
}

fn put(s: &mut Session, at: &str, f: &str) {
    s.execute("range.setValues", json!({"range": at, "values": [[f]], "parse": true})).unwrap();
}

/// The `<f>` text of each cell in the first sheet part.
fn file_formula(bytes: &[u8], at: &str) -> Option<String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut xml = String::new();
    z.by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut xml).unwrap();
    let start = xml.find(&format!("<c r=\"{at}\""))?;
    let cell = &xml[start..];
    let cell = &cell[..cell.find("</c>")?];
    let f = &cell[cell.find("<f")?..];
    let f = &f[f.find('>')? + 1..];
    Some(f[..f.find("</f>")?].replace("&quot;", "\"").replace("&amp;", "&"))
}

/// (cell, formula typed, file text, Excel's value).
fn cases() -> [(&'static str, &'static str, &'static str, Value); 3] {
    [
        ("G2", "=COLUMNS(T)", "COLUMNS(T[])", Value::Number(4.0)),
        ("G3", "=INDEX(T,2,4)", "INDEX(T[],2,4)", Value::Number(8.0)),
        ("G4", "=VLOOKUP(2,T,3,FALSE)", "VLOOKUP(2,T[],3,FALSE)", Value::from("y")),
    ]
}

#[test]
fn a_bare_table_name_is_written_as_the_empty_structured_reference() {
    let mut s = table();
    for (at, f, _, _) in cases() {
        put(&mut s, at, f);
    }
    let bytes = gridcraft_xlsx::write_xlsx(&s.doc().unwrap().wb).unwrap();
    let mut bad = vec![];
    for (at, f, file, _) in cases() {
        let got = file_formula(&bytes, at);
        if got.as_deref() != Some(file) {
            bad.push(format!("{at} {f}: file text {got:?}, want {file:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_file_with_the_empty_structured_reference_reads_back_the_whole_table() {
    let mut s = table();
    for (at, f, _, _) in cases() {
        put(&mut s, at, f);
    }
    let bytes = gridcraft_xlsx::write_xlsx(&s.doc().unwrap().wb).unwrap();
    let (mut back, _) = gridcraft_xlsx::read_xlsx(&bytes).unwrap();
    gridcraft_calc::Calc::new().recalc_all(&mut back);
    let again = gridcraft_xlsx::write_xlsx(&back).unwrap();
    let mut bad = vec![];
    for (at, f, file, want) in cases() {
        let got = back.sheets[0].value(CellRef::parse(at).unwrap());
        if got != want {
            bad.push(format!("{at} {f}: reopened value {got:?}, want {want:?}"));
        }
        let saved = file_formula(&again, at);
        if saved.as_deref() != Some(file) {
            bad.push(format!("{at} {f}: saved again as {saved:?}, want {file:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Guard: the in-app formula text keeps the bare table name.
#[test]
fn the_formula_text_in_the_app_keeps_the_bare_name() {
    let mut s = table();
    put(&mut s, "G2", "=COLUMNS(T)");
    let r = s.execute("sheet.read", json!({"range": "G2", "formulas": true})).unwrap();
    assert_eq!(r["values"][0][0], json!("=COLUMNS(T)"));
    assert_eq!(super::v(&s, "G2"), Value::Number(4.0));
}

#[test]
fn data_and_totals_without_a_totals_row_is_the_data_rows() {
    let mut s = table();
    put(&mut s, "G6", "=ROWS(T[[#Data],[#Totals],[a]])");
    put(&mut s, "G7", "=SUM(T[[#Data],[#Totals],[b]])");
    assert_eq!(super::v(&s, "G6"), Value::Number(4.0));
    assert_eq!(super::v(&s, "G7"), Value::Number(26.0));
}

/// Guards that already agree with Excel (probe 1205du).
#[test]
fn table_references_that_already_agree_with_excel() {
    let mut s = table();
    for (at, f, want) in [
        ("H2", "=ROWS(T[#All])", Value::Number(5.0)),
        ("H3", "=ROWS(T[[#Headers],[#Data],[a]])", Value::Number(5.0)),
        ("H4", "=SUM(T[d])", Value::Number(36.0)),
        ("H5", "=COUNTBLANK(T[c])", Value::Number(1.0)),
        ("H6", "=SUM(T[#Totals])", Value::Error(gridcraft_core::CellError::Ref)),
    ] {
        put(&mut s, at, f);
        assert_eq!(super::v(&s, at), want, "{f}");
    }
}
