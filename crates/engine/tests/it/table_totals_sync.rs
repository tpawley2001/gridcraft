//! Totals row: the saved `tableColumn` totals attributes match what the totals-row cells hold
//! (ECMA-376 18.5.1.3/18.5.1.6; Office requires a non-`custom`, non-`none` totalsRowFunction to
//! match a `SUBTOTAL(n,ref)` formula in that cell, and no totalsRowLabel with `custom`), and
//! deleting the worksheet row holding the totals row turns the totals row off
//! (storytold/gridcraft#3751, measured in Excel there).

use std::io::Read;

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

fn run(s: &mut Session, cmd: &str, p: Json) -> Json {
    s.execute(cmd, p).unwrap()
}

fn num(s: &mut Session, at: &str) -> Json {
    s.execute("sheet.read", json!({"range": at})).unwrap()["values"][0][0].clone()
}

/// Orders on A1:B4 (Item/Amount, a 10, b 20, c 30) with a Sum totals row on row 5.
fn orders() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    run(&mut s, "range.setValues", json!({"range": "A1", "values": [["Item", "Amount"], ["a", 10], ["b", 20], ["c", 30]]}));
    run(&mut s, "insert.table", json!({"range": "A1:B4", "header": true, "name": "Orders"}));
    run(&mut s, "table.totalRow", json!({"table": "Orders", "on": true}));
    run(&mut s, "table.totalFunction", json!({"table": "Orders", "column": "Amount", "function": "sum"}));
    s
}

fn table_xml(s: &mut Session, tag: &str) -> String {
    let path = std::env::temp_dir().join(format!("gc-totals-sync-{tag}-{}.xlsx", std::process::id()));
    run(s, "file.save", json!({"path": path.to_str().unwrap()}));
    let bytes = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut f = z.by_name("xl/tables/table1.xml").unwrap();
    let mut xml = String::new();
    f.read_to_string(&mut xml).unwrap();
    xml
}

/// The `<tableColumn ...>` element (with its children, if any) named `name`.
fn column<'a>(xml: &'a str, name: &str) -> &'a str {
    let start =
        xml.match_indices("<tableColumn ").map(|(i, _)| i).find(|&i| xml[i..].split('>').next().unwrap().contains(&format!("name=\"{name}\"")));
    let i = start.unwrap_or_else(|| panic!("no tableColumn {name} in {xml}"));
    let rest = &xml[i..];
    let head_end = rest.find('>').unwrap();
    if rest[..head_end].ends_with('/') { &rest[..=head_end] } else { &rest[..rest.find("</tableColumn>").unwrap() + "</tableColumn>".len()] }
}

#[test]
fn control_plain_sum_total_keeps_its_function() {
    let mut s = orders();
    let xml = table_xml(&mut s, "ok");
    assert!(column(&xml, "Amount").contains(r#"totalsRowFunction="sum""#), "{xml}");
    assert!(column(&xml, "Item").contains(r#"totalsRowLabel="Total""#), "{xml}");
}

#[test]
fn other_formula_in_a_totals_cell_is_saved_as_custom() {
    let mut s = orders();
    run(&mut s, "cell.set", json!({"cell": "B5", "input": "=SUBTOTAL(109,[Amount])*2"}));
    let xml = table_xml(&mut s, "custom");
    let col = column(&xml, "Amount");
    assert!(col.contains(r#"totalsRowFunction="custom""#), "{col}");
    assert!(col.contains("<totalsRowFormula>"), "{col}");
    assert!(!col.contains("totalsRowLabel"), "{col}");
}

#[test]
fn label_cell_overtyped_with_a_formula_is_custom_without_label() {
    let mut s = orders();
    run(&mut s, "cell.set", json!({"cell": "A5", "input": "=COUNTA(Orders[Amount])"}));
    let xml = table_xml(&mut s, "label");
    let col = column(&xml, "Item");
    assert!(col.contains(r#"totalsRowFunction="custom""#), "{col}");
    assert!(col.contains("<totalsRowFormula>"), "{col}");
    assert!(!col.contains("totalsRowLabel"), "{col}");
}

#[test]
fn value_written_over_a_function_total_saves_no_function() {
    let mut s = orders();
    run(&mut s, "range.setValues", json!({"range": "B5", "values": [[99]]}));
    let xml = table_xml(&mut s, "value");
    let col = column(&xml, "Amount");
    assert!(!col.contains("totalsRowFunction=\"sum\""), "{col}");
    assert!(!col.contains("<totalsRowFormula>"), "{col}");
}

#[test]
fn deleting_the_totals_row_turns_totals_off_and_keeps_every_record() {
    let mut s = orders();
    run(&mut s, "range.setValues", json!({"range": "E1", "values": [["=SUM(Orders[Amount])"], ["=ROWS(Orders[Amount])"], ["=SUM(B2:B4)"]]}));
    run(&mut s, "home.deleteRows", json!({"rows": "5:5"}));
    assert_eq!(num(&mut s, "E1").as_f64(), Some(60.0));
    assert_eq!(num(&mut s, "E2").as_f64(), Some(3.0));
    assert_eq!(num(&mut s, "E3").as_f64(), Some(60.0));
    let xml = table_xml(&mut s, "del");
    assert!(xml.contains(r#"ref="A1:B4""#), "{xml}");
    assert!(!xml.contains(r#"totalsRowCount="1""#), "{xml}");
}

#[test]
fn deleting_data_rows_with_the_totals_row_turns_totals_off() {
    let mut s = orders();
    run(&mut s, "home.deleteRows", json!({"rows": "4:9"}));
    let xml = table_xml(&mut s, "deltail");
    assert!(xml.contains(r#"ref="A1:B3""#), "{xml}");
    assert!(!xml.contains(r#"totalsRowCount="1""#), "{xml}");
}
