//! TEXT of a negative serial in a 1904-date-system workbook. Expected strings were measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook with the 1904 date
//! system (calcprobes1127d, 2026-11-27); no workbook bytes are embedded.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, DateSystem, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval_1904(formula: &str) -> Value {
    let mut wb = Workbook::new();
    wb.date_system = DateSystem::D1904;
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn text_of_negative_serial_in_1904_workbook_matches_excel() {
    let rows: &[(&str, &str)] = &[
        (r#"TEXT(-1.5,"h:mm")"#, "-12:00"),
        (r#"TEXT(-1.5,"h:mm AM/PM")"#, "-12:00 PM"),
        (r#"TEXT(-1.5,"mm:ss")"#, "-00:00"),
        (r#"TEXT(-1.5,"h:mm;@")"#, "-12:00"),
        (r#"TEXT(-1.5,"m/d/yyyy")"#, "-1/2/1904"),
        (r#"TEXT(-1.5,"m/d/yyyy h:mm")"#, "-1/2/1904 12:00"),
        (r#"TEXT(-1.5,"d")"#, "-2"),
        (r#"TEXT(-0.25,"h:mm")"#, "-6:00"),
        (r#"TEXT(-0.25,"h:mm AM/PM")"#, "-6:00 AM"),
        (r#"TEXT(-0.25,"mm:ss")"#, "-00:00"),
        (r#"TEXT(-0.25,"h:mm;@")"#, "-6:00"),
        (r#"TEXT(-0.25,"m/d/yyyy")"#, "-1/1/1904"),
        (r#"TEXT(-0.25,"m/d/yyyy h:mm")"#, "-1/1/1904 6:00"),
        (r#"TEXT(-0.25,"d")"#, "-1"),
        (r#"TEXT(-0.5,"h:mm")"#, "-12:00"),
        (r#"TEXT(-0.5,"h:mm AM/PM")"#, "-12:00 PM"),
        (r#"TEXT(-0.5,"mm:ss")"#, "-00:00"),
        (r#"TEXT(-0.5,"h:mm;@")"#, "-12:00"),
        (r#"TEXT(-0.5,"m/d/yyyy")"#, "-1/1/1904"),
        (r#"TEXT(-0.5,"m/d/yyyy h:mm")"#, "-1/1/1904 12:00"),
        (r#"TEXT(-0.5,"d")"#, "-1"),
        (r#"TEXT(-0.000694444444444444,"h:mm")"#, "-0:01"),
        (r#"TEXT(-0.000694444444444444,"h:mm AM/PM")"#, "-12:01 AM"),
        (r#"TEXT(-0.000694444444444444,"mm:ss")"#, "-01:00"),
        (r#"TEXT(-0.000694444444444444,"h:mm;@")"#, "-0:01"),
        (r#"TEXT(-0.000694444444444444,"m/d/yyyy")"#, "-1/1/1904"),
        (r#"TEXT(-0.000694444444444444,"m/d/yyyy h:mm")"#, "-1/1/1904 0:01"),
        (r#"TEXT(-0.000694444444444444,"d")"#, "-1"),
        (r#"TEXT(-1.000011574,"h:mm")"#, "-0:00"),
        (r#"TEXT(-1.000011574,"h:mm AM/PM")"#, "-12:00 AM"),
        (r#"TEXT(-1.000011574,"mm:ss")"#, "-00:01"),
        (r#"TEXT(-1.000011574,"h:mm;@")"#, "-0:00"),
        (r#"TEXT(-1.000011574,"m/d/yyyy")"#, "-1/2/1904"),
        (r#"TEXT(-1.000011574,"m/d/yyyy h:mm")"#, "-1/2/1904 0:00"),
        (r#"TEXT(-1.000011574,"d")"#, "-2"),
        (r#"TEXT(-36.75,"h:mm")"#, "-18:00"),
        (r#"TEXT(-36.75,"h:mm AM/PM")"#, "-6:00 PM"),
        (r#"TEXT(-36.75,"mm:ss")"#, "-00:00"),
        (r#"TEXT(-36.75,"h:mm;@")"#, "-18:00"),
        (r#"TEXT(-36.75,"m/d/yyyy")"#, "-2/6/1904"),
        (r#"TEXT(-36.75,"m/d/yyyy h:mm")"#, "-2/6/1904 18:00"),
        (r#"TEXT(-36.75,"d")"#, "-6"),
    ];
    let mut failures = Vec::new();
    for (formula, want) in rows {
        let got = eval_1904(formula);
        if got != Value::from(*want) {
            failures.push(format!("{formula}: expected {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{} mismatches:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn text_of_negative_serial_in_1900_workbook_stays_an_error() {
    // Control: in the default 1900 system a negative serial is not a valid date/time, so TEXT
    // with a date/time format keeps returning #VALUE! (unchanged behaviour).
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(r#"=TEXT(-1.5,"h:mm")"#)));
    Calc::new().recalc_all(&mut wb);
    assert!(matches!(wb.sheet(0).unwrap().value(at), Value::Error(_)));
}
