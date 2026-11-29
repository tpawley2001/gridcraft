//! Legacy formulas (plain `<f>`, no `cm`, no `t="array"`) read from an .xlsx intersect by
//! parameter class, as measured in Microsoft 365 Excel on the same inputs (E1:E40 = 10*row,
//! F1:H1 = 1,2,3, each formula in column B of its row): ROWS and COLUMNS take an expression as a
//! whole array, N reads a reference at its top-left cell but intersects an expression, and MATCH
//! intersects an expression lookup_array to one value, which is no lookup array (#N/A).

use std::io::Write;

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellError, CellRef, Value};
use gridcraft_engine::io;
use serde_json::json;

const NS_MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_PKG_R: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const CT: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml";

/// (row, legacy formula in column B, Excel's value).
fn probes() -> Vec<(u32, &'static str, Value)> {
    vec![
        (1, "ROWS(E1:E40+0)", Value::Number(40.0)),
        (4, "COLUMNS(F1:H1+0)", Value::Number(3.0)),
        (10, "MATCH(TRUE,E1:E40&gt;5,0)", Value::Error(CellError::NA)),
        (14, "N(E1:E40)", Value::Number(10.0)),
        (16, "N(E1:E40+0)", Value::Number(160.0)),
    ]
}

fn package() -> Vec<u8> {
    let probes = probes();
    let mut rows = String::new();
    for r in 1..=40u32 {
        let mut cells = String::new();
        if let Some((_, f, _)) = probes.iter().find(|(pr, ..)| *pr == r) {
            cells.push_str(&format!(r#"<c r="B{r}"><f>{f}</f></c>"#));
        }
        cells.push_str(&format!(r#"<c r="E{r}"><v>{}</v></c>"#, r * 10));
        if r == 1 {
            cells.push_str(r#"<c r="F1"><v>1</v></c><c r="G1"><v>2</v></c><c r="H1"><v>3</v></c>"#);
        }
        rows.push_str(&format!(r#"<row r="{r}">{cells}</row>"#));
    }
    let sheet = format!(r#"<?xml version="1.0"?><worksheet xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheetData>{rows}</sheetData></worksheet>"#);
    let parts: Vec<(&str, String)> = vec![
        (
            "[Content_Types].xml",
            format!(
                r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.xml" ContentType="{CT}.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="{CT}.worksheet+xml"/></Types>"#
            ),
        ),
        (
            "_rels/.rels",
            format!(
                r#"<?xml version="1.0"?><Relationships xmlns="{NS_PKG_R}"><Relationship Id="rId1" Type="{NS_R}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#
            ),
        ),
        (
            "xl/workbook.xml",
            format!(
                r#"<?xml version="1.0"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheets><sheet name="Probe" sheetId="1" r:id="rId1"/></sheets></workbook>"#
            ),
        ),
        (
            "xl/_rels/workbook.xml.rels",
            format!(
                r#"<?xml version="1.0"?><Relationships xmlns="{NS_PKG_R}"><Relationship Id="rId1" Type="{NS_R}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#
            ),
        ),
        ("xl/worksheets/sheet1.xml", sheet),
    ];
    let mut out = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut out);
    for (name, body) in &parts {
        zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    out.into_inner()
}

#[test]
fn legacy_formulas_from_xlsx_intersect_by_parameter_class() {
    let mut s = Session::new();
    s.execute("file.open", json!({"name": "probe.xlsx", "base64": io::base64_encode(&package())})).unwrap();
    s.execute("formulas.calculateNow", json!({})).unwrap();
    let sheet = s.doc().unwrap().wb.sheet(0).unwrap();
    let wrong: Vec<String> = probes()
        .into_iter()
        .filter_map(|(r, f, want)| {
            let at = CellRef::new(r - 1, 1);
            let got = sheet.value(at);
            let text = sheet.cell(at).and_then(|c| c.formula.as_ref()).map(|f| f.text.clone()).unwrap_or_default();
            (got != want).then(|| format!("B{r} {f} (read as {text}): expected {want:?}, got {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
