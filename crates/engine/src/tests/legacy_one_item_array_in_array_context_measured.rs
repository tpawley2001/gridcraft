//! Legacy formulas READ FROM A FILE (plain `<f>`, no dynamic-array metadata): a one-item array constant
//! given to OFFSET / INDIRECT is its element only where the call is evaluated as a plain value. Inside an
//! argument Excel evaluates as an array (here ARRAYTOTEXT's first argument) the call is lifted over it and
//! gives a 1x1 array, not a reference. Values are Excel's (Microsoft 365, en-US, CalculateFull; probes
//! 1205zn, 1205zt, 1205zv, 1205zq), at the measured rows, each formula written as Excel saved it.
//! Fixture values live in columns U and V (rows 1..6), probe formulas in column B: they never overlap.

use std::io::Write;

use gridcraft_core::{CellRef, Value};
use gridcraft_model::Workbook;

use crate::io::XLSX_FUNCTIONS;

const CT: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WB: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
const WB_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#;

/// The measured wrapper: `IFERROR(ARRAYTOTEXT(X,1)&"","E"&ERROR.TYPE(X))`.
fn w(x: &str) -> String {
    format!("IFERROR(_xlfn.ARRAYTOTEXT({x},1)&\"\",\"E\"&ERROR.TYPE({x}))")
}

/// `u` / `v` are the values of U1.. / V1.. as cell bodies ("" = empty cell). Probe formulas `(row, file text)`
/// go in column B, each with a filled cell to its right (C) and below it, as in the measured sheets: a
/// legacy formula never spills.
fn package(u: &[&str], v: &[&str], probes: &[(u32, String)]) -> Vec<u8> {
    let mut sorted = probes.to_vec();
    sorted.sort_by_key(|p| p.0);
    let probe_rows: Vec<u32> = sorted.iter().map(|p| p.0).collect();
    let last = sorted.last().map_or(0, |p| p.0 + 1).max(u32::try_from(u.len()).unwrap()).max(u32::try_from(v.len()).unwrap());
    let mut rows = String::new();
    for row in 1..=last {
        let mut cells = String::new();
        if let Some((_, f)) = sorted.iter().find(|p| p.0 == row) {
            let f = f.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
            cells.push_str(&format!("<c r=\"B{row}\"><f ca=\"1\">{f}</f><v>0</v></c><c r=\"C{row}\"><v>9</v></c>"));
        } else if row > 1 && probe_rows.contains(&(row - 1)) {
            cells.push_str(&format!("<c r=\"B{row}\"><v>9</v></c><c r=\"C{row}\"><v>9</v></c>"));
        }
        for (col, vals) in [("U", u), ("V", v)] {
            match vals.get(usize::try_from(row).unwrap() - 1) {
                Some(&"") | None => {}
                Some(x) if x.parse::<f64>().is_ok() => cells.push_str(&format!("<c r=\"{col}{row}\"><v>{x}</v></c>")),
                Some(x) => cells.push_str(&format!("<c r=\"{col}{row}\" t=\"str\"><v>{x}</v></c>")),
            }
        }
        if !cells.is_empty() {
            rows.push_str(&format!("<row r=\"{row}\">{cells}</row>"));
        }
    }
    let sheet = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>{rows}</sheetData></worksheet>"#
    );
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for (name, body) in [
        ("[Content_Types].xml", CT),
        ("_rels/.rels", RELS),
        ("xl/workbook.xml", WB),
        ("xl/_rels/workbook.xml.rels", WB_RELS),
        ("xl/worksheets/sheet1.xml", sheet.as_str()),
    ] {
        z.start_file(name, o).unwrap();
        z.write_all(body.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn check(u: &[&str], v: &[&str], rows: &[(u32, &str, &str, &str)]) {
    let probes: Vec<(u32, String)> = rows.iter().map(|r| (r.0, r.1.to_string())).collect();
    let bytes = package(u, v, &probes);
    let mut wb: Workbook =
        gridcraft_xlsx::read_xlsx_with(&bytes, (XLSX_FUNCTIONS, &gridcraft_calc::is_known_function as &dyn Fn(&str) -> bool)).unwrap().0;
    gridcraft_calc::Calc::new().recalc_all(&mut wb);
    let mut bad = Vec::new();
    for &(row, formula, kind, expected) in rows {
        let got = wb.sheet(0).unwrap().value(CellRef::new(row - 1, 1));
        let ok = match (kind, &got) {
            ("num", Value::Number(n)) => *n == expected.parse::<f64>().unwrap(),
            ("bool", Value::Bool(b)) => b.to_string().eq_ignore_ascii_case(expected),
            ("text", Value::Text(t)) => &**t == expected,
            ("err", Value::Error(e)) => e.to_string() == expected,
            _ => false,
        };
        if !ok {
            bad.push(format!("B{row} {formula}: expected {kind} {expected}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} legacy rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

const A_U: &[&str] = &["1", "2", "3"];
const A_V: &[&str] = &["4", "5", "6"];
const B_U: &[&str] = &["3", "1", "", "2", "x", "5"];
const B_V: &[&str] = &["10", "20", "30", "40", "50", "60"];
const C_U: &[&str] = &["3", "1", "2"];

/// Probe 1205zn (rows as measured).
#[test]
fn legacy_one_item_array_in_offset_inside_an_array_argument_is_lifted() {
    check(
        A_U,
        A_V,
        &[
            (1, w("OFFSET(U1,{2},0)").as_str(), "err", "#N/A"),
            (16, w("ROWS(OFFSET(U1,0,0,{2}))").as_str(), "text", "{1}"),
            (43, w("ISREF(OFFSET(U1,{2},0))").as_str(), "text", "{FALSE}"),
            (64, w("COLUMNS(OFFSET(U1,0,0,1,{2}))").as_str(), "text", "{1}"),
        ],
    );
}

/// Probe 1205zt.
#[test]
fn legacy_one_item_array_offset_under_reference_readers_inside_an_array_argument() {
    check(
        B_U,
        B_V,
        &[
            (80, w("ISREF(OFFSET(U1,{3},0))").as_str(), "text", "{FALSE}"),
            (95, w("COUNT(OFFSET(U1,{3},0))").as_str(), "text", "{0}"),
            (105, w("_xlfn.AGGREGATE(9,6,OFFSET(U1,{3},0))").as_str(), "text", "E3"),
            (125, w("_xlfn.FORMULATEXT(OFFSET(U1,{3},0))").as_str(), "text", "{#N/A}"),
            (135, w("OFFSET(OFFSET(U1,{3},0),0,1)").as_str(), "err", "#N/A"),
        ],
    );
}

/// Probes 1205zt B124 and 1205zv B27: an array of references is not "a range whose top-left cell is read".
#[test]
fn legacy_formulatext_isformula_of_a_lifted_reference_array_are_value_errors() {
    check(
        B_U,
        B_V,
        &[
            (124, w("_xlfn.FORMULATEXT(CHOOSE({1;2},U1,U3:U4))").as_str(), "text", "{#VALUE!;#VALUE!}"),
            (27, w("_xlfn.ISFORMULA(IF(_xlfn.SEQUENCE(2),U1))").as_str(), "text", "{#VALUE!;#VALUE!}"),
        ],
    );
}

/// Probe 1205zq B53.
#[test]
fn legacy_one_item_array_in_indirect_inside_an_array_argument_is_lifted() {
    check(C_U, &[], &[(53, w("_xlfn.SHEET(INDIRECT({\"U2\"}))").as_str(), "text", "E7")]);
}

/// Guards (probe 1205zq, bare formulas in value context): these pass today and must keep passing.
#[test]
fn legacy_one_item_array_in_value_context_still_gives_a_reference() {
    check(
        C_U,
        &[],
        &[
            (11, "OFFSET(U1,{2},0)", "num", "2"),
            (20, "ISREF(OFFSET(U1,{2},0))", "bool", "TRUE"),
            (23, "IFERROR(OFFSET(U1,{2},0),\"x\")", "num", "2"),
            (54, "_xlfn.SHEET(INDIRECT({\"U2\"}))", "num", "1"),
            (30, "OFFSET(U1,2,0)", "num", "2"),
        ],
    );
}
