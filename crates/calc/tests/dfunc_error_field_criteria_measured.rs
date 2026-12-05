//! Database functions given an error as the field or criteria argument. Measured in Microsoft 365
//! Excel (en-US, CalculateFull) on a synthetic probe workbook (probes 1205zl/1205zm). Each row is wrapped as
//! IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f)); "E2" #DIV/0!, "E3" #VALUE!.
//! Fixture: R1 "Fld", R2 =1/0, R3 3; S1 "Fld", S2 ">0"; N1 =1/0. Formulas and values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 13), Cell::formula(Formula::new("=1/0")));
    sheet.cells.set(CellRef::new(0, 17), Cell::value(Value::Text("Fld".into())));
    sheet.cells.set(CellRef::new(1, 17), Cell::formula(Formula::new("=1/0")));
    sheet.cells.set(CellRef::new(2, 17), Cell::value(Value::Number(3.0)));
    sheet.cells.set(CellRef::new(0, 18), Cell::value(Value::Text("Fld".into())));
    sheet.cells.set(CellRef::new(1, 18), Cell::value(Value::Text(">0".into())));
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn database_functions_with_an_error_field_or_criteria_match_excel() {
    let rows: &[(&str, &str)] = &[
        ("DSUM(R1:R3,1,1/0)", "E2"),
        ("DSUM(R1:R3,1,SEQUENCE(1)/0)", "{#DIV/0!}"),
        ("DSUM(R1:R3,1,N1)", "E3"),
        ("DSUM(R1:R3,1/0,S1:S2)", "E2"),
        ("DSUM(R1:R3,SEQUENCE(1)/0,S1:S2)", "{#DIV/0!}"),
        ("DSUM(R1:R3,N1,S1:S2)", "E3"),
        ("DCOUNT(R1:R3,1,S1:S2)", "{1}"),
        ("DCOUNTA(R1:R3,1/0,S1:S2)", "E2"),
        ("DCOUNTA(R1:R3,SEQUENCE(1)/0,S1:S2)", "{#DIV/0!}"),
        ("DCOUNTA(R1:R3,N1,S1:S2)", "E3"),
        ("DSUM(R1:R3,1,{2})", "{#VALUE!}"),
        ("DSUM(R1:R3,1,SEQUENCE(1)*2)", "{#VALUE!}"),
        ("DSUM(R1:R3,{2},S1:S2)", "{#VALUE!}"),
        ("DSUM(R1:R3,SEQUENCE(1)*2,S1:S2)", "{#VALUE!}"),
        ("DCOUNTA(R1:R3,{2},S1:S2)", "{#VALUE!}"),
        ("DCOUNTA(R1:R3,SEQUENCE(1)*2,S1:S2)", "{#VALUE!}"),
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
