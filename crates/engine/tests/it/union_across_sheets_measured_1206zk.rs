//! The reference operators (`,` union, ` ` intersection) over references on different sheets give
//! `#VALUE!` (a value, not a reference), as Microsoft 365 Excel answers them. Expected values measured
//! in Excel (synthetic probe workbook, 30 cells).

use gridcraft_engine::Session;
use serde_json::json;

fn session() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    for (i, v) in ["1", "2", "3"].iter().enumerate() {
        s.execute("cell.set", json!({"cell": format!("D{}", i + 1), "input": v})).unwrap();
    }
    s.execute("sheet.add", json!({"name": "Sheet2"})).unwrap();
    for (i, (a, b)) in [("10", "20"), ("20", "40"), ("30", "60")].iter().enumerate() {
        s.execute("cell.set", json!({"cell": format!("A{}", i + 1), "input": a})).unwrap();
        s.execute("cell.set", json!({"cell": format!("B{}", i + 1), "input": b})).unwrap();
    }
    s.execute("sheet.add", json!({"name": "Sheet3"})).unwrap();
    s.execute("cell.set", json!({"cell": "A1", "input": "100"})).unwrap();
    s.execute("sheet.activate", json!({"sheet": "Sheet1"})).unwrap();
    s
}

fn display(s: &mut Session, formula: &str) -> String {
    s.execute("cell.set", json!({"cell": "F1", "input": format!("={formula}")})).unwrap();
    let c = s.execute("cell.get", json!({"cell": "F1"})).unwrap();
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
fn a_union_across_sheets_is_a_value_error() {
    check(&[
        ("AREAS((D1,Sheet2!A1))", "#VALUE!"),
        ("SUM((D1,Sheet2!A1))", "#VALUE!"),
        ("SUM((D1:D3,Sheet2!A1:A3))", "#VALUE!"),
        ("AREAS((Sheet2!A1,Sheet3!A1))", "#VALUE!"),
        ("COUNT((D1,Sheet2!A1))", "0"),
        ("INDEX((D1:D3,Sheet2!A1:A3),1,1,2)", "#VALUE!"),
        ("ROWS((D1,Sheet2!A1))", "#VALUE!"),
        ("ISREF((D1,Sheet2!A1))", "FALSE"),
        ("ISERROR((D1,Sheet2!A1))", "TRUE"),
        ("MAX((D1,Sheet2!A1))", "#VALUE!"),
        ("SUM((D1,Sheet2!A1),5)", "#VALUE!"),
        ("AREAS((D1,D2,Sheet2!A1))", "#VALUE!"),
        ("SUM(((D1,D2),Sheet2!A1))", "#VALUE!"),
        ("SUM((Sheet1!D1,Sheet2!A1))", "#VALUE!"),
        ("CELL(\"address\",(D1,Sheet2!A1))", "#VALUE!"),
        ("LARGE((D1:D3,Sheet2!A1:A3),1)", "#VALUE!"),
        ("RANK(2,(D1:D3,Sheet2!A1:A3))", "#VALUE!"),
        ("AREAS(LET(x,(D1,Sheet2!A1),x))", "#VALUE!"),
        ("AREAS(IF(TRUE,(D1,Sheet2!A1)))", "#VALUE!"),
        ("SUMPRODUCT((D1,Sheet2!A1))", "#VALUE!"),
    ]);
}

#[test]
fn an_intersection_across_sheets_is_a_value_error() {
    check(&[("SUM(D1:D3 Sheet2!A1:A3)", "#VALUE!"), ("SUM(D1:D3 D5:D6)", "#NULL!"), ("SUM(Sheet2!A1:B1 Sheet2!B1:B3)", "20")]);
}

#[test]
fn same_sheet_unions_and_plain_arguments_are_unchanged() {
    check(&[
        ("AREAS((Sheet2!A1,Sheet2!B1))", "2"),
        ("SUM((Sheet2!A1,Sheet2!B1:B2))", "70"),
        ("AREAS((D1,Sheet1!D2))", "2"),
        ("SUM((D1,Sheet1!D2))", "3"),
        ("SUM(D1,Sheet2!A1)", "11"),
        ("SUM(INDIRECT(\"D1,Sheet2!A1\"))", "#REF!"),
        ("SUM(Sheet2:Sheet3!A1)", "110"),
    ]);
}
