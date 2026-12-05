//! IRR/LINEST/LOGEST/TREND/GROWTH with an error among the known values are #VALUE!. Measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe
//! workbooks (probes 1205zj/1205zk). Each row is wrapped as IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f));
//! "E2" #DIV/0!, "E3" #VALUE!, "E6" #NUM!, "E7" #N/A. N1 =1/0, N2:N4 -100/60/70, N5 =NA(), P1:P4 1..4.
//! Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 13), Cell::formula(Formula::new("=1/0")));
    for (r, v) in [(1, -100.0), (2, 60.0), (3, 70.0)] {
        sheet.cells.set(CellRef::new(r, 13), Cell::value(Value::Number(v)));
    }
    sheet.cells.set(CellRef::new(4, 13), Cell::formula(Formula::new("=NA()")));
    for r in 0..4 {
        sheet.cells.set(CellRef::new(r, 15), Cell::value(Value::Number(f64::from(r + 1))));
    }
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn irr_and_regressions_with_an_error_value_match_excel() {
    let rows: &[(&str, &str)] = &[
        ("IRR(N1:N4)", "E3"),
        ("IRR(N2:N5)", "E3"),
        ("NPV(0.1,N1:N4)", "E2"),
        ("MIRR(N1:N4,0.1,0.1)", "E2"),
        ("XIRR(N1:N4,P1:P4)", "E2"),
        ("GROWTH(N1:N4)", "E3"),
        ("GROWTH(N2:N5)", "E6"),
        ("GROWTH(P1:P4,N1:N4)", "E3"),
        ("LINEST(N1:N4)", "E3"),
        ("LINEST(P1:P4,N1:N4)", "E3"),
        ("LINEST(N2:N5)", "E3"),
        ("LOGEST(N1:N4)", "E3"),
        ("LOGEST(N1)", "E3"),
        ("TREND(N1:N4)", "E3"),
        ("TREND(N1)", "E3"),
        ("TREND(SEQUENCE(1)/0)", "E3"),
        ("IRR(1/0)", "E2"),
        ("IRR(SEQUENCE(1)/0)", "E3"),
        ("IRR(N1)", "E3"),
        ("MIRR(1/0,0.1,0.1)", "E2"),
        ("MIRR(SEQUENCE(1)/0,0.1,0.1)", "E2"),
        ("MIRR(N1,0.1,0.1)", "E2"),
        ("GROWTH(1/0)", "E2"),
        ("GROWTH(SEQUENCE(1)/0)", "E3"),
        ("GROWTH(N1)", "E3"),
        ("LINEST(1/0)", "E2"),
        ("LINEST(SEQUENCE(1)/0)", "E3"),
        ("LINEST(N1)", "E3"),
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
