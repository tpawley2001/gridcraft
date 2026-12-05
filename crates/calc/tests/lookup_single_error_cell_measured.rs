//! Lookups whose lookup array / table is a one-cell reference holding an error are #N/A (the error is
//! just a non-matching element), while a plain error value still propagates; T of an array maps
//! element-wise. Measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook
//! (probe 1205zi). Each row is wrapped as IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f)); "E2" is
//! #DIV/0!, "E7" is #N/A. N1 holds =1/0. Formulas and values only; no workbook bytes.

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
fn lookups_over_one_error_cell_match_excel() {
    let rows: &[(&str, &str)] = &[
        ("XLOOKUP(1,1/0,{1})", "E2"),
        ("XLOOKUP(1,SEQUENCE(1)/0,{1})", "E7"),
        ("XLOOKUP(1,N1,{1})", "E7"),
        ("XLOOKUP(1,{1},1/0)", "E2"),
        ("XLOOKUP(1,{1},SEQUENCE(1)/0)", "E2"),
        ("XLOOKUP(1,{1},N1)", "E2"),
        ("XMATCH(1,1/0)", "E2"),
        ("XMATCH(1,SEQUENCE(1)/0)", "E7"),
        ("XMATCH(1,N1)", "E7"),
        ("MATCH(1,1/0,0)", "E2"),
        ("MATCH(1,SEQUENCE(1)/0,0)", "E7"),
        ("MATCH(1,N1,0)", "E7"),
        ("LOOKUP(1,1/0,{1})", "E2"),
        ("LOOKUP(1,SEQUENCE(1)/0,{1})", "E7"),
        ("LOOKUP(1,N1,{1})", "E7"),
        ("VLOOKUP(1,1/0,1,0)", "E2"),
        ("VLOOKUP(1,SEQUENCE(1)/0,1,0)", "E7"),
        ("VLOOKUP(1,N1,1,0)", "E7"),
        ("HLOOKUP(1,1/0,1,0)", "E2"),
        ("HLOOKUP(1,SEQUENCE(1)/0,1,0)", "E7"),
        ("HLOOKUP(1,N1,1,0)", "E7"),
        ("N(1/0)", "E2"),
        ("N(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("N(N1)", "E2"),
        ("T(1/0)", "E2"),
        ("T(SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("T(N1)", "E2"),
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
