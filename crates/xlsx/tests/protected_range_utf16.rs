//! Allow Edit Range titles (`protectedRange@name`, ECMA-376 Part 1 §18.3.1.71): Excel takes at most 255 UTF-16 code
//! units and repairs the sheet otherwise (measured: 200 astral emoji = 400 units is repaired, 127 = 254 units opens).
//! The writer cuts by UTF-16 units and never splits a surrogate pair.

use std::io::{Read, Write};

use gridcraft_xlsx::{read_xlsx, write_xlsx};

const CT: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WB: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Data" sheetId="1" r:id="rId1"/><sheet name="Plain" sheetId="2" r:id="rId2"/></sheets></workbook>"#;
const WB_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#;

fn rep(c: char, n: usize) -> String {
    std::iter::repeat_n(c, n).collect()
}

fn sheet(extra: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="2"><c r="A2" t="inlineStr"><is><t>go</t></is></c><c r="B2"><v>5</v></c></row></sheetData>{extra}<pageMargins left="0.7" right="0.7" top="0.75" bottom="0.75" header="0.3" footer="0.3"/></worksheet>"#
    )
}

fn package(extra: &str) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for (name, body) in [
        ("[Content_Types].xml", CT.to_string()),
        ("_rels/.rels", RELS.to_string()),
        ("xl/workbook.xml", WB.to_string()),
        ("xl/_rels/workbook.xml.rels", WB_RELS.to_string()),
        ("xl/worksheets/sheet1.xml", sheet(extra)),
        ("xl/worksheets/sheet2.xml", sheet("")),
    ] {
        z.start_file(name, o).unwrap();
        z.write_all(body.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}

/// The saved XML of the `n`th sheet part (1-based).
fn saved_sheet(bytes: &[u8], n: usize) -> String {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut s = String::new();
    archive.by_name(&format!("xl/worksheets/sheet{n}.xml")).unwrap().read_to_string(&mut s).unwrap();
    s
}

/// The value of attribute `name` on the first `<tag ` element of `xml`.
fn attr(xml: &str, tag: &str, name: &str) -> Option<String> {
    let start = xml.find(&format!("<{tag} "))?;
    let el = &xml[start..start + xml[start..].find('>')?];
    let key = format!(" {name}=\"");
    el.find(&key).map(|i| el[i + key.len()..].split('"').next().unwrap().to_string())
}

/// The saved `protectedRange@name` for a title `t` read from a file.
fn saved_title(t: &str) -> String {
    let src = format!(r#"<protectedRanges><protectedRange name="{t}" sqref="A2:B2"/></protectedRanges>"#);
    let (wb, _) = read_xlsx(&package(&src)).unwrap();
    let xml = saved_sheet(&write_xlsx(&wb).unwrap(), 1);
    attr(&xml, "protectedRange", "name").unwrap_or_else(|| panic!("protectedRange kept: {xml}"))
}

const EMO: char = '\u{1F600}';

#[test]
fn title_over_255_utf16_units_is_cut_by_units() {
    // 200 emoji = 400 units -> 127 emoji (254 units); a 128th would make 256.
    assert_eq!(saved_title(&rep(EMO, 200)), rep(EMO, 127));
    // 127 emoji + "abc" = 257 units -> 127 emoji + "a" = 255 units.
    assert_eq!(saved_title(&format!("{}abc", rep(EMO, 127))), format!("{}a", rep(EMO, 127)));
    // "a" + 127 emoji = 255 units: within the limit, unchanged.
    let fits = format!("a{}", rep(EMO, 127));
    assert_eq!(saved_title(&fits), fits);
}

#[test]
fn ascii_title_limit_unchanged() {
    assert_eq!(saved_title(&rep('R', 255)), rep('R', 255));
    assert_eq!(saved_title(&rep('R', 300)), rep('R', 255));
}
