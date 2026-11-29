//! Typed formulas that the SpreadsheetML formula grammar ([MS-XLSX] 2.2.2) forbids are refused at entry:
//! Excel refuses to open a whole workbook that contains one (measured 2026-11-28 with `ERROR.TYPE(#SPILL!)`,
//! `ERROR.TYPE(#CALC!)`, `PHONETIC("abc")`, `RANK(2,{1,2,2,3})` and `LET(a,"x",{1},a)`).

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use serde_json::json;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    for (cell, v) in [("A1", "1"), ("A2", "2"), ("A3", "3"), ("A4", "4"), ("B1", "x")] {
        s.execute("cell.set", json!({"cell": cell, "input": v})).unwrap();
    }
    s
}

fn formula_text(s: &Session, cell: &str) -> Option<String> {
    let doc = s.doc().unwrap();
    let sheet = doc.wb.active().unwrap();
    sheet.cell(CellRef::parse(cell).unwrap()).and_then(|c| c.formula.as_ref().map(|f| f.text.to_string()))
}

fn refused(s: &mut Session, input: &str) -> bool {
    s.execute("cell.set", json!({"cell": "D1", "input": "keep"})).unwrap();
    let r = s.execute("cell.set", json!({"cell": "D1", "input": input}));
    if r.is_ok() {
        return false;
    }
    let msg = format!("{:?}", r.unwrap_err());
    assert!(msg.contains("There's a problem with this formula"), "{input}: {msg}");
    let doc = s.doc().unwrap();
    let v = doc.wb.active().unwrap().value(CellRef::parse("D1").unwrap());
    assert_eq!(v, Value::Text("keep".into()), "{input}: a refused formula leaves the cell unchanged");
    true
}

#[test]
fn error_literals_outside_the_grammar_are_refused() {
    let mut s = session();
    for f in ["=ERROR.TYPE(#SPILL!)", "=ERROR.TYPE(#CALC!)", "=#SPILL!", "=IF(A1,#CALC!,1)", "={1,#SPILL!}", "=ISERROR(#BLOCKED!)"] {
        assert!(refused(&mut s, f), "{f} must be refused");
    }
    for f in ["=ERROR.TYPE(#N/A)", "=#DIV/0!", "=ISERROR(#NULL!)", "={1,#N/A}", "=IFERROR(#VALUE!,#NUM!)", "=ISREF(#REF!)", "=ERROR.TYPE(#NAME?)"] {
        assert!(!refused(&mut s, f), "{f} must be accepted");
    }
}

#[test]
fn constants_in_reference_only_slots_are_refused() {
    let mut s = session();
    for f in [
        "=PHONETIC(\"abc\")",
        "=RANK(2,{1,2,2,3})",
        "=RANK.EQ(2,{1,2,3})",
        "=RANK.AVG(2,5)",
        "=COUNTIF({1,2,3},1)",
        "=SUMIF({1,2},\">1\")",
        "=SUMIF(A1:A4,\">1\",{1,2,3,4})",
        "=AVERAGEIF(\"a\",1)",
        "=SUMIFS(A1:A4,{1,2,3,4},\">1\")",
        "=COUNTIFS(A1:A4,\">1\",{1,2,3,4},\">1\")",
        "=MAXIFS({1,2},A1:A2,\">0\")",
        "=COUNTBLANK(\"\")",
        "=AREAS(1)",
        "=ROW(1)",
        "=COLUMN({1,2})",
        "=CELL(\"row\",\"A1\")",
        "=OFFSET(\"A1\",1,1)",
        "=DSUM({1,2},1,A1:A2)",
        "=SUBTOTAL(9,{1,2,3})",
        "=SUBTOTAL(9,A1:A4,5)",
        "=AGGREGATE(9,6,A1:A4,{1,2})",
        "=FORMULATEXT(1)",
        "=ISFORMULA(TRUE)",
        "=ROW(A1+0)",
        "=ROW(-A1)",
        "=COUNTIF(A1:A4&\"\",1)",
        "=IF(A1,RANK(2,{1,2}),0)",
        "=SUM(1,COUNTIF({1},1))",
    ] {
        assert!(refused(&mut s, f), "{f} must be refused");
    }
}

#[test]
fn references_in_reference_only_slots_are_accepted() {
    let mut s = session();
    for f in [
        "=RANK(2,A1:A4)",
        "=RANK(2,(A1:A2,A3:A4))",
        "=RANK(2,((A1:A4)))",
        "=RANK.EQ(2,A1:A4,1)",
        "=PHONETIC(B1)",
        "=COUNTIF(A1:A4,1)",
        "=COUNTIF(A:A,\">1\")",
        "=SUMIF(A1:A4,\">1\",A1:A4)",
        "=SUMIFS(A1:A4,A1:A4,\">1\",A1:A4,\"<4\")",
        "=COUNTIFS(A1:A4,\">1\",A1:A4,\"<4\")",
        "=ROW()",
        "=COLUMN()",
        "=ROW(A1:A4 A2:B3)",
        "=CELL(\"address\")",
        "=CELL(\"row\",A2)",
        "=OFFSET(A1,1,0)",
        "=SUBTOTAL(9,A1:A4,A1:A2)",
        "=AGGREGATE(14,6,{1,2,3},2)",
        "=AGGREGATE(9,6,A1:A4,A1:A2)",
        "=COUNTIF(OFFSET(A1,0,0,4),\">1\")",
        "=RANK(2,INDEX(A1:A4,0))",
        "=RANK(2,IF(TRUE,A1:A4,A1:A2))",
        "=RANK(2,INDIRECT(\"A1:A4\"))",
        "=SUM(COUNTIF(CHOOSE(1,A1:A4,A1:A2),1))",
        "=LET(r,A1:A4,RANK(2,r))",
        "=ROW(Sheet1!A1)",
        "=AREAS(#REF!)",
        "=DSUM(A1:A4,1,A1:A2)",
    ] {
        assert!(!refused(&mut s, f), "{f} must be accepted");
        assert!(formula_text(&s, "D1").is_some(), "{f} enters as a formula");
    }
}

#[test]
fn let_and_lambda_name_slots_must_be_names() {
    let mut s = session();
    for f in ["=LET(a,\"x\",{1},a)", "=LET(1,2,3)", "=LET(\"a\",1,a)", "=LET(a,1,b+1,2,a)", "=LAMBDA(1,x,x)(2)", "=LAMBDA({1},2)()"] {
        assert!(refused(&mut s, f), "{f} must be refused");
    }
    for f in ["=LET(a,1,a+1)", "=LET(a,1,b,a+1,b*2)", "=LAMBDA(x,x+1)(2)", "=LAMBDA(x,y,x*y)(2,3)", "=LET(f,LAMBDA(x,x*2),f(3))"] {
        assert!(!refused(&mut s, f), "{f} must be accepted");
    }
}
