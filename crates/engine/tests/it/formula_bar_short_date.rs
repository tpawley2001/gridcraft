//! The formula bar and the cell editor show a date the system's way, whatever the cell's number format: the short date
//! (en-US `m/d/yyyy`), the time with seconds when there is one, the time alone under 1, as Excel. Committing that text
//! unchanged keeps the value. From storytold/gridcraft#3523 by quantforge-br.

use gridcraft_core::{CellRef, Value};
use gridcraft_engine::Session;
use serde_json::json;

fn s() -> Session {
    let mut s = Session::new();
    s.new_workbook();
    s
}

fn v(s: &Session, a1: &str) -> Value {
    s.doc().unwrap().wb.active().unwrap().value(CellRef::parse(a1).unwrap())
}

#[test]
fn editing_a_date_cell_shows_the_short_date_not_the_cell_format() {
    let mut s = s();
    let cases: [(f64, &str, &str); 12] = [
        // (value, cell format, editor text). 46085 = 2026-03-04, 46266 = 2026-09-01.
        (46085.0, "yyyy-mm-dd", "3/4/2026"),
        (46266.0, r"[$-40C]mmmm\-yy;@", "9/1/2026"),
        (46266.0, "mmmm-yy", "9/1/2026"),
        // `1-Sep` would read back as September 1 of the current year, not of 2026.
        (46266.0, "d-mmm", "9/1/2026"),
        (46085.0, "dddd, mmmm d", "3/4/2026"),
        (46266.5625, "m/d/yyyy h:mm", "9/1/2026 1:30:00 PM"),
        (46266.5625, "m/d/yyyy", "9/1/2026 1:30:00 PM"),
        // A time alone stays a time, with its minutes ("9 AM" would lose them).
        (0.4, "h AM/PM", "9:36:00 AM"),
        // A duration past a day is a date and a time, as in Excel.
        (1.5, "[h]:mm", "1/1/1900 12:00:00 PM"),
        // Fractions of a second would be lost: the serial.
        (46290.123456789, "m/d/yyyy", "46290.123456789"),
        // A negative number is no date.
        (-1.25, "m/d/yyyy", "-1.25"),
        // Plain numbers are untouched.
        (42.0, "General", "42"),
    ];
    for (i, (n, code, _)) in cases.iter().enumerate() {
        let a = format!("A{}", i + 1);
        s.execute("range.setValues", json!({"range": a, "values": [[n]]})).unwrap();
        s.execute("home.numberFormat", json!({"range": a, "code": code})).unwrap();
    }
    for (i, (n, code, want)) in cases.iter().enumerate() {
        let a = format!("A{}", i + 1);
        let text = {
            let d = s.doc().unwrap();
            gridcraft_engine::display::edit_text(&d.wb, d.wb.active().unwrap(), CellRef::parse(&a).unwrap())
        };
        assert_eq!(text, *want, "{code}");
        s.execute("cell.set", json!({"cell": a, "input": text})).unwrap();
        assert_eq!(v(&s, &a), Value::Number(*n), "{code}: committing the editor text unchanged keeps the value");
    }
}
