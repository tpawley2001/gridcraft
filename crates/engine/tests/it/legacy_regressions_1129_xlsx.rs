//! Legacy formulas (plain `<f>`, no `cm`, no `t="array"`) read from an .xlsx, measured in
//! Microsoft 365 Excel:
//! - `CELL("width",X:X)` shows the column width in its one cell (the top-left of the
//!   {width, is_default} array); a legacy formula never spills.
//! - The sum-across-sheets idiom `SUMPRODUCT(SUMIF(INDIRECT(ROW(INDIRECT("1:"&$N$2))&"M!A:A"),$A4,
//!   INDIRECT(...&"M!H:H")))` adds one SUMIF per sheet named by the array.

use std::io::Write;

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use gridcraft_engine::io;
use serde_json::json;

const NS_MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_PKG_R: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const CT: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml";

/// An .xlsx package with one worksheet per `(name, sheet XML)`.
fn package(sheets: &[(String, String)]) -> Vec<u8> {
    let mut overrides = String::new();
    let mut entries = String::new();
    let mut rels = String::new();
    for (i, (name, _)) in sheets.iter().enumerate() {
        let n = i + 1;
        overrides.push_str(&format!(r#"<Override PartName="/xl/worksheets/sheet{n}.xml" ContentType="{CT}.worksheet+xml"/>"#));
        entries.push_str(&format!(r#"<sheet name="{name}" sheetId="{n}" r:id="rId{n}"/>"#));
        rels.push_str(&format!(r#"<Relationship Id="rId{n}" Type="{NS_R}/worksheet" Target="worksheets/sheet{n}.xml"/>"#));
    }
    let mut parts: Vec<(String, String)> = vec![
        (
            "[Content_Types].xml".into(),
            format!(
                r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.xml" ContentType="{CT}.sheet.main+xml"/>{overrides}</Types>"#
            ),
        ),
        (
            "_rels/.rels".into(),
            format!(
                r#"<?xml version="1.0"?><Relationships xmlns="{NS_PKG_R}"><Relationship Id="rId1" Type="{NS_R}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#
            ),
        ),
        (
            "xl/workbook.xml".into(),
            format!(r#"<?xml version="1.0"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheets>{entries}</sheets></workbook>"#),
        ),
        ("xl/_rels/workbook.xml.rels".into(), format!(r#"<?xml version="1.0"?><Relationships xmlns="{NS_PKG_R}">{rels}</Relationships>"#)),
    ];
    for (i, (_, xml)) in sheets.iter().enumerate() {
        parts.push((format!("xl/worksheets/sheet{}.xml", i + 1), xml.clone()));
    }
    let mut out = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut out);
    for (name, body) in &parts {
        zip.start_file(name.as_str(), zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    out.into_inner()
}

fn open(bytes: &[u8]) -> Session {
    let mut s = Session::new();
    s.execute("file.open", json!({"name": "probe.xlsx", "base64": io::base64_encode(bytes)})).unwrap();
    s.execute("formulas.calculateNow", json!({})).unwrap();
    s
}

/// `(sheet index, row, col, Excel's value)` checked against the session; returns the mismatches.
fn mismatches(s: &Session, want: &[(usize, u32, u32, f64)]) -> Vec<String> {
    let wb = &s.doc().unwrap().wb;
    want.iter()
        .filter_map(|&(si, r, c, v)| {
            let sheet = wb.sheet(si).unwrap();
            let at = CellRef::new(r, c);
            let got = sheet.value(at);
            let text = sheet.cell(at).and_then(|x| x.formula.as_ref()).map(|f| f.text.clone()).unwrap_or_default();
            (got != Value::Number(v)).then(|| format!("sheet {si} R{}C{} {text}: expected {v}, got {got:?}", r + 1, c + 1))
        })
        .collect()
}

#[test]
fn legacy_cell_width_of_a_whole_column_shows_the_width_without_spilling() {
    let mut cells = String::new();
    for col in ["A", "B", "C", "D", "E", "F", "G", "H"] {
        cells.push_str(&format!(r#"<c r="{col}2"><f>CELL("width",{col}:{col})</f></c>"#));
    }
    let sheet = format!(
        r#"<?xml version="1.0"?><worksheet xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheetFormatPr defaultColWidth="11" defaultRowHeight="12.75"/><cols><col min="2" max="4" width="12" customWidth="1"/><col min="7" max="7" width="10.85546875" customWidth="1"/></cols><sheetData><row r="2">{cells}</row></sheetData></worksheet>"#
    );
    let s = open(&package(&[("Sheet1".into(), sheet)]));
    let sheet = s.doc().unwrap().wb.sheet(0).unwrap();
    let w: Vec<Value> = (0..8).map(|c| sheet.value(CellRef::new(1, c))).collect();
    // A legacy formula never spills: every cell shows a number.
    assert!(w.iter().all(|v| matches!(v, Value::Number(_))), "legacy CELL(\"width\") must show one number per cell, got {w:?}");
    // Excel (Verdana 10 workbook): A 10, B:D 11, E:H 10. The digits depend on the Normal font, so
    // check the relations it showed: B:D equal and one more than A; A, E, F, G, H equal.
    let n = |c: usize| if let Value::Number(x) = w[c] { x } else { f64::NAN };
    assert!(n(1) == n(2) && n(2) == n(3), "B:D (width 12) differ: {w:?}");
    assert!([4, 5, 6, 7].iter().all(|&c| n(c) == n(0)), "A, E:H (default 11, G 10.86) differ: {w:?}");
    assert_eq!(n(1), n(0) + 1.0, "B (width 12) is one more than A (default 11): {w:?}");
}

/// Three sheets `1<suffix>`, `2<suffix>`, `3<suffix>`: A4 "AAA", H4 100 / 20 / 3, N2 = 1 / 2 / 3, and
/// O4 the legacy sum-across-sheets formula over sheets 1..N2.
fn sum_across_sheets(suffix: &str) -> Vec<String> {
    let h = [100.0, 20.0, 3.0];
    let sheets: Vec<(String, String)> = (1..=3)
        .map(|k| {
            let f = format!(
                r#"SUMPRODUCT(SUMIF(INDIRECT(ROW(INDIRECT("1:"&amp;$N$2))&amp;"{suffix}!A:A"),$A4,INDIRECT(ROW(INDIRECT("1:"&amp;$N$2))&amp;"{suffix}!h:h")))"#
            );
            let xml = format!(
                r#"<?xml version="1.0"?><worksheet xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheetData><row r="2"><c r="N2"><v>{k}</v></c></row><row r="4"><c r="A4" t="inlineStr"><is><t>AAA</t></is></c><c r="H4"><v>{}</v></c><c r="O4"><f>{f}</f></c></row></sheetData></worksheet>"#,
                h[k - 1]
            );
            (format!("{k}{suffix}"), xml)
        })
        .collect();
    let s = open(&package(&sheets));
    mismatches(&s, &[(0, 3, 14, 100.0), (1, 3, 14, 120.0), (2, 3, 14, 123.0)])
}

#[test]
fn legacy_sumproduct_sumif_over_indirect_sheet_array_adds_every_sheet() {
    let wrong = sum_across_sheets("M");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn legacy_sumproduct_sumif_over_indirect_sheet_array_with_non_ascii_sheet_names() {
    let wrong = sum_across_sheets("月");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
