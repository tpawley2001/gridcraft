//! A frozen sheet's `<sheetView topLeftCell>` (the frozen area's own scroll position, ECMA-376 Part 1 §18.3.1.87) is kept
//! on save next to the scrolling pane's `<pane topLeftCell>` (§18.3.1.66). From storytold/gridcraft#3535.

use std::io::Read;

use super::minimal;
use crate::{read_xlsx, write_xlsx};

fn sheet_xml(bytes: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut s = String::new();
    zip.by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut s).unwrap();
    s
}

/// Opens a one-sheet package with `views` as its `<sheetViews>` content and saves it again.
fn resave(views: &str) -> String {
    let body = format!(r#"<sheetViews>{views}</sheetViews><sheetData><row r="1"><c r="A1"><v>1</v></c></row></sheetData>"#);
    let (wb, _) = read_xlsx(&minimal(&body, &[], "", "")).unwrap();
    sheet_xml(&write_xlsx(&wb).unwrap())
}

/// The `<sheetView ...>` start tag and the `<pane .../>` element of the written sheet.
fn view_and_pane(xml: &str) -> (String, Option<String>) {
    let start = xml.find("<sheetView ").expect("a sheetView");
    let view = xml[start..start + xml[start..].find('>').unwrap() + 1].to_string();
    let pane = xml.find("<pane ").map(|p| xml[p..p + xml[p..].find("/>").unwrap() + 2].to_string());
    (view, pane)
}

#[test]
fn frozen_rows_scrolled_right_keep_both_positions() {
    let xml = resave(
        r#"<sheetView tabSelected="1" topLeftCell="AD1" workbookViewId="0"><pane ySplit="8" topLeftCell="AD9" activePane="bottomLeft" state="frozen"/></sheetView>"#,
    );
    let (view, pane) = view_and_pane(&xml);
    assert!(view.contains(r#"topLeftCell="AD1""#), "{view}");
    let pane = pane.expect("frozen pane written");
    assert!(pane.contains(r#"ySplit="8""#) && pane.contains(r#"topLeftCell="AD9""#) && pane.contains(r#"state="frozen""#), "{pane}");
}

#[test]
fn frozen_rows_and_columns_keep_both_positions() {
    let xml = resave(
        r#"<sheetView workbookViewId="0" topLeftCell="C5"><pane xSplit="2" ySplit="3" topLeftCell="F40" activePane="bottomRight" state="frozen"/></sheetView>"#,
    );
    let (view, pane) = view_and_pane(&xml);
    assert!(view.contains(r#"topLeftCell="C5""#), "{view}");
    assert!(pane.unwrap().contains(r#"topLeftCell="F40""#));
}

#[test]
fn a_frozen_sheet_without_a_view_position_does_not_gain_one() {
    let xml = resave(r#"<sheetView workbookViewId="0"><pane ySplit="1" topLeftCell="A20" activePane="bottomLeft" state="frozen"/></sheetView>"#);
    let (view, pane) = view_and_pane(&xml);
    assert!(!view.contains("topLeftCell"), "{view}");
    assert!(pane.unwrap().contains(r#"topLeftCell="A20""#));
}

#[test]
fn an_unfrozen_sheet_keeps_its_scroll_position_as_before() {
    let xml = resave(r#"<sheetView workbookViewId="0" topLeftCell="B7"/>"#);
    let (view, pane) = view_and_pane(&xml);
    assert!(view.contains(r#"topLeftCell="B7""#), "{view}");
    assert!(pane.is_none(), "{xml}");
}

#[test]
fn the_frozen_view_position_survives_a_second_save() {
    let body = r#"<sheetViews><sheetView topLeftCell="AD1" workbookViewId="0"><pane ySplit="8" topLeftCell="AD9" activePane="bottomLeft" state="frozen"/></sheetView></sheetViews><sheetData/>"#;
    let (wb, _) = read_xlsx(&minimal(body, &[], "", "")).unwrap();
    let (back, _) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    let (view, _) = view_and_pane(&sheet_xml(&write_xlsx(&back).unwrap()));
    assert!(view.contains(r#"topLeftCell="AD1""#), "{view}");
}
