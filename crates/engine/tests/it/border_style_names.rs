//! `home.borders` takes every one of Excel's 13 line styles by its SpreadsheetML name
//! (ECMA-376 Part 1 §18.18.3 ST_BorderStyle), and refuses an unknown style or preset without
//! changing anything, instead of silently drawing a thin line (P06-174, port of
//! storytold/gridcraft#3218).

use gridcraft_engine::Session;
use gridcraft_engine::model::BorderStyle;
use serde_json::{Value as Json, json};

/// Excel's 13 line styles, as `<border><top style="...">` names them.
const LINE_STYLES: [(&str, BorderStyle); 13] = [
    ("thin", BorderStyle::Thin),
    ("medium", BorderStyle::Medium),
    ("dashed", BorderStyle::Dashed),
    ("dotted", BorderStyle::Dotted),
    ("thick", BorderStyle::Thick),
    ("double", BorderStyle::Double),
    ("hair", BorderStyle::Hair),
    ("mediumDashed", BorderStyle::MediumDashed),
    ("dashDot", BorderStyle::DashDot),
    ("mediumDashDot", BorderStyle::MediumDashDot),
    ("dashDotDot", BorderStyle::DashDotDot),
    ("mediumDashDotDot", BorderStyle::MediumDashDotDot),
    ("slantDashDot", BorderStyle::SlantDashDot),
];

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({})).unwrap();
    s
}

fn top_style(s: &mut Session, cell: &str) -> Json {
    let c = s.execute("cell.get", json!({"cell": cell})).unwrap();
    c["style"]["borders"]["top"]["style"].clone()
}

fn as_json(style: BorderStyle) -> Json {
    serde_json::to_value(style).unwrap()
}

#[test]
fn every_excel_line_style_is_applied_by_name() {
    let mut s = session();
    for (row, (name, style)) in LINE_STYLES.iter().enumerate() {
        let cell = format!("B{}", row * 2 + 2);
        s.execute("home.borders", json!({"range": cell, "preset": "all", "style": name})).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(top_style(&mut s, &cell), as_json(*style), "style `{name}` on {cell}");
    }
}

#[test]
fn the_model_has_one_name_table_for_none_and_the_13_line_styles() {
    assert_eq!(BorderStyle::NAMES.len(), 14, "none and Excel's 13 line styles");
    assert_eq!(BorderStyle::from_name("none"), Some(BorderStyle::None));
    assert_eq!(BorderStyle::None.name(), "none");
    for (name, style) in LINE_STYLES {
        assert_eq!(BorderStyle::from_name(name), Some(style), "{name}");
        assert_eq!(style.name(), name, "{style:?}");
        assert!(BorderStyle::NAMES.contains(&(style, name)), "{name} in NAMES");
    }
    // Names are case-sensitive, as in the file format.
    assert_eq!(BorderStyle::from_name("Thin"), None);
    assert_eq!(BorderStyle::from_name("mediumdashdotdot"), None);
}

#[test]
fn an_unknown_style_is_refused_and_changes_nothing() {
    let mut s = session();
    let before = top_style(&mut s, "C3");
    for bad in ["Thin", "bold", "medium-dashed", ""] {
        let r = s.execute("home.borders", json!({"range": "C3", "preset": "all", "style": bad}));
        let err = r.expect_err(&format!("style `{bad}` must be refused")).to_string();
        assert!(err.contains("mediumDashDotDot"), "the error lists the valid names: {err}");
        assert_eq!(top_style(&mut s, "C3"), before, "style `{bad}` changed the cell");
    }
}

#[test]
fn an_unknown_preset_is_refused_and_changes_nothing() {
    let mut s = session();
    let before = top_style(&mut s, "D4");
    for bad in ["everything", "All", "outline"] {
        let r = s.execute("home.borders", json!({"range": "D4", "preset": bad, "style": "thin"}));
        let err = r.expect_err(&format!("preset `{bad}` must be refused")).to_string();
        assert!(err.contains("thickOutside"), "the error lists the valid presets: {err}");
        assert_eq!(top_style(&mut s, "D4"), before, "preset `{bad}` changed the cell");
    }
}

#[test]
fn known_presets_and_the_default_style_still_work() {
    let mut s = session();
    s.execute("home.borders", json!({"range": "E5", "preset": "all"})).unwrap();
    assert_eq!(top_style(&mut s, "E5"), as_json(BorderStyle::Thin), "style defaults to thin");
    s.execute("home.borders", json!({"range": "E5", "preset": "none"})).unwrap();
    assert_eq!(top_style(&mut s, "E5"), as_json(BorderStyle::None));
    for preset in [
        "all",
        "outside",
        "thickOutside",
        "inside",
        "insideHorizontal",
        "insideVertical",
        "topBottom",
        "topThickBottom",
        "topDoubleBottom",
        "diagonalDown",
        "diagonalUp",
        "bottom",
        "top",
        "left",
        "right",
        "thickBottom",
        "doubleBottom",
    ] {
        s.execute("home.borders", json!({"range": "F6:G7", "preset": preset, "style": "hair"})).unwrap_or_else(|e| panic!("preset {preset}: {e}"));
    }
}
