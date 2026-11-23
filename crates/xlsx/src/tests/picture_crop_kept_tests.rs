//! A cropped picture (`xdr:pic/xdr:blipFill/a:srcRect`, ECMA-376 Part 1 §20.1.8.55: l/t/r/b in
//! 1/1000ths of a percent cut off each edge; negative = outset) keeps its crop through open + save.
//! Packages are built in code.

use std::io::Read;

use super::make_zip;
use crate::{read_xlsx, write_xlsx};

const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const PNG: &[u8] = b"\x89\x50\x4e\x47\x0d\x0a\x1a\x0a\x00\x00\x00\x0d\x49\x48\x44\x52\x00\x00\x00\x01\x00\x00\x00\x01\x08\x02\x00\x00\x00\x90\x77\x53\xde\x00\x00\x00\x0c\x49\x44\x41\x54\x78\x9c\x63\xf8\xcf\xc0\x00\x00\x03\x01\x01\x00\xc9\xfe\x92\xef\x00\x00\x00\x00\x49\x45\x4e\x44\xae\x42\x60\x82";

/// One sheet whose drawing holds one picture of image1.png; `src` is what follows `a:blip`
/// inside its `xdr:blipFill`.
fn package(src: &str) -> Vec<u8> {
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
    let drawing = format!(
        r#"<?xml version="1.0"?><xdr:wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="{NS_R}"><xdr:twoCellAnchor><xdr:from><xdr:col>1</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>1</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from><xdr:to><xdr:col>4</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>6</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to><xdr:pic><xdr:nvPicPr><xdr:cNvPr id="2" name="Picture 1"/><xdr:cNvPicPr/></xdr:nvPicPr><xdr:blipFill><a:blip r:embed="rId1"/>{src}<a:stretch><a:fillRect/></a:stretch></xdr:blipFill><xdr:spPr><a:xfrm><a:off x="609600" y="190500"/><a:ext cx="1828800" cy="952500"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></xdr:spPr></xdr:pic><xdr:clientData/></xdr:twoCellAnchor></xdr:wsDr>"#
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

/// The picture's `xdr:blipFill` (from `<xdr:blipFill` up to `</xdr:blipFill>`) in a saved workbook.
fn blip_fill_in(bytes: &[u8]) -> String {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    z.by_name("xl/drawings/drawing1.xml").unwrap().read_to_string(&mut xml).unwrap();
    let start = xml.find("<xdr:blipFill").unwrap_or_else(|| panic!("the picture has no xdr:blipFill: {xml}"));
    let end = xml[start..].find("</xdr:blipFill>").unwrap_or_else(|| panic!("xdr:blipFill is not closed: {xml}"));
    xml[start..start + end].to_string()
}

/// Open + save a picture whose `xdr:blipFill` holds `src` after its blip; the written `xdr:blipFill`.
fn saved(src: &str) -> String {
    let (wb, _) = read_xlsx(&package(src)).unwrap();
    assert_eq!(wb.sheets[0].images.len(), 1, "the picture opens");
    blip_fill_in(&write_xlsx(&wb).unwrap())
}

/// The `a:srcRect` element in `blip_fill`, or None.
fn src_rect(blip_fill: &str) -> Option<String> {
    let s = blip_fill.find("<a:srcRect")?;
    let e = blip_fill[s..].find("/>")?;
    Some(blip_fill[s..s + e + 2].to_string())
}

/// `attr="val"` is in the element, and no other crop attribute is.
fn has_only(el: &str, want: &[(&str, &str)]) -> bool {
    ["l", "t", "r", "b"].iter().all(|a| {
        let needle = format!(" {a}=\"");
        match want.iter().find(|(n, _)| n == a) {
            Some((_, v)) => el.contains(&format!(" {a}=\"{v}\"")),
            None => !el.contains(&needle),
        }
    })
}

#[test]
fn crop_is_read_and_written_back_in_place() {
    let got = saved(r#"<a:srcRect l="10000" t="5000" r="20000"/>"#);
    let el = src_rect(&got).unwrap_or_else(|| panic!("the crop was dropped: {got}"));
    assert!(has_only(&el, &[("l", "10000"), ("t", "5000"), ("r", "20000")]), "{el}");
    let (b, s, st) = (got.find("<a:blip").unwrap(), got.find("<a:srcRect").unwrap(), got.find("<a:stretch").unwrap());
    assert!(b < s && s < st, "srcRect sits between blip and stretch: {got}");
}

#[test]
fn an_outset_survives() {
    let got = saved(r#"<a:srcRect l="-25000" b="12500"/>"#);
    let el = src_rect(&got).unwrap_or_else(|| panic!("the outset was dropped: {got}"));
    assert!(has_only(&el, &[("l", "-25000"), ("b", "12500")]), "{el}");
}

#[test]
fn no_crop_is_not_invented() {
    for src in ["", "<a:srcRect/>", r#"<a:srcRect l="0" t="0" r="0" b="0"/>"#] {
        let got = saved(src);
        assert!(src_rect(&got).is_none(), "{src:?}: {got}");
    }
}

#[test]
fn crop_survives_a_second_save() {
    let first = write_xlsx(&read_xlsx(&package(r#"<a:srcRect t="33333" r="1"/>"#)).unwrap().0).unwrap();
    let again = blip_fill_in(&write_xlsx(&read_xlsx(&first).unwrap().0).unwrap());
    let el = src_rect(&again).unwrap_or_else(|| panic!("lost on the second save: {again}"));
    assert!(has_only(&el, &[("t", "33333"), ("r", "1")]), "{el}");
}
