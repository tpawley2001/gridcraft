//! Opening an .xlsx re-fits rows without customHeight (ECMA-376 Part 1, 18.3.1.73 `row`). Excel counts
//! wrapped text in hidden columns in that re-fit, laid out at the column's stored width as if it were
//! shown. Measured on Microsoft 365 Excel (its re-save after a full recalculation): a row whose only
//! text is a 15-word sentence in a hidden 133 px column comes back at 75 pt (5 lines); a
//! hidden cell holding two short lines makes its row 30 pt. Interactive AutoFit is a different path
//! and keeps ignoring hidden columns (see auto_row_height_on_open.rs).

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::io;
use gridcraft_engine::model::{Cell, LineInfo, Style, Workbook};

const PX_PER_PT: f32 = 96.0 / 72.0;

fn at(s: &str) -> CellRef {
    CellRef::parse(s).unwrap()
}

/// Calibri 11 (default) sheet. Columns A:E visible, F (12.71 ch) and G (18.28 ch) hidden, H visible.
/// Every listed row stores ht 33.75 pt with no customHeight unless `custom` says otherwise.
fn workbook() -> Workbook {
    let mut wb = Workbook::new();
    let mut wrap = Style::default();
    wrap.align.wrap = true;
    let wrap = wb.styles.intern(wrap);
    let sh = wb.sheet_mut(0).unwrap();
    for (col, chars, hidden) in [
        (0u32, 12.14, false),
        (1, 36.14, false),
        (2, 35.71, false),
        (3, 30.71, false),
        (4, 10.71, false),
        (5, 12.71, true),
        (6, 18.28, true),
        (7, 9.0, false),
    ] {
        let px = (chars * 7.0 + 5.0) as f32;
        sh.cols.insert(col, LineInfo { size: Some(px), hidden, custom: true, ..LineInfo::default() });
    }
    let long = "e-mail address of the corresponding author for all further correspondence on this paper please";
    let cells: [(&str, &str); 9] = [
        // Row 2: visible headings fit on one line; hidden G2 fits on one line at its width too.
        ("A2", "First Author"),
        ("B2", "Title"),
        ("C2", "Authors"),
        ("D2", "Affiliation"),
        ("E2", "Country"),
        ("G2", "e-mail address"),
        // Row 8: one short visible word, and hidden F8 holds two short lines.
        ("A8", "Field"),
        ("F8", "first part\nsecond"),
        // Row 10: same as row 6, but with customHeight: never re-fitted.
        ("G10", long),
    ];
    for (cell, text) in cells {
        let mut c = Cell::value(Value::text(text));
        c.style = wrap;
        sh.cells.set(at(cell), c);
    }
    for row in [1u32, 7] {
        sh.rows.insert(row, LineInfo { size: Some(33.75 * PX_PER_PT), ..LineInfo::default() });
    }
    sh.rows.insert(9, LineInfo { size: Some(33.75 * PX_PER_PT), custom: true, ..LineInfo::default() });
    wb
}

fn reopened_heights_pt() -> Vec<(u32, f32)> {
    let bytes = io::save_bytes(&workbook(), "hidden.xlsx").expect("save");
    let (wb, _) = io::open_bytes("hidden.xlsx", &bytes).expect("open");
    let sh = wb.sheet(0).unwrap();
    [1u32, 7, 9].iter().map(|&r| (r, sh.row_height(r) / PX_PER_PT)).collect()
}

fn height(row: u32) -> f32 {
    reopened_heights_pt().into_iter().find(|(r, _)| *r == row).unwrap().1
}

/// A package shaped exactly like the workbook Excel was measured on: Calibri 11 Normal style, no
/// theme, cellXfs 1 = wrapText, column G (`width="18.9943"`, 133 px) hidden, row 6 `ht="33.75"` with
/// no customHeight and its only text an inline string in G6. Excel's re-save writes `ht="75"`.
fn probe_xlsx() -> Vec<u8> {
    const NS: &str = r#"xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships""#;
    let text = "e-mail address of the corresponding author for all further correspondence on this paper please";
    let sheet = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet {NS}><sheetFormatPr defaultRowHeight="15"/><cols><col min="1" max="1" width="12.8571" customWidth="1"/><col min="7" max="7" width="18.9943" customWidth="1" hidden="1"/></cols><sheetData><row r="6" ht="33.75"><c r="G6" s="1" t="inlineStr"><is><t>{text}</t></is></c><c r="H6"><v>6</v></c></row></sheetData></worksheet>"#
    );
    let styles = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="1"><font><sz val="11"/><color theme="1"/><name val="Calibri"/><family val="2"/><scheme val="minor"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="2"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0" applyAlignment="1"><alignment wrapText="1"/></xf></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#;
    let parts: [(&str, String); 6] = [
        (
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/></Types>"#.to_string(),
        ),
        (
            "_rels/.rels",
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#.to_string(),
        ),
        ("xl/workbook.xml", format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook {NS}><sheets><sheet name="heights" sheetId="1" r:id="rId1"/></sheets></workbook>"#)),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#.to_string(),
        ),
        ("xl/styles.xml", styles.to_string()),
        ("xl/worksheets/sheet1.xml", sheet),
    ];
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, body) in parts {
        out.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        std::io::Write::write_all(&mut out, body.as_bytes()).unwrap();
    }
    out.finish().unwrap().into_inner()
}

#[test]
fn hidden_column_text_drives_the_refit_on_open() {
    // Excel: 75 pt (5 x 15). Ignoring the hidden column gives the 15 pt default.
    let (wb, _) = io::open_bytes("probe.xlsx", &probe_xlsx()).expect("open");
    let h = wb.sheet(0).unwrap().row_height(5) / PX_PER_PT;
    assert!((h - 75.0).abs() < 0.5, "row 6 (only hidden G6, 5 lines at 133 px): {h} pt, Excel 75");
}

#[test]
fn hidden_column_line_breaks_count_on_open() {
    // Two short lines in hidden F8: 30 pt, as Excel re-fits a row whose hidden cell holds one line break.
    let h = height(7);
    assert!((h - 30.0).abs() < 0.5, "row 8 (hidden F8 two lines): {h} pt, Excel 30");
}

#[test]
fn one_line_hidden_text_keeps_the_default_row() {
    // Excel re-fits this row (ht 33.75, no customHeight) to 15 pt: G2 'e-mail address' fits its column.
    let h = height(1);
    assert!((h - 15.0).abs() < 0.5, "row 2: {h} pt, Excel 15");
}

#[test]
fn custom_height_rows_are_never_refitted() {
    let h = height(9);
    assert!((h - 33.75).abs() < 0.5, "row 10 (customHeight): {h} pt, Excel keeps 33.75");
}
