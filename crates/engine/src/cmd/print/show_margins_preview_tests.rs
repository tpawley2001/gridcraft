//! `file.printPreview` reports each page's margins, Center on page settings and where the printed
//! block sits on the paper, so File > Print can draw Excel's Show Margins guides over the preview.
//! Letter portrait is 612 x 792 pt; margins are inches (72 pt each).
use serde_json::json;

use super::*;

fn sheet_with_block(margins: Json, center_h: bool, center_v: bool) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    let rows: Vec<Vec<Json>> = (1..=3).map(|i| vec![json!(i), json!(i * 10), json!(i * 100)]).collect();
    s.execute("range.setValues", json!({"range": "A1", "values": rows})).unwrap();
    s.execute(
        "pageLayout.pageSetup",
        json!({"paper": "Letter", "orientation": "portrait", "margins": margins, "centerH": center_h, "centerV": center_v}),
    )
    .unwrap();
    s
}

fn first_page(s: &mut Session) -> Json {
    let pv = s.execute("file.printPreview", json!({})).unwrap();
    assert_eq!(pv["pages"], 1);
    pv["pageList"][0].clone()
}

fn num(v: &Json) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("expected a number, got {v}"))
}

fn close(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() <= 0.02, "{what}: {a} vs {b}");
}

const MARGINS: [(&str, f64); 6] = [("left", 1.0), ("right", 0.5), ("top", 2.0), ("bottom", 0.5), ("header", 0.4), ("footer", 0.3)];

fn margins_json() -> Json {
    let mut m = serde_json::Map::new();
    for (k, v) in MARGINS {
        m.insert(k.to_string(), json!(v));
    }
    Json::Object(m)
}

#[test]
fn page_entry_reports_the_sheet_margins_in_inches() {
    let mut s = sheet_with_block(margins_json(), false, false);
    let page = first_page(&mut s);
    for (k, v) in MARGINS {
        close(num(&page["margins"][k]), v, k);
    }
    assert_eq!(page["centerH"], false);
    assert_eq!(page["centerV"], false);
}

#[test]
fn uncentred_block_starts_at_the_left_and_top_margins() {
    let mut s = sheet_with_block(margins_json(), false, false);
    let page = first_page(&mut s);
    let c = &page["content"];
    close(num(&c["x"]), 72.0, "x = left margin");
    close(num(&c["y"]), 144.0, "y = top margin");
    let (w, h) = (num(&c["w"]), num(&c["h"]));
    assert!(w > 0.0 && w < 612.0 - 1.5 * 72.0, "w = {w}: three default columns fit inside the printable width");
    assert!(h > 0.0 && h < 792.0 - 2.5 * 72.0, "h = {h}: three default rows fit inside the printable height");
}

#[test]
fn centred_block_sits_in_the_middle_of_the_printable_area() {
    let mut s = sheet_with_block(margins_json(), true, true);
    let page = first_page(&mut s);
    assert_eq!(page["centerH"], true);
    assert_eq!(page["centerV"], true);
    let c = &page["content"];
    let (w, h) = (num(&c["w"]), num(&c["h"]));
    // Printable area: 612 - 72 - 36 = 504 pt wide from x = 72; 792 - 144 - 36 = 612 pt tall from y = 144.
    close(num(&c["x"]), 72.0 + (504.0 - w) / 2.0, "centred x");
    close(num(&c["y"]), 144.0 + (612.0 - h) / 2.0, "centred y");
}

#[test]
fn centring_does_not_change_the_block_size() {
    let mut plain = sheet_with_block(margins_json(), false, false);
    let mut centred = sheet_with_block(margins_json(), true, true);
    let (a, b) = (first_page(&mut plain), first_page(&mut centred));
    close(num(&a["content"]["w"]), num(&b["content"]["w"]), "w");
    close(num(&a["content"]["h"]), num(&b["content"]["h"]), "h");
}

#[test]
fn single_page_query_carries_the_same_fields() {
    let mut s = sheet_with_block(margins_json(), true, false);
    let listed = first_page(&mut s);
    let one = s.execute("file.printPreview", json!({"page": 1})).unwrap()["page"].clone();
    assert_eq!(one["margins"], listed["margins"]);
    assert_eq!(one["content"], listed["content"]);
    assert_eq!(one["centerH"], true);
}
