//! Header and footer pictures (`&G`) print. A sheet's `<headerFooter>` (ECMA-376 Part 1 §18.3.1.46) puts `&G`
//! in a section; the picture itself is a VML shape in the part named by `<legacyDrawingHF>` (§18.3.1.51),
//! whose id says where it goes (`CH` = centre header of odd/default pages), whose `style` gives its size,
//! and whose `<v:imagedata o:relid>` names the image. Excel prints the picture at `&G` and never moves
//! cells for it.

use std::io::Write;

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

const NS_MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const NS_PKG_R: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const CT: &str = "application/vnd.openxmlformats-officedocument";

/// A 2 x 2 pixel opaque RGB PNG (valid CRCs, so it decodes).
const PNG_2X2: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x02,
    0x08, 0x02, 0x00, 0x00, 0x00, 0xFD, 0xD4, 0x9A, 0x73, 0x00, 0x00, 0x00, 0x12, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x10, 0x89, 0x5A, 0x20,
    0x12, 0xB5, 0x80, 0x01, 0x42, 0x01, 0x00, 0x1B, 0x66, 0x04, 0x39, 0xA5, 0x26, 0x44, 0xD9, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

fn rels(items: &[(&str, &str, &str)]) -> String {
    let mut s = format!(r#"<?xml version="1.0"?><Relationships xmlns="{NS_PKG_R}">"#);
    for (id, ty, target) in items {
        s.push_str(&format!(r#"<Relationship Id="{id}" Type="{NS_R}/{ty}" Target="{target}"/>"#));
    }
    s.push_str("</Relationships>");
    s
}

/// One sheet, A1:B3 filled, odd header `header`; with `drawing` the sheet has a `legacyDrawingHF` whose
/// VML shape `CH` (72 x 36 pt) shows a PNG.
fn package(header: &str, drawing: bool) -> Vec<u8> {
    let mut types = format!(
        r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="png" ContentType="image/png"/><Override PartName="/xl/workbook.xml" ContentType="{CT}.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="{CT}.spreadsheetml.worksheet+xml"/>"#
    );
    if drawing {
        types.push_str(&format!(r#"<Default Extension="vml" ContentType="{CT}.vmlDrawing"/>"#));
    }
    types.push_str("</Types>");
    let workbook = format!(
        r#"<?xml version="1.0"?><workbook xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheets><sheet name="Data" sheetId="1" r:id="rId1"/></sheets></workbook>"#
    );
    let mut cells = String::new();
    for r in 1..=3 {
        cells.push_str(&format!(r#"<row r="{r}"><c r="A{r}"><v>{r}</v></c><c r="B{r}"><v>{}</v></c></row>"#, r * 10));
    }
    let hf_ref = if drawing { r#"<legacyDrawingHF r:id="rId1"/>"# } else { "" };
    let worksheet = format!(
        r#"<?xml version="1.0"?><worksheet xmlns="{NS_MAIN}" xmlns:r="{NS_R}"><sheetData>{cells}</sheetData><pageMargins left="0.7" right="0.7" top="0.75" bottom="0.75" header="0.3" footer="0.3"/><headerFooter><oddHeader>{header}</oddHeader></headerFooter>{hf_ref}</worksheet>"#
    );
    let vml = r##"<xml xmlns:v="urn:schemas-microsoft-com:vml" xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:x="urn:schemas-microsoft-com:office:excel"><o:shapelayout v:ext="edit"><o:idmap v:ext="edit" data="1"/></o:shapelayout><v:shapetype id="_x0000_t75" coordsize="21600,21600" o:spt="75" o:preferrelative="t" path="m@4@5l@4@11@9@11@9@5xe" filled="f" stroked="f"><v:stroke joinstyle="miter"/><o:lock v:ext="edit" aspectratio="t"/></v:shapetype><v:shape id="CH" o:spid="_x0000_s1025" type="#_x0000_t75" style="position:absolute;margin-left:0;margin-top:0;width:72pt;height:36pt;z-index:1"><v:imagedata o:relid="rId1" o:title="logo"/><o:lock v:ext="edit" rotation="t"/></v:shape></xml>"##;
    let mut parts: Vec<(String, Vec<u8>)> = vec![
        ("[Content_Types].xml".into(), types.into_bytes()),
        ("_rels/.rels".into(), rels(&[("rId1", "officeDocument", "xl/workbook.xml")]).into_bytes()),
        ("xl/workbook.xml".into(), workbook.into_bytes()),
        ("xl/_rels/workbook.xml.rels".into(), rels(&[("rId1", "worksheet", "worksheets/sheet1.xml")]).into_bytes()),
        ("xl/worksheets/sheet1.xml".into(), worksheet.into_bytes()),
    ];
    if drawing {
        parts.push(("xl/worksheets/_rels/sheet1.xml.rels".into(), rels(&[("rId1", "vmlDrawing", "../drawings/vmlDrawing1.vml")]).into_bytes()));
        parts.push(("xl/drawings/vmlDrawing1.vml".into(), vml.as_bytes().to_vec()));
        parts.push(("xl/drawings/_rels/vmlDrawing1.vml.rels".into(), rels(&[("rId1", "image", "../media/image1.png")]).into_bytes()));
        parts.push(("xl/media/image1.png".into(), PNG_2X2.to_vec()));
    }
    let mut out = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut out);
    for (name, body) in &parts {
        zip.start_file(name.as_str(), zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(body).unwrap();
    }
    zip.finish().unwrap();
    out.into_inner()
}

fn open(bytes: &[u8]) -> Session {
    let mut s = Session::new();
    s.execute("file.open", json!({"name": "letterhead.xlsx", "base64": gridcraft_engine::io::base64_encode(bytes)})).unwrap();
    s
}

/// The number of image XObjects in the active sheet's PDF.
fn pdf_images(s: &mut Session) -> usize {
    let r = s.execute("file.exportPdf", json!({})).unwrap();
    let pdf = gridcraft_engine::io::base64_decode(r["base64"].as_str().unwrap()).unwrap();
    pdf.windows(15).filter(|w| *w == b"/Subtype /Image").count()
}

fn page_ranges(s: &mut Session) -> Vec<String> {
    let list: Vec<Json> = s.execute("file.printPreview", json!({})).unwrap()["pageList"].as_array().unwrap().clone();
    list.iter().map(|p| p["range"].as_str().unwrap().to_string()).collect()
}

#[test]
fn centre_header_picture_prints() {
    let mut s = open(&package("&amp;C&amp;G", true));
    assert!(pdf_images(&mut s) >= 1, "the header picture is drawn into the PDF");
}

#[test]
fn no_picture_without_the_header_drawing() {
    let mut s = open(&package("&amp;C&amp;G", false));
    assert_eq!(pdf_images(&mut s), 0);
}

#[test]
fn no_picture_when_the_header_text_has_no_g_code() {
    let mut s = open(&package("&amp;CReport", true));
    assert_eq!(pdf_images(&mut s), 0, "Excel draws a header picture only where &G is");
}

#[test]
fn header_picture_still_prints_after_save_and_reopen() {
    let mut s = open(&package("&amp;C&amp;G", true));
    let saved = s.execute("file.saveBytes", json!({"format": "xlsx"})).unwrap();
    let bytes = gridcraft_engine::io::base64_decode(saved["base64"].as_str().unwrap()).unwrap();
    let mut again = open(&bytes);
    assert!(pdf_images(&mut again) >= 1, "the kept legacyDrawingHF + VML + image survive the save");
}

#[test]
fn header_picture_does_not_change_the_printed_pages() {
    let mut with = open(&package("&amp;C&amp;G", true));
    let mut without = open(&package("&amp;C&amp;G", false));
    assert_eq!(page_ranges(&mut with), page_ranges(&mut without));
    assert_eq!(page_ranges(&mut with), ["A1:B3"]);
}
