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

fn eval_zs2(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 20), Cell::value(Value::Text("h".into())));
    for (r, v) in [3.0, 1.0, 2.0].into_iter().enumerate() {
        sheet.cells.set(CellRef::new(u32::try_from(r).unwrap() + 1, 20), Cell::value(Value::Number(v)));
    }
    sheet.cells.set(CellRef::new(0, 22), Cell::value(Value::Text("h".into())));
    sheet.cells.set(CellRef::new(1, 22), Cell::value(Value::Text(">1".into())));
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

/// Probe 1205zs2 (U1:U4 = h,3,1,2; criteria W1:W2 = h,">1"): a computed array as the database (an IF with an
/// array condition gives values, not a reference) lifts over it, one #VALUE! per element; the range is the control.
#[test]
fn database_given_a_computed_array_lifts_with_value_errors() {
    let rows: &[(&str, &str)] = &[
        ("DSUM(IF(SEQUENCE(1),U1:U2),\"h\",W1:W2)", "{#VALUE!;#VALUE!}"),
        ("DSUM(IF(SEQUENCE(4),U1:U4),\"h\",W1:W2)", "{#VALUE!;#VALUE!;#VALUE!;#VALUE!}"),
        ("DSUM(U1:U4,\"h\",W1:W2)", "{5}"),
        ("DCOUNT(IF(SEQUENCE(1),U1:U2),1,W1:W2)", "{#VALUE!;#VALUE!}"),
        ("DCOUNT(IF(SEQUENCE(4),U1:U4),1,W1:W2)", "{#VALUE!;#VALUE!;#VALUE!;#VALUE!}"),
        ("DCOUNT(U1:U4,1,W1:W2)", "{2}"),
        ("DGET(IF(SEQUENCE(1),U1:U2),1,W1:W2)", "{#VALUE!;#VALUE!}"),
        ("DGET(IF(SEQUENCE(4),U1:U4),1,W1:W2)", "{#VALUE!;#VALUE!;#VALUE!;#VALUE!}"),
        ("DGET(U1:U4,1,W1:W2)", "E6"),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval_zs2(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
