//! LOOKUP's vector form reads a result reference from its top-left cell along its orientation, past the given range
//! (a single cell extends to the right); INDEX area_num below 1 is #VALUE!. Expected values measured from Excel's
//! CalculateFull results of a synthetic probe workbook; no Excel-produced bytes are included.
use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Want {
    N(f64),
    S(&'static str),
    E(&'static str),
}
use Want::{E, N, S};

/// D1:D5 = 1..5, I1:I7 = 10..70, K1:O1 = k1..k5, K2:O2 = r1..r5; everything else blank.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for i in 0..5u32 {
        sheet.cells.set(CellRef::new(i, 3), Cell::value(Value::Number(f64::from(i + 1))));
        sheet.cells.set(CellRef::new(0, 10 + i), Cell::value(Value::from(format!("k{}", i + 1).as_str())));
        sheet.cells.set(CellRef::new(1, 10 + i), Cell::value(Value::from(format!("r{}", i + 1).as_str())));
    }
    for i in 0..7u32 {
        sheet.cells.set(CellRef::new(i, 8), Cell::value(Value::Number(f64::from(10 * (i + 1)))));
    }
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("={formula}"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn err(code: &str) -> CellError {
    match code {
        "#N/A" => CellError::NA,
        "#VALUE!" => CellError::Value,
        "#REF!" => CellError::Ref,
        other => panic!("unexpected error code {other}"),
    }
}

const ROWS: &[(&str, Want)] = &[
    ("LOOKUP(1,D1:D5,I1:I2)", N(10.0)),
    ("LOOKUP(1,D1:D5,I1)", N(10.0)),
    ("LOOKUP(1,D1:D5,K1:L1)", S("k1")),
    ("LOOKUP(1,D1:D5,K1)", S("k1")),
    ("LOOKUP(1,D1:D5,I3:I4)", N(30.0)),
    ("LOOKUP(1,D1:D5,K1:L2)", E("#N/A")),
    ("LOOKUP(1,D1:D5,K1:K2)", S("k1")),
    ("LOOKUP(1,D1:D5,{10,20})", N(10.0)),
    ("LOOKUP(1,D1:D5,{10;20})", N(10.0)),
    ("LOOKUP(1,D1:D5,I2:I3)", N(20.0)),
    ("LOOKUP(1,D1:D5,INDEX(I1:I7,1):INDEX(I1:I7,2))", N(10.0)),
    ("LOOKUP(1,D1:D5,OFFSET(I1,0,0,2,1))", N(10.0)),
    ("LOOKUP(1,D1:D5,N1:O1)", S("k4")),
    ("LOOKUP(1,{1,2,3,4,5},I1:I2)", N(10.0)),
    ("LOOKUP(1,{1,2,3,4,5},K1:L1)", S("k1")),
    ("LOOKUP(1,{1,2,3,4,5},K1)", S("k1")),
    ("LOOKUP(2,D1:D5,I1:I2)", N(20.0)),
    ("LOOKUP(2,D1:D5,I1)", N(0.0)),
    ("LOOKUP(2,D1:D5,K1:L1)", S("k2")),
    ("LOOKUP(2,D1:D5,K1)", S("k2")),
    ("LOOKUP(2,D1:D5,I3:I4)", N(40.0)),
    ("LOOKUP(2,D1:D5,K1:L2)", E("#N/A")),
    ("LOOKUP(2,D1:D5,K1:K2)", S("r1")),
    ("LOOKUP(2,D1:D5,{10,20})", N(20.0)),
    ("LOOKUP(2,D1:D5,{10;20})", N(20.0)),
    ("LOOKUP(2,D1:D5,I2:I3)", N(30.0)),
    ("LOOKUP(2,D1:D5,INDEX(I1:I7,1):INDEX(I1:I7,2))", N(20.0)),
    ("LOOKUP(2,D1:D5,OFFSET(I1,0,0,2,1))", N(20.0)),
    ("LOOKUP(2,D1:D5,N1:O1)", S("k5")),
    ("LOOKUP(2,{1,2,3,4,5},I1:I2)", N(20.0)),
    ("LOOKUP(2,{1,2,3,4,5},K1:L1)", S("k2")),
    ("LOOKUP(2,{1,2,3,4,5},K1)", S("k2")),
    ("LOOKUP(3,D1:D5,I1:I2)", N(30.0)),
    ("LOOKUP(3,D1:D5,I1)", S("k1")),
    ("LOOKUP(3,D1:D5,K1:L1)", S("k3")),
    ("LOOKUP(3,D1:D5,K1)", S("k3")),
    ("LOOKUP(3,D1:D5,I3:I4)", N(50.0)),
    ("LOOKUP(3,D1:D5,K1:L2)", E("#N/A")),
    ("LOOKUP(3,D1:D5,K1:K2)", N(0.0)),
    ("LOOKUP(3,D1:D5,{10,20})", E("#N/A")),
    ("LOOKUP(3,D1:D5,{10;20})", E("#N/A")),
    ("LOOKUP(3,D1:D5,I2:I3)", N(40.0)),
    ("LOOKUP(3,D1:D5,INDEX(I1:I7,1):INDEX(I1:I7,2))", N(30.0)),
    ("LOOKUP(3,D1:D5,OFFSET(I1,0,0,2,1))", N(30.0)),
    ("LOOKUP(3,D1:D5,N1:O1)", N(0.0)),
    ("LOOKUP(3,{1,2,3,4,5},I1:I2)", N(30.0)),
    ("LOOKUP(3,{1,2,3,4,5},K1:L1)", S("k3")),
    ("LOOKUP(3,{1,2,3,4,5},K1)", S("k3")),
    ("LOOKUP(5,D1:D5,I1:I2)", N(50.0)),
    ("LOOKUP(5,D1:D5,I1)", S("k3")),
    ("LOOKUP(5,D1:D5,K1:L1)", S("k5")),
    ("LOOKUP(5,D1:D5,K1)", S("k5")),
    ("LOOKUP(5,D1:D5,I3:I4)", N(70.0)),
    ("LOOKUP(5,D1:D5,K1:L2)", E("#N/A")),
    ("LOOKUP(5,D1:D5,K1:K2)", N(0.0)),
    ("LOOKUP(5,D1:D5,{10,20})", E("#N/A")),
    ("LOOKUP(5,D1:D5,{10;20})", E("#N/A")),
    ("LOOKUP(5,D1:D5,I2:I3)", N(60.0)),
    ("LOOKUP(5,D1:D5,INDEX(I1:I7,1):INDEX(I1:I7,2))", N(50.0)),
    ("LOOKUP(5,D1:D5,OFFSET(I1,0,0,2,1))", N(50.0)),
    ("LOOKUP(5,D1:D5,N1:O1)", N(0.0)),
    ("LOOKUP(5,{1,2,3,4,5},I1:I2)", N(50.0)),
    ("LOOKUP(5,{1,2,3,4,5},K1:L1)", S("k5")),
    ("LOOKUP(5,{1,2,3,4,5},K1)", S("k5")),
    ("LOOKUP(9,D1:D5,I1:I2)", N(50.0)),
    ("LOOKUP(9,D1:D5,I1)", S("k3")),
    ("LOOKUP(9,D1:D5,K1:L1)", S("k5")),
    ("LOOKUP(9,D1:D5,K1)", S("k5")),
    ("LOOKUP(9,D1:D5,I3:I4)", N(70.0)),
    ("LOOKUP(9,D1:D5,K1:L2)", E("#N/A")),
    ("LOOKUP(9,D1:D5,K1:K2)", N(0.0)),
    ("LOOKUP(9,D1:D5,{10,20})", E("#N/A")),
    ("LOOKUP(9,D1:D5,{10;20})", E("#N/A")),
    ("LOOKUP(9,D1:D5,I2:I3)", N(60.0)),
    ("LOOKUP(9,D1:D5,INDEX(I1:I7,1):INDEX(I1:I7,2))", N(50.0)),
    ("LOOKUP(9,D1:D5,OFFSET(I1,0,0,2,1))", N(50.0)),
    ("LOOKUP(9,D1:D5,N1:O1)", N(0.0)),
    ("LOOKUP(9,{1,2,3,4,5},I1:I2)", N(50.0)),
    ("LOOKUP(9,{1,2,3,4,5},K1:L1)", S("k5")),
    ("LOOKUP(9,{1,2,3,4,5},K1)", S("k5")),
    ("LOOKUP(5,D1:D5,O1)", N(0.0)),
    ("LOOKUP(2,D1:D5,O1)", N(0.0)),
    ("INDEX((D1:D2,I1:I3),1,1,0)", E("#VALUE!")),
    ("INDEX(D1:D5,1,1,0)", E("#VALUE!")),
    ("INDEX((D1:D2,I1:I3),1,1,-1)", E("#VALUE!")),
    ("INDEX(D1:D5,1,1,-1)", E("#VALUE!")),
    ("INDEX((D1:D2,I1:I3),1,1,0.5)", E("#VALUE!")),
    ("INDEX(D1:D5,1,1,0.5)", E("#VALUE!")),
    ("INDEX((D1:D2,I1:I3),1,1,1.9)", N(1.0)),
    ("INDEX(D1:D5,1,1,1.9)", N(1.0)),
    ("INDEX((D1:D2,I1:I3),1,1,2)", N(10.0)),
    ("INDEX(D1:D5,1,1,2)", E("#REF!")),
    ("INDEX((D1:D2,I1:I3),1,1,3)", E("#REF!")),
    ("INDEX(D1:D5,1,1,3)", E("#REF!")),
    ("INDEX((D1:D2,I1:I3),1,1,TRUE)", N(1.0)),
    ("INDEX(D1:D5,1,1,TRUE)", N(1.0)),
    ("INDEX((D1:D2,I1:I3),1,1,\"1\")", N(1.0)),
    ("INDEX(D1:D5,1,1,\"1\")", N(1.0)),
];

#[test]
fn measured_rows() {
    let mut bad = Vec::new();
    for (formula, want) in ROWS {
        let got = eval(formula);
        let ok = match (want, &got) {
            (N(n), Value::Number(g)) => (n - g).abs() <= 1e-9 * n.abs().max(1.0),
            // A blank cell read through the reference shows as 0 in the formula cell.
            (N(n), Value::Empty) => *n == 0.0,
            (S(s), Value::Text(t)) => t.as_ref() == *s,
            (E(e), Value::Error(g)) => err(e) == *g,
            _ => false,
        };
        if !ok {
            bad.push(format!("{formula}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), ROWS.len(), bad.join("\n"));
}
