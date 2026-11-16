//! IFS and SWITCH return the number 0 for an omitted result argument, and COUNT counts the empty value
//! of an omitted IF branch, as Microsoft 365 Excel does (values measured in Excel).

use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

use crate::Calc;

struct T {
    wb: Workbook,
    calc: Calc,
}

impl T {
    fn new() -> T {
        T { wb: Workbook::new(), calc: Calc::new() }
    }
    fn set(&mut self, at: &str, input: &str) {
        let at = CellRef::parse(at).unwrap();
        self.wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(input)));
        self.calc.cells_changed(&mut self.wb, &[(0, at)]);
    }
    fn get(&self, at: &str) -> Value {
        self.wb.sheet(0).unwrap().value(CellRef::parse(at).unwrap())
    }
    fn eval(&mut self, formula: &str) -> Value {
        self.set("A1", formula);
        self.get("A1")
    }
}

#[test]
fn ifs_and_switch_join_an_omitted_result_as_zero() {
    let mut t = T::new();
    assert_eq!(t.eval(r#"=IFS(TRUE,)&"x""#), Value::from("0x"));
    assert_eq!(t.eval(r#"=SWITCH(1,1,)&"x""#), Value::from("0x"));
    assert_eq!(t.eval(r#"=SWITCH(2,1,"a",)&"x""#), Value::from("0x"));
    assert_eq!(t.eval(r#"="|"&SWITCH(2,1,5,)&"|""#), Value::from("|0|"));
}

#[test]
fn count_counts_an_omitted_if_branch() {
    let mut t = T::new();
    assert_eq!(t.eval("=COUNT(IF(TRUE,))"), Value::Number(1.0));
    assert_eq!(t.eval("=COUNTA(IF(TRUE,))"), Value::Number(1.0));
    assert_eq!(t.eval("=COUNT(Z99)"), Value::Number(0.0));
    assert_eq!(t.eval(r#"=COUNT("")"#), Value::Number(0.0));
}

#[test]
fn other_functions_keep_an_omitted_argument_empty() {
    let mut t = T::new();
    for f in [
        r#"=IF(TRUE,)&"x""#,
        r#"=CHOOSE(1,,"a")&"x""#,
        r#"=IFERROR(1/0,)&"x""#,
        r#"=IFNA(NA(),)&"x""#,
        r#"=LET(a,IF(TRUE,),a&"x")"#,
        r#"=TEXTJOIN("-",TRUE,IF(TRUE,),"x")"#,
    ] {
        assert_eq!(t.eval(f), Value::from("x"), "{f}");
    }
    assert_eq!(t.eval("=ISNUMBER(IF(TRUE,))"), Value::Bool(false));
    assert_eq!(t.eval(r#"=IF(TRUE,)="""#), Value::Bool(true));
    assert_eq!(t.eval("=IF(TRUE,)=0"), Value::Bool(true));
}
