//! TEXT() with a format whose only date/time code is one elapsed code ([h], [m], [s]) has no
//! calendar range and keeps the minus sign; an elapsed code combined with other time codes is
//! #VALUE! for negative values (1900 date system). Expected values measured from Excel's
//! CalculateFull results (synthetic probe workbook); no Excel-produced bytes are included here.
use gridcraft_core::{CellError, DateSystem, Value};
use gridcraft_numfmt::text_function;

const S: DateSystem = DateSystem::D1900;

fn t(v: f64, code: &str) -> Result<String, CellError> {
    text_function(&Value::Number(v), code, S)
}

#[test]
fn elapsed_only_formats_have_no_range_and_keep_the_sign() {
    let rows: [(f64, [&str; 3]); 8] = [
        (-0.5, ["-12", "-720", "-43200"]),
        (-0.0001, ["-0", "-0", "-9"]),
        (1e7, ["240000000", "14400000000", "864000000000"]),
        (2958465.5, ["71003172", "4260190320", "255611419200"]),
        (2958466.0, ["71003184", "4260191040", "255611462400"]),
        (1e12, ["24000000000000", "1440000000000000", "86400000000000000"]),
        (0.999999999, ["24", "1440", "86400"]),
        (-1e7, ["-240000000", "-14400000000", "-864000000000"]),
    ];
    for (v, want) in rows {
        for (code, w) in ["[h]", "[m]", "[s]"].iter().zip(want) {
            assert_eq!(t(v, code), Ok(w.to_string()), "TEXT({v},{code:?})");
        }
    }
    assert_eq!(t(1e10, "[ss]"), Ok("864000000000000".into()));
    assert_eq!(t(1e10, "[mm]"), Ok("14400000000000".into()));
    assert_eq!(t(1e7, "[s] \"s\""), Ok("864000000000 s".into()));
    assert_eq!(t(2958466.0, "[s] \"s\""), Ok("255611462400 s".into()));
}

#[test]
fn elapsed_with_other_time_codes_keeps_the_range() {
    for code in ["[h]:mm", "[mm]:ss", "[ss].00", "[h]:mm:ss.0"] {
        for v in [-0.5, -0.0001, 1e7, -1e7, 2958466.0, 1e12] {
            assert_eq!(t(v, code), Err(CellError::Value), "TEXT({v},{code:?})");
        }
    }
    assert_eq!(t(2958465.5, "[h]:mm"), Ok("71003172:00".into()));
    assert_eq!(t(2958465.5, "[mm]:ss"), Ok("4260190320:00".into()));
    assert_eq!(t(2958465.5, "[ss].00"), Ok("255611419200.00".into()));
    assert_eq!(t(2958465.5, "[h]:mm:ss.0"), Ok("71003172:00:00.0".into()));
    assert_eq!(t(0.999999999, "[h]:mm:ss.0"), Ok("24:00:00.0".into()));
}
