//! An unbound name that reads as an R1C1 reference (`c`, `r`, `R`, `rc`, `r1c1`, `R2C3`) in a
//! conditional formatting formula, a data validation formula or a defined name's formula: Excel
//! won't open a workbook whose conditional formatting or validation formula holds one, and repairs
//! (drops) a defined name whose formula does. Measured one rule or name per file on Microsoft 365
//! Excel (probe 1205r); such formulas are refused at entry, as in cells.

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [[5]]})).unwrap();
    s
}

fn cf(s: &mut Session, f: &str) -> Result<Json, String> {
    s.execute("home.conditionalFormat", json!({"range": "A1:A3", "rule": {"type": "expression", "formula": f, "preset": "yellowFill"}}))
        .map_err(|e| format!("{e:?}"))
}

fn dv(s: &mut Session, kind: &str, f: &str) -> Result<Json, String> {
    let mut p = json!({"range": "B1:B3", "type": kind, "formula1": f});
    if kind == "whole" {
        p["operator"] = json!("greater");
    }
    s.execute("data.validation", p).map_err(|e| format!("{e:?}"))
}

fn name(s: &mut Session, refers: &str) -> Result<Json, String> {
    s.execute("formulas.defineName", json!({"name": "Xv", "refersTo": refers})).map_err(|e| format!("{e:?}"))
}

fn counts(s: &Session) -> (usize, usize, usize) {
    let wb = &s.doc().unwrap().wb;
    let sh = &wb.sheets[0];
    (sh.cond_formats.len(), sh.validations.len(), wb.names.iter().filter(|n| n.name == "Xv").count())
}

/// Excel refused to open each of these files.
#[test]
fn rule_formulas_with_unbound_r1c1_names_are_refused() {
    for f in ["=c>1", "=r1c1>1"] {
        let mut s = book();
        assert!(cf(&mut s, f).is_err(), "conditional format {f} should be refused");
        assert_eq!(counts(&s), (0, 0, 0), "{f}: nothing is added");
    }
    for (kind, f) in [("custom", "=c>0"), ("list", "=r"), ("whole", "=R")] {
        let mut s = book();
        assert!(dv(&mut s, kind, f).is_err(), "{kind} validation {f} should be refused");
        assert_eq!(counts(&s), (0, 0, 0), "{f}: nothing is added");
    }
}

/// Excel repaired each of these files, removing the name.
#[test]
fn defined_names_with_unbound_r1c1_names_are_refused() {
    for f in ["=c+1", "=SUM(rc)", "=R2C3"] {
        let mut s = book();
        assert!(name(&mut s, f).is_err(), "defined name {f} should be refused");
        assert_eq!(counts(&s), (0, 0, 0), "{f}: no name is added");
    }
}

/// Excel opened each of these files as they were.
#[test]
fn other_names_and_bound_names_are_kept() {
    let mut s = book();
    cf(&mut s, "=LET(c,1,c)>0").unwrap();
    assert_eq!(counts(&s).0, 1);
    let mut s = book();
    name(&mut s, "=cc+1").unwrap();
    assert_eq!(counts(&s).2, 1);
    let mut s = book();
    name(&mut s, "=1").unwrap();
    s.execute("range.setValues", json!({"range": "C1", "values": [["=Xv+1"]]})).unwrap();
    assert_eq!(counts(&s).2, 1);
}
