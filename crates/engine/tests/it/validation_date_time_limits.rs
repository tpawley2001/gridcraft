//! Data validation date and time limits are saved as serial numbers, as Excel does
//! (`<formula1>36526</formula1>` for a "date >= 1/1/2000" rule). Text such as `12:00` in
//! `formula1` is not a formula: Excel refuses the whole file.

use std::io::Read;

use gridcraft_engine::Session;
use serde_json::json;

fn sheet_xml(s: &Session) -> String {
    let bytes = gridcraft_xlsx::write_xlsx(&s.doc().unwrap().wb).unwrap();
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut f = z.by_name("xl/worksheets/sheet1.xml").expect("sheet part");
    let mut x = String::new();
    f.read_to_string(&mut x).unwrap();
    x
}

/// The `<dataValidation ...>...</dataValidation>` element whose sqref is `sqref`.
fn rule<'a>(xml: &'a str, sqref: &str) -> &'a str {
    let key = format!("sqref=\"{sqref}\"");
    let base = xml.find("<dataValidations").unwrap_or_else(|| panic!("no dataValidations in {xml}"));
    let at = base + xml[base..].find(&key).unwrap_or_else(|| panic!("no rule for {sqref} in {xml}"));
    let start = xml[..at].rfind("<dataValidation ").unwrap();
    let end = at + xml[at..].find("</dataValidation>").unwrap() + "</dataValidation>".len();
    &xml[start..end]
}

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

#[test]
fn typed_dates_and_times_are_saved_as_serials() {
    let mut s = book();
    let dv = |s: &mut Session, p: serde_json::Value| s.execute("data.validation", p).unwrap();
    dv(&mut s, json!({"range": "A1:A5", "type": "date", "operator": "greaterOrEqual", "formula1": "2026-01-01"}));
    dv(&mut s, json!({"range": "B1:B5", "type": "date", "operator": "between", "formula1": "2026-01-01", "formula2": "2030-01-01"}));
    dv(&mut s, json!({"range": "C1", "type": "time", "operator": "less", "formula1": "12:00"}));
    dv(&mut s, json!({"range": "D1", "type": "time", "operator": "between", "formula1": "6:00", "formula2": "18:00"}));
    let xml = sheet_xml(&s);
    assert!(rule(&xml, "A1:A5").contains("<formula1>46023</formula1>"), "{}", rule(&xml, "A1:A5"));
    let b = rule(&xml, "B1:B5");
    assert!(b.contains("<formula1>46023</formula1>") && b.contains("<formula2>47484</formula2>"), "{b}");
    assert!(rule(&xml, "C1").contains("<formula1>0.5</formula1>"), "{}", rule(&xml, "C1"));
    let d = rule(&xml, "D1");
    assert!(d.contains("<formula1>0.25</formula1>") && d.contains("<formula2>0.75</formula2>"), "{d}");
}

#[test]
fn formula_limits_and_other_rule_types_are_unchanged() {
    let mut s = book();
    let dv = |s: &mut Session, p: serde_json::Value| s.execute("data.validation", p).unwrap();
    dv(&mut s, json!({"range": "A1", "type": "date", "operator": "greaterOrEqual", "formula1": "=TODAY()"}));
    dv(&mut s, json!({"range": "B1", "type": "date", "operator": "lessOrEqual", "formula1": "=$E$1"}));
    dv(&mut s, json!({"range": "C1", "type": "whole", "operator": "between", "formula1": "1", "formula2": "100"}));
    dv(&mut s, json!({"range": "D1", "type": "textLength", "operator": "lessOrEqual", "formula1": "5"}));
    let xml = sheet_xml(&s);
    assert!(rule(&xml, "A1").contains("<formula1>TODAY()</formula1>"), "{}", rule(&xml, "A1"));
    assert!(rule(&xml, "B1").contains("<formula1>$E$1</formula1>"), "{}", rule(&xml, "B1"));
    let c = rule(&xml, "C1");
    assert!(c.contains("<formula1>1</formula1>") && c.contains("<formula2>100</formula2>"), "{c}");
    assert!(rule(&xml, "D1").contains("<formula1>5</formula1>"), "{}", rule(&xml, "D1"));
}

#[test]
fn writer_never_saves_a_time_text_limit() {
    // A rule that reaches the writer holding typed text (an older session, another importer).
    let mut s = book();
    s.execute("data.validation", json!({"range": "A1", "type": "time", "operator": "less", "formula1": "=0.5"})).unwrap();
    std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().wb).sheet_mut(0).unwrap().validations[0].f1 = "12:00".into();
    let xml = sheet_xml(&s);
    assert!(!xml.contains("<formula1>12:00</formula1>"), "{xml}");
    assert!(rule(&xml, "A1").contains("<formula1>0.5</formula1>"), "{}", rule(&xml, "A1"));
}
