//! Review › Check Accessibility follows Excel's Accessibility Checker rules: alt text must not be (or
//! contain) a picture file name, and a workbook should have no blank sheets.

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

fn issues(s: &mut Session, issue: &str) -> Vec<Json> {
    let all = s.execute("review.checkAccessibility", json!({})).unwrap();
    all.as_array().unwrap().iter().filter(|i| i["issue"] == issue).cloned().collect()
}

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["data"]]})).unwrap();
    s
}

fn alt_reported(alt: &str) -> bool {
    let mut s = book();
    s.execute("insert.picture", json!({"base64": PNG, "mime": "image/png", "at": "C5", "alt": alt})).unwrap();
    let found = issues(&mut s, "Missing alternative text");
    assert!(found.len() <= 1, "{alt}: {found:?}");
    found.first().is_some_and(|i| {
        assert_eq!(i["sheet"], "Sheet1", "{alt}");
        assert_eq!(i["reason"], "fileName", "{alt}: {i}");
        assert!(i["object"].as_str().is_some_and(|o| !o.is_empty()), "{alt}: {i}");
        true
    })
}

#[test]
fn alt_text_that_is_a_picture_file_name_is_reported() {
    for alt in ["photo.PNG", r"C:\Users\me\Pictures\IMG_0042.jpg", "logo.svg shown in the header", "Chart of sales (q3.emf)", "/home/a/scan.tiff"] {
        assert!(alt_reported(alt), "{alt}");
    }
}

#[test]
fn descriptive_alt_text_is_not_reported() {
    for alt in ["Quarterly sales by region, bar chart", "Version 2.5 of the logo", "See report.pdf for details", "jpg", "A .png file icon"] {
        assert!(!alt_reported(alt), "{alt}");
    }
}

#[test]
fn empty_alt_text_keeps_its_own_report() {
    let mut s = book();
    s.execute("insert.picture", json!({"base64": PNG, "mime": "image/png", "at": "C5"})).unwrap();
    let found = issues(&mut s, "Missing alternative text");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_ne!(found[0]["reason"], "fileName");
}

#[test]
fn blank_sheets_are_reported() {
    let mut s = book();
    s.execute("home.insertSheet", json!({"name": "Empty"})).unwrap();
    s.execute("home.insertSheet", json!({"name": "Picture only"})).unwrap();
    s.execute("insert.picture", json!({"base64": PNG, "mime": "image/png", "at": "B2", "alt": "Company logo"})).unwrap();
    s.execute("home.insertSheet", json!({"name": "Formula"})).unwrap();
    s.execute("range.setValues", json!({"range": "B3", "values": [["=Sheet1!A1"]]})).unwrap();
    let found = issues(&mut s, "Blank sheet");
    let names: Vec<&str> = found.iter().map(|i| i["sheet"].as_str().unwrap()).collect();
    assert_eq!(names, ["Empty"], "{found:?}");
}

#[test]
fn formatting_alone_does_not_make_a_sheet_non_blank() {
    let mut s = book();
    s.execute("home.insertSheet", json!({"name": "Styled"})).unwrap();
    s.execute("selection.set", json!({"range": "A1:B4"})).unwrap();
    s.execute("home.numberFormat", json!({"code": "0.00"})).unwrap();
    let found = issues(&mut s, "Blank sheet");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["sheet"], "Styled");
}
