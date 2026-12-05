//! MAP/BYROW/BYCOL/SCAN/REDUCE whose array argument is one plain error value (not an array, not a
//! reference) return that error without calling the LAMBDA; a 1x1 array or a single-cell reference
//! holding an error still runs the LAMBDA. Measured in Microsoft 365 Excel (en-US, CalculateFull) on
//! a synthetic probe workbook (probe 1205u). Each row is wrapped as
//! IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f)); "E2" is #DIV/0!. N1 holds =1/0.
//! Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 13), Cell::formula(Formula::new("=1/0")));
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn lambda_helpers_of_a_plain_error_value_match_excel() {
    let rows: &[(&str, &str)] = &[
        ("MAP(1/0,LAMBDA(x,1))", "E2"),
        ("MAP(SEQUENCE(1)/0,LAMBDA(x,1))", "{1}"),
        ("MAP(N1,LAMBDA(x,ISERROR(x)))", "{TRUE}"),
        ("MAP(1/0,LAMBDA(x,ISERROR(x)))", "E2"),
        ("MAP(SEQUENCE(1)/0,LAMBDA(x,ISERROR(x)))", "{TRUE}"),
        ("BYROW(N1,LAMBDA(r,1))", "{1}"),
        ("BYROW(1/0,LAMBDA(r,1))", "E2"),
        ("BYROW(SEQUENCE(1)/0,LAMBDA(r,1))", "{1}"),
        ("BYCOL(N1,LAMBDA(r,ROWS(r)))", "{1}"),
        ("BYCOL(1/0,LAMBDA(r,ROWS(r)))", "E2"),
        ("BYCOL(SEQUENCE(1)/0,LAMBDA(r,ROWS(r)))", "{1}"),
        ("SCAN(0,N1,LAMBDA(a,x,1))", "{1}"),
        ("SCAN(0,1/0,LAMBDA(a,x,1))", "E2"),
        ("SCAN(0,SEQUENCE(1)/0,LAMBDA(a,x,1))", "{1}"),
        ("REDUCE(0,N1,LAMBDA(a,x,a+1))", "{1}"),
        ("REDUCE(0,1/0,LAMBDA(a,x,a+1))", "E2"),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
