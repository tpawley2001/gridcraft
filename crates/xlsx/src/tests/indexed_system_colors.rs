//! Legacy colour indexes past the 64-entry palette (ECMA-376 Part 1 §18.8.27): 64 is the system
//! foreground (automatic), 65 the system background, which Excel draws white.

use crate::styles::read_color;
use crate::tables::INDEXED;
use crate::xml::parse;
use gridcraft_model::Color;

fn color(xml: &str) -> Color {
    let el = parse(xml.as_bytes()).unwrap();
    read_color(&el, &INDEXED)
}

#[test]
fn index_65_is_white() {
    assert_eq!(color(r#"<color indexed="65"/>"#), Color::Rgb(0xFFFFFF));
    assert_eq!(color(r#"<bgColor indexed="65"/>"#), Color::Rgb(0xFFFFFF));
    assert_eq!(color(r#"<fgColor indexed="65"/>"#), Color::Rgb(0xFFFFFF));
}

#[test]
fn index_64_and_past_65_stay_automatic() {
    assert_eq!(color(r#"<color indexed="64"/>"#), Color::Auto);
    assert_eq!(color(r#"<color indexed="66"/>"#), Color::Auto);
    assert_eq!(color(r#"<color indexed="200"/>"#), Color::Auto);
}

#[test]
fn palette_indexes_unchanged() {
    assert_eq!(color(r#"<color indexed="1"/>"#), Color::Rgb(0xFFFFFF));
    assert_eq!(color(r#"<color indexed="10"/>"#), Color::Rgb(0xFF0000));
    // A custom palette still wins for 0..=63.
    let el = parse(br#"<color indexed="10"/>"#).unwrap();
    let mut custom = INDEXED.to_vec();
    custom[10] = 0x123456;
    assert_eq!(read_color(&el, &custom), Color::Rgb(0x123456));
}
