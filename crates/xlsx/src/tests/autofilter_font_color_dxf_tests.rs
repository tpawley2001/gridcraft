//! AutoFilter color criteria (`colorFilter`, ECMA-376 Part 1 §18.3.2.1): Excel keeps the chosen
//! color of both kinds, cell color and font color (`cellColor="0"`), in the referenced dxf's
//! fill foreground color.
use gridcraft_model::{Color, FilterCriterion, Workbook};

use super::minimal;
use crate::{read_xlsx, write_xlsx};

const STYLES_REL: &str =
    r#"<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>"#;

/// A styles part whose dxf 0 has `dxf0` and dxf 1 a red font only.
fn styles(dxf0: &str) -> String {
    format!(
        r#"<?xml version="1.0"?><styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="1"><font><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf/></cellStyleXfs><cellXfs count="1"><xf/></cellXfs><dxfs count="2"><dxf>{dxf0}</dxf><dxf><font><color rgb="FF00B050"/></font></dxf></dxfs></styleSheet>"#
    )
}

const RED_FILL: &str = r#"<fill><patternFill patternType="solid"><fgColor rgb="FFFF0000"/><bgColor rgb="FFFF0000"/></patternFill></fill>"#;
const THEME_FILL: &str = r#"<fill><patternFill patternType="solid"><fgColor theme="5"/><bgColor theme="5"/></patternFill></fill>"#;

fn book(dxf0: &str, filter: &str) -> Workbook {
    let body = format!(
        r#"<sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>N</t></is></c></row><row r="2"><c r="A2"><v>1</v></c></row></sheetData><autoFilter ref="A1:A2"><filterColumn colId="0">{filter}</filterColumn></autoFilter>"#
    );
    read_xlsx(&minimal(&body, &[("xl/styles.xml", &styles(dxf0))], STYLES_REL, "")).unwrap().0
}

fn criterion(wb: &Workbook) -> FilterCriterion {
    wb.sheets[0].autofilter.as_ref().expect("autofilter").criteria[0].1.clone()
}

fn saved(wb: &Workbook) -> Workbook {
    read_xlsx(&write_xlsx(wb).unwrap()).unwrap().0
}

/// The `<dxf>` element the saved file's `colorFilter` points at.
fn saved_dxf(wb: &Workbook) -> String {
    let bytes = write_xlsx(wb).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut part = |name: &str| {
        let mut s = String::new();
        std::io::Read::read_to_string(&mut zip.by_name(name).unwrap(), &mut s).unwrap();
        s
    };
    let sheet = part("xl/worksheets/sheet1.xml");
    let styles = part("xl/styles.xml");
    let id: usize = sheet.split("<colorFilter dxfId=\"").nth(1).unwrap().split('"').next().unwrap().parse().unwrap();
    let dxfs = styles.split("<dxfs").nth(1).unwrap();
    dxfs.split("<dxf>").nth(id + 1).map(|d| d.split("</dxf>").next().unwrap().to_string()).unwrap_or_else(|| {
        // `<dxf/>` (empty) carries no color either.
        String::new()
    })
}

#[test]
fn a_font_color_criterion_reads_its_color_from_the_dxf_fill() {
    let wb = book(RED_FILL, r#"<colorFilter dxfId="0" cellColor="0"/>"#);
    assert_eq!(criterion(&wb), FilterCriterion::FontColor(Color::Rgb(0xFF0000)));
}

#[test]
fn a_font_color_criterion_with_a_theme_color_matches_the_same_cell_color_criterion() {
    let font = book(THEME_FILL, r#"<colorFilter dxfId="0" cellColor="0"/>"#);
    let fill = book(THEME_FILL, r#"<colorFilter dxfId="0"/>"#);
    let FilterCriterion::FillColor(c) = criterion(&fill) else { panic!("cell color criterion") };
    assert_ne!(c, Color::Auto);
    assert_eq!(criterion(&font), FilterCriterion::FontColor(c));
}

#[test]
fn a_font_color_in_the_dxf_font_is_still_read() {
    let wb = book(RED_FILL, r#"<colorFilter dxfId="1" cellColor="0"/>"#);
    assert_eq!(criterion(&wb), FilterCriterion::FontColor(Color::Rgb(0x00B050)));
}

#[test]
fn a_font_color_criterion_is_saved_in_the_dxf_fill_as_excel_does() {
    let wb = book(RED_FILL, r#"<colorFilter dxfId="0" cellColor="0"/>"#);
    let dxf = saved_dxf(&wb);
    assert!(dxf.contains("<fgColor rgb=\"FFFF0000\""), "{dxf}");
    let back = saved(&wb);
    assert_eq!(criterion(&back), FilterCriterion::FontColor(Color::Rgb(0xFF0000)));
}

#[test]
fn a_font_color_read_from_the_dxf_font_is_saved_in_the_fill_and_survives() {
    let wb = book(RED_FILL, r#"<colorFilter dxfId="1" cellColor="0"/>"#);
    let dxf = saved_dxf(&wb);
    assert!(dxf.contains("<fgColor rgb=\"FF00B050\""), "{dxf}");
    assert_eq!(criterion(&saved(&wb)), FilterCriterion::FontColor(Color::Rgb(0x00B050)));
}

#[test]
fn a_cell_color_criterion_is_unchanged() {
    let wb = book(RED_FILL, r#"<colorFilter dxfId="0"/>"#);
    assert_eq!(criterion(&wb), FilterCriterion::FillColor(Color::Rgb(0xFF0000)));
    assert_eq!(criterion(&saved(&wb)), FilterCriterion::FillColor(Color::Rgb(0xFF0000)));
    assert!(saved_dxf(&wb).contains("<fgColor rgb=\"FFFF0000\""));
}
