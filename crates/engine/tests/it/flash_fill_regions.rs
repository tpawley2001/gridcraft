//! Flash Fill over a data region: a header row is not an example, every column of the region is a
//! source, and single source characters are not matched inside literal text. Expected values follow
//! Excel's documented Flash Fill behaviour (Microsoft support, "Using Flash Fill in Excel").

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, Value};
use serde_json::json;

fn set(s: &mut Session, cell: &str, v: &str) {
    s.execute("cell.set", json!({"cell": cell, "input": format!("'{v}")})).unwrap();
}

fn text(s: &Session, cell: &str) -> String {
    let c = CellRef::parse(cell).unwrap();
    match s.doc().unwrap().wb.sheet(0).unwrap().value(c) {
        Value::Text(t) => t.to_string(),
        Value::Empty => String::new(),
        other => format!("{other:?}"),
    }
}

fn texts(s: &Session, cells: &[&str]) -> Vec<String> {
    cells.iter().map(|c| text(s, c)).collect()
}

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

#[test]
fn a_header_row_is_not_an_example() {
    let mut s = session();
    for (i, v) in ["Region", "North", "South", "East", "West"].iter().enumerate() {
        set(&mut s, &format!("A{}", i + 1), v);
    }
    set(&mut s, "B1", "Code");
    set(&mut s, "B2", "Nor");
    s.execute("edit.flashFill", json!({"range": "B3:B5"})).unwrap();
    assert_eq!(texts(&s, &["B1", "B2", "B3", "B4", "B5"]), ["Code", "Nor", "Sou", "Eas", "Wes"]);
}

#[test]
fn first_and_last_name_columns_combine_under_headers() {
    let mut s = session();
    for (r, (f, l)) in [("First", "Last"), ("Ann", "Lee"), ("Bob", "Ray"), ("Cy", "Ng")].iter().enumerate() {
        set(&mut s, &format!("A{}", r + 1), f);
        set(&mut s, &format!("B{}", r + 1), l);
    }
    set(&mut s, "C1", "Full");
    set(&mut s, "C2", "Ann Lee");
    s.execute("edit.flashFill", json!({"range": "C3:C4"})).unwrap();
    assert_eq!(texts(&s, &["C1", "C3", "C4"]), ["Full", "Bob Ray", "Cy Ng"]);
}

#[test]
fn columns_can_be_reordered_with_literal_punctuation() {
    let mut s = session();
    for (r, (f, l)) in [("Ann", "Lee"), ("Bob", "Ray"), ("Cy", "Ng")].iter().enumerate() {
        set(&mut s, &format!("A{}", r + 1), f);
        set(&mut s, &format!("B{}", r + 1), l);
    }
    set(&mut s, "C1", "Lee, Ann");
    s.execute("edit.flashFill", json!({"range": "C2:C3"})).unwrap();
    assert_eq!(texts(&s, &["C2", "C3"]), ["Ray, Bob", "Ng, Cy"]);
}

#[test]
fn literal_text_is_not_matched_to_single_source_letters() {
    let mut s = session();
    for (i, v) in ["North", "South", "East", "West"].iter().enumerate() {
        set(&mut s, &format!("A{}", i + 1), v);
    }
    set(&mut s, "B1", "north@x.com");
    s.execute("edit.flashFill", json!({"range": "B2:B4"})).unwrap();
    assert_eq!(texts(&s, &["B2", "B3", "B4"]), ["south@x.com", "east@x.com", "west@x.com"]);
}

#[test]
fn last_characters_count_from_the_end_of_the_word() {
    let mut s = session();
    for (i, v) in ["North", "East", "South", "West"].iter().enumerate() {
        set(&mut s, &format!("A{}", i + 1), v);
    }
    set(&mut s, "B1", "rth");
    set(&mut s, "B2", "ast");
    s.execute("edit.flashFill", json!({"range": "B3:B4"})).unwrap();
    assert_eq!(texts(&s, &["B3", "B4"]), ["uth", "est"]);
}

#[test]
fn a_source_column_on_the_right_is_used() {
    let mut s = session();
    for (i, v) in ["North", "South", "East", "West"].iter().enumerate() {
        set(&mut s, &format!("C{}", i + 1), v);
    }
    set(&mut s, "B1", "NORTH");
    s.execute("edit.flashFill", json!({"range": "B2:B4"})).unwrap();
    assert_eq!(texts(&s, &["B2", "B3", "B4"]), ["SOUTH", "EAST", "WEST"]);
}
