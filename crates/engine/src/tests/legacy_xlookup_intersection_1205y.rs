//! Legacy (pre-dynamic-array) cell formulas whose XLOOKUP result is a multi-cell range: Excel returns the
//! range as a reference and the legacy cell intersects it with its own row, like LET/TAKE/INDEX/IF. Measured
//! in Microsoft 365 Excel (en-US, CalculateFull) on synthetic workbooks whose formulas carry no dynamic-array
//! metadata (probe 1205y). Data: P2:P5 = 10,20,30,50, Q2 = 1; each formula in rows 1..7 of its own column.

use std::io::{Read, Write};

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

#[derive(Clone, Copy)]
enum Want {
    N(f64),
    E(CellError),
}

const V: Want = Want::E(CellError::Value);

/// Excel's value in rows 1..7 for a result intersected from P2:P5.
fn intersected() -> [Want; 7] {
    [V, Want::N(10.0), Want::N(20.0), Want::N(30.0), Want::N(50.0), V, V]
}

/// (formula, Excel's values in rows 1..7).
fn columns() -> Vec<(&'static str, [Want; 7])> {
    vec![(r#"XLOOKUP(1,Q2,P2:P5)"#, intersected()), (r#"XLOOKUP(1,Q2,P2:P5)+0"#, intersected()), (r#"XLOOKUP("z",Q2,P2:P5,P2:P5)"#, intersected())]
}

/// Rows that already agree with Excel and must keep agreeing.
fn guard_columns() -> Vec<(&'static str, [Want; 7])> {
    vec![
        (r#"XLOOKUP(1,Q2:Q3,P2:P5)"#, [V; 7]),
        (r#"TAKE(P2:P5,4)"#, intersected()),
        (r#"IF(TRUE,P2:P5)"#, intersected()),
        (r#"LET(x,P2:P5,x)"#, intersected()),
        (r#"FILTER(P2:P5,P2:P5>0)"#, [Want::N(10.0); 7]),
    ]
}

/// The package with every dynamic-array marker removed: a file from pre-dynamic-array Excel.
fn as_legacy_file(bytes: &[u8]) -> Vec<u8> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let o: zip::write::SimpleFileOptions = Default::default();
    for i in 0..archive.len() {
        let mut part = archive.by_index(i).unwrap();
        let name = part.name().unwrap().to_string();
        let mut body = Vec::new();
        part.read_to_end(&mut body).unwrap();
        if name.starts_with("xl/worksheets/sheet") {
            let mut xml = String::from_utf8(body).unwrap().replace(" cm=\"1\"", "");
            while let Some(start) = xml.find("<f t=\"array\"") {
                let end = start + xml[start..].find('>').unwrap();
                xml.replace_range(start..=end, "<f>");
            }
            body = xml.into_bytes();
        }
        z.start_file(name, o).unwrap();
        z.write_all(&body).unwrap();
    }
    z.finish().unwrap().into_inner()
}

fn check(cols: Vec<(&'static str, [Want; 7])>) -> Vec<String> {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for (r, c, v) in [(1, 15, 10.0), (2, 15, 20.0), (3, 15, 30.0), (4, 15, 50.0), (1, 16, 1.0)] {
        s.cells.set(CellRef::new(r, c), Cell::value(Value::Number(v)));
    }
    for (c, (f, _)) in cols.iter().enumerate() {
        for r in 0..7 {
            s.cells.set(CellRef::new(r, 1 + c as u32), Cell::formula(Formula::new(f)));
        }
    }
    let legacy = as_legacy_file(&gridcraft_xlsx::write_xlsx(&wb).unwrap());
    let (mut back, _) = gridcraft_xlsx::read_xlsx(&legacy).unwrap();
    gridcraft_calc::Calc::new().recalc_all(&mut back);
    let sh = back.sheet(0).unwrap();
    let mut bad = Vec::new();
    for (c, (f, wants)) in cols.iter().enumerate() {
        for (r, want) in wants.iter().enumerate() {
            let got = sh.value(CellRef::new(r as u32, 1 + c as u32));
            let ok = match (want, &got) {
                (Want::N(x), Value::Number(y)) => (x - y).abs() <= 1e-12 * x.abs().max(1.0),
                (Want::E(x), Value::Error(y)) => x == y,
                _ => false,
            };
            if !ok {
                bad.push(format!("row {} ={f}: got {got:?}", r + 1));
            }
        }
    }
    bad
}

#[test]
fn legacy_xlookup_range_result_is_intersected_like_excel() {
    let bad = check(columns());
    assert!(bad.is_empty(), "{} legacy cells differ from Excel:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn legacy_range_results_that_already_agree_with_excel() {
    let bad = check(guard_columns());
    assert!(bad.is_empty(), "{} legacy cells differ from Excel:\n{}", bad.len(), bad.join("\n"));
}
