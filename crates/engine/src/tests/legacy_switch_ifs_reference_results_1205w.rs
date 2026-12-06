//! Legacy (pre-dynamic-array) formulas where SWITCH or IFS hands a range or union to a parameter that
//! takes a reference or an array. Excel passes SWITCH's and IFS's result arguments through like IF's and
//! CHOOSE's: no implicit intersection, so `SUM(SWITCH(1,1,P2:P5))` sums the whole range. Measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on a synthetic workbook whose formulas carry no dynamic-array
//! metadata (probe 1205w). Data: P2:P5 = 10,20,30,50, Q2 = 1; each formula in column B of its own row (rows
//! 1..28, none inside P2:P5's rows except B2..B5, whose results don't depend on intersection).

use std::io::{Read, Write};

use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Want {
    N(f64),
    E(CellError),
}

/// (address, row, formula, Excel's value).
#[rustfmt::skip]
fn formulas() -> Vec<(&'static str, u32, &'static str, Want)> {
    vec![
    ("B1", 0, r##"AREAS(SWITCH(1,1,(P2,P5)))"##, Want::N(2.0)),
    ("B2", 1, r##"AREAS(IFS(TRUE,(P2,P5)))"##, Want::N(2.0)),
    ("B3", 2, r##"AREAS(SWITCH(2,1,P2,(P2,P5)))"##, Want::N(2.0)),
    ("B4", 3, r##"AREAS(SWITCH(9,1,P2,(P2,P5)))"##, Want::N(2.0)),
    ("B5", 4, r##"SUM(SWITCH(1,1,P2:P5))"##, Want::N(110.0)),
    ("B6", 5, r##"SUM(IFS(TRUE,P2:P5))"##, Want::N(110.0)),
    ("B7", 6, r##"SUMIF(SWITCH(1,1,P2:P5),">15")"##, Want::N(100.0)),
    ("B8", 7, r##"SUMIF(IFS(TRUE,P2:P5),">15")"##, Want::N(100.0)),
    ("B9", 8, r##"ROWS(SWITCH(1,1,P2:P5))"##, Want::N(4.0)),
    ("B10", 9, r##"ROWS(IFS(TRUE,P2:P5))"##, Want::N(4.0)),
    ("B11", 10, r##"COUNT(SWITCH(1,1,P2:P5))"##, Want::N(4.0)),
    ("B12", 11, r##"ROW(SWITCH(1,1,P4))"##, Want::N(4.0)),
    ("B13", 12, r##"SUM(SWITCH(1,1,P2:P3):P5)"##, Want::N(110.0)),
    ("B14", 13, r##"SUM(IFS(TRUE,P2):P5)"##, Want::N(110.0)),
    ("B15", 14, r##"SUM(INDEX(SWITCH(1,1,P2:P5),2))"##, Want::N(20.0)),
    ("B16", 15, r##"SUM(OFFSET(SWITCH(1,1,P2:P5),1,0))"##, Want::N(100.0)),
    ("B17", 16, r##"SUBTOTAL(9,SWITCH(1,1,P2:P5))"##, Want::N(110.0)),
    ("B18", 17, r##"COUNTIF(IFS(FALSE,P2,TRUE,P2:P5),">15")"##, Want::N(3.0)),
    ("B19", 18, r##"SUM(SWITCH(1,1,(P2,P5)))"##, Want::N(60.0)),
    ("B20", 19, r##"SUM(IFS(TRUE,(P2,P5)))"##, Want::N(60.0)),
    ("B21", 20, r##"AREAS(IF(TRUE,(P2,P5)))"##, Want::N(2.0)),
    ("B22", 21, r##"SUM(IF(TRUE,P2:P5))"##, Want::N(110.0)),
    ("B23", 22, r##"SUM(CHOOSE(1,P2:P5))"##, Want::N(110.0)),
    ("B24", 23, r##"SWITCH(1,1,P2:P5)"##, Want::E(CellError::Value)),
    ("B25", 24, r##"IFS(TRUE,P2:P5)"##, Want::E(CellError::Value)),
    ("B26", 25, r##"SUMPRODUCT(SWITCH(1,1,P2:P5))"##, Want::N(110.0)),
    ("B27", 26, r##"MAX(SWITCH(1,1,P2:P5,2,P3))"##, Want::N(50.0)),
    ("B28", 27, r##"SUM(SWITCH(1,1,P2:P5)*1)"##, Want::N(110.0)),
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

#[test]
fn legacy_switch_ifs_results_pass_references_through_like_excel() {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for (r, c, v) in [(1, 15, 10.0), (2, 15, 20.0), (3, 15, 30.0), (4, 15, 50.0), (1, 16, 1.0)] {
        s.cells.set(CellRef::new(r, c), Cell::value(Value::Number(v)));
    }
    let rows = formulas();
    for (_, r, f, _) in &rows {
        s.cells.set(CellRef::new(*r, 1), Cell::formula(Formula::new(f)));
    }
    let legacy = as_legacy_file(&gridcraft_xlsx::write_xlsx(&wb).unwrap());
    let (mut back, _) = gridcraft_xlsx::read_xlsx(&legacy).unwrap();
    gridcraft_calc::Calc::new().recalc_all(&mut back);
    let sh = back.sheet(0).unwrap();
    let mut bad = Vec::new();
    for (a, r, f, want) in &rows {
        let got = sh.value(CellRef::new(*r, 1));
        let ok = match (want, &got) {
            (Want::N(x), Value::Number(y)) => (x - y).abs() <= 1e-12 * x.abs().max(1.0),
            (Want::E(x), Value::Error(y)) => x == y,
            _ => false,
        };
        if !ok {
            bad.push(format!("{a} ={f}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} legacy formulas differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
