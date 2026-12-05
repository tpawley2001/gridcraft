//! A criterion made of only an ordering operator (">", ">=", "<", "<=") matches no cell in the
//! criteria and database functions; "=" matches blanks and "<>" non-blanks. Expected values measured
//! from Excel's CalculateFull results (synthetic probe workbook); no Excel-produced bytes are included.
use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// H1:J11 = Name / Qty / Mix with ten rows; Qty is powers of two so a sum names the matched rows.
fn eval(formula: &str, crit_cell: Option<&str>) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    let mut put = |row: u32, col: u32, cell: Cell| sheet.cells.set(CellRef::new(row, col), cell);
    let text = |s: &str| Cell::value(Value::from(s));
    put(0, 7, text("Name"));
    put(0, 8, text("Qty"));
    put(0, 9, text("Mix"));
    let names: [Option<&str>; 10] =
        [Some("apple"), Some("Apple pie"), Some("banana"), None, Some("*star"), Some("a?c"), Some("abc"), Some(""), Some("Applesauce"), Some("zed")];
    for (i, n) in names.iter().enumerate() {
        let r = i as u32 + 1;
        match n {
            Some("") => put(r, 7, Cell::formula(Formula::new("=\"\""))),
            Some(s) => put(r, 7, text(s)),
            None => {}
        }
        put(r, 8, Cell::value(Value::Number(f64::from(1u32 << i))));
    }
    let mix: [Option<Cell>; 10] = [
        Some(Cell::value(Value::Number(10.0))),
        Some(text("x")),
        None,
        Some(Cell::value(Value::Bool(true))),
        Some(Cell::value(Value::Number(0.0))),
        Some(Cell::formula(Formula::new("=\"\""))),
        Some(Cell::value(Value::Number(-3.0))),
        Some(Cell::formula(Formula::new("=\"10\""))),
        Some(Cell::value(Value::Bool(false))),
        Some(Cell::value(Value::Number(2.5))),
    ];
    for (i, c) in mix.into_iter().enumerate() {
        if let Some(c) = c {
            put(i as u32 + 1, 9, c);
        }
    }
    // Criteria cells: L1 holds the criterion; P1:P2 / S1:S2 are database criteria blocks.
    if let Some(c) = crit_cell {
        put(0, 11, text(c));
        put(0, 15, text("Mix"));
        put(1, 15, text(c));
        put(0, 18, text("Name"));
        put(1, 18, text(c));
    }
    let at = CellRef::new(20, 0);
    put(20, 0, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn assert_number(formula: &str, crit: &str, expected: f64) {
    match eval(formula, Some(crit)) {
        Value::Number(n) => assert!((n - expected).abs() < 1e-9, "{formula} with {crit:?}: expected {expected}, got {n}"),
        other => panic!("{formula} with {crit:?}: expected {expected}, got {other:?}"),
    }
}

const FORMULAS: [&str; 10] = [
    "=COUNTIF($H$2:$H$11,L1)",
    "=SUMIF($H$2:$H$11,L1,$I$2:$I$11)",
    "=COUNTIFS($H$2:$H$11,L1)",
    "=SUMIFS($I$2:$I$11,$H$2:$H$11,L1)",
    "=COUNTIF($J$2:$J$11,L1)",
    "=SUMIF($J$2:$J$11,L1,$I$2:$I$11)",
    "=DSUM($H$1:$J$11,\"Qty\",P1:P2)",
    "=DSUM($H$1:$J$11,\"Qty\",S1:S2)",
    "=MAXIFS($I$2:$I$11,$H$2:$H$11,L1)",
    "=DCOUNTA($H$1:$J$11,\"Name\",S1:S2)",
];

#[test]
fn bare_greater_than_matches_nothing() {
    for op in [">", ">="] {
        for f in FORMULAS {
            assert_number(f, op, 0.0);
        }
    }
}

#[test]
fn bare_less_than_matches_nothing() {
    for op in ["<", "<="] {
        for f in FORMULAS {
            assert_number(f, op, 0.0);
        }
    }
}

#[test]
fn bare_operator_literal_in_formula() {
    assert_number("=SUMIF($H$2:$H$11,\">\",$I$2:$I$11)", ">", 0.0);
    assert_number("=SUMIF($H$2:$H$11,\">=\",$I$2:$I$11)", ">", 0.0);
    assert_number("=COUNTIF($J$2:$J$11,\">\")", ">", 0.0);
}

#[test]
fn averageif_with_bare_operator_is_div0() {
    for op in [">", ">=", "<", "<="] {
        match eval("=AVERAGEIF($J$2:$J$11,L1,$I$2:$I$11)", Some(op)) {
            Value::Error(e) => assert_eq!(e, CellError::Div0, "{op}"),
            other => panic!("AVERAGEIF with {op:?}: expected #DIV/0!, got {other:?}"),
        }
    }
}

#[test]
fn operator_with_operand_still_compares() {
    // Unchanged rows of the same measurement: text after the operator is compared as before.
    assert_number("=COUNTIF($H$2:$H$11,L1)", "=", 1.0);
    assert_number("=COUNTIF($H$2:$H$11,L1)", "<>", 9.0);
    assert_number("=COUNTIF($J$2:$J$11,L1)", "=", 1.0);
    assert_number("=COUNTIF($J$2:$J$11,L1)", "<>", 9.0);
}
