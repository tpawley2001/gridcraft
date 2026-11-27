//! Shapes and text boxes linked to a cell (`xdr:sp textlink`, ECMA-376 Part 1 §20.5.2.29) keep the link
//! on open + save, and their text body holds the linked cell's text in a `TxLink` field, which Excel
//! requires whenever `textlink` is set. Packages are built in code.

use std::io::Read;

use super::make_zip;
use crate::{read_xlsx, write_xlsx};

const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";

const CONTENT_TYPES: &str = r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/drawings/drawing1.xml" ContentType="application/vnd.openxmlformats-officedocument.drawing+xml"/></Types>"#;
const ROOT_RELS: &str = r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;

/// A text box at column `col`, linked through `textlink` (written as given), whose stored text is `text`.
fn linked_box(id: u32, col: u32, textlink: &str, text: &str) -> String {
    format!(
        r#"<xdr:twoCellAnchor><xdr:from><xdr:col>{col}</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>3</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:from><xdr:to><xdr:col>{}</xdr:col><xdr:colOff>0</xdr:colOff><xdr:row>6</xdr:row><xdr:rowOff>0</xdr:rowOff></xdr:to><xdr:sp macro="" textlink="{textlink}"><xdr:nvSpPr><xdr:cNvPr id="{id}" name="TextBox {id}"/><xdr:cNvSpPr txBox="1"/></xdr:nvSpPr><xdr:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1905000" cy="571500"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></xdr:spPr><xdr:txBody><a:bodyPr/><a:lstStyle/><a:p><a:fld id="{{6C2F1B3E-0D4A-4B8E-9F11-2A7C5D90E{id:03}}}" type="TxLink"><a:rPr lang="en-US" sz="1100"/><a:pPr/><a:t>{text}</a:t></a:fld><a:endParaRPr lang="en-US" sz="1100"/></a:p></xdr:txBody></xdr:sp><xdr:clientData/></xdr:twoCellAnchor>"#,
        col + 3
    )
}

/// Sheet "Main" (A1 = 42, with the drawing) and sheet "Data" (B2 = the text "North").
fn package(anchors: &[String]) -> Vec<u8> {
    let workbook = format!(
        r#"<?xml version="1.0"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheets><sheet name="Main" sheetId="1" r:id="rId1"/><sheet name="Data" sheetId="2" r:id="rId2"/></sheets></workbook>"#
    );
    let wb_rels = format!(
        r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{NS_R}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="{NS_R}/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#
    );
    let sheet1 = format!(
        r#"<?xml version="1.0"?><worksheet xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheetData><row r="1"><c r="A1"><v>42</v></c></row></sheetData><drawing r:id="rId1"/></worksheet>"#
    );
    let sheet2 = format!(
        r#"<?xml version="1.0"?><worksheet xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheetData><row r="2"><c r="B2" t="inlineStr"><is><t>North</t></is></c></row></sheetData></worksheet>"#
    );
    let sheet1_rels = format!(
        r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{NS_R}/drawing" Target="../drawings/drawing1.xml"/></Relationships>"#
    );
    let drawing = format!(
        r#"<?xml version="1.0"?><xdr:wsDr xmlns:xdr="http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="{NS_R}">{}</xdr:wsDr>"#,
        anchors.concat()
    );
    make_zip(&[
        ("[Content_Types].xml", CONTENT_TYPES.as_bytes()),
        ("_rels/.rels", ROOT_RELS.as_bytes()),
        ("xl/workbook.xml", workbook.as_bytes()),
        ("xl/_rels/workbook.xml.rels", wb_rels.as_bytes()),
        ("xl/worksheets/sheet1.xml", sheet1.as_bytes()),
        ("xl/worksheets/sheet2.xml", sheet2.as_bytes()),
        ("xl/worksheets/_rels/sheet1.xml.rels", sheet1_rels.as_bytes()),
        ("xl/drawings/drawing1.xml", drawing.as_bytes()),
    ])
}

/// The saved drawing part of sheet "Main" after open + save (+ a second open + save when `twice`).
fn saved_drawing(pkg: &[u8], twice: bool) -> String {
    let (wb, _) = read_xlsx(pkg).unwrap();
    let mut out = write_xlsx(&wb).unwrap();
    if twice {
        let (wb2, _) = read_xlsx(&out).unwrap();
        out = write_xlsx(&wb2).unwrap();
    }
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(out)).unwrap();
    let names: Vec<String> = z.file_names().filter_map(Result::ok).map(|n| n.to_string()).collect();
    let name =
        names.iter().find(|n| n.starts_with("xl/drawings/") && n.ends_with(".xml") && !n.contains("_rels")).expect("no drawing part written").clone();
    let mut s = String::new();
    z.by_name(&name).unwrap().read_to_string(&mut s).unwrap();
    s
}

/// The `xdr:sp` element (open tag through `</xdr:sp>`) of the shape named `name`.
fn sp_of(drawing: &str, name: &str) -> String {
    let at = drawing.find(&format!("name=\"{name}\"")).unwrap_or_else(|| panic!("{name} not written: {drawing}"));
    let start = drawing[..at].rfind("<xdr:sp ").expect("shape open tag");
    let end = at + drawing[at..].find("</xdr:sp>").expect("shape close tag");
    drawing[start..end].to_string()
}

/// The `textlink` attribute value written on the shape's open tag.
fn textlink(sp: &str) -> String {
    let open = &sp[..sp.find('>').unwrap()];
    let i = open.find("textlink=\"").unwrap_or_else(|| panic!("no textlink attribute: {open}")) + "textlink=\"".len();
    open[i..i + open[i..].find('"').unwrap()].to_string()
}

/// The text of the shape's `TxLink` field, if it has one.
fn txlink_text(sp: &str) -> Option<String> {
    let f = sp.find("type=\"TxLink\"")?;
    let rest = &sp[f..];
    let end = rest.find("</a:fld>")?;
    let t = rest[..end].find("<a:t>")? + "<a:t>".len();
    let t_end = t + rest[t..end].find("</a:t>")?;
    Some(rest[t..t_end].to_string())
}

#[test]
fn a_text_box_linked_to_a_cell_keeps_its_link_and_shows_the_cells_text() {
    for twice in [false, true] {
        let d = saved_drawing(&package(&[linked_box(2, 3, "$A$1", "stale")]), twice);
        let sp = sp_of(&d, "TextBox 2");
        assert_eq!(textlink(&sp), "$A$1", "twice={twice}: {sp}");
        assert!(sp.contains("<xdr:txBody>"), "Excel needs a text body when textlink is set: {sp}");
        assert_eq!(txlink_text(&sp).as_deref(), Some("42"), "twice={twice}: {sp}");
    }
}

#[test]
fn a_link_to_another_sheet_is_kept() {
    let d = saved_drawing(&package(&[linked_box(2, 3, "Data!$B$2", "old")]), true);
    let sp = sp_of(&d, "TextBox 2");
    assert_eq!(textlink(&sp), "Data!$B$2", "{sp}");
    assert_eq!(txlink_text(&sp).as_deref(), Some("North"), "{sp}");
}

#[test]
fn an_unlinked_text_box_keeps_an_empty_textlink_and_its_field_text() {
    let d = saved_drawing(&package(&[linked_box(2, 3, "", "Plain words"), linked_box(3, 8, "$A$1", "stale")]), false);
    let plain = sp_of(&d, "TextBox 2");
    assert_eq!(textlink(&plain), "", "{plain}");
    assert!(plain.contains("Plain words"), "an a:fld run's text is the shape's text: {plain}");
    let linked = sp_of(&d, "TextBox 3");
    assert_eq!(textlink(&linked), "$A$1", "{linked}");
}
