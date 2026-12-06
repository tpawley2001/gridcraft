//! 3-D references (`Sheet2:Sheet3!E1`) as measured in Microsoft 365 Excel (en-US, CalculateFull) on a
//! synthetic probe workbook: which functions read them, which refuse them (#VALUE!), a value use (#REF!),
//! unions (#NULL!) and intersections (#VALUE!) with one, INDIRECT of 3-D text (#REF!).
//! Formulas and values only; no workbook bytes.

use std::sync::Arc;

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, DefinedName, Formula, Sheet, Workbook};

enum X {
    N(f64),
    T(&'static str),
    B(bool),
    E(CellError),
}

fn book() -> Workbook {
    let mut wb = Workbook::new();
    let s1 = wb.sheet_mut(0).unwrap();
    s1.cells.set(CellRef::new(0, 4), Cell::value(Value::Number(1.0)));
    s1.cells.set(CellRef::new(1, 4), Cell::value(Value::Number(2.0)));
    s1.cells.set(CellRef::new(0, 5), Cell::value(Value::Text(Arc::from("x"))));
    for (name, base) in [("Sheet2", 10.0), ("Sheet3", 100.0), ("Sheet4", 1000.0)] {
        let mut s = Sheet::new(name);
        for r in 0..3u32 {
            s.cells.set(CellRef::new(r, 4), Cell::value(Value::Number(base * f64::from(r + 1))));
        }
        s.cells.set(CellRef::new(0, 5), Cell::value(Value::Text(Arc::from(format!("t{name}").as_str()))));
        s.cells.set(CellRef::new(1, 5), Cell::value(Value::Bool(true)));
        wb.sheets.push(Arc::new(s));
    }
    wb
}

fn eval(formula: &str) -> Value {
    let mut wb = book();
    // Probe 1206zm: workbook-scoped names that hold a 3-D reference.
    for (name, formula) in [
        ("Td", "Sheet2:Sheet4!$E$1"),
        ("TdR", "Sheet2:Sheet4!$E$1:$E$3"),
        ("TdS", "SUM(Sheet2:Sheet4!$E$1)"),
        ("TdU", "(Sheet1!$E$1,Sheet2:Sheet4!$E$1)"),
    ] {
        wb.names.push(DefinedName { name: name.into(), scope: None, formula: formula.into(), comment: String::new(), hidden: false });
    }
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn check(rows: &[(&str, X)]) {
    let mut bad = vec![];
    for (f, want) in rows {
        let got = eval(f);
        let ok = match (want, &got) {
            (X::N(n), Value::Number(g)) => (n - g).abs() <= 1e-9 * n.abs().max(1.0),
            (X::T(t), Value::Text(g)) => **g == **t,
            (X::B(b), Value::Bool(g)) => b == g,
            (X::E(e), Value::Error(g)) => e == g,
            _ => false,
        };
        if !ok {
            bad.push(format!("{f} -> {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} rows differ from Excel:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn three_d_reference_where_a_value_is_needed_is_ref_error() {
    use CellError::Ref;
    check(&[
        ("=Sheet2:Sheet3!E1+1", X::E(Ref)),
        ("=SUM(Sheet2:Sheet3!E1*2)", X::E(Ref)),
        ("=SUM(--Sheet2:Sheet3!E1)", X::E(Ref)),
        ("=ERROR.TYPE(Sheet2:Sheet3!E1)", X::N(4.0)),
        ("=ARRAYTOTEXT(Sheet2:Sheet3!E1:E3)", X::E(Ref)),
        ("=SUMPRODUCT(Sheet2:Sheet3!E1)", X::E(Ref)),
        ("=MODE.MULT(Sheet2:Sheet3!E1:E3)", X::E(Ref)),
        ("=INDIRECT(\"Sheet2:Sheet3!E1\")", X::E(Ref)),
        ("=SUM(INDIRECT(\"Sheet2:Sheet3!E1\"))", X::E(Ref)),
    ]);
}

#[test]
fn reference_functions_refuse_a_three_d_reference() {
    use CellError::Value as V;
    check(&[
        ("=AREAS(Sheet2:Sheet3!E1)", X::E(V)),
        ("=ROWS(Sheet2:Sheet3!E1:E3)", X::E(V)),
        ("=COLUMNS(Sheet2:Sheet3!E1:E3)", X::E(V)),
        ("=ROW(Sheet2:Sheet3!E1:E3)", X::E(V)),
        ("=COLUMN(Sheet2:Sheet3!E1)", X::E(V)),
        ("=INDEX(Sheet2:Sheet3!E1:E3,2)", X::E(V)),
        ("=INDEX(Sheet2:Sheet3!E1:E3,2,1,1)", X::E(V)),
        ("=CELL(\"address\",Sheet2:Sheet3!E1)", X::E(V)),
        ("=CELL(\"contents\",Sheet2:Sheet3!E1)", X::E(V)),
        ("=N(Sheet2:Sheet3!E1)", X::E(V)),
        ("=T(Sheet2:Sheet3!F1)", X::E(V)),
        ("=FORMULATEXT(Sheet2:Sheet3!E1)", X::E(V)),
        ("=ISFORMULA(Sheet2:Sheet3!E1)", X::E(V)),
        ("=MATCH(10,Sheet2:Sheet3!E1:E3,0)", X::E(V)),
        ("=VLOOKUP(10,Sheet2:Sheet3!E1:E3,1,0)", X::E(V)),
        ("=SUBTOTAL(9,Sheet2:Sheet3!E1:E3)", X::E(V)),
        ("=AGGREGATE(9,0,Sheet2:Sheet3!E1:E3)", X::E(V)),
        ("=AGGREGATE(14,6,Sheet2:Sheet3!E1:E3,1)", X::E(V)),
        ("=ISREF(Sheet2:Sheet3!E1)", X::B(false)),
    ]);
}

#[test]
fn union_and_intersection_with_a_three_d_reference() {
    check(&[
        ("=SUM((E1,Sheet2:Sheet3!E1))", X::E(CellError::Null)),
        ("=AREAS((E1,Sheet2:Sheet3!E1))", X::E(CellError::Null)),
        ("=SUM(Sheet2:Sheet3!E1 Sheet2:Sheet3!E1:E2)", X::E(CellError::Value)),
        ("=SUM(Sheet2:Sheet3!E1,E1)", X::N(111.0)),
    ]);
}

#[test]
fn concat_and_textjoin_read_a_three_d_reference() {
    check(&[("=CONCAT(Sheet2:Sheet3!E1)", X::T("10100")), ("=TEXTJOIN(\",\",1,Sheet2:Sheet3!E1:E3)", X::T("10,20,30,100,200,300"))]);
}

/// Rows that already match Excel: keep them.
#[test]
fn guards_three_d_reference_rows_that_already_match_excel() {
    use CellError::Value as V;
    check(&[
        ("=SUM(Sheet2:Sheet3!E1)", X::N(110.0)),
        ("=SUM(Sheet2:Sheet3!E1:E3)", X::N(660.0)),
        ("=SUM(Sheet3:Sheet2!E1)", X::N(110.0)),
        ("=SUM(Sheet2:Sheet2!E1)", X::N(10.0)),
        ("=SUM(Sheet1:Sheet4!E1:F3)", X::N(6663.0)),
        ("=COUNT(Sheet2:Sheet3!E1:E3)", X::N(6.0)),
        ("=COUNTA(Sheet2:Sheet4!E1:F3)", X::N(15.0)),
        ("=AVERAGE(Sheet2:Sheet3!E1:E3)", X::N(110.0)),
        ("=MAX(Sheet2:Sheet3!E1:E3)", X::N(300.0)),
        ("=MIN(Sheet2:Sheet3!E1:E3)", X::N(10.0)),
        ("=PRODUCT(Sheet2:Sheet3!E1)", X::N(1000.0)),
        ("=STDEV(Sheet2:Sheet3!E1:E3)", X::N(117.303026388921)),
        ("=MEDIAN(Sheet2:Sheet3!E1:E3)", X::N(65.0)),
        ("=LARGE(Sheet2:Sheet3!E1:E3,2)", X::N(200.0)),
        ("=SMALL(Sheet2:Sheet3!E1:E3,2)", X::N(20.0)),
        ("=RANK(20,Sheet2:Sheet3!E1:E3)", X::N(5.0)),
        ("=PERCENTILE(Sheet2:Sheet3!E1:E3,0.5)", X::N(65.0)),
        ("=COUNTIF(Sheet2:Sheet3!E1,\">0\")", X::E(V)),
        ("=SUMIF(Sheet2:Sheet3!E1:E3,\">0\")", X::E(V)),
        ("=COUNTBLANK(Sheet2:Sheet3!E1:E3)", X::E(V)),
        ("=TYPE(Sheet2:Sheet3!E1)", X::N(16.0)),
        ("=ISBLANK(Sheet2:Sheet3!E1)", X::B(false)),
        ("=SUM(LET(x,Sheet2:Sheet3!E1,x))", X::N(110.0)),
        ("=SUM(IF(TRUE,Sheet2:Sheet3!E1))", X::N(110.0)),
        ("=SUM(CHOOSE(1,Sheet2:Sheet3!E1))", X::N(110.0)),
        ("=SUM(VSTACK(Sheet2:Sheet3!E1:E3))", X::N(660.0)),
        ("=OFFSET(Sheet2:Sheet3!E1,1,0)", X::E(V)),
        ("=SUM(OFFSET(Sheet2:Sheet3!E1,1,0))", X::E(V)),
        ("=MAP(Sheet2:Sheet3!E1,LAMBDA(v,v))", X::E(V)),
        ("=SUM('Sheet2:Sheet3'!E1)", X::N(110.0)),
        ("=SUM(Sheet2:Sheet3!E:E)", X::N(660.0)),
        ("=SUM(Sheet2:Sheet3!1:1)", X::N(110.0)),
        ("=MAXA(Sheet2:Sheet3!E1:F2)", X::N(200.0)),
        ("=AVERAGEA(Sheet2:Sheet3!E1:F2)", X::N(41.5)),
        ("=VAR.S(Sheet2:Sheet3!E1:E3)", X::N(13760.0)),
        ("=SUMSQ(Sheet2:Sheet3!E1)", X::N(10100.0)),
        ("=GCD(Sheet2:Sheet3!E1)", X::E(V)),
        ("=AND(Sheet2:Sheet3!F2)", X::B(true)),
        ("=OR(Sheet2:Sheet3!E1)", X::B(true)),
        ("=IFERROR(Sheet2:Sheet3!E1,\"e\")", X::T("e")),
        ("=ISNUMBER(Sheet2:Sheet3!E1)", X::B(false)),
        ("=SUM(Sheet2:Sheet3!E1:Sheet2:Sheet3!E2)", X::E(V)),
    ]);
}

/// Probe 1206zm: a defined name holding a 3-D reference behaves like the 3-D reference itself, and more
/// functions that need a value or an array from their argument (#REF!) or a reference (#VALUE!).
#[test]
fn three_d_reference_in_names_and_value_arguments() {
    use CellError::{Null, Ref, Value as V};
    check(&[
        ("=Td+1", X::E(Ref)),
        ("=ROWS(TdR)", X::E(V)),
        ("=AREAS(Td)", X::E(V)),
        ("=SUM(TdU)", X::E(Null)),
        ("=ISREF(Td)", X::B(false)),
        ("=CONCAT(Td)", X::T("101001000")),
        // Probe 1206zo: INDIRECT of a name that holds a 3-D reference is #REF! (not a reference).
        ("=SUM(INDIRECT(\"Td\"))", X::E(Ref)),
        ("=ISREF(INDIRECT(\"Td\"))", X::B(false)),
        ("=MODE(Sheet2:Sheet4!E1)", X::E(Ref)),
        ("=MODE.SNGL(Sheet2:Sheet4!E1:E2)", X::E(Ref)),
        ("=SUMX2MY2(Sheet2:Sheet4!E1,Sheet2:Sheet4!E2)", X::E(Ref)),
        ("=SUM(SORT(Sheet2:Sheet4!E1))", X::E(Ref)),
        ("=SUM(UNIQUE(Sheet2:Sheet4!E1))", X::E(Ref)),
        ("=SUM(FILTER(Sheet2:Sheet4!E1,TRUE))", X::E(V)),
        ("=NUMBERVALUE(Sheet2:Sheet4!E1)", X::E(Ref)),
        ("=LEN(Sheet2:Sheet4!E1)", X::E(Ref)),
        // A range operator applied to a 3-D range is #REF!, even inside COUNT.
        ("=COUNT(Sheet2:Sheet4!E1:E2:E3)", X::E(Ref)),
    ]);
}

/// Probe 1206zm rows that already match Excel: keep them.
#[test]
fn guards_three_d_reference_functions_that_accept_it() {
    use CellError::{Ref, Value as V};
    check(&[
        ("=SUM(Td)", X::N(1110.0)),
        ("=SUM(TdR)", X::N(6660.0)),
        ("=TdS", X::N(1110.0)),
        ("=COUNT(TdR)", X::N(9.0)),
        ("=STDEV.P(Sheet2:Sheet4!E1)", X::N(446.98993277254)),
        ("=VAR.P(Sheet2:Sheet4!E1)", X::N(199800.0)),
        ("=RANK.EQ(100,Sheet2:Sheet4!E1)", X::N(2.0)),
        ("=RANK.AVG(100,Sheet2:Sheet4!E1)", X::N(2.0)),
        ("=QUARTILE(Sheet2:Sheet4!E1:E3,1)", X::N(30.0)),
        ("=PERCENTILE.EXC(Sheet2:Sheet4!E1:E3,0.5)", X::N(200.0)),
        ("=GEOMEAN(Sheet2:Sheet4!E1)", X::N(100.0)),
        ("=HARMEAN(Sheet2:Sheet4!E1)", X::N(27.027027027027)),
        ("=AVEDEV(Sheet2:Sheet4!E1)", X::N(420.0)),
        ("=DEVSQ(Sheet2:Sheet4!E1)", X::N(599400.0)),
        ("=KURT(Sheet2:Sheet4!E1:E2)", X::N(1.64749489779751)),
        ("=SKEW(Sheet2:Sheet4!E1:E2)", X::N(1.55182911662272)),
        ("=MAXIFS(Sheet2:Sheet4!E1,Sheet2:Sheet4!E1,\">0\")", X::E(V)),
        ("=XOR(Sheet2:Sheet4!E1)", X::B(true)),
        ("=NPV(0.1,Sheet2:Sheet4!E1)", X::N(843.05033809166)),
        ("=TRIMMEAN(Sheet2:Sheet4!E1:E3,0.2)", X::N(740.0)),
        ("=PERCENTRANK(Sheet2:Sheet4!E1,100)", X::N(0.5)),
        ("=MAX(Sheet2:Sheet4!E1,5000)", X::N(5000.0)),
        ("=SUM(TAKE(Sheet2:Sheet4!E1:E3,1))", X::E(V)),
        ("=ROWS(VSTACK(Sheet2:Sheet4!E1:E2))", X::N(6.0)),
        ("=COLUMNS(HSTACK(Sheet2:Sheet4!E1:E2))", X::N(3.0)),
        ("=ROWS(HSTACK(Sheet2:Sheet4!E1:E2))", X::N(2.0)),
    ]);
}
