//! Table Design › Convert to Range: defined names that name the table become ordinary cell
//! references with the same cells, so no saved name names a table that no longer exists.

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn run(s: &mut Session, cmd: &str, p: Json) -> Json {
    s.execute(cmd, p).unwrap()
}

fn eval(s: &mut Session, formula: &str) -> Json {
    run(s, "cell.set", json!({"sheet": "Sheet1", "cell": "H1", "input": formula}));
    s.execute("sheet.read", json!({"sheet": "Sheet1", "range": "H1"})).unwrap()["values"][0][0].clone()
}

fn num(v: &Json) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|t| t.parse().ok())).unwrap_or(f64::NAN)
}

fn name_text(s: &Session, name: &str) -> String {
    let wb = &s.doc().unwrap().wb;
    wb.names.iter().find(|n| n.name.eq_ignore_ascii_case(name)).map(|n| n.formula.clone()).unwrap_or_else(|| panic!("no name {name}"))
}

fn workbook() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Item", "Amt"], ["a", 10], ["b", 20]]}));
    run(&mut s, "insert.table", json!({"range": "A1:B3", "name": "Orders", "header": true}));
    for (n, r) in [
        ("Amts2", "=Orders[Amt]"),
        ("AllO", "=Orders[#All]"),
        ("Hdr", "=Orders[[#Headers],[Item]]"),
        ("Two", "=Orders[[Item]:[Amt]]"),
        ("Other", "=Sheet1!$A$1"),
    ] {
        run(&mut s, "formulas.defineName", json!({"name": n, "refersTo": r}));
    }
    run(&mut s, "formulas.defineName", json!({"name": "Loc", "refersTo": "=Orders[Amt]", "scope": "Sheet1"}));
    s
}

fn converted() -> Session {
    let mut s = workbook();
    run(&mut s, "table.convertToRange", json!({"table": "Orders"}));
    s
}

fn check_values(s: &mut Session, sum: f64) {
    assert_eq!(num(&eval(s, "=SUM(Amts2)")), sum);
    assert_eq!(num(&eval(s, "=ROWS(AllO)")), 3.0);
    assert_eq!(num(&eval(s, "=COLUMNS(AllO)")), 2.0);
    assert_eq!(eval(s, "=Hdr").as_str(), Some("Item"));
    assert_eq!(num(&eval(s, "=ROWS(Two)*COLUMNS(Two)")), 4.0);
    assert_eq!(num(&eval(s, "=SUM(Loc)")), sum);
}

#[test]
fn names_naming_the_table_become_cell_references() {
    let mut s = converted();
    assert!(s.doc().unwrap().wb.sheets.iter().all(|sh| sh.tables.is_empty()));
    for n in ["Amts2", "AllO", "Hdr", "Two", "Loc"] {
        let t = name_text(&s, n);
        assert!(!t.contains("Orders["), "{n} still names the table: {t}");
    }
    assert!(name_text(&s, "Amts2").contains("$B$2:$B$3"), "{}", name_text(&s, "Amts2"));
    check_values(&mut s, 30.0);
}

#[test]
fn names_not_naming_the_table_are_unchanged() {
    let s = converted();
    let t = name_text(&s, "Other");
    assert_eq!(t.trim_start_matches('='), "Sheet1!$A$1");
}

#[test]
fn rewritten_names_follow_later_edits() {
    let mut s = converted();
    run(&mut s, "cell.set", json!({"cell": "B2", "input": "15"}));
    assert_eq!(num(&eval(&mut s, "=SUM(Amts2)")), 35.0);
    assert_eq!(num(&eval(&mut s, "=SUM(Loc)")), 35.0);
}

#[test]
fn a_cell_using_a_name_keeps_its_result_right_after_converting() {
    let mut s = workbook();
    run(&mut s, "cell.set", json!({"cell": "D1", "input": "=SUM(Amts2)"}));
    run(&mut s, "table.convertToRange", json!({"table": "Orders"}));
    let v = s.execute("sheet.read", json!({"range": "D1"})).unwrap()["values"][0][0].clone();
    assert_eq!(num(&v), 30.0);
}

#[test]
fn the_saved_workbook_names_no_removed_table() {
    let mut s = converted();
    let r = run(&mut s, "file.saveBytes", json!({"format": "xlsx"}));
    let b64 = r["base64"].as_str().unwrap().to_string();
    run(&mut s, "file.open", json!({"name": "x.xlsx", "base64": b64}));
    for n in &s.doc().unwrap().wb.names {
        assert!(!n.formula.contains("Orders["), "{} = {}", n.name, n.formula);
    }
    check_values(&mut s, 30.0);
}

#[test]
fn undo_brings_the_table_and_the_names_back() {
    let mut s = converted();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.doc().unwrap().wb.sheets[0].tables.len(), 1);
    assert_eq!(name_text(&s, "Amts2").trim_start_matches('='), "Orders[Amt]");
    check_values(&mut s, 30.0);
}
