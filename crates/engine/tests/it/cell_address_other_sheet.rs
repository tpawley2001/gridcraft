//! CELL("address", r) of a reference on another sheet is prefixed `[file]Sheet!` (quoted as a sheet name needs), as
//! Microsoft 365 Excel answers it; a same-sheet reference stays bare. Expected values measured in Excel.

use gridcraft_engine::Session;
use serde_json::json;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    for nm in ["Sheet2", "My Sheet", "It's", "1x"] {
        s.execute("sheet.add", json!({"name": nm})).unwrap();
        s.execute("cell.set", json!({"cell": "A1", "input": "7"})).unwrap();
    }
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    let saved = s.execute("file.saveBytes", json!({"format": "xlsx"})).unwrap();
    s.execute("file.open", json!({"name": "book.xlsx", "base64": saved["base64"]})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    s
}

fn display(s: &mut Session, formula: &str) -> String {
    s.execute("cell.set", json!({"cell": "E1", "input": format!("={formula}")})).unwrap();
    let c = s.execute("cell.get", json!({"cell": "E1"})).unwrap();
    c["display"].as_str().map(str::to_string).unwrap_or_else(|| c["value"].to_string())
}

fn check(rows: &[(&str, &str)]) {
    let mut s = session();
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = display(&mut s, f);
        if got != *want {
            bad.push(format!("{f}: got {got}, Excel {want}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn another_sheet_names_the_book_and_sheet() {
    check(&[
        ("CELL(\"address\",Sheet2!B3)", "[book.xlsx]Sheet2!$B$3"),
        ("CELL(\"address\",'My Sheet'!B3)", "'[book.xlsx]My Sheet'!$B$3"),
        ("CELL(\"address\",'It''s'!B3:C4)", "'[book.xlsx]It''s'!$B$3"),
        ("CELL(\"address\",'1x'!A1)", "'[book.xlsx]1x'!$A$1"),
        ("CELL(\"address\",Sheet2!$B:$B)", "[book.xlsx]Sheet2!$B$1"),
        ("CELL(\"address\",INDIRECT(\"Sheet2!A1\"))", "[book.xlsx]Sheet2!$A$1"),
        ("CELL(\"address\",INDEX(Sheet2!A1:C3,2,2))", "[book.xlsx]Sheet2!$B$2"),
        ("CELL(\"address\",(Sheet2!A1,Sheet2!C3))", "[book.xlsx]Sheet2!$A$1,$C$3"),
        ("CELL(\"address\",Sheet2:Sheet2!A1)", "[book.xlsx]Sheet2!$A$1"),
    ]);
}

#[test]
fn same_sheet_stays_bare() {
    check(&[("CELL(\"address\",Sheet1!B3)", "$B$3"), ("CELL(\"address\",B3)", "$B$3"), ("CELL(\"address\",(A1,C3))", "$A$1,$C$3")]);
}
