//! Review › Check Accessibility warns about cells whose text colour is too close to the background
//! (WCAG 2.1 AA: 4.5:1, or 3:1 for text of 18 pt and up).

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn contrast_count(font: &str, fill: Option<&str>, size: f64, value: Json) -> Option<u64> {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "B2", "values": [[value]]})).unwrap();
    s.execute("home.fontColor", json!({"range": "B2", "color": font})).unwrap();
    if let Some(fill) = fill {
        s.execute("home.fillColor", json!({"range": "B2", "color": fill})).unwrap();
    }
    s.execute("selection.set", json!({"range": "B2"})).unwrap();
    s.execute("home.fontSize", json!({"size": size})).unwrap();
    let all = s.execute("review.checkAccessibility", json!({})).unwrap();
    let found: Vec<Json> = all.as_array().unwrap().iter().filter(|i| i["issue"] == "Hard-to-read text contrast").cloned().collect();
    assert!(found.len() <= 1, "{found:?}");
    found.first().map(|i| {
        assert_eq!(i["sheet"], "Sheet1");
        i["count"].as_u64().unwrap()
    })
}

#[test]
fn low_contrast_text_is_counted() {
    for (font, fill, size) in [("#777777", None, 11.0), ("#FFFF00", None, 11.0), ("#949494", None, 11.0), ("#959595", None, 18.0)] {
        assert_eq!(contrast_count(font, fill, size, json!("Total")), Some(1), "{font} {fill:?} {size}");
    }
    assert_eq!(contrast_count("#FFFF00", None, 11.0, json!(42)), Some(1));
}

#[test]
fn readable_text_is_not_counted() {
    for (font, fill, size) in [("#767676", None, 11.0), ("#000000", None, 11.0), ("#FFFFFF", Some("#0000FF"), 11.0), ("#949494", None, 18.0)] {
        assert_eq!(contrast_count(font, fill, size, json!("Total")), None, "{font} {fill:?} {size}");
    }
}

#[test]
fn empty_cells_are_not_counted() {
    assert_eq!(contrast_count("#FFFF00", None, 11.0, json!(null)), None);
}
