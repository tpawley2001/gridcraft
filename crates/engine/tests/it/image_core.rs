//! IMAGE with the default host (no image fetcher installed): Excel knows the function, so it is never
//! `#NAME?`; with nothing allowed to fetch the picture it is `#BLOCKED!`, which `ERROR.TYPE` numbers 11
//! (Microsoft's ERROR.TYPE page). Cases follow storytold/gridcraft#3129 (Daniel Lubryka).

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn eval(formula: &str) -> Value {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "A1", "input": formula})).unwrap();
    s.doc().unwrap().wb.sheet(0).unwrap().value(CellRef::parse("A1").unwrap())
}

const URL: &str = "https://example.invalid/picture.png";

#[test]
fn image_without_a_fetcher_is_blocked() {
    assert_eq!(eval(&format!(r#"=IMAGE("{URL}")"#)), Value::Error(CellError::Blocked));
    assert_eq!(eval(&format!(r#"=IMAGE("{URL}","alt text",0)"#)), Value::Error(CellError::Blocked));
    assert_eq!(eval(&format!(r#"=IMAGE("{URL}",,3,20,30)"#)), Value::Error(CellError::Blocked));
}

#[test]
fn blocked_image_error_type_and_is_functions() {
    assert_eq!(eval(&format!(r#"=ERROR.TYPE(IMAGE("{URL}"))"#)), Value::Number(11.0));
    assert_eq!(eval(&format!(r#"=ISERROR(IMAGE("{URL}"))"#)), Value::Bool(true));
    assert_eq!(eval(&format!(r#"=ISERR(IMAGE("{URL}"))"#)), Value::Bool(true));
    assert_eq!(eval(&format!(r#"=IFERROR(IMAGE("{URL}"),"none")"#)), Value::Text("none".into()));
}

#[test]
fn image_is_a_known_function() {
    assert_ne!(eval(&format!(r#"=IMAGE("{URL}")"#)), Value::Error(CellError::Name));
}
