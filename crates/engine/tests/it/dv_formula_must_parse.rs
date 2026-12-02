//! A data validation formula that does not parse is refused at entry instead of being saved
//! verbatim: every `formula1`/`formula2` must follow the formula grammar ([MS-XLSX] 2.2.2.3), which
//! also rules out the bang forms (`!A1`, `!Name`) that only defined names may use.

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["a"], ["b"], ["c"]]})).unwrap();
    s.execute("formulas.defineName", json!({"name": "Rate", "refersTo": "=Sheet1!$A$1"})).unwrap();
    s.execute("formulas.defineName", json!({"name": "ItemList", "refersTo": "=Sheet1!$A$1:$A$3"})).unwrap();
    s
}

fn rules(s: &Session) -> usize {
    s.doc().unwrap().wb.sheets[0].validations.len()
}

fn dv(s: &mut Session, params: Json) -> Result<Json, String> {
    s.execute("data.validation", params).map_err(|e| format!("{e:?}"))
}

#[test]
fn unparseable_formulas_are_refused() {
    for (kind, f1) in [
        ("custom", "=SUM("),
        ("custom", "=E1+"),
        ("custom", "=E1>!A1"),
        ("custom", "=E1>!Rate"),
        ("whole", "=TODAY("),
        ("whole", "=!A1"),
        ("list", "=SUM("),
        ("list", "=!ItemList"),
    ] {
        let mut s = book();
        let before = rules(&s);
        let r = dv(&mut s, json!({"range": "E2:E5", "type": kind, "operator": "greaterThan", "formula1": f1}));
        assert!(r.is_err(), "{kind} {f1} was accepted");
        assert_eq!(rules(&s), before, "{kind} {f1} left a rule behind");
    }
}

#[test]
fn unparseable_formula2_is_refused() {
    let mut s = book();
    let r = dv(&mut s, json!({"range": "E2:E5", "type": "whole", "operator": "between", "formula1": "1", "formula2": "=MAX(A1:A3"}));
    assert!(r.is_err(), "an unparseable formula2 was accepted");
    assert_eq!(rules(&s), 0);
}

#[test]
fn refused_formula_keeps_the_existing_rule() {
    let mut s = book();
    dv(&mut s, json!({"range": "E2:E5", "type": "whole", "operator": "greaterThan", "formula1": "0"})).unwrap();
    assert!(dv(&mut s, json!({"range": "E2:E5", "type": "custom", "formula1": "=E2>!A1"})).is_err());
    let v = &s.doc().unwrap().wb.sheets[0].validations;
    assert_eq!(v.len(), 1, "the earlier rule must stay");
    assert_eq!(v[0].f1, "0");
}

#[test]
fn formulas_that_parse_still_work() {
    for params in [
        json!({"type": "list", "formula1": "Yes,No"}),
        json!({"type": "list", "formula1": "=$A$1:$A$3"}),
        json!({"type": "list", "formula1": "=ItemList"}),
        json!({"type": "custom", "formula1": "=E2>Rate"}),
        json!({"type": "whole", "operator": "between", "formula1": "1", "formula2": "9"}),
        json!({"type": "date", "operator": "greaterThan", "formula1": "=DATE(2026,1,1)"}),
        json!({"type": "time", "operator": "lessThan", "formula1": "12:00"}),
        json!({"type": "any"}),
    ] {
        let mut s = book();
        let mut p = params.clone();
        p["range"] = json!("E2:E5");
        assert!(dv(&mut s, p).is_ok(), "{params} was refused");
        assert_eq!(rules(&s), 1, "{params} added no rule");
    }
}
