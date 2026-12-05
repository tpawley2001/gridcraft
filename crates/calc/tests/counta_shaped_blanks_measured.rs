//! COUNTA counts a blank element of an array that a function laid out from a range (UNIQUE, SORT, SORTBY, FILTER,
//! TRANSPOSE, EXPAND, CHOOSECOLS, CHOOSEROWS, MAP, like VSTACK/TOCOL already do), but not the empty cells of a
//! reference (TAKE/DROP/INDEX/OFFSET/IF/CHOOSE/LET/XLOOKUP of a range, or the range itself). ISBLANK, COUNT and ROWS
//! rows guard what is already right. Expected values measured from Excel's CalculateFull results of a synthetic
//! probe workbook; no Excel-produced bytes are included.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// H1:H8 = 1, <blank>, "x", 2, ="", TRUE, <blank>, 3. The formula goes in A30.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    let mut put = |row: u32, cell: Cell| sheet.cells.set(CellRef::new(row - 1, 7), cell);
    put(1, Cell::value(Value::Number(1.0)));
    put(3, Cell::value(Value::from("x")));
    put(4, Cell::value(Value::Number(2.0)));
    put(5, Cell::formula(Formula::new("=\"\"")));
    put(6, Cell::value(Value::Bool(true)));
    put(8, Cell::value(Value::Number(3.0)));
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("={formula}"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

const ROWS: &[(&str, f64)] = &[
    ("COUNTA(UNIQUE($H$1:$H$8))", 7.0),
    ("COUNTA(SORT($H$1:$H$8))", 8.0),
    ("COUNTA(VSTACK($H$1:$H$8))", 8.0),
    ("COUNTA(HSTACK($H$1:$H$8))", 8.0),
    ("COUNTA(TOCOL($H$1:$H$8))", 8.0),
    ("COUNTA(TRANSPOSE($H$1:$H$8))", 8.0),
    ("COUNTA(EXPAND($H$1:$H$8,8))", 8.0),
    ("COUNTA(WRAPROWS(TOROW($H$1:$H$8),4))", 8.0),
    ("COUNTA(CHOOSECOLS($H$1:$H$8,1))", 8.0),
    ("COUNTA(CHOOSEROWS($H$1:$H$8,1,2,3))", 3.0),
    ("COUNTA(TAKE($H$1:$H$8,3))", 2.0),
    ("COUNTA(DROP($H$1:$H$8,1))", 5.0),
    ("COUNTA(FILTER($H$1:$H$8,ROW($H$1:$H$8)>0))", 8.0),
    ("COUNTA(SORTBY($H$1:$H$8,ROW($H$1:$H$8)))", 8.0),
    ("COUNTA(IF(TRUE,$H$1:$H$8))", 6.0),
    ("COUNTA(INDEX($H$1:$H$8,0,1))", 6.0),
    ("COUNTA(OFFSET($H$1:$H$8,0,0))", 6.0),
    ("COUNTA(LET(a,$H$1:$H$8,a))", 6.0),
    ("COUNTA(CHOOSE(1,$H$1:$H$8))", 6.0),
    ("COUNTA(UNIQUE($H$1:$H$8,,TRUE))", 6.0),
    ("COUNTA(SORT(UNIQUE($H$1:$H$8)))", 7.0),
    ("COUNTA(MAP($H$1:$H$8,LAMBDA(v,v)))", 8.0),
    ("COUNTA(XLOOKUP(1,{1},$H$1:$H$8))", 6.0),
    ("COUNTA($H$1:$H$8)", 6.0),
    ("SUM(--ISBLANK(UNIQUE($H$1:$H$8)))", 1.0),
    ("SUM(--ISBLANK(SORT($H$1:$H$8)))", 2.0),
    ("SUM(--ISBLANK(VSTACK($H$1:$H$8)))", 2.0),
    ("SUM(--ISBLANK(HSTACK($H$1:$H$8)))", 2.0),
    ("SUM(--ISBLANK(TOCOL($H$1:$H$8)))", 2.0),
    ("SUM(--ISBLANK(TRANSPOSE($H$1:$H$8)))", 2.0),
    ("SUM(--ISBLANK(EXPAND($H$1:$H$8,8)))", 2.0),
    ("SUM(--ISBLANK(WRAPROWS(TOROW($H$1:$H$8),4)))", 2.0),
    ("SUM(--ISBLANK(CHOOSECOLS($H$1:$H$8,1)))", 2.0),
    ("SUM(--ISBLANK(CHOOSEROWS($H$1:$H$8,1,2,3)))", 1.0),
    ("SUM(--ISBLANK(TAKE($H$1:$H$8,3)))", 1.0),
    ("SUM(--ISBLANK(DROP($H$1:$H$8,1)))", 2.0),
    ("SUM(--ISBLANK(FILTER($H$1:$H$8,ROW($H$1:$H$8)>0)))", 2.0),
    ("SUM(--ISBLANK(SORTBY($H$1:$H$8,ROW($H$1:$H$8))))", 2.0),
    ("SUM(--ISBLANK(IF(TRUE,$H$1:$H$8)))", 2.0),
    ("SUM(--ISBLANK(INDEX($H$1:$H$8,0,1)))", 2.0),
    ("SUM(--ISBLANK(OFFSET($H$1:$H$8,0,0)))", 2.0),
    ("SUM(--ISBLANK(LET(a,$H$1:$H$8,a)))", 2.0),
    ("SUM(--ISBLANK(CHOOSE(1,$H$1:$H$8)))", 2.0),
    ("SUM(--ISBLANK(UNIQUE($H$1:$H$8,,TRUE)))", 0.0),
    ("SUM(--ISBLANK(SORT(UNIQUE($H$1:$H$8))))", 1.0),
    ("SUM(--ISBLANK(MAP($H$1:$H$8,LAMBDA(v,v))))", 2.0),
    ("SUM(--ISBLANK(XLOOKUP(1,{1},$H$1:$H$8)))", 2.0),
    ("SUM(--ISBLANK($H$1:$H$8))", 2.0),
    ("COUNT(UNIQUE($H$1:$H$8))", 3.0),
    ("COUNT(SORT($H$1:$H$8))", 3.0),
    ("COUNT(VSTACK($H$1:$H$8))", 3.0),
    ("COUNT(HSTACK($H$1:$H$8))", 3.0),
    ("COUNT(TOCOL($H$1:$H$8))", 3.0),
    ("COUNT(TRANSPOSE($H$1:$H$8))", 3.0),
    ("COUNT(EXPAND($H$1:$H$8,8))", 3.0),
    ("COUNT(WRAPROWS(TOROW($H$1:$H$8),4))", 3.0),
    ("COUNT(CHOOSECOLS($H$1:$H$8,1))", 3.0),
    ("COUNT(CHOOSEROWS($H$1:$H$8,1,2,3))", 1.0),
    ("COUNT(TAKE($H$1:$H$8,3))", 1.0),
    ("COUNT(DROP($H$1:$H$8,1))", 2.0),
    ("COUNT(FILTER($H$1:$H$8,ROW($H$1:$H$8)>0))", 3.0),
    ("COUNT(SORTBY($H$1:$H$8,ROW($H$1:$H$8)))", 3.0),
    ("COUNT(IF(TRUE,$H$1:$H$8))", 3.0),
    ("COUNT(INDEX($H$1:$H$8,0,1))", 3.0),
    ("COUNT(OFFSET($H$1:$H$8,0,0))", 3.0),
    ("COUNT(LET(a,$H$1:$H$8,a))", 3.0),
    ("COUNT(CHOOSE(1,$H$1:$H$8))", 3.0),
    ("COUNT(UNIQUE($H$1:$H$8,,TRUE))", 3.0),
    ("COUNT(SORT(UNIQUE($H$1:$H$8)))", 3.0),
    ("COUNT(MAP($H$1:$H$8,LAMBDA(v,v)))", 3.0),
    ("COUNT(XLOOKUP(1,{1},$H$1:$H$8))", 3.0),
    ("COUNT($H$1:$H$8)", 3.0),
    ("ROWS(UNIQUE($H$1:$H$8))", 7.0),
    ("ROWS(SORT($H$1:$H$8))", 8.0),
    ("ROWS(VSTACK($H$1:$H$8))", 8.0),
    ("ROWS(HSTACK($H$1:$H$8))", 8.0),
    ("ROWS(TOCOL($H$1:$H$8))", 8.0),
    ("ROWS(TRANSPOSE($H$1:$H$8))", 1.0),
    ("ROWS(EXPAND($H$1:$H$8,8))", 8.0),
    ("ROWS(WRAPROWS(TOROW($H$1:$H$8),4))", 2.0),
    ("ROWS(CHOOSECOLS($H$1:$H$8,1))", 8.0),
    ("ROWS(CHOOSEROWS($H$1:$H$8,1,2,3))", 3.0),
    ("ROWS(TAKE($H$1:$H$8,3))", 3.0),
    ("ROWS(DROP($H$1:$H$8,1))", 7.0),
    ("ROWS(FILTER($H$1:$H$8,ROW($H$1:$H$8)>0))", 8.0),
    ("ROWS(SORTBY($H$1:$H$8,ROW($H$1:$H$8)))", 8.0),
    ("ROWS(IF(TRUE,$H$1:$H$8))", 8.0),
    ("ROWS(INDEX($H$1:$H$8,0,1))", 8.0),
    ("ROWS(OFFSET($H$1:$H$8,0,0))", 8.0),
    ("ROWS(LET(a,$H$1:$H$8,a))", 8.0),
    ("ROWS(CHOOSE(1,$H$1:$H$8))", 8.0),
    ("ROWS(UNIQUE($H$1:$H$8,,TRUE))", 6.0),
    ("ROWS(SORT(UNIQUE($H$1:$H$8)))", 7.0),
    ("ROWS(MAP($H$1:$H$8,LAMBDA(v,v)))", 8.0),
    ("ROWS(XLOOKUP(1,{1},$H$1:$H$8))", 8.0),
    ("ROWS($H$1:$H$8)", 8.0),
];

#[test]
fn measured_rows() {
    let mut bad = Vec::new();
    for (formula, want) in ROWS {
        let got = eval(formula);
        if got != Value::Number(*want) {
            bad.push(format!("={formula}: got {got:?}, Excel {want}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), ROWS.len(), bad.join("\n"));
}
