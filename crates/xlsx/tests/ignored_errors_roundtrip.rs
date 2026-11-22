//! A worksheet's `<ignoredErrors>` (ECMA-376 Part 1 §18.3.1.51): the cells whose error-checking
//! warning the user dismissed, per rule, survive open and save. Excel accepts at most 9
//! `<ignoredError>` elements per sheet.

use std::io::{Read, Write};

use gridcraft_xlsx::{read_xlsx, write_xlsx};

const CT: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/></Types>"#;
const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;
const WB: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Data" sheetId="1" r:id="rId1"/><sheet name="Plain" sheetId="2" r:id="rId2"/></sheets></workbook>"#;
const WB_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/></Relationships>"#;

const RULES: [&str; 9] = [
    "evalError",
    "twoDigitTextYear",
    "numberStoredAsText",
    "formula",
    "formulaRange",
    "unlockedFormula",
    "emptyCellReference",
    "listDataValidation",
    "calculatedColumn",
];

fn sheet(ignored: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="2"><c r="A2" t="inlineStr"><is><t>12</t></is></c><c r="B2"><f>SUM(C2:D2)</f><v>0</v></c></row><row r="5"><c r="C5" t="inlineStr"><is><t>7</t></is></c></row></sheetData><pageMargins left="0.7" right="0.7" top="0.75" bottom="0.75" header="0.3" footer="0.3"/>{ignored}</worksheet>"#
    )
}

fn package(ignored: &str) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for (name, body) in [
        ("[Content_Types].xml", CT.to_string()),
        ("_rels/.rels", RELS.to_string()),
        ("xl/workbook.xml", WB.to_string()),
        ("xl/_rels/workbook.xml.rels", WB_RELS.to_string()),
        ("xl/worksheets/sheet1.xml", sheet(ignored)),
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

/// The `<ignoredError>` elements of a sheet's XML, each as (sorted sqref items, sorted true rules).
fn ignored(xml: &str) -> Vec<(Vec<String>, Vec<String>)> {
    let mut out = vec![];
    for chunk in xml.split("<ignoredError ").skip(1) {
        let el = &chunk[..chunk.find("/>").expect("an empty element")];
        let attr = |name: &str| {
            let key = format!("{name}=\"");
            el.find(&key).map(|i| el[i + key.len()..].split('"').next().unwrap().to_string())
        };
        let mut sqref: Vec<String> = attr("sqref").expect("sqref").split_whitespace().map(str::to_string).collect();
        sqref.sort();
        let mut rules: Vec<String> = RULES.iter().filter(|r| matches!(attr(r).as_deref(), Some("1") | Some("true"))).map(|r| r.to_string()).collect();
        rules.sort();
        out.push((sqref, rules));
    }
    out.sort();
    out
}

fn v(items: &[&str]) -> Vec<String> {
    let mut v: Vec<String> = items.iter().map(|s| s.to_string()).collect();
    v.sort();
    v
}

#[test]
fn ignored_errors_survive_save_in_place() {
    let src = r#"<ignoredErrors><ignoredError sqref="A2 C5" numberStoredAsText="1"/><ignoredError sqref="B2" formulaRange="1" formula="true"/></ignoredErrors>"#;
    let (wb, _) = read_xlsx(&package(src)).unwrap();
    let bytes = write_xlsx(&wb).unwrap();
    let xml = saved_sheet(&bytes, 1);
    assert_eq!(ignored(&xml), vec![(v(&["A2", "C5"]), v(&["numberStoredAsText"])), (v(&["B2"]), v(&["formula", "formulaRange"]))], "{xml}");
    let at = xml.find("<ignoredErrors").unwrap();
    assert!(xml.find("<pageMargins").unwrap() < at, "after pageMargins (CT_Worksheet order): {xml}");
    if let Some(d) = xml.find("<drawing") {
        assert!(at < d, "before drawing: {xml}");
    }
    assert!(!saved_sheet(&bytes, 2).contains("ignoredError"), "a sheet without ignored errors writes none");
    // A second round trip is stable.
    let again = write_xlsx(&read_xlsx(&bytes).unwrap().0).unwrap();
    assert_eq!(ignored(&saved_sheet(&again, 1)), ignored(&xml));
}

#[test]
fn every_rule_attribute_is_kept() {
    let els: String = RULES.iter().enumerate().map(|(i, r)| format!(r#"<ignoredError sqref="E{}" {r}="1"/>"#, i + 1)).collect();
    let (wb, _) = read_xlsx(&package(&format!("<ignoredErrors>{els}</ignoredErrors>"))).unwrap();
    let got = ignored(&saved_sheet(&write_xlsx(&wb).unwrap(), 1));
    let want: Vec<(Vec<String>, Vec<String>)> = {
        let mut w: Vec<_> = RULES.iter().enumerate().map(|(i, r)| (v(&[&format!("E{}", i + 1)]), v(&[r]))).collect();
        w.sort();
        w
    };
    assert_eq!(got, want);
}

#[test]
fn never_more_than_nine_elements_and_no_cell_loses_a_rule() {
    // 12 distinct rule combinations: Excel accepts at most 9 <ignoredError> elements on a sheet.
    let combos: Vec<Vec<&str>> = (0..12).map(|i| vec![RULES[i % 9], RULES[(i + 1 + i / 9) % 9]]).collect();
    let els: String = combos
        .iter()
        .enumerate()
        .map(|(i, rs)| format!(r#"<ignoredError sqref="F{}" {}/>"#, i + 1, rs.iter().map(|r| format!("{r}=\"1\"")).collect::<Vec<_>>().join(" ")))
        .collect();
    let (wb, _) = read_xlsx(&package(&format!("<ignoredErrors>{els}</ignoredErrors>"))).unwrap();
    let got = ignored(&saved_sheet(&write_xlsx(&wb).unwrap(), 1));
    assert!(!got.is_empty() && got.len() <= 9, "{} elements", got.len());
    // Every (cell, rule) pair of the source is still ignored by some element naming that cell.
    for (i, rs) in combos.iter().enumerate() {
        let cell = format!("F{}", i + 1);
        for r in rs {
            assert!(got.iter().any(|(sq, rules)| rules.contains(&r.to_string()) && sq.iter().any(|s| covers(s, &cell))), "{cell} lost {r}: {got:?}");
        }
    }
}

/// Whether the sqref item `s` (a cell or a range in one column F) covers `cell`.
fn covers(s: &str, cell: &str) -> bool {
    let row = |a: &str| a.trim_start_matches(|c: char| c.is_ascii_alphabetic()).parse::<u32>().unwrap();
    let r = row(cell);
    match s.split_once(':') {
        Some((a, b)) => a.starts_with('F') && row(a) <= r && r <= row(b),
        None => s == cell,
    }
}
