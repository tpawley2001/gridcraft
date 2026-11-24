//! A `<pageSetup>` that states `paperSize="1"` (US Letter) keeps it on save. ECMA-376 Part 1
//! §18.3.1.63 gives 1 as the schema default, but Excel reads an absent paperSize as the default
//! paper of the machine's locale and printer ([MS-OI29500] §2.1.638 h), so dropping a stated 1
//! turns a Letter sheet into A4 in an A4-locale Excel. An unstated paper stays unstated.

use super::minimal;
use crate::{read_xlsx, write_xlsx};

const DATA: &str = r#"<sheetData><row r="1"><c r="A1"><v>1</v></c></row></sheetData>"#;

fn written_setup_of(bytes: &[u8]) -> String {
    let xml = crate::package::Package::open(bytes).unwrap().read("xl/worksheets/sheet1.xml").unwrap().unwrap();
    let xml = String::from_utf8(xml).unwrap();
    xml.split_once("<pageSetup").and_then(|(_, r)| r.split_once('>')).map(|(t, _)| t.to_string()).unwrap_or_default()
}

/// The `<pageSetup ...>` start tag written when a sheet whose body is `body` is read and saved.
fn resaved_setup(body: &str) -> String {
    let (wb, _) = read_xlsx(&minimal(&format!("{DATA}{body}"), &[], "", "")).unwrap();
    written_setup_of(&write_xlsx(&wb).unwrap())
}

#[test]
fn stated_letter_is_kept() {
    for body in [r#"<pageSetup paperSize="1"/>"#, r#"<pageSetup paperSize="1" orientation="landscape"/>"#] {
        let tag = resaved_setup(body);
        assert!(tag.contains(r#"paperSize="1""#), "{body} saved as {tag}");
    }
}

#[test]
fn stated_letter_survives_two_saves() {
    let (wb, _) = read_xlsx(&minimal(&format!(r#"{DATA}<pageSetup paperSize="1"/>"#), &[], "", "")).unwrap();
    let (again, _) = read_xlsx(&write_xlsx(&wb).unwrap()).unwrap();
    let tag = written_setup_of(&write_xlsx(&again).unwrap());
    assert!(tag.contains(r#"paperSize="1""#), "{tag}");
}

#[test]
fn unstated_paper_stays_unstated() {
    for body in ["", r#"<pageSetup orientation="landscape"/>"#, r#"<pageSetup paperSize="0"/>"#] {
        let tag = resaved_setup(body);
        assert!(!tag.contains("paperSize"), "{body:?} saved as {tag}");
    }
}

#[test]
fn other_stated_papers_are_kept_as_before() {
    for (id, want) in [("9", r#"paperSize="9""#), ("5", r#"paperSize="5""#)] {
        let tag = resaved_setup(&format!(r#"<pageSetup paperSize="{id}"/>"#));
        assert!(tag.contains(want), "{id}: {tag}");
    }
}
