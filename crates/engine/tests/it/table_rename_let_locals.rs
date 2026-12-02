//! Renaming a table renames its references, but not a LET or LAMBDA local that happens to share the
//! table's name: inside its scope the bare name is the local. Structured references are never locals.

use gridcraft_engine::Session;
use serde_json::{Value as Json, json};

const CELLS: [(&str, &str); 6] = [
    ("D1", "=LET(Orders,5,Sales,6,Orders+Sales)"),
    ("D2", "=LET(Orders,5,Orders*2)"),
    ("D3", "=LAMBDA(Orders,Orders+1)(3)"),
    ("D4", "=SUM(Orders[Amount])+LET(x,Orders[Qty],SUM(x))"),
    ("D5", "=LET(Orders,1,Orders+SUM(Orders[Amount]))"),
    ("D6", "=ROWS(Orders)"),
];

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("range.setValues", json!({"range": "A1:B3", "values": [["Amount", "Qty"], [1, 2], [3, 4]]})).unwrap();
    s.execute("insert.table", json!({"range": "A1:B3", "name": "Orders", "header": true})).unwrap();
    for (at, f) in CELLS {
        s.execute("range.setValues", json!({"range": at, "values": [[f]], "parse": true})).unwrap();
    }
    s
}

fn cell(s: &mut Session, at: &str, formulas: bool) -> Json {
    s.execute("sheet.read", json!({"sheet": "Sheet1", "range": at, "formulas": formulas})).unwrap()["values"][0][0].clone()
}

fn formula(s: &mut Session, at: &str) -> String {
    cell(s, at, true).as_str().unwrap_or_default().to_string()
}

fn num(v: &Json) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|t| t.parse().ok())).unwrap_or(f64::NAN)
}

#[test]
fn locals_named_like_the_table_are_left_alone() {
    let mut s = session();
    s.execute("table.rename", json!({"table": "Orders", "name": "Sales"})).unwrap();
    let want = [
        ("D1", "=LET(Orders,5,Sales,6,Orders+Sales)", 11.0),
        ("D2", "=LET(Orders,5,Orders*2)", 10.0),
        ("D3", "=LAMBDA(Orders,Orders+1)(3)", 4.0),
        ("D4", "=SUM(Sales[Amount])+LET(x,Sales[Qty],SUM(x))", 10.0),
        ("D5", "=LET(Orders,1,Orders+SUM(Sales[Amount]))", 5.0),
        ("D6", "=ROWS(Sales)", 2.0),
    ];
    for (at, f, v) in want {
        assert_eq!(formula(&mut s, at), f, "{at} formula");
        assert_eq!(num(&cell(&mut s, at, false)), v, "{at} value");
    }
}

#[test]
fn values_do_not_change_across_the_rename() {
    let mut s = session();
    let before: Vec<f64> = CELLS.iter().map(|(at, _)| num(&cell(&mut s, at, false))).collect();
    assert_eq!(before, vec![11.0, 10.0, 4.0, 10.0, 5.0, 2.0]);
    s.execute("table.rename", json!({"table": "Orders", "name": "Sales"})).unwrap();
    let after: Vec<f64> = CELLS.iter().map(|(at, _)| num(&cell(&mut s, at, false))).collect();
    assert_eq!(before, after);
}

#[test]
fn rename_that_a_local_would_capture_is_refused() {
    let mut s = session();
    s.execute("range.setValues", json!({"range": "F1", "values": [["=LET(Sales,1,ROWS(Orders)+Sales)"]], "parse": true})).unwrap();
    assert_eq!(num(&cell(&mut s, "F1", false)), 3.0);
    let r = s.execute("table.rename", json!({"table": "Orders", "name": "Sales"}));
    assert!(r.is_err(), "renaming Orders to Sales would rebind ROWS(Orders) to the local Sales");
    assert_eq!(formula(&mut s, "F1"), "=LET(Sales,1,ROWS(Orders)+Sales)");
    assert_eq!(formula(&mut s, "D6"), "=ROWS(Orders)", "nothing half-applied");
    assert_eq!(formula(&mut s, "D4"), "=SUM(Orders[Amount])+LET(x,Orders[Qty],SUM(x))");
    assert_eq!(num(&cell(&mut s, "F1", false)), 3.0);
    // The table keeps its name: a reference to it still resolves.
    s.execute("range.setValues", json!({"range": "F2", "values": [["=SUM(Orders[Qty])"]], "parse": true})).unwrap();
    assert_eq!(num(&cell(&mut s, "F2", false)), 6.0);
}
