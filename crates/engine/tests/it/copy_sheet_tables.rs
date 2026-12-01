//! Move or Copy Sheet (copy): the copy keeps the sheet's tables under new unique names, and the
//! copy's formulas read the copied tables (upstream issue storytold/gridcraft#3736).

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn run(s: &mut Session, cmd: &str, p: Json) -> Json {
    s.execute(cmd, p).unwrap()
}

fn read(s: &mut Session, sheet: &str, cell: &str, formulas: bool) -> Json {
    s.execute("sheet.read", json!({"sheet": sheet, "range": cell, "formulas": formulas})).unwrap()["values"][0][0].clone()
}

fn num(v: &Json) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|t| t.parse().ok())).unwrap_or(f64::NAN)
}

/// (sheet name, table name, range) of every table in the workbook.
fn tables(s: &Session) -> Vec<(String, String, String)> {
    let wb = &s.doc().unwrap().wb;
    wb.sheets.iter().flat_map(|sh| sh.tables.iter().map(|t| (sh.name.clone(), t.name.clone(), t.range.to_string()))).collect()
}

fn session(other: bool) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    run(&mut s, "sheet.rename", json!({"name": "Source"}));
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Key", "Amount"], ["a", 10], ["b", 20]]}));
    run(&mut s, "insert.table", json!({"range": "A1:B3", "header": true, "name": "Orders"}));
    run(&mut s, "cell.set", json!({"cell": "E2", "input": "=SUM(Orders[Amount])"}));
    if other {
        run(&mut s, "home.insertSheet", json!({"name": "Other"}));
        run(&mut s, "cell.set", json!({"sheet": "Other", "cell": "A1", "input": "=SUM(Orders[Amount])"}));
    }
    s
}

/// Copies Source to the end of the workbook and returns the copy's name.
fn copy(s: &mut Session) -> String {
    let n = s.doc().unwrap().wb.sheets.len();
    run(s, "sheet.move", json!({"sheet": "Source", "to": n, "copy": true}));
    s.doc().unwrap().wb.sheets[n].name.clone()
}

fn copied_table(s: &Session, sheet: &str) -> String {
    let t = tables(s);
    let mine: Vec<_> = t.iter().filter(|(sh, _, _)| sh == sheet).collect();
    assert_eq!(mine.len(), 1, "the copy has its own table: {t:?}");
    assert_eq!(mine[0].2, "A1:B3");
    mine[0].1.clone()
}

#[test]
fn the_copy_totals_its_own_table() {
    let mut s = session(false);
    let c = copy(&mut s);
    run(&mut s, "cell.set", json!({"sheet": c, "cell": "B2", "input": "99"}));
    assert_eq!(num(&read(&mut s, "Source", "E2", false)), 30.0);
    assert_eq!(num(&read(&mut s, &c, "E2", false)), 119.0);
    let name = copied_table(&s, &c);
    let f = read(&mut s, &c, "E2", true);
    assert_eq!(f.as_str().unwrap().to_ascii_lowercase(), format!("=sum({}[amount])", name.to_ascii_lowercase()));
}

#[test]
fn the_copied_table_gets_a_new_unique_name() {
    let mut s = session(false);
    let c = copy(&mut s);
    let name = copied_table(&s, &c);
    assert!(!name.eq_ignore_ascii_case("Orders"), "{name}");
    assert!(name.to_ascii_lowercase().starts_with("orders"), "{name}");
    assert_eq!(tables(&s).len(), 2);
    assert_eq!(read(&mut s, "Source", "E2", true), json!("=SUM(Orders[Amount])"));
}

#[test]
fn formulas_on_other_sheets_keep_the_original_table() {
    let mut s = session(true);
    let c = copy(&mut s);
    run(&mut s, "cell.set", json!({"sheet": c, "cell": "B2", "input": "99"}));
    assert_eq!(num(&read(&mut s, "Other", "A1", false)), 30.0);
    assert_eq!(read(&mut s, "Other", "A1", true), json!("=SUM(Orders[Amount])"));
}

#[test]
fn two_copies_make_three_distinct_tables() {
    let mut s = session(false);
    copy(&mut s);
    copy(&mut s);
    let mut names: Vec<String> = tables(&s).into_iter().map(|t| t.1.to_ascii_lowercase()).collect();
    assert_eq!(names.len(), 3);
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 3, "table names must be unique");
}

#[test]
fn the_copied_table_survives_save_and_reopen() {
    let mut s = session(false);
    let c = copy(&mut s);
    run(&mut s, "cell.set", json!({"sheet": c, "cell": "B2", "input": "99"}));
    let r = run(&mut s, "file.saveBytes", json!({"format": "xlsx"}));
    let b64 = r["base64"].as_str().unwrap().to_string();
    run(&mut s, "file.open", json!({"name": "x.xlsx", "base64": b64}));
    assert_eq!(tables(&s).len(), 2);
    copied_table(&s, &c);
    assert_eq!(num(&read(&mut s, &c, "E2", false)), 119.0);
    assert_eq!(num(&read(&mut s, "Source", "E2", false)), 30.0);
}

#[test]
fn undo_removes_the_copy_and_its_table() {
    let mut s = session(false);
    copy(&mut s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.doc().unwrap().wb.sheets.len(), 1);
    assert_eq!(tables(&s), vec![("Source".to_string(), "Orders".to_string(), "A1:B3".to_string())]);
}
