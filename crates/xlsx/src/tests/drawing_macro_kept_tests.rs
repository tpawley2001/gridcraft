//! A picture's or shape's assigned macro (Excel's Assign Macro: the `macro` attribute of
//! `xdr:pic` / `xdr:sp`, ECMA-376 Part 1 §20.5.2) survives open + save, verbatim
//! (storytold/gridcraft issue #4541). Packages are built in code.

use std::io::Read;

use super::make_zip;
use crate::{read_xlsx, write_xlsx};

const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const PNG: &[u8] = b"\x89\x50\x4e\x47\x0d\x0a\x1a\x0a\x00\x00\x00\x0d\x49\x48\x44\x52\x00\x00\x00\x01\x00\x00\x00\x01\x08\x02\x00\x00\x00\x90\x77\x53\xde\x00\x00\x00\x0c\x49\x44\x41\x54\x78\x9c\x63\xf8\xcf\xc0\x00\x00\x03\x01\x01\x00\xc9\xfe\x92\xef\x00\x00\x00\x00\x49\x45\x4e\x44\xae\x42\x60\x82";

fn anchor(row: u32, object: &str) -> String {
    format!(
        r#"<xdr:twoCellAnchor><xdr:from><xdr:col>1</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{row}</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from><xdr:to><xdr:col>3</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>{}</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to>{object}<xdr:clientData/></xdr:twoCellAnchor>"#,
        row + 3
    )
}

/// A picture of image1.png; `attrs` goes inside the `<xdr:pic` start tag.
fn pic(id: u32, name: &str, attrs: &str) -> String {
    format!(
        r#"<xdr:pic{attrs}><xdr:nvPicPr><xdr:cNvPr id="{id}" name="{name}"/><xdr:cNvPicPr/></xdr:nvPicPr><xdr:blipFill><a:blip r:embed="rId1"/><a:stretch><a:fillRect/></a:stretch></xdr:blipFill><xdr:spPr><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></xdr:spPr></xdr:pic>"#
    )
}

/// A rectangle shape with the given `macro` attribute value (already escaped).
fn rect(id: u32, name: &str, macro_attr: &str) -> String {
    format!(
        r#"<xdr:sp macro="{macro_attr}" textlink=""><xdr:nvSpPr><xdr:cNvPr id="{id}" name="{name}"/><xdr:cNvSpPr/></xdr:nvSpPr><xdr:spPr><a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:solidFill><a:srgbClr val="4472C4"/></a:solidFill></xdr:spPr></xdr:sp>"#
    )
}

fn package(objects: &[String]) -> Vec<u8> {
    let ct = r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="png" ContentType="image/png"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/drawings/drawing1.xml" ContentType="application/vnd.openxmlformats-officedocument.drawing+xml"/></Types>"#;
    let root = format!(
        r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{NS_R}/officeDocument" Target="xl/workbook.xml"/></Relationships>"#
    );
    let wb = format!(
        r#"<?xml version="1.0"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    );
    let wb_rels = format!(
        r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{NS_R}/worksheet" Target="worksheets/sheet1.xml"/></Relationships>"#
    );
    let sheet = format!(
        r#"<?xml version="1.0"?><worksheet xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheetData><row r="1"><c r="A1"><v>1</v></c></row></sheetData><drawing r:id="rId1"/></worksheet>"#
    );
    let sheet_rels = format!(
        r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{NS_R}/drawing" Target="../drawings/drawing1.xml"/></Relationships>"#
    );
    let anchors: String = objects.iter().enumerate().map(|(i, o)| anchor(1 + 4 * i as u32, o)).collect();
    let drawing = format!(
        r#"<?xml version="1.0"?><xdr:wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="{NS_R}">{anchors}</xdr:wsDr>"#
    );
    let d_rels = format!(
        r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{NS_R}/image" Target="../media/image1.png"/></Relationships>"#
    );
    make_zip(&[
        ("[Content_Types].xml", ct.as_bytes()),
        ("_rels/.rels", root.as_bytes()),
        ("xl/workbook.xml", wb.as_bytes()),
        ("xl/_rels/workbook.xml.rels", wb_rels.as_bytes()),
        ("xl/worksheets/sheet1.xml", sheet.as_bytes()),
        ("xl/worksheets/_rels/sheet1.xml.rels", sheet_rels.as_bytes()),
        ("xl/drawings/drawing1.xml", drawing.as_bytes()),
        ("xl/drawings/_rels/drawing1.xml.rels", d_rels.as_bytes()),
        ("xl/media/image1.png", PNG),
    ])
}

/// Open + save; the saved drawing part.
fn saved_drawing(objects: &[String]) -> String {
    let (wb, _) = read_xlsx(&package(objects)).unwrap();
    let bytes = write_xlsx(&wb).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let name = z
        .file_names()
        .filter_map(Result::ok)
        .find(|n| n.starts_with("xl/drawings/") && n.ends_with(".xml") && !n.contains("_rels"))
        .unwrap()
        .to_string();
    let mut xml = String::new();
    z.by_name(&name).unwrap().read_to_string(&mut xml).unwrap();
    xml
}

/// The start tag (`<xdr:pic ...>` or `<xdr:sp ...>`) of the object whose `cNvPr name` is `name`.
fn start_tag(xml: &str, tag: &str, name: &str) -> String {
    let at = xml.find(&format!("name=\"{name}\"")).unwrap_or_else(|| panic!("{name} was not written: {xml}"));
    let open = format!("<{tag}");
    let start = xml[..at]
        .match_indices(&open)
        .filter(|(i, _)| matches!(xml.as_bytes().get(i + open.len()), Some(b' ' | b'>')))
        .map(|(i, _)| i)
        .last()
        .unwrap_or_else(|| panic!("no <{tag} before {name}: {xml}"));
    xml[start..start + xml[start..].find('>').unwrap() + 1].to_string()
}

/// The `macro` attribute of a start tag, if any.
fn macro_of(tag: &str) -> Option<String> {
    tag.split(" macro=\"").nth(1).map(|r| r.split('"').next().unwrap().to_string())
}

#[test]
fn a_picture_keeps_its_assigned_macro() {
    let xml = saved_drawing(&[pic(2, "Button Picture", r#" macro="[0]!MySub""#)]);
    let tag = start_tag(&xml, "xdr:pic", "Button Picture");
    assert_eq!(macro_of(&tag).as_deref(), Some("[0]!MySub"), "{tag}");
}

#[test]
fn a_picture_without_a_macro_gets_none() {
    let xml = saved_drawing(&[pic(2, "Plain Picture", "")]);
    let tag = start_tag(&xml, "xdr:pic", "Plain Picture");
    assert!(macro_of(&tag).is_none_or(|m| m.is_empty()), "{tag}");
}

#[test]
fn a_shape_keeps_its_assigned_macro_escaped() {
    let xml = saved_drawing(&[rect(3, "Run Button", "'Book 1.xlsm'!Module1.Run&amp;Go"), rect(4, "Plain Box", "")]);
    let tag = start_tag(&xml, "xdr:sp", "Run Button");
    assert_eq!(macro_of(&tag).as_deref(), Some("'Book 1.xlsm'!Module1.Run&amp;Go"), "{tag}");
    let plain = start_tag(&xml, "xdr:sp", "Plain Box");
    assert!(macro_of(&plain).is_none_or(|m| m.is_empty()), "{plain}");
}

#[test]
fn pictures_and_shapes_keep_their_own_macros_side_by_side() {
    let xml = saved_drawing(&[pic(2, "P1", r#" macro="[0]!First""#), rect(3, "S1", "[0]!Second"), pic(4, "P2", r#" macro="[0]!Third""#)]);
    assert_eq!(macro_of(&start_tag(&xml, "xdr:pic", "P1")).as_deref(), Some("[0]!First"));
    assert_eq!(macro_of(&start_tag(&xml, "xdr:sp", "S1")).as_deref(), Some("[0]!Second"));
    assert_eq!(macro_of(&start_tag(&xml, "xdr:pic", "P2")).as_deref(), Some("[0]!Third"));
}
