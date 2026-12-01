//! Structured references to a deleted table column, or to a table on a deleted sheet, become #REF!
//! as in Excel, so they never reconnect to a later column of the same name and are never saved
//! naming a table or column that no longer exists (storytold/gridcraft#3754, #3914).

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn run(s: &mut Session, cmd: &str, p: Json) -> Json {
    s.execute(cmd, p).unwrap()
}

fn cell(s: &mut Session, sheet: &str, at: &str, formulas: bool) -> Json {
    s.execute("sheet.read", json!({"sheet": sheet, "range": at, "formulas": formulas})).unwrap()["values"][0][0].clone()
}

fn formula(s: &mut Session, sheet: &str, at: &str) -> String {
    cell(s, sheet, at, true).as_str().unwrap_or_default().to_string()
}

fn num(v: &Json) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|t| t.parse().ok())).unwrap_or(f64::NAN)
}

fn is_ref_error(v: &Json) -> bool {
    v.to_string().contains("#REF!")
}

fn reopen(s: &mut Session) {
    let r = run(s, "file.saveBytes", json!({"format": "xlsx"}));
    let b64 = r["base64"].as_str().unwrap().to_string();
    run(s, "file.open", json!({"name": "x.xlsx", "base64": b64}));
}

/// Orders on Source!A1:C3 (Key, Amount, Bonus), formulas on Report.
fn orders() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    run(&mut s, "sheet.rename", json!({"name": "Source"}));
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Key", "Amount", "Bonus"], ["a", 10, 100], ["b", 20, 200]]}));
    run(&mut s, "insert.table", json!({"range": "A1:C3", "header": true, "name": "Orders"}));
    run(&mut s, "home.insertSheet", json!({"name": "Report"}));
    run(&mut s, "cell.set", json!({"sheet": "Report", "cell": "A1", "input": "=SUM(Orders[Amount])"}));
    run(&mut s, "cell.set", json!({"sheet": "Report", "cell": "A2", "input": "=SUM(Orders[Bonus])"}));
    run(&mut s, "sheet.activate", json!({"sheet": "Source"}));
    s
}

fn delete_amount(s: &mut Session) {
    run(s, "home.deleteColumns", json!({"cols": "B:B"}));
}

fn check_deleted(s: &mut Session) {
    assert_eq!(formula(s, "Report", "A1"), "=SUM(#REF!)");
    assert!(is_ref_error(&cell(s, "Report", "A1", false)));
    assert_eq!(formula(s, "Report", "A2"), "=SUM(Orders[Bonus])");
    assert_eq!(num(&cell(s, "Report", "A2", false)), 300.0);
}

#[test]
fn deleting_a_table_column_turns_its_references_into_ref_errors() {
    let mut s = orders();
    delete_amount(&mut s);
    check_deleted(&mut s);
}

#[test]
fn a_recreated_column_does_not_reconnect_old_references() {
    let mut s = orders();
    delete_amount(&mut s);
    run(&mut s, "home.insertColumns", json!({"cols": "B:B"}));
    run(&mut s, "range.setValues", json!({"range": "B1", "values": [["Amount"], [1000], [2000]]}));
    run(&mut s, "cell.set", json!({"sheet": "Report", "cell": "A4", "input": "=SUM(Orders[Amount])"}));
    assert!(is_ref_error(&cell(&mut s, "Report", "A1", false)), "the old reference stays #REF!");
    assert_eq!(num(&cell(&mut s, "Report", "A4", false)), 3000.0, "a newly typed reference uses the new column");
}

#[test]
fn deleted_column_references_survive_save_and_reopen() {
    let mut s = orders();
    delete_amount(&mut s);
    reopen(&mut s);
    check_deleted(&mut s);
}

#[test]
fn undo_restores_the_column_references() {
    let mut s = orders();
    delete_amount(&mut s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(formula(&mut s, "Report", "A1"), "=SUM(Orders[Amount])");
    assert_eq!(num(&cell(&mut s, "Report", "A1", false)), 30.0);
}

#[test]
fn a_defined_name_on_a_deleted_column_becomes_ref() {
    let mut s = orders();
    run(&mut s, "formulas.defineName", json!({"name": "Amt", "refersTo": "=Orders[Amount]"}));
    delete_amount(&mut s);
    let names = run(&mut s, "formulas.nameManager", json!({}));
    let amt = names.as_array().unwrap().iter().find(|n| n["name"] == "Amt").expect("name Amt kept").clone();
    assert_eq!(amt["refersTo"], "=#REF!");
}

/// Sales on Sheet1!A1:B3 (Item, Amt), formulas on Sheet2.
fn sales() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Item", "Amt"], ["a", 10], ["b", 20]]}));
    run(&mut s, "insert.table", json!({"range": "A1:B3", "header": true, "name": "Sales"}));
    run(&mut s, "home.insertSheet", json!({"name": "Sheet2"}));
    run(&mut s, "cell.set", json!({"sheet": "Sheet2", "cell": "A1", "input": "=SUM(Sales[Amt])"}));
    run(&mut s, "sheet.activate", json!({"sheet": "Sheet1"}));
    s
}

#[test]
fn deleting_the_sheet_of_a_table_turns_its_references_into_ref_errors() {
    let mut s = sales();
    run(&mut s, "home.deleteSheet", json!({"sheet": "Sheet1"}));
    assert_eq!(formula(&mut s, "Sheet2", "A1"), "=SUM(#REF!)");
    assert!(is_ref_error(&cell(&mut s, "Sheet2", "A1", false)));
    let r = run(&mut s, "file.saveBytes", json!({"format": "xlsx"}));
    let b64 = r["base64"].as_str().unwrap().to_string();
    run(&mut s, "file.open", json!({"name": "x.xlsx", "base64": b64}));
    assert_eq!(formula(&mut s, "Sheet2", "A1"), "=SUM(#REF!)", "no reference to the deleted table is saved");
}

#[test]
fn undo_restores_the_sheet_and_its_table_references() {
    let mut s = sales();
    run(&mut s, "home.deleteSheet", json!({"sheet": "Sheet1"}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(formula(&mut s, "Sheet2", "A1"), "=SUM(Sales[Amt])");
    assert_eq!(num(&cell(&mut s, "Sheet2", "A1", false)), 30.0);
}

/// Deleting rows, columns or cells that hold a whole table removes the table; every structured
/// reference to it becomes #REF!, exactly as when its sheet is deleted.
#[test]
fn deleting_the_cells_of_a_whole_table_turns_its_references_into_ref_errors() {
    for (cmd, p) in [
        ("home.deleteRows", json!({"sheet": "Sheet1", "range": "A1:A3"})),
        ("home.deleteColumns", json!({"sheet": "Sheet1", "range": "A1:B1"})),
        ("home.deleteCells", json!({"sheet": "Sheet1", "range": "A1:B3", "shift": "up"})),
        ("home.deleteCells", json!({"sheet": "Sheet1", "range": "A1:B3", "shift": "left"})),
    ] {
        let mut s = sales();
        run(&mut s, cmd, p.clone());
        assert!(s.doc().unwrap().wb.table("Sales").is_none(), "{cmd} {p}: the table is gone");
        assert_eq!(formula(&mut s, "Sheet2", "A1"), "=SUM(#REF!)", "{cmd} {p}");
        assert!(is_ref_error(&cell(&mut s, "Sheet2", "A1", false)), "{cmd} {p}");
        reopen(&mut s);
        assert_eq!(formula(&mut s, "Sheet2", "A1"), "=SUM(#REF!)", "{cmd} {p}: no reference to the deleted table is saved");
        let mut s = sales();
        run(&mut s, cmd, p.clone());
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(formula(&mut s, "Sheet2", "A1"), "=SUM(Sales[Amt])", "{cmd} {p}: undo");
        assert_eq!(num(&cell(&mut s, "Sheet2", "A1", false)), 30.0, "{cmd} {p}: undo");
    }
}
