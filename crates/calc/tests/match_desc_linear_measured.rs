//! MATCH with match_type -1 is a forward linear scan; XMATCH/XLOOKUP match_mode 2 with a binary search mode is
//! #VALUE!; fractional search/match modes are floored. Expected values measured from Excel's CalculateFull results
//! of synthetic probe workbooks; no Excel-produced bytes are included.
use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Want {
    N(f64),
    S(&'static str),
    E(&'static str),
}
use Want::{E, N, S};

fn col(c: char) -> u32 {
    c as u32 - 'A' as u32
}

/// D = ascending, E = descending, F = unsorted numbers; G = mixed types; H = text; J = short mixed column
/// with a blank (J3); H20 is blank.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    let mut put = |c: char, row: u32, cell: Cell| sheet.cells.set(CellRef::new(row - 1, col(c)), cell);
    let num = |v: f64| Cell::value(Value::Number(v));
    let text = |s: &str| Cell::value(Value::from(s));
    let d = [1.0, 2.0, 2.0, 3.0, 5.0, 8.0, 8.0, 8.0, 13.0, 21.0, 34.0, 55.0];
    let f = [8.0, 3.0, 21.0, 1.0, 55.0, 2.0, 13.0, 5.0, 34.0, 8.0, 2.0, 8.0];
    for i in 0..12u32 {
        put('D', i + 1, num(d[i as usize]));
        put('E', i + 1, num(d[11 - i as usize]));
        put('F', i + 1, num(f[i as usize]));
    }
    let g: [Option<Cell>; 12] = [
        Some(num(3.0)),
        Some(text("b")),
        Some(text("A")),
        Some(Cell::value(Value::Bool(true))),
        Some(Cell::formula(Formula::new("=\"\""))),
        None,
        Some(text("a")),
        Some(num(1.0)),
        Some(Cell::value(Value::Bool(false))),
        Some(Cell::formula(Formula::new("=1/0"))),
        Some(text("10")),
        Some(text("B")),
    ];
    for (i, c) in g.into_iter().enumerate() {
        if let Some(c) = c {
            put('G', i as u32 + 1, c);
        }
    }
    for (i, s) in ["a", "A", "apple", "b", "B", "banana", "ba*", "c", "c", "Cherry", "z", "Z"].iter().enumerate() {
        put('H', i as u32 + 1, text(s));
    }
    put('J', 1, num(3.0));
    put('J', 2, text("x"));
    put('J', 4, num(1.0));
    put('J', 5, Cell::formula(Formula::new("=\"\"")));
    put('J', 6, Cell::value(Value::Bool(true)));
    let at = CellRef::new(29, 0);
    put('A', 30, Cell::formula(Formula::new(&format!("={formula}"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn err(code: &str) -> CellError {
    match code {
        "#N/A" => CellError::NA,
        "#VALUE!" => CellError::Value,
        "#DIV/0!" => CellError::Div0,
        "#NUM!" => CellError::Num,
        other => panic!("unexpected error code {other}"),
    }
}

const ROWS: &[(&str, Want)] = &[
    ("MATCH(0,$D$1:$D$12,-1)", N(12.0)),
    ("MATCH(1,$D$1:$D$12,-1)", N(1.0)),
    ("MATCH(2,$D$1:$D$12,-1)", E("#N/A")),
    ("MATCH(4,$D$1:$D$12,-1)", E("#N/A")),
    ("MATCH(8,$D$1:$D$12,-1)", E("#N/A")),
    ("MATCH(9,$D$1:$D$12,-1)", E("#N/A")),
    ("MATCH(55,$D$1:$D$12,-1)", E("#N/A")),
    ("MATCH(56,$D$1:$D$12,-1)", E("#N/A")),
    ("MATCH(\"8\",$D$1:$D$12,-1)", E("#N/A")),
    ("MATCH(TRUE,$D$1:$D$12,-1)", E("#N/A")),
    ("MATCH(0,$E$1:$E$12,-1)", N(12.0)),
    ("MATCH(1,$E$1:$E$12,-1)", N(12.0)),
    ("MATCH(2,$E$1:$E$12,-1)", N(10.0)),
    ("MATCH(4,$E$1:$E$12,-1)", N(8.0)),
    ("MATCH(8,$E$1:$E$12,-1)", N(5.0)),
    ("MATCH(9,$E$1:$E$12,-1)", N(4.0)),
    ("MATCH(55,$E$1:$E$12,-1)", N(1.0)),
    ("MATCH(56,$E$1:$E$12,-1)", E("#N/A")),
    ("MATCH(\"8\",$E$1:$E$12,-1)", E("#N/A")),
    ("MATCH(TRUE,$E$1:$E$12,-1)", E("#N/A")),
    ("MATCH(0,$F$1:$F$12,-1)", N(12.0)),
    ("MATCH(1,$F$1:$F$12,-1)", N(4.0)),
    ("MATCH(2,$F$1:$F$12,-1)", N(3.0)),
    ("MATCH(4,$F$1:$F$12,-1)", N(1.0)),
    ("MATCH(8,$F$1:$F$12,-1)", N(1.0)),
    ("MATCH(9,$F$1:$F$12,-1)", E("#N/A")),
    ("MATCH(55,$F$1:$F$12,-1)", E("#N/A")),
    ("MATCH(56,$F$1:$F$12,-1)", E("#N/A")),
    ("MATCH(\"8\",$F$1:$F$12,-1)", E("#N/A")),
    ("MATCH(TRUE,$F$1:$F$12,-1)", E("#N/A")),
    ("MATCH(0,$G$1:$G$12,-1)", N(8.0)),
    ("MATCH(1,$G$1:$G$12,-1)", N(8.0)),
    ("MATCH(2,$G$1:$G$12,-1)", N(1.0)),
    ("MATCH(4,$G$1:$G$12,-1)", E("#N/A")),
    ("MATCH(8,$G$1:$G$12,-1)", E("#N/A")),
    ("MATCH(9,$G$1:$G$12,-1)", E("#N/A")),
    ("MATCH(55,$G$1:$G$12,-1)", E("#N/A")),
    ("MATCH(56,$G$1:$G$12,-1)", E("#N/A")),
    ("MATCH(\"8\",$G$1:$G$12,-1)", N(3.0)),
    ("MATCH(TRUE,$G$1:$G$12,-1)", N(4.0)),
    ("MATCH(\"a\",$G$1:$G$12,-1)", N(3.0)),
    ("MATCH(\"A\",$G$1:$G$12,-1)", N(3.0)),
    ("MATCH(\"b*\",$G$1:$G$12,-1)", E("#N/A")),
    ("MATCH(\"?\",$G$1:$G$12,-1)", N(3.0)),
    ("MATCH(\"~*\",$G$1:$G$12,-1)", N(3.0)),
    ("MATCH(\"ba?ana\",$G$1:$G$12,-1)", E("#N/A")),
    ("MATCH(\"z\",$G$1:$G$12,-1)", E("#N/A")),
    ("MATCH(\"\",$G$1:$G$12,-1)", N(5.0)),
    ("MATCH(\"c\",$G$1:$G$12,-1)", E("#N/A")),
    ("MATCH(\"10\",$G$1:$G$12,-1)", N(3.0)),
    ("XMATCH(\"a\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"a\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("MATCH(\"a\",$H$1:$H$12,-1)", N(1.0)),
    ("XMATCH(\"A\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"A\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("MATCH(\"A\",$H$1:$H$12,-1)", N(1.0)),
    ("XMATCH(\"b*\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"b*\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("MATCH(\"b*\",$H$1:$H$12,-1)", E("#N/A")),
    ("XMATCH(\"?\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"?\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("MATCH(\"?\",$H$1:$H$12,-1)", N(12.0)),
    ("XMATCH(\"~*\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"~*\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("MATCH(\"~*\",$H$1:$H$12,-1)", N(12.0)),
    ("XMATCH(\"ba?ana\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"ba?ana\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("MATCH(\"ba?ana\",$H$1:$H$12,-1)", E("#N/A")),
    ("XMATCH(\"z\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"z\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("MATCH(\"z\",$H$1:$H$12,-1)", E("#N/A")),
    ("XMATCH(\"\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("MATCH(\"\",$H$1:$H$12,-1)", N(12.0)),
    ("XMATCH(\"c\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"c\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("MATCH(\"c\",$H$1:$H$12,-1)", E("#N/A")),
    ("XMATCH(\"10\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"10\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("MATCH(\"10\",$H$1:$H$12,-1)", N(12.0)),
    ("XMATCH(\"a\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"a\",$D$1:$D$12,2,2)", E("#VALUE!")),
    ("XLOOKUP(\"a\",$H$1:$H$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XLOOKUP(\"a\",$D$1:$D$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XMATCH(\"a\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("XMATCH(\"a\",$D$1:$D$12,2,-2)", E("#VALUE!")),
    ("XLOOKUP(\"a\",$H$1:$H$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XLOOKUP(\"a\",$D$1:$D$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XMATCH(\"a\",$H$1:$H$12,2,1)", N(1.0)),
    ("XMATCH(\"a\",$D$1:$D$12,2,1)", E("#N/A")),
    ("XLOOKUP(\"a\",$H$1:$H$12,$D$1:$D$12,\"nf\",2,1)", N(1.0)),
    ("XLOOKUP(\"a\",$D$1:$D$12,$D$1:$D$12,\"nf\",2,1)", S("nf")),
    ("XMATCH(\"a\",$H$1:$H$12,2,-1)", N(2.0)),
    ("XMATCH(\"a\",$D$1:$D$12,2,-1)", E("#N/A")),
    ("XLOOKUP(\"a\",$H$1:$H$12,$D$1:$D$12,\"nf\",2,-1)", N(2.0)),
    ("XLOOKUP(\"a\",$D$1:$D$12,$D$1:$D$12,\"nf\",2,-1)", S("nf")),
    ("XMATCH(\"b*\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"b*\",$D$1:$D$12,2,2)", E("#VALUE!")),
    ("XLOOKUP(\"b*\",$H$1:$H$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XLOOKUP(\"b*\",$D$1:$D$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XMATCH(\"b*\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("XMATCH(\"b*\",$D$1:$D$12,2,-2)", E("#VALUE!")),
    ("XLOOKUP(\"b*\",$H$1:$H$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XLOOKUP(\"b*\",$D$1:$D$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XMATCH(\"b*\",$H$1:$H$12,2,1)", N(4.0)),
    ("XMATCH(\"b*\",$D$1:$D$12,2,1)", E("#N/A")),
    ("XLOOKUP(\"b*\",$H$1:$H$12,$D$1:$D$12,\"nf\",2,1)", N(3.0)),
    ("XLOOKUP(\"b*\",$D$1:$D$12,$D$1:$D$12,\"nf\",2,1)", S("nf")),
    ("XMATCH(\"b*\",$H$1:$H$12,2,-1)", N(7.0)),
    ("XMATCH(\"b*\",$D$1:$D$12,2,-1)", E("#N/A")),
    ("XLOOKUP(\"b*\",$H$1:$H$12,$D$1:$D$12,\"nf\",2,-1)", N(8.0)),
    ("XLOOKUP(\"b*\",$D$1:$D$12,$D$1:$D$12,\"nf\",2,-1)", S("nf")),
    ("XMATCH(\"zz\",$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(\"zz\",$D$1:$D$12,2,2)", E("#VALUE!")),
    ("XLOOKUP(\"zz\",$H$1:$H$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XLOOKUP(\"zz\",$D$1:$D$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XMATCH(\"zz\",$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("XMATCH(\"zz\",$D$1:$D$12,2,-2)", E("#VALUE!")),
    ("XLOOKUP(\"zz\",$H$1:$H$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XLOOKUP(\"zz\",$D$1:$D$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XMATCH(\"zz\",$H$1:$H$12,2,1)", E("#N/A")),
    ("XMATCH(\"zz\",$D$1:$D$12,2,1)", E("#N/A")),
    ("XLOOKUP(\"zz\",$H$1:$H$12,$D$1:$D$12,\"nf\",2,1)", S("nf")),
    ("XLOOKUP(\"zz\",$D$1:$D$12,$D$1:$D$12,\"nf\",2,1)", S("nf")),
    ("XMATCH(\"zz\",$H$1:$H$12,2,-1)", E("#N/A")),
    ("XMATCH(\"zz\",$D$1:$D$12,2,-1)", E("#N/A")),
    ("XLOOKUP(\"zz\",$H$1:$H$12,$D$1:$D$12,\"nf\",2,-1)", S("nf")),
    ("XLOOKUP(\"zz\",$D$1:$D$12,$D$1:$D$12,\"nf\",2,-1)", S("nf")),
    ("XMATCH(8,$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(8,$D$1:$D$12,2,2)", E("#VALUE!")),
    ("XLOOKUP(8,$H$1:$H$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XLOOKUP(8,$D$1:$D$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XMATCH(8,$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("XMATCH(8,$D$1:$D$12,2,-2)", E("#VALUE!")),
    ("XLOOKUP(8,$H$1:$H$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XLOOKUP(8,$D$1:$D$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XMATCH(8,$H$1:$H$12,2,1)", E("#N/A")),
    ("XMATCH(8,$D$1:$D$12,2,1)", N(6.0)),
    ("XLOOKUP(8,$H$1:$H$12,$D$1:$D$12,\"nf\",2,1)", S("nf")),
    ("XLOOKUP(8,$D$1:$D$12,$D$1:$D$12,\"nf\",2,1)", N(8.0)),
    ("XMATCH(8,$H$1:$H$12,2,-1)", E("#N/A")),
    ("XMATCH(8,$D$1:$D$12,2,-1)", N(8.0)),
    ("XLOOKUP(8,$H$1:$H$12,$D$1:$D$12,\"nf\",2,-1)", S("nf")),
    ("XLOOKUP(8,$D$1:$D$12,$D$1:$D$12,\"nf\",2,-1)", N(8.0)),
    ("XMATCH(4,$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(4,$D$1:$D$12,2,2)", E("#VALUE!")),
    ("XLOOKUP(4,$H$1:$H$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XLOOKUP(4,$D$1:$D$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XMATCH(4,$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("XMATCH(4,$D$1:$D$12,2,-2)", E("#VALUE!")),
    ("XLOOKUP(4,$H$1:$H$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XLOOKUP(4,$D$1:$D$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XMATCH(4,$H$1:$H$12,2,1)", E("#N/A")),
    ("XMATCH(4,$D$1:$D$12,2,1)", E("#N/A")),
    ("XLOOKUP(4,$H$1:$H$12,$D$1:$D$12,\"nf\",2,1)", S("nf")),
    ("XLOOKUP(4,$D$1:$D$12,$D$1:$D$12,\"nf\",2,1)", S("nf")),
    ("XMATCH(4,$H$1:$H$12,2,-1)", E("#N/A")),
    ("XMATCH(4,$D$1:$D$12,2,-1)", E("#N/A")),
    ("XLOOKUP(4,$H$1:$H$12,$D$1:$D$12,\"nf\",2,-1)", S("nf")),
    ("XLOOKUP(4,$D$1:$D$12,$D$1:$D$12,\"nf\",2,-1)", S("nf")),
    ("XMATCH(TRUE,$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(TRUE,$D$1:$D$12,2,2)", E("#VALUE!")),
    ("XLOOKUP(TRUE,$H$1:$H$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XLOOKUP(TRUE,$D$1:$D$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XMATCH(TRUE,$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("XMATCH(TRUE,$D$1:$D$12,2,-2)", E("#VALUE!")),
    ("XLOOKUP(TRUE,$H$1:$H$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XLOOKUP(TRUE,$D$1:$D$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XMATCH(TRUE,$H$1:$H$12,2,1)", E("#N/A")),
    ("XMATCH(TRUE,$D$1:$D$12,2,1)", E("#N/A")),
    ("XLOOKUP(TRUE,$H$1:$H$12,$D$1:$D$12,\"nf\",2,1)", S("nf")),
    ("XLOOKUP(TRUE,$D$1:$D$12,$D$1:$D$12,\"nf\",2,1)", S("nf")),
    ("XMATCH(TRUE,$H$1:$H$12,2,-1)", E("#N/A")),
    ("XMATCH(TRUE,$D$1:$D$12,2,-1)", E("#N/A")),
    ("XLOOKUP(TRUE,$H$1:$H$12,$D$1:$D$12,\"nf\",2,-1)", S("nf")),
    ("XLOOKUP(TRUE,$D$1:$D$12,$D$1:$D$12,\"nf\",2,-1)", S("nf")),
    ("XMATCH(H20,$H$1:$H$12,2,2)", E("#VALUE!")),
    ("XMATCH(H20,$D$1:$D$12,2,2)", E("#VALUE!")),
    ("XLOOKUP(H20,$H$1:$H$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XLOOKUP(H20,$D$1:$D$12,$D$1:$D$12,\"nf\",2,2)", E("#VALUE!")),
    ("XMATCH(H20,$H$1:$H$12,2,-2)", E("#VALUE!")),
    ("XMATCH(H20,$D$1:$D$12,2,-2)", E("#VALUE!")),
    ("XLOOKUP(H20,$H$1:$H$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XLOOKUP(H20,$D$1:$D$12,$D$1:$D$12,\"nf\",2,-2)", E("#VALUE!")),
    ("XMATCH(H20,$H$1:$H$12,2,1)", E("#N/A")),
    ("XMATCH(H20,$D$1:$D$12,2,1)", E("#N/A")),
    ("XLOOKUP(H20,$H$1:$H$12,$D$1:$D$12,\"nf\",2,1)", S("nf")),
    ("XLOOKUP(H20,$D$1:$D$12,$D$1:$D$12,\"nf\",2,1)", S("nf")),
    ("XMATCH(H20,$H$1:$H$12,2,-1)", E("#N/A")),
    ("XMATCH(H20,$D$1:$D$12,2,-1)", E("#N/A")),
    ("XLOOKUP(H20,$H$1:$H$12,$D$1:$D$12,\"nf\",2,-1)", S("nf")),
    ("XLOOKUP(H20,$D$1:$D$12,$D$1:$D$12,\"nf\",2,-1)", S("nf")),
    ("XMATCH(\"a\",$H$1:$H$12,3,2)", E("#VALUE!")),
    ("XMATCH(\"a\",$H$1:$H$12,-2,2)", E("#VALUE!")),
    ("XMATCH(\"a\",$H$1:$H$12,2.5,2)", E("#VALUE!")),
    ("XMATCH(\"a\",$H$1:$H$12,1.9,2)", N(1.0)),
    ("XMATCH(\"a\",$D$1:$D$12,0,3)", E("#VALUE!")),
    ("XMATCH(\"a\",$D$1:$D$12,0,0)", E("#VALUE!")),
    ("XMATCH(\"a\",$D$1:$D$12,0,1.5)", E("#N/A")),
    ("XMATCH(\"a\",$D$1:$D$12,0,-1.5)", E("#N/A")),
    ("XMATCH(\"a\",$D$1:$D$12,0,2.9)", E("#N/A")),
    ("XMATCH(8,$H$1:$H$12,3,2)", E("#VALUE!")),
    ("XMATCH(8,$H$1:$H$12,-2,2)", E("#VALUE!")),
    ("XMATCH(8,$H$1:$H$12,2.5,2)", E("#VALUE!")),
    ("XMATCH(8,$H$1:$H$12,1.9,2)", N(1.0)),
    ("XMATCH(8,$D$1:$D$12,0,3)", E("#VALUE!")),
    ("XMATCH(8,$D$1:$D$12,0,0)", E("#VALUE!")),
    ("XMATCH(8,$D$1:$D$12,0,1.5)", N(6.0)),
    ("XMATCH(8,$D$1:$D$12,0,-1.5)", N(6.0)),
    ("XMATCH(8,$D$1:$D$12,0,2.9)", N(6.0)),
];

#[test]
fn measured_rows() {
    let mut bad = Vec::new();
    for (formula, want) in ROWS {
        let got = eval(formula);
        let ok = match (want, &got) {
            (N(n), Value::Number(g)) => (n - g).abs() <= 1e-9 * n.abs().max(1.0),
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
