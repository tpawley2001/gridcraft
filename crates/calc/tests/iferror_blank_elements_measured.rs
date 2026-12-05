//! IFERROR and IFNA never return a blank element: an empty cell chosen as the value or the fallback becomes the
//! number 0, element by element over ranges and arrays. Expected values measured from Excel's CalculateFull results
//! of synthetic probe workbooks; no Excel-produced bytes are included.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Want {
    N(f64),
    S(&'static str),
    B(bool),
}
use Want::{B, N, S};

/// J1:J7 = 3, "x", <blank>, 1, ="", TRUE, =NA(); K/L and P1 are blank.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    let mut put = |row: u32, cell: Cell| sheet.cells.set(CellRef::new(row - 1, 9), cell);
    put(1, Cell::value(Value::Number(3.0)));
    put(2, Cell::value(Value::from("x")));
    put(4, Cell::value(Value::Number(1.0)));
    put(5, Cell::formula(Formula::new("=\"\"")));
    put(6, Cell::value(Value::Bool(true)));
    put(7, Cell::formula(Formula::new("=NA()")));
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("={formula}"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

const ROWS: &[(&str, Want)] = &[
    ("TEXTJOIN(\"|\",FALSE,SORT(J1:J6))", S("1|3||x|TRUE|")),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(J1:J6),\"E\"))", S("1|3||x|TRUE|0")),
    ("TEXTJOIN(\"|\",FALSE,IF(TRUE,SORT(J1:J6)))", S("1|3||x|TRUE|")),
    ("SUM(--ISBLANK(SORT(J1:J6)))", N(1.0)),
    ("SUM(--(TYPE(SORT(J1:J6))=1))", N(0.0)),
    ("ROWS(SORT(J1:J6))", N(6.0)),
    ("TEXTJOIN(\"|\",FALSE,SORT(J1:J6,1,-1))", S("TRUE|x||3|1|")),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(J1:J6,1,-1),\"E\"))", S("TRUE|x||3|1|0")),
    ("TEXTJOIN(\"|\",FALSE,IF(TRUE,SORT(J1:J6,1,-1)))", S("TRUE|x||3|1|")),
    ("SUM(--ISBLANK(SORT(J1:J6,1,-1)))", N(1.0)),
    ("SUM(--(TYPE(SORT(J1:J6,1,-1))=1))", N(0.0)),
    ("ROWS(SORT(J1:J6,1,-1))", N(6.0)),
    ("TEXTJOIN(\"|\",FALSE,UNIQUE(J1:J6))", S("3|x||1||TRUE")),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(UNIQUE(J1:J6),\"E\"))", S("3|x|0|1||TRUE")),
    ("TEXTJOIN(\"|\",FALSE,IF(TRUE,UNIQUE(J1:J6)))", S("3|x||1||TRUE")),
    ("SUM(--ISBLANK(UNIQUE(J1:J6)))", N(1.0)),
    ("SUM(--(TYPE(UNIQUE(J1:J6))=1))", N(0.0)),
    ("ROWS(UNIQUE(J1:J6))", N(6.0)),
    ("TEXTJOIN(\"|\",FALSE,SORTBY(J1:J6,{1;2;3;4;5;6},-1))", S("TRUE||1||x|3")),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(J1:J6,{1;2;3;4;5;6},-1),\"E\"))", S("TRUE||1|0|x|3")),
    ("TEXTJOIN(\"|\",FALSE,IF(TRUE,SORTBY(J1:J6,{1;2;3;4;5;6},-1)))", S("TRUE||1||x|3")),
    ("SUM(--ISBLANK(SORTBY(J1:J6,{1;2;3;4;5;6},-1)))", N(1.0)),
    ("SUM(--(TYPE(SORTBY(J1:J6,{1;2;3;4;5;6},-1))=1))", N(0.0)),
    ("ROWS(SORTBY(J1:J6,{1;2;3;4;5;6},-1))", N(6.0)),
    ("TEXTJOIN(\"|\",FALSE,FILTER(J1:J6,{1;1;1;1;1;1}))", S("3|x||1||TRUE")),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(FILTER(J1:J6,{1;1;1;1;1;1}),\"E\"))", S("3|x|0|1||TRUE")),
    ("TEXTJOIN(\"|\",FALSE,IF(TRUE,FILTER(J1:J6,{1;1;1;1;1;1})))", S("3|x||1||TRUE")),
    ("SUM(--ISBLANK(FILTER(J1:J6,{1;1;1;1;1;1})))", N(1.0)),
    ("SUM(--(TYPE(FILTER(J1:J6,{1;1;1;1;1;1}))=1))", N(0.0)),
    ("ROWS(FILTER(J1:J6,{1;1;1;1;1;1}))", N(6.0)),
    ("TEXTJOIN(\"|\",FALSE,VSTACK(J1:J6))", S("3|x||1||TRUE")),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(VSTACK(J1:J6),\"E\"))", S("3|x|0|1||TRUE")),
    ("TEXTJOIN(\"|\",FALSE,IF(TRUE,VSTACK(J1:J6)))", S("3|x||1||TRUE")),
    ("SUM(--ISBLANK(VSTACK(J1:J6)))", N(1.0)),
    ("SUM(--(TYPE(VSTACK(J1:J6))=1))", N(0.0)),
    ("ROWS(VSTACK(J1:J6))", N(6.0)),
    ("TEXTJOIN(\"|\",FALSE,TAKE(J1:J6,4))", S("3|x||1")),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(TAKE(J1:J6,4),\"E\"))", S("3|x|0|1")),
    ("TEXTJOIN(\"|\",FALSE,IF(TRUE,TAKE(J1:J6,4)))", S("3|x||1")),
    ("SUM(--ISBLANK(TAKE(J1:J6,4)))", N(1.0)),
    ("SUM(--(TYPE(TAKE(J1:J6,4))=1))", N(0.0)),
    ("ROWS(TAKE(J1:J6,4))", N(4.0)),
    ("TEXTJOIN(\"|\",FALSE,J1:J6)", S("3|x||1||TRUE")),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(J1:J6,\"E\"))", S("3|x|0|1||TRUE")),
    ("TEXTJOIN(\"|\",FALSE,IF(TRUE,J1:J6))", S("3|x||1||TRUE")),
    ("COUNTBLANK(J1:J6)", N(2.0)),
    ("SUM(--(TYPE(J1:J6)=1))", N(0.0)),
    ("ROWS(J1:J6)", N(6.0)),
    ("TEXTJOIN(\"|\",FALSE,CHOOSEROWS(J1:J6,3))", S("")),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(CHOOSEROWS(J1:J6,3),\"E\"))", S("0")),
    ("TEXTJOIN(\"|\",FALSE,IF(TRUE,CHOOSEROWS(J1:J6,3)))", S("")),
    ("SUM(--ISBLANK(CHOOSEROWS(J1:J6,3)))", N(1.0)),
    ("SUM(--(TYPE(CHOOSEROWS(J1:J6,3))=1))", N(0.0)),
    ("ROWS(CHOOSEROWS(J1:J6,3))", N(1.0)),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(J3,\"E\"))", S("")),
    ("TYPE(IFERROR(J3,\"E\"))", N(1.0)),
    ("ISBLANK(IFERROR(J3,\"E\"))", B(true)),
    ("TEXTJOIN(\"|\",FALSE,IFNA(J3,\"E\"))", S("")),
    ("TYPE(IFNA(J3,\"E\"))", N(1.0)),
    ("ISBLANK(IFNA(J3,\"E\"))", B(true)),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(J1:J7,\"E\"))", S("3|x|0|1||TRUE|E")),
    ("SUM(--(TYPE(IFERROR(J1:J7,\"E\"))=1))", N(0.0)),
    ("SUM(--ISBLANK(IFERROR(J1:J7,\"E\")))", N(0.0)),
    ("TEXTJOIN(\"|\",FALSE,IFNA(J1:J7,\"E\"))", S("3|x|0|1||TRUE|E")),
    ("SUM(--(TYPE(IFNA(J1:J7,\"E\"))=1))", N(0.0)),
    ("SUM(--ISBLANK(IFNA(J1:J7,\"E\")))", N(0.0)),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(J1:J6),\"E\"))", S("1|3||x|TRUE|0")),
    ("SUM(--(TYPE(IFERROR(SORT(J1:J6),\"E\"))=1))", N(0.0)),
    ("SUM(--ISBLANK(IFERROR(SORT(J1:J6),\"E\")))", N(0.0)),
    ("TEXTJOIN(\"|\",FALSE,IFNA(SORT(J1:J6),\"E\"))", S("1|3||x|TRUE|0")),
    ("SUM(--(TYPE(IFNA(SORT(J1:J6),\"E\"))=1))", N(0.0)),
    ("SUM(--ISBLANK(IFNA(SORT(J1:J6),\"E\")))", N(0.0)),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(INDEX(J1:J7,3),\"E\"))", S("")),
    ("TYPE(IFERROR(INDEX(J1:J7,3),\"E\"))", N(1.0)),
    ("ISBLANK(IFERROR(INDEX(J1:J7,3),\"E\"))", B(true)),
    ("TEXTJOIN(\"|\",FALSE,IFNA(INDEX(J1:J7,3),\"E\"))", S("")),
    ("TYPE(IFNA(INDEX(J1:J7,3),\"E\"))", N(1.0)),
    ("ISBLANK(IFNA(INDEX(J1:J7,3),\"E\"))", B(true)),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(J3:J3,\"E\"))", S("")),
    ("TYPE(IFERROR(J3:J3,\"E\"))", N(1.0)),
    ("ISBLANK(IFERROR(J3:J3,\"E\"))", B(true)),
    ("TEXTJOIN(\"|\",FALSE,IFNA(J3:J3,\"E\"))", S("")),
    ("TYPE(IFNA(J3:J3,\"E\"))", N(1.0)),
    ("ISBLANK(IFNA(J3:J3,\"E\"))", B(true)),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(NA(),J3))", S("")),
    ("TYPE(IFERROR(NA(),J3))", N(1.0)),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(NA(),J5))", S("")),
    ("TYPE(IFERROR(NA(),J5))", N(2.0)),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(NA(),J1:J3))", S("3|x|")),
    ("TYPE(IFERROR(NA(),J1:J3))", N(64.0)),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(J7:J7,J3))", S("")),
    ("TEXTJOIN(\"|\",FALSE,IFERROR({1,#N/A,3},J3:L3))", S("1|0|3")),
    ("TEXTJOIN(\"|\",FALSE,IFNA(NA(),J3))", S("")),
    ("TYPE(IFNA(NA(),J3))", N(1.0)),
    ("TEXTJOIN(\"|\",FALSE,IFNA(NA(),J5))", S("")),
    ("TYPE(IFNA(NA(),J5))", N(2.0)),
    ("TEXTJOIN(\"|\",FALSE,IFNA(NA(),J1:J3))", S("3|x|")),
    ("TYPE(IFNA(NA(),J1:J3))", N(64.0)),
    ("TEXTJOIN(\"|\",FALSE,IFNA(J7:J7,J3))", S("")),
    ("TEXTJOIN(\"|\",FALSE,IFNA({1,#N/A,3},J3:L3))", S("1|0|3")),
    ("CODE(CHAR(1))", N(1.0)),
    ("UNICODE(CHAR(1))", N(1.0)),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(HSTACK(P1,1),\"E\"))", S("0|1")),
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
            _ => false,
        };
        if !ok {
            bad.push(format!("{formula}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), ROWS.len(), bad.join("\n"));
}
