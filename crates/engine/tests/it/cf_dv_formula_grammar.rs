//! Conditional formatting and data validation formulas follow Excel's file grammar for them
//! ([MS-XLSX] 2.2.2.2 and 2.2.2.3): no structured references, array constants, union or
//! intersection operators or LAMBDA parameters, and
//! for data validation no 3-D references. Such formulas are refused at entry.

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn book() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1", "values": [["Item", "Amt"], ["a", 10], ["b", 20]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B3", "name": "Orders", "header": true})).unwrap();
    s.execute("home.insertSheet", json!({"name": "Sheet2"})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    s.execute("formulas.defineName", json!({"name": "ItemList", "refersTo": "=Orders[Item]"})).unwrap();
    s
}

fn counts(s: &Session) -> (usize, usize) {
    let sh = &s.doc().unwrap().wb.sheets[0];
    (sh.validations.len(), sh.cond_formats.len())
}

fn dv(s: &mut Session, kind: &str, f: &str) -> Result<Json, String> {
    s.execute("data.validation", json!({"range": "E1", "type": kind, "formula1": f})).map_err(|e| format!("{e:?}"))
}

fn cf(s: &mut Session, f: &str) -> Result<Json, String> {
    s.execute("home.conditionalFormat", json!({"range": "F1:F3", "rule": {"type": "expression", "formula": f}, "style": {"fill": "#FFC7CE"}}))
        .map_err(|e| format!("{e:?}"))
}

#[test]
fn validation_refuses_forbidden_shapes() {
    for (kind, f) in [
        ("list", "=Orders[Item]"),
        ("list", "={1,2,3}"),
        ("custom", "=E1>MAX({1,2})"),
        ("custom", "=E1>SUM(A1:B3 B1:B3)"),
        ("custom", "=E1>SUM((A2,B2))"),
        ("custom", "=SUM(Sheet1:Sheet2!B2)>0"),
        ("custom", "=LAMBDA(x,x)(E1)>0"),
    ] {
        let mut s = book();
        let before = counts(&s);
        assert!(dv(&mut s, kind, f).is_err(), "{kind} {f} was accepted");
        assert_eq!(counts(&s), before, "{f} left a rule behind");
    }
}

#[test]
fn conditional_formatting_refuses_forbidden_shapes() {
    for f in ["=F1>SUM(Orders[Amt])", "=[@Amt]>15", "=F1>MAX({1,2})", "=F1>SUM(A1:B3 B1:B3)", "=F1>SUM((A2,B2))"] {
        let mut s = book();
        let before = counts(&s);
        assert!(cf(&mut s, f).is_err(), "{f} was accepted");
        assert_eq!(counts(&s), before, "{f} left a rule behind");
    }
}

#[test]
fn validation_keeps_allowed_formulas() {
    for (kind, f) in [
        ("list", "=ItemList"),
        ("list", "=INDIRECT(\"Orders[Item]\")"),
        ("list", "=$A$2:$A$3"),
        ("custom", "=E1>SUM(A2:A3,B2:B3)"),
        ("custom", "=E1>Sheet2!A1"),
        ("custom", "=COUNTIF($A:$A,E1)>0"),
        ("custom", "=COUNTIF($D$1:INDEX($D:$D,ROW(E1)),E1)=1"),
    ] {
        let mut s = book();
        let r = dv(&mut s, kind, f);
        assert!(r.is_ok(), "{kind} {f} refused: {r:?}");
        assert_eq!(counts(&s).0, 1, "{f}");
    }
}

#[test]
fn conditional_formatting_keeps_allowed_formulas() {
    for f in ["=F1>Sheet2!A1", "=F1>SUM(A2:A3,B2:B3)", "=COUNTIF($A:$A,F1)>1"] {
        let mut s = book();
        let r = cf(&mut s, f);
        assert!(r.is_ok(), "{f} refused: {r:?}");
        assert_eq!(counts(&s).1, 1, "{f}");
    }
}
