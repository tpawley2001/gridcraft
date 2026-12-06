//! Legacy formulas READ FROM A FILE (plain `<f>`, no dynamic-array metadata), as an older Excel saves them,
//! calculate like Excel (Microsoft 365, en-US, CalculateFull; probes 1205zq, 1129ab, 1130b, 1130i, 1130v,
//! 1201d): FORMULATEXT/ISFORMULA of a multi-cell reference read its top-left cell (the formula's row is
//! outside the range, so this is not implicit intersection), and a 1x1 array constant in OFFSET's rows or
//! INDIRECT's ref_text is its element, the call still giving a reference. These matched before the
//! dynamic-array lifting work and must match again; dynamic formulas keep lifting (tested elsewhere).

use std::io::Write;

use gridcraft_core::{CellRef, Value};
use gridcraft_model::Workbook;

use crate::io::XLSX_FUNCTIONS;

const CT: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WB: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>"#;
const WB_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#;

/// Fixture (rows 1..4): D1 = dynamic =SEQUENCE(3) spilling D1:D3; P2:P4 = 10,20,30; H = 1,2,3; K1 = =1+1, K2 = 7; L1 = =SUM(H1:H3), L2 = 5, L3 = =1+1;
/// M1 = =SUM(H1:H3), M2 = 4; N1 = 1, N2 = =1+1; U = 3,1,2. Probe formulas `(row, file text)` go in column B
/// of rows 10 and below, written exactly as Excel writes a legacy formula (`_xlfn.` prefixes, plain `<f>`).
fn package(probes: &[(u32, &str)]) -> Vec<u8> {
    let fixture: [&[(&str, &str)]; 4] = [
        &[
            ("D1", "<f t=\"array\" ref=\"D1:D3\">_xlfn.SEQUENCE(3)</f><v>1</v>"),
            ("H1", "<v>1</v>"),
            ("K1", "<f>1+1</f><v>2</v>"),
            ("L1", "<f>SUM(H1:H3)</f><v>6</v>"),
            ("M1", "<f>SUM(H1:H3)</f><v>6</v>"),
            ("N1", "<v>1</v>"),
            ("U1", "<v>3</v>"),
        ],
        &[
            ("D2", "<v>2</v>"),
            ("H2", "<v>2</v>"),
            ("K2", "<v>7</v>"),
            ("L2", "<v>5</v>"),
            ("M2", "<v>4</v>"),
            ("N2", "<f>1+1</f><v>2</v>"),
            ("P2", "<v>10</v>"),
            ("U2", "<v>1</v>"),
        ],
        &[("D3", "<v>3</v>"), ("H3", "<v>3</v>"), ("L3", "<f>1+1</f><v>2</v>"), ("P3", "<v>20</v>"), ("U3", "<v>2</v>")],
        &[("P4", "<v>30</v>")],
    ];
    let mut rows = String::new();
    for (i, cells) in fixture.iter().enumerate() {
        rows.push_str(&format!("<row r=\"{}\">", i + 1));
        for (at, body) in cells.iter() {
            // D1 is a dynamic-array formula (spills D1:D3): Excel marks it with cm="1".
            let cm = if *at == "D1" { " cm=\"1\"" } else { "" };
            rows.push_str(&format!("<c r=\"{at}\"{cm}>{body}</c>"));
        }
        rows.push_str("</row>");
    }
    // Each probe has a filled cell to its right (C) and below it (B of the next row), as in the measured
    // sheets: a legacy formula never spills, so these cells must not turn it into #SPILL!.
    let mut sorted = probes.to_vec();
    sorted.sort_by_key(|p| p.0);
    let probe_rows: Vec<u32> = sorted.iter().map(|p| p.0).collect();
    for (row, f) in &sorted {
        let f = f.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        rows.push_str(&format!("<row r=\"{row}\"><c r=\"B{row}\"><f ca=\"1\">{f}</f><v>0</v></c><c r=\"C{row}\"><v>9</v></c></row>"));
        let next = row + 1;
        if !probe_rows.contains(&next) {
            rows.push_str(&format!("<row r=\"{next}\"><c r=\"B{next}\"><v>9</v></c><c r=\"C{next}\"><v>9</v></c></row>"));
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

fn opened_and_recalculated(probes: &[(u32, &str)]) -> Workbook {
    let bytes = package(probes);
    let mut wb = gridcraft_xlsx::read_xlsx_with(&bytes, (XLSX_FUNCTIONS, &gridcraft_calc::is_known_function as &dyn Fn(&str) -> bool)).unwrap().0;
    gridcraft_calc::Calc::new().recalc_all(&mut wb);
    wb
}

fn check(rows: &[(u32, &str, &str, &str)]) {
    let probes: Vec<(u32, &str)> = rows.iter().map(|r| (r.0, r.1)).collect();
    let wb = opened_and_recalculated(&probes);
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

#[test]
fn legacy_file_formulatext_isformula_of_a_range_read_its_top_left_cell() {
    check(&[
        (162, "_xlfn.FORMULATEXT(L1:L3)", "text", "=SUM(H1:H3)"),
        (165, "_xlfn.ISFORMULA(L1:L2)", "bool", "TRUE"),
        (147, "_xlfn.ISFORMULA(H1:H2)", "bool", "FALSE"),
        (151, "_xlfn.FORMULATEXT(M1:N2)", "text", "=SUM(H1:H3)"),
        (93, "_xlfn.ISFORMULA(K1:K3)", "bool", "TRUE"),
        (97, "_xlfn.FORMULATEXT(K1:K2)", "text", "=1+1"),
    ]);
}

#[test]
fn legacy_file_one_item_array_offset_and_indirect_give_references() {
    check(&[
        (11, "OFFSET(U1,{2},0)", "num", "2"),
        (20, "ISREF(OFFSET(U1,{2},0))", "bool", "TRUE"),
        (21, "ISERROR(OFFSET(U1,{2},0))", "bool", "FALSE"),
        (22, "ERROR.TYPE(OFFSET(U1,{2},0))", "err", "#N/A"),
        (23, "IFERROR(OFFSET(U1,{2},0),\"x\")", "num", "2"),
        (24, "_xlfn.IFNA(OFFSET(U1,{2},0),\"x\")", "num", "2"),
        (54, "_xlfn.SHEET(INDIRECT({\"U2\"}))", "num", "1"),
    ]);
}

/// Guards: legacy forms that already match Excel keep matching.
#[test]
fn legacy_file_guards() {
    check(&[
        (30, "OFFSET(U1,2,0)", "num", "2"),
        (31, "ISREF(OFFSET(U1,2,0))", "bool", "TRUE"),
        (32, "_xlfn.FORMULATEXT(L1)", "text", "=SUM(H1:H3)"),
        (33, "_xlfn.ISFORMULA(L2)", "bool", "FALSE"),
        (34, "_xlfn.SHEET(INDIRECT(\"U2\"))", "num", "1"),
        (35, "SUM(H1:H3)", "num", "6"),
    ]);
}

/// Probe 1205q B55 (legacy `TYPE(@D1#)`, written `TYPE(_xlfn.ANCHORARRAY(D1))`) and probe 1205zzi B31
/// (legacy `LET(a,P2:P4,FORMULATEXT(a))`, P2:P4 plain values), wrapped as measured. Both matched before
/// 12-05 16:14 (zzi) / 12-06 01:08 (q). A spill reference in a legacy TYPE is NOT intersected, unlike a
/// plain multi-cell range (`legacy_type_reference_1205dv.rs`).
#[test]
fn legacy_file_spill_anchor_type_and_let_formulatext() {
    check(&[
        (55, "IFERROR(_xlfn.ARRAYTOTEXT(TYPE(_xlfn.ANCHORARRAY(D1)),1)&\"\",\"E\"&ERROR.TYPE(TYPE(_xlfn.ANCHORARRAY(D1))))", "text", "{64}"),
        (
            70,
            "IFERROR(_xlfn.ARRAYTOTEXT(_xlfn.LET(_xlpm.a,P2:P4,_xlfn.FORMULATEXT(_xlpm.a)),1)&\"\",\"E\"&ERROR.TYPE(_xlfn.LET(_xlpm.a,P2:P4,_xlfn.FORMULATEXT(_xlpm.a))))",
            "text",
            "E7",
        ),
    ]);
}
