//! Total Row formulas over table columns whose names hold characters a structured reference
//! must escape (`[`, `]`, `#`, `'`, each preceded by `'`). Measured in Microsoft 365 Excel: a
//! file holding `SUBTOTAL(101,T[Price [USD]])` or `SUBTOTAL(109,T[Its '#1])` in a total row
//! cannot be opened at all; the escaped `T[Price '[USD']]` / `T[It''s '#1]` open normally and
//! Excel computes 4 and 100 for the data below.

use std::io::Read;

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn run(s: &mut Session, cmd: &str, p: Json) -> Json {
    s.execute(cmd, p).unwrap()
}

/// Table T on D1:G5 (headers a | b c | Price [USD] | It's #1) with its total row on row 6.
fn table() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    run(
        &mut s,
        "range.setValues",
        json!({"range": "D1", "values": [
            ["a", "b c", "Price [USD]", "It's #1"],
            [1, "x", 2.5, 10],
            [2, "y", 3.5, 20],
            [3, null, 4.5, 30],
            [4, "z", 5.5, 40]
        ]}),
    );
    run(&mut s, "insert.table", json!({"range": "D1:G5", "header": true, "name": "T"}));
    run(&mut s, "table.totalRow", json!({"table": "T", "on": true}));
    run(&mut s, "table.totalFunction", json!({"table": "T", "column": "a", "function": "sum"}));
    run(&mut s, "table.totalFunction", json!({"table": "T", "column": "b c", "function": "count"}));
    run(&mut s, "table.totalFunction", json!({"table": "T", "column": "Price [USD]", "function": "average"}));
    run(&mut s, "table.totalFunction", json!({"table": "T", "column": "It's #1", "function": "sum"}));
    s
}

fn saved_part(s: &mut Session, tag: &str, part: &str) -> String {
    let path = std::env::temp_dir().join(format!("gc-total-escape-{tag}-{}.xlsx", std::process::id()));
    run(s, "file.save", json!({"path": path.to_str().unwrap()}));
    let bytes = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut f = z.by_name(part).unwrap();
    let mut xml = String::new();
    f.read_to_string(&mut xml).unwrap();
    xml
}

/// The `<f>` text saved for cell `at` (XML entities undone).
fn file_formula(sheet_xml: &str, at: &str) -> String {
    let i = sheet_xml.find(&format!("<c r=\"{at}\"")).unwrap_or_else(|| panic!("no cell {at} in {sheet_xml}"));
    let cell = &sheet_xml[i..];
    let cell = &cell[..cell.find("</c>").unwrap_or_else(|| panic!("{at} has no formula: {cell}"))];
    let f = cell.find("<f").and_then(|j| cell[j..].find('>').map(|k| j + k + 1)).unwrap_or_else(|| panic!("{at} has no <f>: {cell}"));
    let end = cell[f..].find("</f>").unwrap() + f;
    cell[f..end].replace("&apos;", "'").replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

fn values(s: &mut Session, range: &str) -> Json {
    s.execute("sheet.read", json!({"range": range})).unwrap()["values"][0].clone()
}

#[test]
fn total_row_formulas_escape_bracket_hash_and_apostrophe() {
    let mut s = table();
    let xml = saved_part(&mut s, "f", "xl/worksheets/sheet1.xml");
    assert_eq!(file_formula(&xml, "F6"), "SUBTOTAL(101,T[Price '[USD']])");
    assert_eq!(file_formula(&xml, "G6"), "SUBTOTAL(109,T[It''s '#1])");
}

#[test]
fn total_row_values_over_escaped_columns_match_excel() {
    let mut s = table();
    assert_eq!(values(&mut s, "D6:G6"), json!([10.0, 3.0, 4.0, 100.0]));
}

#[test]
fn retyped_escaped_total_keeps_its_function() {
    let mut s = table();
    run(&mut s, "range.setValues", json!({"range": "F6", "values": [["=SUBTOTAL(101,T[Price '[USD']])"]]}));
    let xml = saved_part(&mut s, "t", "xl/tables/table1.xml");
    let col = xml.split("<tableColumn ").find(|c| c.contains("name=\"Price [USD]\"")).unwrap_or_else(|| panic!("{xml}"));
    let head = col.split('>').next().unwrap();
    assert!(head.contains(r#"totalsRowFunction="average""#), "{head}");
}

#[test]
fn control_plain_column_names_unchanged() {
    let mut s = table();
    let xml = saved_part(&mut s, "c", "xl/worksheets/sheet1.xml");
    assert_eq!(file_formula(&xml, "D6"), "SUBTOTAL(109,T[a])");
    assert_eq!(file_formula(&xml, "E6"), "SUBTOTAL(103,T[b c])");
}
