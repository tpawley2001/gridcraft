//! LAMBDA optional parameters (`[y]`) and omitted arguments. Expected results were measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook (2026-11-30); no workbook
//! bytes are embedded.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 1);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

enum Expect {
    Bool(bool),
    Num(f64),
    Text(&'static str),
}

#[test]
fn lambda_optional_params_match_excel() {
    let rows: &[(&str, Expect)] = &[
        ("=LAMBDA(x,[y],ISOMITTED(y))(1)", Expect::Bool(true)),
        ("=LAMBDA(x,[y],ISOMITTED(y))(1,2)", Expect::Bool(false)),
        ("=LAMBDA(x,[y],ISOMITTED(y))(1,)", Expect::Bool(true)),
        ("=LAMBDA(x,[y],IF(ISOMITTED(y),x,x+y))(1,)", Expect::Num(1.0)),
        ("=LAMBDA(x,[y],IF(ISOMITTED(y),x,x+y))(1,5)", Expect::Num(6.0)),
        ("=LAMBDA(x,[y],y)(1)", Expect::Num(0.0)),
        ("=LAMBDA(x,[y],y+1)(1)", Expect::Num(1.0)),
        ("=LAMBDA(x,[y],y&\"a\")(1)", Expect::Text("a")),
        ("=LAMBDA(x,[y],ISBLANK(y))(1)", Expect::Bool(true)),
        ("=LAMBDA(x,[y],TYPE(y))(1)", Expect::Num(1.0)),
        ("=LAMBDA(x,[y],ISOMITTED(x))(,2)", Expect::Bool(true)),
        ("=LET(f,LAMBDA(x,[y],ISOMITTED(y)),f(1))", Expect::Bool(true)),
        ("=LET(f,LAMBDA(x,[y],ISOMITTED(y)),f(1,2))", Expect::Bool(false)),
        ("=LET(f,LAMBDA(x,[y],IF(ISOMITTED(y),x*10,x+y)),f(3)+f(3,4))", Expect::Num(37.0)),
    ];
    let mut bad = Vec::new();
    for (formula, want) in rows {
        let got = eval(formula);
        let ok = match (want, &got) {
            (Expect::Bool(b), Value::Bool(g)) => b == g,
            (Expect::Num(n), Value::Number(g)) => (n - g).abs() < 1e-12,
            (Expect::Text(t), Value::Text(g)) => **t == **g,
            _ => false,
        };
        if !ok {
            bad.push(format!("{formula}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
