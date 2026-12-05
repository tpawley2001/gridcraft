//! FILTERXML name tests against prefixed elements, and document text that spells an error value, as measured
//! in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook. Formulas and values only.

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn eval(formula: &str) -> Value {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "X1", "values": [["<n:r xmlns:n=\"u\"><n:a>1</n:a></n:r>"]], "parse": false})).unwrap();
    s.execute("cell.set", json!({"cell": "A1", "input": formula})).unwrap();
    s.doc().unwrap().wb.sheet(0).unwrap().value(CellRef::parse("A1").unwrap())
}

#[test]
fn unprefixed_name_test_skips_prefixed_elements() {
    assert_eq!(eval("=FILTERXML(X1,\"//a\")"), Value::Error(CellError::Value));
    assert_eq!(eval("=IFERROR(FILTERXML(X1,\"//a\")&\"\",\"E\"&ERROR.TYPE(FILTERXML(X1,\"//a\")))"), Value::Text("E3".into()));
    // Still found by its prefix or by local-name().
    assert_eq!(eval("=FILTERXML(X1,\"//n:a\")"), Value::Number(1.0));
    assert_eq!(eval("=FILTERXML(X1,\"//*[local-name()='a']\")"), Value::Number(1.0));
}

#[test]
fn unprefixed_element_in_a_default_namespace_is_still_matched() {
    assert_eq!(eval("=FILTERXML(\"<a xmlns='urn:x'><b>3</b></a>\",\"//b\")"), Value::Number(3.0));
}

#[test]
fn text_spelling_an_error_stays_text() {
    assert_eq!(eval("=FILTERXML(\"<r>#N/A</r>\",\"/r\")"), Value::Text("#N/A".into()));
    assert_eq!(eval("=ISTEXT(FILTERXML(\"<r>#N/A</r>\",\"/r\"))"), Value::Bool(true));
}
