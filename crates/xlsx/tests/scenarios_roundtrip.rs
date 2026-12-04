//! A worksheet's What-If scenarios (`<scenarios>`, ECMA-376 Part 1 §18.3.1.76, `<scenario>` §18.3.1.75,
//! `<inputCells>` §18.3.1.52) survive open and save, in CT_Worksheet order, within Excel's limits
//! (name/comment/val at most 255 characters, user 1..54, at most 32 input cells, current/show in range).

use std::io::{Read, Write};

use gridcraft_xlsx::{read_xlsx, write_xlsx};

const CT: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WB: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Model" sheetId="1" r:id="rId1"/><sheet name="Plain" sheetId="2" r:id="rId2"/></sheets></workbook>"#;
const WB_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#;

/// A worksheet with input cells B1:B3, a result in D1, sheet protection and a merged range around `scen`.
fn sheet(scen: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="B1"><v>10</v></c><c r="D1"><f>B1*(1+B2)</f><v>10.5</v></c></row><row r="2"><c r="B2"><v>0.05</v></c></row><row r="3"><c r="B3" t="inlineStr"><is><t>abc</t></is></c></row></sheetData><sheetProtection sheet="1" objects="1"/>{scen}<mergeCells count="1"><mergeCell ref="F1:G1"/></mergeCells><pageMargins left="0.7" right="0.7" top="0.75" bottom="0.75" header="0.3" footer="0.3"/></worksheet>"#
    )
}

fn package(scen: &str) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for (name, body) in [
        ("[Content_Types].xml", CT.to_string()),
        ("_rels/.rels", RELS.to_string()),
        ("xl/workbook.xml", WB.to_string()),
        ("xl/_rels/workbook.xml.rels", WB_RELS.to_string()),
        ("xl/worksheets/sheet1.xml", sheet(scen)),
        ("xl/worksheets/sheet2.xml", sheet("")),
    ] {
        z.start_file(name, o).unwrap();
        z.write_all(body.as_bytes()).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn saved_sheet(bytes: &[u8], n: usize) -> String {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut s = String::new();
    archive.by_name(&format!("xl/worksheets/sheet{n}.xml")).unwrap().read_to_string(&mut s).unwrap();
    s
}

fn round_trip(scen: &str) -> Vec<u8> {
    let (wb, _) = read_xlsx(&package(scen)).unwrap();
    write_xlsx(&wb).unwrap()
}

/// Attributes of one start tag (`name="value"`, either quote), XML entities decoded.
fn attrs(tag: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    let mut rest = tag;
    while let Some(eq) = rest.find('=') {
        let name = rest[..eq].rsplit(|c: char| c.is_whitespace() || c == '<').next().unwrap().trim().to_string();
        let after = &rest[eq + 1..];
        let q = after.chars().next().unwrap();
        let end = after[1..].find(q).unwrap();
        let raw = &after[1..1 + end];
        let val = raw.replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&");
        out.push((name, val));
        rest = &after[end + 2..];
    }
    out
}

fn attr(tag: &str, name: &str) -> Option<String> {
    attrs(tag).into_iter().find(|(n, _)| n == name).map(|(_, v)| v)
}

/// The start tags (`<name ...>` or `<name .../>`) of every `name` element in `xml`.
fn tags<'a>(xml: &'a str, name: &str) -> Vec<&'a str> {
    let open = format!("<{name}");
    let mut out = vec![];
    let mut i = 0;
    while let Some(k) = xml[i..].find(&open) {
        let s = i + k;
        let next = xml[s + open.len()..].chars().next().unwrap();
        let e = s + xml[s..].find('>').unwrap() + 1;
        if next == ' ' || next == '>' || next == '/' {
            out.push(&xml[s..e]);
        }
        i = e;
    }
    out
}

/// The `<scenario>` blocks of a sheet XML: (start tag, inputCells start tags).
fn scenarios(xml: &str) -> Vec<(String, Vec<String>)> {
    let mut out = vec![];
    for chunk in xml.split("<scenario ").skip(1) {
        let tag = format!("<scenario {}", &chunk[..=chunk.find('>').unwrap()]);
        let body = if tag.ends_with("/>") { "" } else { &chunk[..chunk.find("</scenario>").unwrap()] };
        out.push((tag, tags(body, "inputCells").into_iter().map(str::to_string).collect()));
    }
    out
}

const TWO: &str = r#"<scenarios current="1" show="0" sqref="D1:D3"><scenario name="Base" locked="1" hidden="1" count="3" user="Ann" comment="Base case &amp; more"><inputCells r="B1" val="10"/><inputCells r="B2" val="0.05" numFmtId="10"/><inputCells r="B3" val="abc"/></scenario><scenario name="High" count="1" user="Bob"><inputCells r="B1" val="20"/></scenario></scenarios>"#;

fn check_two(xml: &str) {
    let outer = tags(xml, "scenarios");
    assert_eq!(outer.len(), 1, "one <scenarios> element: {xml}");
    assert_eq!(attr(outer[0], "current").as_deref(), Some("1"));
    assert_eq!(attr(outer[0], "show").as_deref(), Some("0"));
    assert_eq!(attr(outer[0], "sqref").as_deref(), Some("D1:D3"));
    let s = scenarios(xml);
    assert_eq!(s.len(), 2, "{xml}");
    let (t, cells) = &s[0];
    assert_eq!(attr(t, "name").as_deref(), Some("Base"));
    assert!(matches!(attr(t, "locked").as_deref(), Some("1" | "true")), "{t}");
    assert!(matches!(attr(t, "hidden").as_deref(), Some("1" | "true")), "{t}");
    assert_eq!(attr(t, "user").as_deref(), Some("Ann"));
    assert_eq!(attr(t, "comment").as_deref(), Some("Base case & more"));
    assert_eq!(attr(t, "count").as_deref(), Some("3"));
    let got: Vec<(Option<String>, Option<String>, Option<String>)> =
        cells.iter().map(|c| (attr(c, "r"), attr(c, "val"), attr(c, "numFmtId"))).collect();
    let s3 = |a: &str, b: &str, c: Option<&str>| (Some(a.to_string()), Some(b.to_string()), c.map(str::to_string));
    assert_eq!(got, vec![s3("B1", "10", None), s3("B2", "0.05", Some("10")), s3("B3", "abc", None)]);
    let (t, cells) = &s[1];
    assert_eq!(attr(t, "name").as_deref(), Some("High"));
    assert!(!matches!(attr(t, "locked").as_deref(), Some("1" | "true")), "{t}");
    assert!(!matches!(attr(t, "hidden").as_deref(), Some("1" | "true")), "{t}");
    assert_eq!(attr(t, "count").as_deref(), Some("1"));
    assert_eq!(cells.len(), 1);
    assert_eq!(attr(&cells[0], "val").as_deref(), Some("20"));
}

#[test]
fn two_scenarios_round_trip() {
    let bytes = round_trip(TWO);
    let xml = saved_sheet(&bytes, 1);
    check_two(&xml);
    // CT_Worksheet order: sheetProtection, protectedRanges, scenarios, autoFilter, ..., mergeCells.
    let at = |n: &str| xml.find(n).unwrap_or_else(|| panic!("{n} missing: {xml}"));
    assert!(at("<sheetProtection") < at("<scenarios"), "{xml}");
    assert!(at("<scenarios") < at("<mergeCells"), "{xml}");
    // A second open and save keeps them too.
    let again = write_xlsx(&read_xlsx(&bytes).unwrap().0).unwrap();
    check_two(&saved_sheet(&again, 1));
    // The other sheet has none.
    assert!(!saved_sheet(&bytes, 2).contains("<scenarios"));
}

#[test]
fn deleted_and_undone_flags_kept() {
    let xml = saved_sheet(
        &round_trip(
            r#"<scenarios><scenario name="S" count="2" user="Ann"><inputCells r="B1" deleted="1" undone="1" val="5"/><inputCells r="B2" val="0.1"/></scenario></scenarios>"#,
        ),
        1,
    );
    let s = scenarios(&xml);
    assert_eq!(s.len(), 1, "{xml}");
    let cells = &s[0].1;
    assert_eq!(cells.len(), 2, "a deleted input cell is still kept: {xml}");
    assert!(matches!(attr(&cells[0], "deleted").as_deref(), Some("1" | "true")), "{xml}");
    assert!(matches!(attr(&cells[0], "undone").as_deref(), Some("1" | "true")), "{xml}");
    assert_eq!(attr(&cells[0], "val").as_deref(), Some("5"));
    assert!(!matches!(attr(&cells[1], "deleted").as_deref(), Some("1" | "true")), "{xml}");
}

#[test]
fn out_of_range_current_and_show_dropped() {
    let xml = saved_sheet(
        &round_trip(
            r#"<scenarios current="5" show="7"><scenario name="A" count="1" user="Ann"><inputCells r="B1" val="1"/></scenario><scenario name="B" count="1" user="Ann"><inputCells r="B1" val="2"/></scenario></scenarios>"#,
        ),
        1,
    );
    let outer = tags(&xml, "scenarios");
    assert_eq!(outer.len(), 1, "{xml}");
    assert_eq!(attr(outer[0], "current"), None, "{xml}");
    assert_eq!(attr(outer[0], "show"), None, "{xml}");
    assert_eq!(scenarios(&xml).len(), 2);
}

#[test]
fn limits_on_save() {
    let long = |c: char, n: usize| c.to_string().repeat(n);
    let cells: String = (1..=33).map(|r| format!(r#"<inputCells r="B{r}" val="{r}"/>"#)).collect();
    let src = format!(
        r#"<scenarios><scenario name="{}" count="1" user="{}" comment="{}"><inputCells r="B1" val="{}"/></scenario><scenario name="Many" count="33" user="">{cells}</scenario></scenarios>"#,
        long('N', 300),
        long('U', 60),
        long('C', 300),
        long('V', 300)
    );
    let xml = saved_sheet(&round_trip(&src), 1);
    let s = scenarios(&xml);
    assert_eq!(s.len(), 2, "{xml}");
    let (t, c) = &s[0];
    assert_eq!(attr(t, "name"), Some(long('N', 255)));
    assert_eq!(attr(t, "user"), Some(long('U', 54)));
    assert_eq!(attr(t, "comment"), Some(long('C', 255)));
    assert_eq!(attr(&c[0], "val"), Some(long('V', 255)));
    let (t, c) = &s[1];
    assert_eq!(attr(t, "user"), None, "an empty user is never written: {t}");
    assert!(!t.contains("user=\"\""), "{t}");
    assert_eq!(c.len(), 32, "at most 32 input cells");
    assert_eq!(attr(t, "count").as_deref(), Some("32"));
    assert_eq!(attr(&c[31], "r").as_deref(), Some("B32"));
}

#[test]
fn no_scenarios_no_element() {
    let bytes = round_trip("");
    assert!(!saved_sheet(&bytes, 1).contains("<scenarios"));
    assert!(!saved_sheet(&bytes, 2).contains("<scenarios"));
}

/// Earlier builds wrote the input cells as `<inputCell>`, which is not in the schema (Excel cannot open
/// such a file). They still read, and a save writes the schema's `<inputCells>`.
#[test]
fn legacy_singular_input_cell_read_and_saved_as_input_cells() {
    let xml = saved_sheet(
        &round_trip(
            r#"<scenarios><scenario name="Old" count="2" user="Ann"><inputCell r="B1" val="7"/><inputCell r="B2" val="0.2"/></scenario></scenarios>"#,
        ),
        1,
    );
    let s = scenarios(&xml);
    assert_eq!(s.len(), 1, "the scenario survives: {xml}");
    let vals: Vec<Option<String>> = s[0].1.iter().map(|c| attr(c, "val")).collect();
    assert_eq!(vals, vec![Some("7".to_string()), Some("0.2".to_string())], "{xml}");
    assert!(tags(&xml, "inputCell").is_empty(), "no singular <inputCell> is written: {xml}");
}

/// Every scenario element written is a schema element: `<inputCells>`, never `<inputCell>`.
#[test]
fn saved_input_cells_use_the_schema_element_name() {
    let xml = saved_sheet(&round_trip(TWO), 1);
    assert!(tags(&xml, "inputCell").is_empty(), "{xml}");
    assert_eq!(tags(&xml, "inputCells").len(), 4, "{xml}");
}
