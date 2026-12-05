//! XMATCH / XLOOKUP binary search (search_mode 2 / -2) with a blank lookup value: Excel's bisection ranks the
//! blank above every value. Expected values measured from Excel's CalculateFull results of a synthetic probe
//! workbook; no Excel-produced bytes are included.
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

/// H = unsorted mixed (blank at H4), I = ascending mixed with blanks at the end, J = descending mixed with
/// blanks at the end, K = numbers/text/errors with a blank at K11. Z99 is the empty lookup value.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    let mut put = |c: char, row: u32, cell: Cell| sheet.cells.set(CellRef::new(row - 1, col(c)), cell);
    let cols: [(char, [&str; 12]); 4] = [
        ('H', ["1", "a", "TRUE", "", "3", "b", "=NA()", "5", "FALSE", "c", "7", "2.5"]),
        ('I', ["1", "2", "3", "a", "b", "c", "FALSE", "TRUE", "", "", "", ""]),
        ('J', ["TRUE", "FALSE", "c", "b", "a", "3", "2", "1", "", "", "", ""]),
        ('K', ["1", "2", "=NA()", "4", "5", "x", "TRUE", "=1/0", "9", "y", "", "10"]),
    ];
    for (c, vals) in cols {
        for (i, v) in vals.iter().enumerate() {
            let cell = match *v {
                "" => continue,
                "TRUE" => Cell::value(Value::Bool(true)),
                "FALSE" => Cell::value(Value::Bool(false)),
                f if f.starts_with('=') => Cell::formula(Formula::new(f)),
                s => match s.parse::<f64>() {
                    Ok(n) => Cell::value(Value::Number(n)),
                    Err(_) => Cell::value(Value::from(s)),
                },
            };
            put(c, i as u32 + 1, cell);
        }
    }
    let at = CellRef::new(29, 0);
    put('A', 30, Cell::formula(Formula::new(&format!("={formula}"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn err(code: &str) -> CellError {
    match code {
        "#N/A" => CellError::NA,
        "#VALUE!" => CellError::Value,
        other => panic!("unexpected error code {other}"),
    }
}

const ROWS: &[(&str, Want)] = &[
    ("XMATCH($Z$99,$H$1:$H$12,-1,1)", N(4.0)),
    ("XMATCH($Z$99,$H$1:$H$12,-1,-1)", N(4.0)),
    ("XMATCH($Z$99,$H$1:$H$12,-1,2)", N(12.0)),
    ("XMATCH($Z$99,$H$1:$H$12,-1,-2)", N(1.0)),
    ("XMATCH($Z$99,$H$1:$H$12,0,1)", N(4.0)),
    ("XMATCH($Z$99,$H$1:$H$12,0,-1)", N(4.0)),
    ("XMATCH($Z$99,$H$1:$H$12,0,2)", E("#N/A")),
    ("XMATCH($Z$99,$H$1:$H$12,0,-2)", E("#N/A")),
    ("XMATCH($Z$99,$H$1:$H$12,1,1)", N(4.0)),
    ("XMATCH($Z$99,$H$1:$H$12,1,-1)", N(4.0)),
    ("XMATCH($Z$99,$H$1:$H$12,1,2)", E("#N/A")),
    ("XMATCH($Z$99,$H$1:$H$12,1,-2)", E("#N/A")),
    ("MATCH($Z$99,$H$1:$H$12,1)", E("#N/A")),
    ("MATCH($Z$99,$H$1:$H$12,0)", E("#N/A")),
    ("MATCH($Z$99,$H$1:$H$12,-1)", N(12.0)),
    ("XLOOKUP($Z$99,$H$1:$H$12,$H$1:$H$12,\"nf\",1,2)", S("nf")),
    ("XLOOKUP($Z$99,$H$1:$H$12,$H$1:$H$12,\"nf\",-1,-2)", N(1.0)),
    ("XMATCH($Z$99,$I$1:$I$12,-1,1)", N(9.0)),
    ("XMATCH($Z$99,$I$1:$I$12,-1,-1)", N(12.0)),
    ("XMATCH($Z$99,$I$1:$I$12,-1,2)", N(9.0)),
    ("XMATCH($Z$99,$I$1:$I$12,-1,-2)", N(1.0)),
    ("XMATCH($Z$99,$I$1:$I$12,0,1)", N(9.0)),
    ("XMATCH($Z$99,$I$1:$I$12,0,-1)", N(12.0)),
    ("XMATCH($Z$99,$I$1:$I$12,0,2)", N(9.0)),
    ("XMATCH($Z$99,$I$1:$I$12,0,-2)", E("#N/A")),
    ("XMATCH($Z$99,$I$1:$I$12,1,1)", N(9.0)),
    ("XMATCH($Z$99,$I$1:$I$12,1,-1)", N(12.0)),
    ("XMATCH($Z$99,$I$1:$I$12,1,2)", N(9.0)),
    ("XMATCH($Z$99,$I$1:$I$12,1,-2)", E("#N/A")),
    ("MATCH($Z$99,$I$1:$I$12,1)", E("#N/A")),
    ("MATCH($Z$99,$I$1:$I$12,0)", E("#N/A")),
    ("MATCH($Z$99,$I$1:$I$12,-1)", N(3.0)),
    ("XLOOKUP($Z$99,$I$1:$I$12,$I$1:$I$12,\"nf\",-1,-2)", N(1.0)),
    ("XMATCH($Z$99,$J$1:$J$12,-1,1)", N(9.0)),
    ("XMATCH($Z$99,$J$1:$J$12,-1,-1)", N(12.0)),
    ("XMATCH($Z$99,$J$1:$J$12,-1,2)", N(9.0)),
    ("XMATCH($Z$99,$J$1:$J$12,-1,-2)", N(1.0)),
    ("XMATCH($Z$99,$J$1:$J$12,0,1)", N(9.0)),
    ("XMATCH($Z$99,$J$1:$J$12,0,-1)", N(12.0)),
    ("XMATCH($Z$99,$J$1:$J$12,0,2)", N(9.0)),
    ("XMATCH($Z$99,$J$1:$J$12,0,-2)", E("#N/A")),
    ("XMATCH($Z$99,$J$1:$J$12,1,1)", N(9.0)),
    ("XMATCH($Z$99,$J$1:$J$12,1,-1)", N(12.0)),
    ("XMATCH($Z$99,$J$1:$J$12,1,2)", N(9.0)),
    ("XMATCH($Z$99,$J$1:$J$12,1,-2)", E("#N/A")),
    ("MATCH($Z$99,$J$1:$J$12,1)", E("#N/A")),
    ("MATCH($Z$99,$J$1:$J$12,0)", E("#N/A")),
    ("MATCH($Z$99,$J$1:$J$12,-1)", N(8.0)),
    ("XLOOKUP($Z$99,$J$1:$J$12,$J$1:$J$12,\"nf\",-1,-2)", B(true)),
    ("XMATCH($Z$99,$K$1:$K$12,-1,1)", N(11.0)),
    ("XMATCH($Z$99,$K$1:$K$12,-1,-1)", N(11.0)),
    ("XMATCH($Z$99,$K$1:$K$12,-1,2)", N(11.0)),
    ("XMATCH($Z$99,$K$1:$K$12,-1,-2)", N(1.0)),
    ("XMATCH($Z$99,$K$1:$K$12,0,1)", N(11.0)),
    ("XMATCH($Z$99,$K$1:$K$12,0,-1)", N(11.0)),
    ("XMATCH($Z$99,$K$1:$K$12,0,2)", N(11.0)),
    ("XMATCH($Z$99,$K$1:$K$12,0,-2)", E("#N/A")),
    ("XMATCH($Z$99,$K$1:$K$12,1,1)", N(11.0)),
    ("XMATCH($Z$99,$K$1:$K$12,1,-1)", N(11.0)),
    ("XMATCH($Z$99,$K$1:$K$12,1,2)", N(11.0)),
    ("XMATCH($Z$99,$K$1:$K$12,1,-2)", E("#N/A")),
    ("MATCH($Z$99,$K$1:$K$12,1)", E("#N/A")),
    ("MATCH($Z$99,$K$1:$K$12,0)", E("#N/A")),
    ("MATCH($Z$99,$K$1:$K$12,-1)", N(12.0)),
    ("XLOOKUP($Z$99,$K$1:$K$12,$K$1:$K$12,\"nf\",-1,-2)", N(1.0)),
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
