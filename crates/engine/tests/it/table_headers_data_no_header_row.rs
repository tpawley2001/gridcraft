//! `T[[#Headers],[#Data]]` on a table whose header row is off is the data rows (the missing header part adds no
//! rows), as Excel answers it; `[#Headers]` alone stays #REF!. Expected values measured in Microsoft 365 Excel.

use gridcraft_engine::Session;
use serde_json::json;

/// U = D2:E4 (header row off, no totals), V = G1:H4 (header on, no totals), W = J2:K5 (header off, totals on: SUM(k)).
fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    for (t, at, end) in [("U", "D1", "E4"), ("V", "G1", "H4"), ("W", "J1", "K4")] {
        s.execute("range.setValues", json!({"range": format!("{at}:{end}"), "values": [["k", "v"], [1, 5], [2, 6], [3, 7]]})).unwrap();
        s.execute("insert.table", json!({"range": format!("{at}:{end}"), "name": t, "header": true})).unwrap();
    }
    s.execute("table.headerRow", json!({"table": "U", "on": false})).unwrap();
    s.execute("table.headerRow", json!({"table": "W", "on": false})).unwrap();
    s.execute("table.totalRow", json!({"table": "W", "on": true})).unwrap();
    s.execute("table.totalFunction", json!({"table": "W", "column": "k", "function": "sum"})).unwrap();
    s
}

fn display(s: &mut Session, formula: &str) -> String {
    s.execute("cell.set", json!({"cell": "A1", "input": format!("={formula}")})).unwrap();
    let c = s.execute("cell.get", json!({"cell": "A1"})).unwrap();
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
fn headers_and_data_without_a_header_row_is_the_data_rows() {
    check(&[
        ("ROWS(U[[#Headers],[#Data]])", "3"),
        ("ROWS(U[[#Headers],[#Data],[k]])", "3"),
        ("SUM(U[[#Headers],[#Data],[k]])", "6"),
        ("CELL(\"address\",U[[#Headers],[#Data]])", "$D$2"),
        ("ROWS(W[[#Headers],[#Data]])", "3"),
        ("SUM(W[[#Headers],[#Data],[k]])", "6"),
    ]);
}

#[test]
fn guards_already_like_excel() {
    check(&[
        ("ROWS(U[#Headers])", "#REF!"),
        ("ROWS(U[[#Headers],[k]])", "#REF!"),
        ("ROWS(U[[#Data],[#Totals]])", "3"),
        ("ROWS(W[[#Data],[#Totals]])", "4"),
        ("SUM(W[[#Data],[#Totals],[k]])", "12"),
        ("ROWS(V[[#Headers],[#Data]])", "4"),
        ("CELL(\"address\",V[[#Headers],[#Data]])", "$G$1"),
        ("ROWS(W[#Totals])", "1"),
    ]);
}
