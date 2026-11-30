//! Default row heights of cell fonts measured on Excel's re-fit of legacy .xls rows that are not
//! custom-height ([MS-XLS] 2.4.221 Row, `fUnsynced` = 0): Excel re-fits such rows on open to the
//! default row of the largest cell font. Each case compares the page list of non-custom rows stored at
//! another height with a control sheet whose rows are custom at Excel's height.
use serde_json::json;

use super::*;

/// Points to 96-dpi pixels.
fn px(pt: f32) -> f32 {
    pt * 96.0 / 72.0
}

/// Arial 10 Normal, 12.75 pt sheet default, Letter portrait with 0.75 in top/bottom margins, `n` rows with a
/// value in column A in `font` at `size`, every row stored at `stored_pt`, custom-height when `custom`, on a
/// sheet carrying the .xls re-fit flags. Returns each printed page's `rows`.
fn page_rows(font: &str, size: f64, n: u32, stored_pt: f32, custom: bool) -> Vec<String> {
    let mut s = Session::new();
    s.new_workbook();
    {
        let doc = s.doc_mut().unwrap();
        let wb = std::sync::Arc::make_mut(&mut doc.wb);
        let mut st = Style::default();
        st.font.name = "Arial".to_string();
        st.font.size = 10.0;
        wb.styles = gridcraft_model::StyleTable::with_default(st);
    }
    s.execute("pageLayout.pageSetup", json!({"paper": "Letter", "orientation": "portrait", "margins": {"top": 0.75, "bottom": 0.75}})).unwrap();
    let range = format!("A1:A{n}");
    let values: Vec<Vec<u32>> = (1..=n).map(|r| vec![r]).collect();
    s.execute("range.setValues", json!({"range": range, "values": values})).unwrap();
    s.execute("home.fontName", json!({"range": range, "name": font})).unwrap();
    s.execute("home.fontSize", json!({"range": range, "size": size})).unwrap();
    {
        let doc = s.doc_mut().unwrap();
        let wb = std::sync::Arc::make_mut(&mut doc.wb);
        let sh = std::sync::Arc::make_mut(&mut wb.sheets[0]);
        sh.default_row_height = px(12.75);
        sh.default_row_custom_height = None;
        for r in 0..n {
            let info = sh.rows.entry(r).or_default();
            info.size = Some(px(stored_pt));
            info.custom = custom;
        }
        sh.fit_auto_row_heights_in_print = true;
        sh.fit_print_rows_without_default_floor = true;
    }
    let pv = s.execute("file.printPreview", json!({})).unwrap();
    let list = pv["pageList"].as_array().unwrap();
    assert_eq!(pv["pages"], list.len());
    list.iter().map(|p| p["rows"].as_str().unwrap().to_string()).collect()
}

/// Non-custom rows of `font` `size` stored at `stored_pt` print like custom rows at `excel_pt`, and the
/// sheet is long enough to tell the two heights apart.
fn check(font: &str, size: f64, stored_pt: f32, excel_pt: f32) {
    let n = 400;
    let got = page_rows(font, size, n, stored_pt, false);
    let want = page_rows(font, size, n, excel_pt, true);
    let old = page_rows(font, size, n, stored_pt, true);
    assert_ne!(want, old, "{font} {size}: the case must tell {excel_pt} pt from {stored_pt} pt rows");
    assert_eq!(got, want, "{font} {size}: rows stored at {stored_pt} pt must print at Excel's {excel_pt} pt");
}

#[test]
fn cambria_10_rows_fit_17_px() {
    check("Cambria", 10.0, 13.2, 12.75);
}

#[test]
fn courier_new_9_rows_fit_16_px() {
    check("Courier New", 9.0, 15.0, 12.0);
}

#[test]
fn frutiger_45_light_10_rows_fit_17_px() {
    check("Frutiger 45 Light", 10.0, 14.25, 12.75);
}

#[test]
fn rockwell_8_rows_fit_14_px() {
    check("Rockwell", 8.0, 13.55, 10.5);
}

#[test]
fn cordia_new_14_rows_fit_29_px() {
    check("Cordia New", 14.0, 25.0, 21.75);
}

#[test]
fn pmingliu_10_stored_by_its_chinese_name_fits_17_px() {
    check("新細明體", 10.0, 13.55, 12.75);
}

#[test]
fn arial_tur_10_rows_fit_17_px() {
    check("Arial Tur", 10.0, 13.55, 12.75);
}
