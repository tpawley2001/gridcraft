//! Opening an `.xlsx` file re-fits rows that hold wrapped text and carry a stored `ht` without
//! `customHeight` (ECMA-376 Part 1, 18.3.1.73) to the lines the text takes, as Microsoft 365 Excel
//! does when it opens the file (measured: stored heights of none, 15 or 300 pt on the same text all
//! come back at the same fitted height). The line counts are Excel's own, from
//! [`super::wrap_line_count_excel_tests`]: Calibri 11 takes 15 pt (20 px) a line.
//! `customHeight` rows keep their height; rows without wrapped text are not touched by the fit.
use serde_json::json;

use super::*;

const NS: &str = r#"xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships""#;

/// cellXfs: 0 plain, 1 wrapped. Calibri 11.
fn styles() -> String {
    let font = r#"<font><sz val="11"/><name val="Calibri"/><family val="2"/></font>"#;
    let xfs = concat!(
        r#"<xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/>"#,
        r#"<xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0" applyAlignment="1"><alignment wrapText="1"/></xf>"#
    );
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><styleSheet {NS}><fonts count="1">{font}</fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="2">{xfs}</cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#
    )
}

/// One row: its attributes after `r`, cell A's cellXfs index and inline text.
struct Row {
    attrs: &'static str,
    s: u32,
    text: &'static str,
}

/// A one-sheet workbook: column A `col_width` characters wide, one row per entry of `rows`.
fn xlsx(col_width: f64, rows: &[Row]) -> Vec<u8> {
    use std::io::Write;
    let ct = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
    let root = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
    let wbx = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook {NS}><sheets><sheet name="S" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    );
    let rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId99" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;
    let body: String = rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let r = i + 1;
            format!(
                r#"<row r="{r}" {}><c r="A{r}" s="{}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c></row>"#,
                row.attrs, row.s, row.text
            )
        })
        .collect();
    let sheet = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet {NS}><sheetFormatPr defaultRowHeight="15"/><cols><col min="1" max="1" width="{col_width}" customWidth="1"/></cols><sheetData>{body}</sheetData></worksheet>"#
    );
    let styles = styles();
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data) in [
        ("[Content_Types].xml", ct),
        ("_rels/.rels", root),
        ("xl/workbook.xml", wbx.as_str()),
        ("xl/_rels/workbook.xml.rels", rels),
        ("xl/styles.xml", styles.as_str()),
        ("xl/worksheets/sheet1.xml", sheet.as_str()),
    ] {
        z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(data.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}

/// Opens the workbook and returns every row's height in points.
fn heights_pt(col_width: f64, rows: &[Row]) -> Vec<f32> {
    let mut s = Session::new();
    s.execute("file.open", json!({"name": "refit.xlsx", "base64": crate::io::base64_encode(&xlsx(col_width, rows))})).unwrap();
    let doc = s.doc().unwrap();
    let sh = doc.wb.sheet(0).unwrap();
    (0..rows.len() as u32).map(|r| sh.row_height(r) * 0.75).collect()
}

const LONG: &str = "CONTINENTAL HOLDINGS OF THE SUPPLIER";
const HT300: &str = r#"ht="300""#;
const HT25_5: &str = r#"ht="25.5""#;
const HT30: &str = r#"ht="30""#;
const CUSTOM300: &str = r#"ht="300" customHeight="1""#;

fn close(got: f32, want: f32) -> bool {
    (got - want).abs() < 0.01
}

#[test]
fn xlsx_load_refit_wrapped_row_with_stored_ht_fits_excels_nine_lines() {
    // Excel: 9 lines at width 7 -> 135 pt.
    let h = heights_pt(7.0, &[Row { attrs: HT300, s: 1, text: LONG }]);
    assert!(close(h[0], 135.0), "{h:?}");
}

#[test]
fn xlsx_load_refit_wrapped_row_with_stored_ht_fits_excels_two_lines() {
    // Excel: 2 lines at width 29.7143 -> 30 pt.
    let h = heights_pt(29.7143, &[Row { attrs: HT300, s: 1, text: LONG }]);
    assert!(close(h[0], 30.0), "{h:?}");
}

#[test]
fn xlsx_load_refit_wrapped_row_fits_down_to_one_line() {
    // Excel: "abcde fghij" takes 1 line at width 29.7143 -> 15 pt, below the stored 25.5.
    let h = heights_pt(29.7143, &[Row { attrs: HT25_5, s: 1, text: "abcde fghij" }]);
    assert!(close(h[0], 15.0), "{h:?}");
}

#[test]
fn xlsx_load_refit_custom_height_row_keeps_its_height() {
    let h = heights_pt(7.0, &[Row { attrs: CUSTOM300, s: 1, text: LONG }]);
    assert!(close(h[0], 300.0), "{h:?}");
}

#[test]
fn xlsx_load_refit_rows_without_wrapped_text_keep_the_stored_height() {
    let h = heights_pt(7.0, &[Row { attrs: HT30, s: 0, text: LONG }]);
    assert!(close(h[0], 30.0), "{h:?}");
}
