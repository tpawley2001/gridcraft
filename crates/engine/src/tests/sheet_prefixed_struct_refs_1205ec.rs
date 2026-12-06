//! A sheet prefix in front of a structured reference (`Sheet1!T[a]`) is read as the table reference and
//! dropped, as Excel saves it (`T[a]`); a sheet-qualified table name with no brackets (`Sheet1!T`) is only a
//! sheet-scoped defined-name lookup, so with no such name it is #NAME?. Table names are workbook-wide
//! ([MS-XLSX] 2.2.2 structure-reference has no sheet part). Values measured in Microsoft 365 Excel
//! (en-US, CalculateFull) on a synthetic workbook: table `T` on Sheet1!A1:D5, formulas on another sheet
//! (probes 1205eb, 1205ec).

use std::io::{Read, Write};

use gridcraft_core::{CellError, CellRef, Value};
use serde_json::json;

use super::s;
use crate::Session;

/// Sheet1: table `T` on A1:D5 (a = 1..4, b = 5..8, c text, d = `[@a]+[@b]`); then a sheet `Other`, active.
fn book() -> Session {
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
    s.execute("sheet.add", json!({"name": "Other"})).unwrap();
    assert_eq!(s.doc().unwrap().wb.sheets[0].name, "Sheet1");
    assert_eq!(s.doc().unwrap().wb.active_sheet(), 1);
    s
}

fn put(s: &mut Session, at: &str, f: &str) -> Result<(), String> {
    s.execute("range.setValues", json!({"range": at, "values": [[f]], "parse": true})).map(|_| ()).map_err(|e| format!("{e:?}"))
}

fn other(s: &Session, at: &str) -> Value {
    s.doc().unwrap().wb.sheets[1].value(CellRef::parse(at).unwrap())
}

fn sheet_xml(bytes: &[u8], part: &str) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut xml = String::new();
    z.by_name(part).unwrap().read_to_string(&mut xml).unwrap();
    xml
}

/// The `<f>` text of a cell in the `Other` sheet part (the second sheet).
fn file_formula(bytes: &[u8], at: &str) -> Option<String> {
    let xml = sheet_xml(bytes, "xl/worksheets/sheet2.xml");
    let start = xml.find(&format!("<c r=\"{at}\""))?;
    let cell = &xml[start..];
    let cell = &cell[..cell.find("</c>")?];
    let f = cell.find("<f")?;
    let body = &cell[f..];
    let open = body.find('>')? + 1;
    let close = body.find("</f>")?;
    Some(body[open..close].replace("&amp;", "&").replace("&quot;", "\"").replace("&apos;", "'"))
}

/// The same package with `from` replaced by `to` in the `Other` sheet part (formula text only).
fn rewrite(bytes: &[u8], edits: &[(&str, &str)]) -> Vec<u8> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let name = f.name().unwrap().to_string();
        let mut data = Vec::new();
        f.read_to_end(&mut data).unwrap();
        if name == "xl/worksheets/sheet2.xml" {
            let mut xml = String::from_utf8(data).unwrap();
            for (from, to) in edits {
                assert!(xml.contains(from), "{from} not in the sheet part");
                xml = xml.replace(from, to);
            }
            data = xml.into_bytes();
        }
        out.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        out.write_all(&data).unwrap();
    }
    out.finish().unwrap().into_inner()
}

/// Typed on another sheet: the prefixed forms are accepted (not refused) and read the table.
#[test]
fn a_typed_sheet_prefix_before_a_table_reference_is_accepted() {
    let mut s = book();
    let mut bad = vec![];
    for (at, f, want) in [
        ("B2", "=ROWS(Sheet1!T[])", 4.0),
        ("B3", "=SUM(Sheet1!T[a])", 10.0),
        ("B4", "=SUM('Sheet1'!T[a])", 10.0),
        ("B5", "=SUM(Sheet1!T[[#Data],[b]])", 26.0),
        ("B6", "=COUNTA(Sheet1!T[#Headers])", 4.0),
    ] {
        match put(&mut s, at, f) {
            Err(e) => bad.push(format!("{f}: refused: {e}")),
            Ok(()) if other(&s, at) != Value::Number(want) => bad.push(format!("{f}: {:?}, want {want}", other(&s, at))),
            Ok(()) => {}
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Saved, the prefix is gone, as Excel saves these formulas.
#[test]
fn a_typed_sheet_prefix_is_dropped_in_the_file() {
    let mut s = book();
    put(&mut s, "B2", "=ROWS(Sheet1!T[])").unwrap();
    put(&mut s, "B3", "=SUM('Sheet1'!T[a])").unwrap();
    let bytes = gridcraft_xlsx::write_xlsx(&s.doc().unwrap().wb).unwrap();
    assert_eq!(file_formula(&bytes, "B2").as_deref(), Some("ROWS(T[])"));
    assert_eq!(file_formula(&bytes, "B3").as_deref(), Some("SUM(T[a])"));
}

/// A file whose formulas carry the prefix (stale cached values) recalculates to Excel's answers and is
/// saved again without the prefix; a sheet-qualified table name alone is #NAME? and kept as written.
#[test]
fn a_file_with_prefixed_table_references_reads_like_excel() {
    let mut s = book();
    put(&mut s, "B2", "=ROWS(T[])").unwrap();
    put(&mut s, "B3", "=SUM(T[a])").unwrap();
    put(&mut s, "B4", "=ROWS(Sheet1!A2:A5)").unwrap();
    put(&mut s, "B5", "=SUM(T[b])").unwrap();
    let bytes = gridcraft_xlsx::write_xlsx(&s.doc().unwrap().wb).unwrap();
    let bytes = rewrite(&bytes, &[("ROWS(T[])", "ROWS(Sheet1!T[])"), ("SUM(T[a])", "SUM(Sheet1!T[a])"), ("Sheet1!A2:A5", "Sheet1!T")]);
    let (mut back, _) = gridcraft_xlsx::read_xlsx(&bytes).unwrap();
    gridcraft_calc::Calc::new().recalc_all(&mut back);
    let got = |at: &str| back.sheets[1].value(CellRef::parse(at).unwrap());
    let mut bad = vec![];
    for (at, want) in [("B2", Value::Number(4.0)), ("B3", Value::Number(10.0)), ("B4", Value::Error(CellError::Name)), ("B5", Value::Number(26.0))] {
        if got(at) != want {
            bad.push(format!("{at}: {:?}, want {want:?}", got(at)));
        }
    }
    let again = gridcraft_xlsx::write_xlsx(&back).unwrap();
    for (at, want) in [("B2", "ROWS(T[])"), ("B3", "SUM(T[a])"), ("B4", "ROWS(Sheet1!T)"), ("B5", "SUM(T[b])")] {
        let saved = file_formula(&again, at);
        if saved.as_deref() != Some(want) {
            bad.push(format!("{at}: saved as {saved:?}, want {want}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Guards that already match Excel and must keep matching: a bare table name is the table, a sheet-scoped
/// defined name is still found through its sheet prefix, ordinary sheet references are unchanged.
#[test]
fn guards_bare_table_names_and_sheet_scoped_names() {
    let mut s = book();
    s.execute("formulas.defineName", json!({"name": "Rate", "refersTo": "=Sheet1!$B$2", "scope": "Sheet1"})).unwrap();
    let mut bad = vec![];
    for (at, f, want) in [
        ("C2", "=ROWS(T)", Value::Number(4.0)),
        ("C3", "=SUM(T[a])", Value::Number(10.0)),
        ("C4", "=Sheet1!Rate*2", Value::Number(10.0)),
        ("C5", "=SUM(Sheet1!A2:A5)", Value::Number(10.0)),
    ] {
        put(&mut s, at, f).unwrap();
        if other(&s, at) != want {
            bad.push(format!("{f}: {:?}, want {want:?}", other(&s, at)));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
