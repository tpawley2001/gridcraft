//! DAVERAGE, DMAX, DMIN, DPRODUCT, DSTDEV, DSTDEVP, DVAR and DVARP return the error held in the field of any selected
//! record (as DSUM already does), as measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe
//! workbook. Records that are not selected never matter, and DCOUNT/DCOUNTA/DGET keep their own rules.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn num(v: f64) -> Cell {
    Cell::value(Value::Number(v))
}
fn txt(s: &str) -> Cell {
    Cell::value(Value::Text(s.into()))
}
fn f(s: &str) -> Cell {
    Cell::formula(Formula::new(s))
}

/// Database J1:M12 (Name, Dept, Age, Pay) as in the probe; criteria P1:P2 Dept=Sales, P5:P7 Dept=Sales|Ops,
/// P9:P10 Dept=Mkt, P13:P14 Age >30, P17:P18 Name=zed. The formula goes in A1.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    let rows: Vec<[Option<Cell>; 4]> = vec![
        [Some(txt("Name")), Some(txt("Dept")), Some(txt("Age")), Some(txt("Pay"))],
        [Some(txt("alice")), Some(txt("Ops")), Some(num(34.0)), Some(num(1000.0))],
        [Some(txt("Bob")), Some(txt("Eng")), Some(num(45.0)), Some(num(2000.0))],
        [Some(txt("ab")), Some(txt("ops")), Some(num(30.0)), Some(num(1500.0))],
        [Some(txt("a*b")), Some(txt("Eng")), Some(txt("30")), None],
        [None, Some(txt("Ops")), Some(num(52.0)), Some(num(1000.0))],
        [Some(txt("Abe")), Some(txt("Sales")), Some(num(28.0)), Some(f("=NA()"))],
        [Some(txt("carl")), Some(txt("Eng")), Some(num(41.0)), Some(txt("x"))],
        [Some(txt("alexander")), Some(txt("Ops")), Some(num(39.0)), Some(num(3000.0))],
        [Some(txt("b")), None, Some(num(30.0)), Some(num(500.0))],
        [Some(f("=\"\"")), Some(txt("Eng")), Some(num(60.0)), Some(num(700.0))],
        [Some(txt("zed")), Some(txt("Mkt")), Some(f("=1/0")), Some(num(800.0))],
    ];
    for (r, row) in rows.into_iter().enumerate() {
        for (c, cell) in row.into_iter().enumerate() {
            if let Some(cell) = cell {
                s.cells.set(CellRef::new(r as u32, 9 + c as u32), cell);
            }
        }
    }
    for (r, v) in [
        (0, "Dept"),
        (1, "Sales"),
        (4, "Dept"),
        (5, "Sales"),
        (6, "Ops"),
        (8, "Dept"),
        (9, "Mkt"),
        (12, "Age"),
        (13, ">30"),
        (16, "Name"),
        (17, "zed"),
    ] {
        s.cells.set(CellRef::new(r, 15), txt(v));
    }
    let at = CellRef::new(0, 0);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

const AGGREGATES: [&str; 8] = ["DAVERAGE", "DMAX", "DMIN", "DPRODUCT", "DSTDEV", "DSTDEVP", "DVAR", "DVARP"];

#[test]
fn an_error_in_a_selected_records_field_propagates() {
    for func in AGGREGATES {
        // Only record Abe (Pay #N/A) is selected.
        assert_eq!(eval(&format!("={func}($J$1:$M$12,4,$P$1:$P$2)")), Value::Error(CellError::NA), "{func} Sales");
        // Abe plus the Ops records (numbers): the error still wins.
        assert_eq!(eval(&format!("={func}($J$1:$M$12,4,$P$5:$P$7)")), Value::Error(CellError::NA), "{func} Sales|Ops");
        // Only zed (Age #DIV/0!) is selected, by Dept and by Name.
        assert_eq!(eval(&format!("={func}($J$1:$M$12,\"Age\",$P$9:$P$10)")), Value::Error(CellError::Div0), "{func} Mkt");
        assert_eq!(eval(&format!("={func}($J$1:$M$12,\"Age\",$P$17:$P$18)")), Value::Error(CellError::Div0), "{func} zed");
    }
}

#[test]
fn unselected_errors_do_not_matter() {
    let close = |v: Value, want: f64, what: &str| match v {
        Value::Number(n) => assert!((n - want).abs() <= want.abs() * 1e-12, "{what}: {n} vs {want}"),
        other => panic!("{what}: {other:?}"),
    };
    // zed's Pay (800) is fine; the #N/A and #DIV/0! records are not selected.
    for func in ["DAVERAGE", "DMAX", "DMIN", "DPRODUCT"] {
        close(eval(&format!("={func}($J$1:$M$12,4,$P$9:$P$10)")), 800.0, func);
    }
    assert_eq!(eval("=DSTDEV($J$1:$M$12,4,$P$9:$P$10)"), Value::Error(CellError::Div0));
    // Age >30 selects alice, Bob, (row 6), carl, alexander and the "" name row: zed's #DIV/0! is not >30.
    close(eval("=DAVERAGE($J$1:$M$12,\"Age\",$P$13:$P$14)"), 45.166666666666664, "DAVERAGE Age");
    close(eval("=DMAX($J$1:$M$12,\"Age\",$P$13:$P$14)"), 60.0, "DMAX Age");
    close(eval("=DMIN($J$1:$M$12,\"Age\",$P$13:$P$14)"), 34.0, "DMIN Age");
    close(eval("=DPRODUCT($J$1:$M$12,\"Age\",$P$13:$P$14)"), 7632986400.0, "DPRODUCT Age");
    close(eval("=DSTDEV($J$1:$M$12,\"Age\",$P$13:$P$14)"), 9.453394452082637, "DSTDEV Age");
}

#[test]
fn counting_functions_keep_their_rules() {
    assert_eq!(eval("=DCOUNT($J$1:$M$12,4,$P$1:$P$2)"), Value::Number(0.0));
    assert_eq!(eval("=DCOUNTA($J$1:$M$12,4,$P$1:$P$2)"), Value::Number(1.0));
    assert_eq!(eval("=DCOUNT($J$1:$M$12,4,$P$5:$P$7)"), Value::Number(4.0));
    assert_eq!(eval("=DCOUNTA($J$1:$M$12,4,$P$5:$P$7)"), Value::Number(5.0));
    assert_eq!(eval("=DGET($J$1:$M$12,4,$P$1:$P$2)"), Value::Error(CellError::NA));
    assert_eq!(eval("=DGET($J$1:$M$12,4,$P$5:$P$7)"), Value::Error(CellError::Num));
}
