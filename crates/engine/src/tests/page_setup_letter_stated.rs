//! Choosing a paper size, Letter included, states it: the saved file then carries `paperSize`, so
//! Excel in another locale keeps the user's choice ([MS-OI29500] §2.1.638 h: an absent paperSize
//! means the locale's and printer's default paper). A new sheet has no stated paper.

use serde_json::json;

use super::s;

fn sheet_xml(wb: &gridcraft_model::Workbook) -> String {
    let bytes = gridcraft_xlsx::write_xlsx(wb).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut out = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("xl/worksheets/sheet1.xml").unwrap(), &mut out).unwrap();
    out
}

fn page_setup_tag(xml: &str) -> String {
    xml.split_once("<pageSetup").and_then(|(_, r)| r.split_once('>')).map(|(t, _)| t.to_string()).unwrap_or_default()
}

#[test]
fn a_new_sheet_has_no_stated_paper() {
    let s = s();
    let wb = &s.doc().unwrap().wb;
    assert!(!wb.active().unwrap().print.paper_set);
    assert!(!page_setup_tag(&sheet_xml(wb)).contains("paperSize"));
}

#[test]
fn choosing_letter_in_page_setup_states_it() {
    let mut s = s();
    s.execute("pageLayout.pageSetup", json!({"paper": "Letter"})).unwrap();
    let wb = &s.doc().unwrap().wb;
    assert!(wb.active().unwrap().print.paper_set);
    let tag = page_setup_tag(&sheet_xml(wb));
    assert!(tag.contains(r#"paperSize="1""#), "{tag}");
}

#[test]
fn undo_takes_the_stated_paper_away_again() {
    let mut s = s();
    s.execute("pageLayout.pageSetup", json!({"paper": "Letter"})).unwrap();
    s.execute("edit.undo", json!({})).unwrap();
    assert!(!s.doc().unwrap().wb.active().unwrap().print.paper_set);
}
