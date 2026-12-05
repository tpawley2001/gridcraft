//! TAKE of a reference returns a reference; TRANSPOSE / WRAPROWS / WRAPCOLS of one blank cell. Expected values
//! measured from Excel's CalculateFull results of a synthetic probe workbook; no Excel-produced bytes are included.
use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Want {
    N(f64),
    S(&'static str),
    B(bool),
    E(&'static str),
}
use Want::{B, E, N, S};

fn col(c: char) -> u32 {
    c as u32 - 'A' as u32
}

/// N1 =1/0, N2 2, N3 blank, N4 "ab", N5 blank, N6 7, O1 "x", O2 "y".
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    let mut put = |c: char, row: u32, cell: Cell| sheet.cells.set(CellRef::new(row - 1, col(c)), cell);
    put('N', 1, Cell::formula(Formula::new("=1/0")));
    put('N', 2, Cell::value(Value::Number(2.0)));
    put('N', 4, Cell::value(Value::from("ab")));
    put('N', 6, Cell::value(Value::Number(7.0)));
    put('O', 1, Cell::value(Value::from("x")));
    put('O', 2, Cell::value(Value::from("y")));
    let at = CellRef::new(29, 0);
    put('A', 30, Cell::formula(Formula::new(&format!("={formula}"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn err(code: &str) -> CellError {
    match code {
        "#VALUE!" => CellError::Value,
        other => panic!("unexpected error code {other}"),
    }
}

const ROWS: &[(&str, Want)] = &[
    // 1. TAKE of a reference is a reference.
    ("ISREF(TAKE(N1:N6,2))", B(true)),
    ("ISREF(TAKE(N1:N6,-2))", B(true)),
    ("ISREF(TAKE(N1:O6,1,-1))", B(true)),
    ("ISREF(TAKE(N1:N6,10))", B(true)),
    ("ISREF(TAKE(N3,1))", B(true)),
    ("ISREF(TAKE(N1:N6,2,1))", B(true)),
    ("ISREF(TAKE(N1:N6,,1))", B(true)),
    ("ISREF(TAKE({1;2},1))", B(false)),
    ("ISREF(TAKE(N1:N6,0))", B(false)),
    ("ISREF(DROP(N1:N6,1))", B(true)),
    ("ISREF(INDEX(N1:N6,1))", B(true)),
    ("CELL(\"address\",TAKE(N1:N6,-2))", S("$N$5")),
    ("CELL(\"address\",TAKE(N1:O6,2,-1))", S("$O$1")),
    ("CELL(\"address\",TAKE(N1:O6,-3,1))", S("$N$4")),
    ("CELL(\"address\",TAKE(N1:N6,10))", S("$N$1")),
    ("ROWS(TAKE(N1:N6,-2))", N(2.0)),
    ("SUM(TAKE(N2:N6,-1):N2)", N(9.0)),
    ("SUM(N6:TAKE(N1:N6,-1))", N(7.0)),
    ("ISBLANK(TAKE(N3,1))", B(true)),
    ("ISBLANK(INDEX(TAKE(N1:N6,3),3))", B(true)),
    ("TYPE(TAKE(N3,1)&\"|\")", N(2.0)),
    // 2. TRANSPOSE of one blank cell is the number 0; a blank inside a larger range stays blank.
    ("TRANSPOSE(N3)", N(0.0)),
    ("ISBLANK(TRANSPOSE(N3))", B(false)),
    ("ISREF(TRANSPOSE(N3))", B(false)),
    ("TYPE(TRANSPOSE(N3))", N(1.0)),
    ("TRANSPOSE(N3)&\"|\"", S("0|")),
    ("ARRAYTOTEXT(TRANSPOSE(N3),1)", S("{0}")),
    ("ARRAYTOTEXT(TRANSPOSE(N3:N3),1)", S("{0}")),
    ("INDEX(TRANSPOSE(N2:N3),1,2)&\"|\"", S("|")),
    ("ARRAYTOTEXT(TRANSPOSE(N2:N3),1)", S("{2,}")),
    ("TRANSPOSE(N4)", S("ab")),
    // 3. WRAPROWS / WRAPCOLS of a reference to one blank cell are #VALUE!.
    ("WRAPROWS(N3,1)", E("#VALUE!")),
    ("WRAPROWS(N3,2)", E("#VALUE!")),
    ("WRAPCOLS(N3,1)", E("#VALUE!")),
    ("WRAPROWS(N3:N3,1)", E("#VALUE!")),
    ("WRAPROWS(N3,1,0)", E("#VALUE!")),
    ("WRAPROWS(N5,1)", E("#VALUE!")),
    ("WRAPCOLS(N3,2,\"p\")", E("#VALUE!")),
    ("ARRAYTOTEXT(WRAPROWS(TOCOL(N3),1),1)", S("{}")),
    ("ARRAYTOTEXT(WRAPROWS(N2:N3,1),1)", S("{2;}")),
    ("ROWS(WRAPROWS(N3:N4,1))", N(2.0)),
    ("WRAPROWS(N2,1)", N(2.0)),
];

#[test]
fn measured_rows() {
    let mut bad = Vec::new();
    for (formula, want) in ROWS {
        let got = eval(formula);
        let ok = match (want, &got) {
            (N(n), Value::Number(g)) => (n - g).abs() <= 1e-9 * n.abs().max(1.0),
            (S(s), Value::Text(t)) => t.as_ref() == *s,
            (B(b), Value::Bool(g)) => b == g,
            (E(e), Value::Error(g)) => err(e) == *g,
            _ => false,
        };
        if !ok {
            bad.push(format!("{formula}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), ROWS.len(), bad.join("\n"));
}
