//! LAMBDA optional parameters typed as `[name]`, as Microsoft 365 Excel accepts them, with the
//! values Excel computes (measured on a synthetic probe workbook, en-US, CalculateFull). In the
//! file the declaration is `_xlop.name` ([MS-XLSX] 2.2.2 lambda-parameter-name); uses stay
//! `_xlpm.name`. Formulas and values only; no workbook bytes.

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn book() -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({})).unwrap();
    s
}

fn value(s: &Session, cell: &str) -> Value {
    s.doc().unwrap().wb.sheet(0).unwrap().value(CellRef::parse(cell).unwrap())
}

fn text(t: &str) -> Value {
    Value::Text(t.into())
}

#[test]
fn optional_parameters_are_accepted_at_entry_with_excels_values() {
    let rows: Vec<(&str, Value)> = vec![
        ("=LAMBDA(x,[y],ISOMITTED(y))(1)", Value::Bool(true)),
        ("=LAMBDA(x,[y],ISOMITTED(y))(1,)", Value::Bool(true)),
        ("=LAMBDA(x,[y],ISOMITTED(y))(1,2)", Value::Bool(false)),
        ("=LAMBDA(x,[y],y+1)(1)", Value::Number(1.0)),
        ("=LAMBDA(x,[y],y&\"a\")(1)", text("a")),
        ("=LAMBDA(x,[y],ISBLANK(y))(1)", Value::Bool(true)),
        ("=LAMBDA(x,[y],IF(y,1,0))(1)", Value::Number(0.0)),
        ("=LAMBDA(x,[y],TYPE(y))(1)", Value::Number(1.0)),
        ("=LAMBDA(x,[y],x)(1,2,3)", Value::Error(CellError::Value)),
        ("=LAMBDA(x,[y],x)()", Value::Error(CellError::Value)),
        ("=LAMBDA(x,[y],ISOMITTED(x))(,2)", Value::Bool(true)),
        ("=LAMBDA(x,[y],COUNTA(y))(1)", Value::Number(1.0)),
        ("=LAMBDA(x,[y],ROWS(y))(1)", Value::Error(CellError::Value)),
    ];
    let mut bad = Vec::new();
    for (i, (f, want)) in rows.iter().enumerate() {
        let cell = format!("A{}", i + 1);
        let mut s = book();
        match s.execute("cell.set", json!({"cell": cell, "input": f})) {
            Err(e) => bad.push(format!("{f}: refused at entry: {e}")),
            Ok(_) => {
                let got = value(&s, &cell);
                if &got != want {
                    bad.push(format!("{f}: want {want:?}, got {got:?}"));
                }
                // The formula reads back as typed.
                let back = s.execute("cell.get", json!({"cell": cell})).unwrap();
                if back["formula"] != json!(f) {
                    bad.push(format!("{f}: reads back as {}", back["formula"]));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{} of {} differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
fn optional_parameters_round_trip_through_xlsx() {
    let path = std::env::temp_dir().join(format!("gridcraft-lambda-optional-{}.xlsx", std::process::id()));
    let mut s = book();
    s.execute("cell.set", json!({"cell": "A1", "input": "=LAMBDA(x,[y],IF(ISOMITTED(y),x,x+y))(1)"})).unwrap();
    s.execute("cell.set", json!({"cell": "A2", "input": "=LAMBDA(x,[y],IF(ISOMITTED(y),x,x+y))(1,5)"})).unwrap();
    s.execute("file.saveAs", json!({"path": path.to_string_lossy()})).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("xl/worksheets/sheet1.xml").unwrap(), &mut xml).unwrap();
    assert!(xml.contains("_xlop.y"), "the optional parameter is declared as _xlop.y: {xml}");
    let mut r = Session::new();
    r.execute("file.open", json!({"path": path.to_string_lossy()})).unwrap();
    assert_eq!(value(&r, "A1"), Value::Number(1.0));
    assert_eq!(value(&r, "A2"), Value::Number(6.0));
    let back = r.execute("cell.get", json!({"cell": "A1"})).unwrap();
    assert_eq!(back["formula"], json!("=LAMBDA(x,[y],IF(ISOMITTED(y),x,x+y))(1)"));
    let _ = std::fs::remove_file(&path);
}
