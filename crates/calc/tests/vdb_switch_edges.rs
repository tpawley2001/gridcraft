//! VDB edges measured from Microsoft 365 Excel's CalculateFull results (synthetic probe workbook; no
//! Excel-produced bytes are included): fractional periods with the straight-line switch, salvage above
//! cost, factor 0 / empty factor, a life under one period and overflow. See storytold/gridcraft#3957.
use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Want {
    Num(f64),
    Err(CellError),
}
use Want::{Err, Num};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 0), Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(CellRef::new(0, 0))
}

const ROWS: &[(&str, Want)] = &[
    ("=VDB(10000,1000,10,0,1,2,FALSE)", Num(2000.0)),
    ("=VDB(10000,1000,10,0,1,2,TRUE)", Num(2000.0)),
    ("=VDB(10000,1000,10,0,1,1.5,FALSE)", Num(1500.0)),
    ("=VDB(10000,1000,10,0,1,3,TRUE)", Num(3000.0)),
    ("=VDB(10000,1000,10,0,1,0.5,FALSE)", Num(900.0)),
    ("=VDB(10000,1000,10,0,0.5,2,FALSE)", Num(1000.0)),
    ("=VDB(10000,1000,10,0,0.5,2,TRUE)", Num(1000.0)),
    ("=VDB(10000,1000,10,0,0.5,1.5,FALSE)", Num(750.0)),
    ("=VDB(10000,1000,10,0,0.5,3,TRUE)", Num(1500.0)),
    ("=VDB(10000,1000,10,0,0.5,0.5,FALSE)", Num(450.0)),
    ("=VDB(10000,1000,10,0.5,1.5,2,FALSE)", Num(1800.0)),
    ("=VDB(10000,1000,10,0.5,1.5,2,TRUE)", Num(1800.0)),
    ("=VDB(10000,1000,10,0.5,1.5,1.5,FALSE)", Num(1387.5)),
    ("=VDB(10000,1000,10,0.5,1.5,3,TRUE)", Num(2550.0)),
    ("=VDB(10000,1000,10,0.5,1.5,0.5,FALSE)", Num(900.0)),
    ("=VDB(10000,1000,10,1.25,3.75,2,FALSE)", Num(3222.4)),
    ("=VDB(10000,1000,10,1.25,3.75,2,TRUE)", Num(3248.0)),
    ("=VDB(10000,1000,10,1.25,3.75,1.5,FALSE)", Num(2713.618359375)),
    ("=VDB(10000,1000,10,1.25,3.75,3,TRUE)", Num(3816.75)),
    ("=VDB(10000,1000,10,1.25,3.75,0.5,FALSE)", Num(2250.0)),
    ("=VDB(10000,1000,10,0,10,2,FALSE)", Num(9000.0)),
    ("=VDB(10000,1000,10,0,10,2,TRUE)", Num(8926.258176000005)),
    ("=VDB(10000,1000,10,0,10,1.5,FALSE)", Num(9000.0)),
    ("=VDB(10000,1000,10,0,10,3,TRUE)", Num(8999.999999999998)),
    ("=VDB(10000,1000,10,0,10,0.5,FALSE)", Num(9000.0)),
    ("=VDB(10000,1000,10,9,10,2,FALSE)", Num(338.86080000000004)),
    ("=VDB(10000,1000,10,9,10,2,TRUE)", Num(268.4354560000003)),
    ("=VDB(10000,1000,10,9,10,1.5,FALSE)", Num(687.4106250000001)),
    ("=VDB(10000,1000,10,9,10,3,TRUE)", Num(0.0)),
    ("=VDB(10000,1000,10,9,10,0.5,FALSE)", Num(900.0)),
    ("=VDB(10000,1000,10,9.5,10,2,FALSE)", Num(169.9831466666666)), // differs today
    ("=VDB(10000,1000,10,9.5,10,2,TRUE)", Num(134.21772800000014)),
    ("=VDB(10000,1000,10,9.5,10,1.5,FALSE)", Num(344.9193489583334)), // differs today
    ("=VDB(10000,1000,10,9.5,10,3,TRUE)", Num(0.0)),
    ("=VDB(10000,1000,10,9.5,10,0.5,FALSE)", Num(450.0)), // differs today
    ("=VDB(10000,1000,10,10,10,2,FALSE)", Num(0.0)),
    ("=VDB(10000,1000,10,10,10,2,TRUE)", Num(0.0)),
    ("=VDB(10000,1000,10,10,10,1.5,FALSE)", Num(0.0)),
    ("=VDB(10000,1000,10,10,10,3,TRUE)", Num(0.0)),
    ("=VDB(10000,1000,10,10,10,0.5,FALSE)", Num(0.0)),
    ("=VDB(10000,1000,10,0,11,2,FALSE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,0,11,2,TRUE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,0,11,1.5,FALSE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,0,11,3,TRUE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,0,11,0.5,FALSE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,3,2,2,FALSE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,3,2,2,TRUE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,3,2,1.5,FALSE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,3,2,3,TRUE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,3,2,0.5,FALSE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,-1,1,2,FALSE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,-1,1,2,TRUE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,-1,1,1.5,FALSE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,-1,1,3,TRUE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,-1,1,0.5,FALSE)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,0,0,2,FALSE)", Num(0.0)),
    ("=VDB(10000,1000,10,0,0,2,TRUE)", Num(0.0)),
    ("=VDB(10000,1000,10,0,0,1.5,FALSE)", Num(0.0)),
    ("=VDB(10000,1000,10,0,0,3,TRUE)", Num(0.0)),
    ("=VDB(10000,1000,10,0,0,0.5,FALSE)", Num(0.0)),
    ("=VDB(10000,1000,10,2.5,2.5,2,FALSE)", Num(0.0)),
    ("=VDB(10000,1000,10,2.5,2.5,2,TRUE)", Num(0.0)),
    ("=VDB(10000,1000,10,2.5,2.5,1.5,FALSE)", Num(0.0)),
    ("=VDB(10000,1000,10,2.5,2.5,3,TRUE)", Num(0.0)),
    ("=VDB(10000,1000,10,2.5,2.5,0.5,FALSE)", Num(0.0)),
    ("=VDB(10000,1000,10,4.2,9.9,2,FALSE)", Num(2898.237070222223)), // differs today
    ("=VDB(10000,1000,10,4.2,9.9,2,TRUE)", Num(2831.574630400002)),
    ("=VDB(10000,1000,10,4.2,9.9,1.5,FALSE)", Num(3994.6285097656237)), // differs today
    ("=VDB(10000,1000,10,4.2,9.9,3,TRUE)", Num(1256.939999999999)),
    ("=VDB(10000,1000,10,4.2,9.9,0.5,FALSE)", Num(5130.0)), // differs today
    ("=VDB(10000,1000,0,0,1)", Err(CellError::Num)),
    ("=VDB(10000,1000,-5,0,1)", Err(CellError::Num)),
    ("=VDB(10000,12000,10,0,1)", Num(-2000.0)), // differs today
    ("=VDB(10000,10000,10,0,5)", Num(0.0)),
    ("=VDB(0,0,10,0,1)", Num(0.0)),
    ("=VDB(-10000,1000,10,0,1)", Err(CellError::Num)),
    ("=VDB(10000,-1000,10,0,1)", Err(CellError::Num)),
    ("=VDB(10000,1000,10,0,1,0)", Num(900.0)), // differs today
    ("=VDB(10000,1000,10,0,1,-2)", Err(CellError::Num)),
    (r#"=VDB(10000,1000,10,0,1,2,"x")"#, Err(CellError::Value)),
    ("=VDB(10000,1000,10,0,1,2,2)", Num(2000.0)),
    (r#"=VDB(10000,1000,10,0,1,2,"TRUE")"#, Num(2000.0)),
    ("=VDB(10000,1000,1.5,0,1.5)", Num(9000.0)),
    ("=VDB(10000,1000,0.5,0,0.5)", Num(9000.0)), // differs today
    ("=VDB(TRUE,0,10,0,1)", Num(0.2)),
    ("=VDB(10000,1000,10,0,1,,TRUE)", Num(0.0)), // differs today
    ("=VDB(10000,1000,10000000000,0,1)", Num(2e-06)),
    ("=VDB(1E+300,0,10,0,1,10000000000)", Err(CellError::Num)), // differs today
    ("=VDB(10000,1000,10,1E-10,2E-10)", Num(1.9999999999600004e-07)),
];

#[test]
fn vdb_matches_excel() {
    let mut bad = Vec::new();
    for (formula, want) in ROWS {
        let got = eval(formula);
        let ok = match (want, &got) {
            (Num(x), Value::Number(y)) => (x - y).abs() <= 1e-9 * x.abs().max(1.0),
            (Err(e), Value::Error(g)) => e == g,
            _ => false,
        };
        if !ok {
            bad.push(format!("{formula}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), ROWS.len(), bad.join("\n"));
}
