//! Renaming a table column by typing over its header cell renames the column in defined names
//! too, as it already does in cell formulas, so no name names a column the table no longer has.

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

/// `Orders` (Item, Amount) on Sheet1!A1:B3 and `Other` (Amount) on Sheet1!D1:D3, with names over both.
fn workbook() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Item", "Amount"], ["a", 10], ["b", 20]]}));
    run(&mut s, "insert.table", json!({"range": "A1:B3", "name": "Orders", "header": true}));
    run(&mut s, "range.setValues", json!({"range": "D1", "values": [["Amount"], [1], [2]]}));
    run(&mut s, "insert.table", json!({"range": "D1:D3", "name": "Other", "header": true}));
    for (n, r) in [
        ("Amts", "=Orders[Amount]"),
        ("Both", "=Orders[[Item]:[Amount]]"),
        ("AmtHdr", "=Orders[[#Headers],[Amount]]"),
        ("OtherAmt", "=Other[Amount]"),
    ] {
        run(&mut s, "formulas.defineName", json!({"name": n, "refersTo": r}));
    }
    run(&mut s, "home.insertSheet", json!({"name": "Sheet2"}));
    run(&mut s, "formulas.defineName", json!({"name": "Loc", "refersTo": "=SUM(orders[amount])", "scope": "Sheet2"}));
    run(&mut s, "cell.set", json!({"sheet": "Sheet2", "cell": "A1", "input": "=Loc"}));
    s
}

/// Types `Total` over the `Amount` header of `Orders`.
fn renamed() -> Session {
    let mut s = workbook();
    run(&mut s, "cell.set", json!({"sheet": "Sheet1", "cell": "B1", "input": "Total"}));
    s
}

fn sheet2_a1(s: &mut Session) -> f64 {
    num(&s.execute("sheet.read", json!({"sheet": "Sheet2", "range": "A1"})).unwrap()["values"][0][0])
}

#[test]
fn names_follow_the_renamed_column() {
    let s = renamed();
    assert_eq!(name_text(&s, "Amts").trim_start_matches('='), "Orders[Total]");
    assert_eq!(name_text(&s, "Both").trim_start_matches('='), "Orders[[Item]:[Total]]");
    assert_eq!(name_text(&s, "AmtHdr").trim_start_matches('='), "Orders[[#Headers],[Total]]");
    let loc = name_text(&s, "Loc");
    assert!(loc.contains("[Total]") && !loc.to_lowercase().contains("amount"), "Loc = {loc}");
}

#[test]
fn names_keep_their_results() {
    let mut s = renamed();
    assert_eq!(num(&eval(&mut s, "=SUM(Amts)")), 30.0);
    assert_eq!(num(&eval(&mut s, "=ROWS(Both)*COLUMNS(Both)")), 4.0);
    assert_eq!(eval(&mut s, "=AmtHdr").as_str(), Some("Total"));
    assert_eq!(sheet2_a1(&mut s), 30.0);
}

#[test]
fn a_name_over_another_table_with_the_same_column_name_is_unchanged() {
    let mut s = renamed();
    assert_eq!(name_text(&s, "OtherAmt").trim_start_matches('='), "Other[Amount]");
    assert_eq!(num(&eval(&mut s, "=SUM(OtherAmt)")), 3.0);
}

#[test]
fn no_saved_name_names_a_missing_column() {
    let s = renamed();
    let wb = &s.doc().unwrap().wb;
    for n in &wb.names {
        assert!(!n.formula.to_lowercase().contains("orders[amount]"), "{} = {}", n.name, n.formula);
    }
}

#[test]
fn undo_brings_the_old_names_back() {
    let mut s = renamed();
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(name_text(&s, "Amts").trim_start_matches('='), "Orders[Amount]");
    assert_eq!(num(&eval(&mut s, "=SUM(Amts)")), 30.0);
}

#[test]
fn control_cell_formulas_already_follow() {
    let mut s = workbook();
    run(&mut s, "cell.set", json!({"sheet": "Sheet1", "cell": "F1", "input": "=SUM(Orders[Amount])"}));
    run(&mut s, "cell.set", json!({"sheet": "Sheet1", "cell": "B1", "input": "Total"}));
    let v = s.execute("sheet.read", json!({"sheet": "Sheet1", "range": "F1"})).unwrap()["values"][0][0].clone();
    assert_eq!(num(&v), 30.0);
}
