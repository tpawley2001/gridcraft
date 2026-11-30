//! LET variables and LAMBDA parameters are local names, not defined names: a formula that uses them is not
//! recalculated after every edit (Excel's volatile functions are NOW, TODAY, RAND, RANDBETWEEN, RANDARRAY,
//! OFFSET, INDIRECT, CELL and INFO; LET and LAMBDA are not among them). Its real precedents are still found.

use gridcraft_calc::Calc;
use gridcraft_calc::eval::precedents;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn at(a1: &str) -> CellRef {
    CellRef::parse(a1).unwrap()
}

fn is_dynamic(formula: &str) -> bool {
    let e = gridcraft_formula::parse(formula).unwrap();
    precedents(&Workbook::new(), 0, &e).1
}

fn reads(formula: &str, a1: &str) -> bool {
    let e = gridcraft_formula::parse(formula).unwrap();
    let cell = at(a1);
    precedents(&Workbook::new(), 0, &e).0.iter().any(|a| a.sheet == 0 && a.range.contains(cell))
}

#[test]
fn local_names_are_not_dynamic() {
    let rows = [
        "=LET(x,A1,x*2)",
        "=LET(x,A1,y,x+1,y*10)",
        "=LET(X,A1,x*2)",
        "=MAKEARRAY(3,4,LAMBDA(r,c,r*c+B1))",
        "=SCAN(0,A1:A3,LAMBDA(a,v,a+v))",
        "=REDUCE(0,A1:A3,LAMBDA(a,v,a+v))",
        "=SUM(MAP(A1:A3,B1:B3,LAMBDA(a,b,a*b)))",
        "=BYROW(A1:B3,LAMBDA(r,MAX(r)))",
        "=LET(f,LAMBDA(x,x*2),f(f(A1)))",
        "=LAMBDA(x,x+1)(A1)",
        "=LAMBDA(x,[y],IF(ISOMITTED(y),x,x+y))(A1,)",
        "=LET(x,A1,LET(y,x,y+x))",
    ];
    let bad: Vec<&str> = rows.iter().copied().filter(|f| is_dynamic(f)).collect();
    assert!(bad.is_empty(), "marked dynamic (recalculated on every edit): {bad:?}");
}

#[test]
fn real_precedents_inside_let_and_lambda_are_kept() {
    assert!(reads("=LET(x,A1,x*2)", "A1"));
    assert!(reads("=MAKEARRAY(3,4,LAMBDA(r,c,r*c+B1))", "B1"));
    assert!(reads("=SCAN(0,A1:A3,LAMBDA(a,v,a+v))", "A2"));
    assert!(reads("=LET(f,LAMBDA(x,x+C5),f(1))", "C5"));
    // A local name as an operand of the range operator: the box isn't known without its value, so the
    // formula either stays dynamic (conservative) or reads the whole box.
    let f = "=LET(x,A1:A3,SUM(x:B5))";
    assert!(is_dynamic(f) || reads(f, "B4"), "{f} would miss an edit to B4");
    let f = "=MAP(A1,LAMBDA(r,SUM(r:C3)))";
    assert!(is_dynamic(f) || reads(f, "C2"), "{f} would miss an edit to C2");
}

#[test]
fn names_outside_their_scope_and_volatile_calls_stay_dynamic() {
    // A defined name, or a LET/LAMBDA name used outside the LET/LAMBDA that binds it.
    assert!(is_dynamic("=Rates*2"));
    assert!(is_dynamic("=LET(x,1,x)+x"));
    assert!(is_dynamic("=LET(x,x,x)"));
    assert!(is_dynamic("=LAMBDA(r,r)(1)+r"));
    assert!(is_dynamic("=LET(x,1,y,2,x)+y"));
    assert!(is_dynamic("=MyFn(1)"));
    // Volatile or reference-making calls inside LET/LAMBDA.
    assert!(is_dynamic("=LET(x,INDIRECT(\"A1\"),x)"));
    assert!(is_dynamic("=MAKEARRAY(2,2,LAMBDA(r,c,RAND()))"));
    assert!(is_dynamic("=LET(x,1,OFFSET(A1,x,0))"));
}

/// Through the engine: an edit to an unrelated cell doesn't recalculate a LAMBDA formula, and an edit
/// to its precedent still does (with the right value).
#[test]
fn unrelated_edits_leave_lambda_formulas_alone() {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    s.cells.set(at("A1"), Cell::value(Value::Number(2.0)));
    s.cells.set(at("B1"), Cell::formula(Formula::new("=SUM(MAKEARRAY(2,2,LAMBDA(r,c,r*c*A1)))")));
    s.cells.set(at("B2"), Cell::formula(Formula::new("=LET(x,A1,x*10)")));
    let mut calc = Calc::new();
    calc.recalc_all(&mut wb);
    assert_eq!(wb.sheet(0).unwrap().value(at("B1")), Value::Number(18.0));
    assert_eq!(wb.sheet(0).unwrap().value(at("B2")), Value::Number(20.0));

    wb.sheet_mut(0).unwrap().cells.set(at("Z9"), Cell::value(Value::Number(1.0)));
    let dirty = calc.cells_changed_dirty(&mut wb, &[(0, at("Z9"))]);
    assert!(!dirty.contains(&(0, at("B1"))), "an unrelated edit recalculated B1: {dirty:?}");
    assert!(!dirty.contains(&(0, at("B2"))), "an unrelated edit recalculated B2: {dirty:?}");

    wb.sheet_mut(0).unwrap().cells.set(at("A1"), Cell::value(Value::Number(3.0)));
    let dirty = calc.cells_changed_dirty(&mut wb, &[(0, at("A1"))]);
    assert!(dirty.contains(&(0, at("B1"))) && dirty.contains(&(0, at("B2"))), "{dirty:?}");
    assert_eq!(wb.sheet(0).unwrap().value(at("B1")), Value::Number(27.0));
    assert_eq!(wb.sheet(0).unwrap().value(at("B2")), Value::Number(30.0));
}
