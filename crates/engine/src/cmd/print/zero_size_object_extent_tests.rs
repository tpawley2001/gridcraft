//! With no print area, a drawing object extends the printed range to the cells it covers. An
//! object with zero height or zero width (a chart collapsed to a line in the file, its `from`
//! and `to` corners on the same row or column, ECMA-376 Part 1 §20.5.2.33) draws nothing, and
//! Excel gives it no room: it adds no rows, no column bands and no pages. Measured on a workbook
//! printed by Excel, whose zero-height charts reached one column past the last value.
//! Default workbook: Letter portrait, default margins and column widths.
use serde_json::json;

use super::*;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "A1", "input": "x"})).unwrap();
    s
}

/// The printed pages' ranges, in print order.
fn pages(s: &mut Session) -> Vec<String> {
    let pv = s.execute("file.printPreview", json!({})).unwrap();
    pv["pageList"].as_array().unwrap().iter().map(|p| p["range"].as_str().unwrap_or("").to_string()).collect()
}

/// What the sheet with only A1 = "x" prints.
fn baseline() -> Vec<String> {
    pages(&mut session())
}

fn anchor(row: u32, col: u32, width: f32, height: f32) -> Anchor {
    Anchor { cell: CellRef::new(row, col), dx: 0.0, dy: 0.0, width, height, mode: gridcraft_model::AnchorMode::MoveAndSize, hidden_end: None }
}

/// A1 = "x" plus one line chart whose anchor is `a`.
fn with_chart(a: Anchor) -> Session {
    let mut s = session();
    s.execute("range.setValues", json!({"range": "C3", "values": [[1], [2], [3]]})).unwrap();
    s.execute("insert.chart", json!({"range": "C3:C5", "type": "line"})).unwrap();
    {
        let d = s.doc_mut().unwrap();
        let wb = std::sync::Arc::make_mut(&mut d.wb);
        let sh = wb.sheet_mut(0).unwrap();
        assert_eq!(sh.charts.len(), 1);
        sh.charts[0].anchor = a;
    }
    s
}

/// A1 = "x" plus one picture whose anchor is `a`.
fn with_picture(a: Anchor) -> Session {
    let mut png = Vec::new();
    let img = image::RgbaImage::from_raw(2, 2, vec![255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 0, 0, 0, 255]).unwrap();
    image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
    let mut s = session();
    {
        let d = s.doc_mut().unwrap();
        let wb = std::sync::Arc::make_mut(&mut d.wb);
        let id = wb.next_object_id();
        wb.sheet_mut(0).unwrap().images.push(Image {
            macro_name: None,
            crop: [0.0; 4],
            camera: None,
            locks: None,
            hidden: false,
            no_print: false,
            hyperlink: None,
            name: None,
            id,
            anchor: a,
            data: png.into(),
            mime: "image/png".into(),
            alt: String::new(),
            blip_ext: Vec::new(),
            border: None,
            link: None,
        });
    }
    s
}

/// The values in C3:C5 alone print on the same single page as A1.
fn baseline_with_values() -> Vec<String> {
    let mut s = session();
    s.execute("range.setValues", json!({"range": "C3", "values": [[1], [2], [3]]})).unwrap();
    pages(&mut s)
}

#[test]
fn a_wide_chart_with_positive_height_still_adds_a_column_band() {
    // Guard: the rule is only for zero-size objects.
    let p = pages(&mut with_chart(anchor(1, 0, 2000.0, 40.0)));
    assert!(p.len() > baseline_with_values().len(), "{p:?}");
}

#[test]
fn a_zero_height_chart_wider_than_the_page_adds_no_column_band() {
    let p = pages(&mut with_chart(anchor(1, 0, 2000.0, 0.0)));
    assert_eq!(p, baseline_with_values());
}

#[test]
fn a_zero_height_chart_far_below_the_data_adds_no_pages() {
    let p = pages(&mut with_chart(anchor(300, 0, 300.0, 0.0)));
    assert_eq!(p, baseline_with_values());
}

#[test]
fn a_zero_width_chart_far_to_the_right_adds_no_pages() {
    let p = pages(&mut with_chart(anchor(1, 40, 0.0, 300.0)));
    assert_eq!(p, baseline_with_values());
}

#[test]
fn a_zero_height_picture_wider_than_the_page_adds_no_column_band() {
    let p = pages(&mut with_picture(anchor(1, 0, 2000.0, 0.0)));
    assert_eq!(p, baseline());
}

#[test]
fn a_wide_picture_with_positive_height_still_adds_a_column_band() {
    let p = pages(&mut with_picture(anchor(1, 0, 2000.0, 40.0)));
    assert!(p.len() > baseline().len(), "{p:?}");
}

#[test]
fn a_zero_height_chart_is_still_saved() {
    let mut s = with_chart(anchor(1, 0, 2000.0, 0.0));
    let r = s.execute("file.saveBytes", json!({"format": "xlsx"})).unwrap();
    let mut back = Session::new();
    back.execute("file.open", json!({"name": "zero.xlsx", "base64": r["base64"].as_str().unwrap()})).unwrap();
    assert_eq!(back.doc().unwrap().wb.active().unwrap().charts.len(), 1, "the collapsed chart is kept in the file");
}
