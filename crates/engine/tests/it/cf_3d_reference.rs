//! A conditional formatting rule formula may not use a reference to a range of sheets
//! (`Sheet1:Sheet2!B2`): [MS-XLSX] 2.2.2.2 forbids it in the main `cfRule` formulas and 2.6.27 in
//! the Excel 2010 `x14:cfRule` form, so no saved file can hold one. Entry refuses it, the way data
//! validation already does; single-sheet references stay allowed.

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "B2", "values": [[1], [2]]})).unwrap();
    s.execute("home.insertSheet", json!({"name": "Sheet2"})).unwrap();
    s.execute("range.setValues", json!({"range": "Sheet2!B2", "values": [[5]]})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    s
}

fn rules(s: &Session) -> usize {
    s.doc().unwrap().wb.sheets[0].cond_formats.len()
}

fn add(s: &mut Session, rule: Json) -> Result<Json, String> {
    s.execute("home.conditionalFormat", json!({"range": "F1:F3", "rule": rule})).map_err(|e| format!("{e:?}"))
}

#[test]
fn three_d_references_are_refused_in_every_rule_formula() {
    for rule in [
        json!({"type": "expression", "formula": "=F1>SUM(Sheet1:Sheet2!B2)", "preset": "lightRedFill"}),
        json!({"type": "expression", "formula": "=SUM('Sheet1:Sheet2'!B2:B3)>0", "preset": "lightRedFill"}),
        json!({"type": "cellIs", "operator": "greaterThan", "value": "=SUM(Sheet1:Sheet2!B2)", "preset": "lightRedFill"}),
        json!({"type": "dataBar", "min": {"type": "formula", "value": "MIN(Sheet1:Sheet2!B2)"}}),
    ] {
        let mut s = book();
        let r = add(&mut s, rule.clone());
        assert!(r.is_err(), "{rule} was accepted");
        assert_eq!(rules(&s), 0, "{rule} left a rule behind");
    }
}

#[test]
fn single_sheet_references_stay_allowed() {
    for rule in [
        json!({"type": "expression", "formula": "=F1>Sheet2!A1", "preset": "lightRedFill"}),
        json!({"type": "expression", "formula": "=F1>SUM(Sheet1!B2:B3)", "preset": "lightRedFill"}),
        json!({"type": "expression", "formula": "=F1>SUM(B2:B3)", "preset": "lightRedFill"}),
        json!({"type": "dataBar", "min": {"type": "formula", "value": "MIN(Sheet2!B2)"}}),
    ] {
        let mut s = book();
        let r = add(&mut s, rule.clone());
        assert!(r.is_ok(), "{rule} refused: {r:?}");
        assert_eq!(rules(&s), 1, "{rule}");
    }
}

#[test]
fn data_validation_still_refuses_three_d_references() {
    let mut s = book();
    let r = s.execute("data.validation", json!({"range": "E1", "type": "custom", "formula1": "=SUM(Sheet1:Sheet2!B2)>0"}));
    assert!(r.is_err());
    assert!(s.doc().unwrap().wb.sheets[0].validations.is_empty());
}
