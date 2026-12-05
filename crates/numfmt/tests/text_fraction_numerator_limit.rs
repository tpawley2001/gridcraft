//! TEXT() with a fraction section that has no whole-number part is #VALUE! once the numerator
//! passes 32767 (fixed denominator) or reaches 2147483647 (approximated denominator). Expected
//! values measured from Excel's CalculateFull results (synthetic probe workbook); no
//! Excel-produced bytes are included here.
use gridcraft_core::{CellError, DateSystem, Value};
use gridcraft_numfmt::text_function;

fn t(v: f64, code: &str) -> Result<String, CellError> {
    text_function(&Value::Number(v), code, DateSystem::D1900)
}

#[test]
fn fixed_denominator_numerator_up_to_32767() {
    let ok: [(f64, &str, &str); 6] = [
        (327.67, "0/100", "32767/100"),
        (3276.7, "0/10", "32767/10"),
        (32767.0, "0/1", "32767/1"),
        (10000.0, "0/3", "30000/3"),
        (0.004, "0/100", "0/100"),
        (99.99, "0/100", "9999/100"),
    ];
    for (v, code, want) in ok {
        assert_eq!(t(v, code), Ok(want.to_string()), "TEXT({v},{code:?})");
    }
}

#[test]
fn fixed_denominator_numerator_past_32767_is_value_error() {
    let bad: [(f64, &str); 12] = [
        (327.68, "0/100"),
        (655.354, "0/100"),
        (-655.35, "0/100"),
        (999.99, "0/100"),
        (3276.8, "0/10"),
        (-6553.5, "0/10"),
        (32768.0, "0/1"),
        (-65535.0, "0/1"),
        (65535.6, "0/1"),
        (21845.0, "0/3"),
        (40000.0, "0/3"),
        (99.99, "?/1000"),
    ];
    for (v, code) in bad {
        assert_eq!(t(v, code), Err(CellError::Value), "TEXT({v},{code:?})");
    }
}

#[test]
fn approximated_denominator_limit() {
    assert_eq!(t(1e9, "?/?"), Ok("1000000000/1".into()));
    assert_eq!(t(65536.0, "?/?"), Ok("65536/1".into()));
    assert_eq!(t(65536.5, "??/??"), Ok("131073/2 ".into()));
    assert_eq!(t(-65536.5, "??/??"), Ok("-131073/2 ".into()));
    for v in [2147483647.0, 2147483648.0, 4294967295.0, 1e10, -2147483648.0] {
        assert_eq!(t(v, "?/?"), Err(CellError::Value), "TEXT({v},\"?/?\")");
    }
    assert_eq!(t(2147483647.5, "??/??"), Err(CellError::Value));
}

#[test]
fn whole_part_sections_are_not_limited() {
    assert_eq!(t(1e15, "# 0/100"), Ok("1000000000000000 0/100".into()));
    assert_eq!(t(65536.5, "# 0/100"), Ok("65536 50/100".into()));
    assert_eq!(t(-1e10, "# 0/100"), Ok("-10000000000 0/100".into()));
}
