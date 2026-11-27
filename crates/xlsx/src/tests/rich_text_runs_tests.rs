//! Rich text runs (ECMA-376 Part 1, 18.4.4 `r`, 18.4.7 `rPr`, 18.4.8 `si`) survive a save: a
//! cell whose shared or inline string has runs with their own font properties is written back
//! with the same text split and the same run properties, as Excel keeps them. A plain string
//! stays a plain `<t>`. Port of storytold/gridcraft#837.

use std::collections::HashMap;
use std::io::Read;

use gridcraft_core::{CellRef, Value};

use super::minimal;
use crate::{read_xlsx, write_xlsx};

const SST: &str = r#"<?xml version="1.0"?><sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><si><t>plain only</t></si><si><r><t xml:space="preserve">plain </t></r><r><rPr><b/><color rgb="FFFF0000"/><sz val="11"/><rFont val="Calibri"/></rPr><t>boldred</t></r><r><t xml:space="preserve"> tail</t></r></si></sst>"#;

const RELS: &str = r#"<Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/>"#;

fn unzip(bytes: &[u8]) -> HashMap<String, String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut out = HashMap::new();
    for i in 0..z.len() {
        let mut f = z.by_index(i).unwrap();
        let mut s = String::new();
        if f.read_to_string(&mut s).is_ok() {
            out.insert(f.name().unwrap().to_string(), s);
        }
    }
    out
}

/// The `<si>` bodies of the saved shared-strings part, in order.
fn saved_si(bytes: &[u8]) -> Vec<String> {
    let parts = unzip(bytes);
    let sst = parts.get("xl/sharedStrings.xml").expect("a sharedStrings part");
    sst.split("<si>").skip(1).map(|s| s.split("</si>").next().unwrap().to_string()).collect()
}

/// The text of each `<r>` of an `<si>` body, in order.
fn run_texts(si: &str) -> Vec<String> {
    si.split("<r>")
        .skip(1)
        .map(|r| {
            let t = r.split("<t").nth(1).expect("a run has a <t>");
            let t = &t[t.find('>').unwrap() + 1..];
            t.split("</t>").next().unwrap().to_string()
        })
        .collect()
}

fn workbook() -> Vec<u8> {
    let body = r#"<sheetData>
      <row r="1"><c r="A1" t="s"><v>0</v></c></row>
      <row r="2"><c r="A2" t="s"><v>1</v></c></row>
      <row r="3"><c r="A3" t="inlineStr"><is><r><rPr><i/><sz val="14"/><rFont val="Arial"/></rPr><t>Big</t></r><r><t xml:space="preserve"> small</t></r></is></c></row>
    </sheetData>"#;
    minimal(body, &[("xl/sharedStrings.xml", SST)], RELS, "")
}

#[test]
fn shared_string_runs_keep_their_split_and_properties_on_save() {
    let (wb, _) = read_xlsx(&workbook()).unwrap();
    let s = wb.sheet(0).unwrap();
    assert_eq!(s.value(CellRef::parse("A2").unwrap()), Value::text("plain boldred tail"));
    let out = write_xlsx(&wb).unwrap();
    let sis = saved_si(&out);
    let rich: Vec<&String> = sis.iter().filter(|si| si.contains("boldred")).collect();
    assert_eq!(rich.len(), 1, "one si holds the A2 text: {sis:?}");
    let si = rich[0];
    assert_eq!(run_texts(si), ["plain ", "boldred", " tail"], "{si}");
    let bold_run = si.split("<r>").find(|r| r.contains(">boldred<")).unwrap();
    assert!(bold_run.contains("<b/>"), "{bold_run}");
    assert!(bold_run.contains(r#"<color rgb="FFFF0000"/>"#), "{bold_run}");
    assert!(bold_run.contains(r#"<rFont val="Calibri"/>"#), "{bold_run}");
    assert!(bold_run.contains(r#"<sz val="11"/>"#), "{bold_run}");
    let first = si.split("<r>").nth(1).unwrap();
    assert!(!first.contains("<b/>") && !first.contains("<color"), "the first run sets nothing: {first}");
}

#[test]
fn inline_string_runs_are_kept_on_save() {
    let (wb, _) = read_xlsx(&workbook()).unwrap();
    assert_eq!(wb.sheet(0).unwrap().value(CellRef::parse("A3").unwrap()), Value::text("Big small"));
    let out = write_xlsx(&wb).unwrap();
    let sis = saved_si(&out);
    let parts = unzip(&out);
    let sheet = parts.get("xl/worksheets/sheet1.xml").unwrap();
    // Saved either as a shared string or as an inline string: both must keep the runs.
    let body = sis.iter().find(|si| si.contains("Big")).cloned().unwrap_or_else(|| {
        let c = sheet.split(r#"<c r="A3""#).nth(1).expect("A3 is saved");
        c.split("</c>").next().unwrap().to_string()
    });
    assert_eq!(run_texts(&body), ["Big", " small"], "{body}");
    let big = body.split("<r>").nth(1).unwrap();
    assert!(big.contains("<i/>") && big.contains(r#"<sz val="14"/>"#) && big.contains(r#"<rFont val="Arial"/>"#), "{big}");
}

#[test]
fn a_plain_string_stays_plain_and_a_second_save_is_stable() {
    let (wb, _) = read_xlsx(&workbook()).unwrap();
    let out = write_xlsx(&wb).unwrap();
    let sis = saved_si(&out);
    let plain = sis.iter().find(|si| si.contains("plain only")).expect("A1 is saved as a shared string");
    assert!(!plain.contains("<r>"), "a plain string has no runs: {plain}");
    let (wb2, _) = read_xlsx(&out).unwrap();
    let out2 = write_xlsx(&wb2).unwrap();
    assert_eq!(saved_si(&out2), sis, "a reopened file saves the same shared strings");
}
