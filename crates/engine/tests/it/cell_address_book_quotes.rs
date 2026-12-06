//! CELL("address", r) of a reference on another sheet quotes the `[file]Sheet` pair when the FILE
//! name needs quotes (a space or a hyphen), not only when the sheet name does, as Microsoft 365 Excel
//! answers it. Expected values measured in Excel (file names with a space / hyphen / plain letters).

use gridcraft_engine::Session;
use serde_json::json;

fn session(file: &str) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    for nm in ["Sheet2", "My Sheet"] {
        s.execute("sheet.add", json!({"name": nm})).unwrap();
        s.execute("cell.set", json!({"cell": "A1", "input": "7"})).unwrap();
    }
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    let saved = s.execute("file.saveBytes", json!({"format": "xlsx"})).unwrap();
    s.execute("file.open", json!({"name": file, "base64": saved["base64"]})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    s
}

fn check(file: &str, rows: &[(&str, &str)]) {
    let mut s = session(file);
    let mut bad = Vec::new();
    for (f, want) in rows {
        s.execute("cell.set", json!({"cell": "E1", "input": format!("={f}")})).unwrap();
        let c = s.execute("cell.get", json!({"cell": "E1"})).unwrap();
        let got = c["display"].as_str().map(str::to_string).unwrap_or_else(|| c["value"].to_string());
        if got != *want {
            bad.push(format!("{file} {f}: got {got}, Excel {want}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_file_name_with_a_space_quotes_the_pair() {
    check(
        "My Book.xlsx",
        &[("CELL(\"address\",Sheet2!B3)", "'[My Book.xlsx]Sheet2'!$B$3"), ("CELL(\"address\",'My Sheet'!B3)", "'[My Book.xlsx]My Sheet'!$B$3")],
    );
}

#[test]
fn a_file_name_with_a_hyphen_quotes_the_pair() {
    check("a-b.xlsx", &[("CELL(\"address\",Sheet2!B3)", "'[a-b.xlsx]Sheet2'!$B$3")]);
}

#[test]
fn a_plain_file_name_stays_bare_unless_the_sheet_needs_quotes() {
    check(
        "plain_1.xlsx",
        &[
            ("CELL(\"address\",Sheet2!B3)", "[plain_1.xlsx]Sheet2!$B$3"),
            ("CELL(\"address\",'My Sheet'!B3)", "'[plain_1.xlsx]My Sheet'!$B$3"),
            ("CELL(\"address\",B3)", "$B$3"),
        ],
    );
}
