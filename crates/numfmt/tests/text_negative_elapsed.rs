//! `TEXT()` of negative values with elapsed-time formats in the 1900 date system, against
//! Microsoft 365 Excel's answers: a section with an elapsed code plus other time codes is
//! `#VALUE!` for a negative value (only a lone elapsed code, as in `[h]`, keeps the minus sign).

use gridcraft_core::{DateSystem, Value};
use gridcraft_numfmt::text_function;

/// 2 h 3 min 4 s as a fraction of a day.
const SHORT: f64 = -7384.0 / 86400.0;
/// 3.14159 days (75:23:53.376); a workbook value, not pi.
const LONG: f64 = -314_159.0 / 100_000.0;

/// (value, format, Excel's result).
const CASES: &[(f64, &str, &str)] = &[
    (SHORT, "[h]:m:s.000", "#VALUE!"),
    (SHORT, "[m]:s.000", "#VALUE!"),
    (SHORT, "[s].000", "#VALUE!"),
    (SHORT, "[hh]:mm:ss.0", "#VALUE!"),
    (SHORT, "[mm]:ss.0", "#VALUE!"),
    (SHORT, "[ss].000", "#VALUE!"),
    (LONG, "[h]:m:s.000", "#VALUE!"),
    (LONG, "[m]:s.000", "#VALUE!"),
    (LONG, "[s].000", "#VALUE!"),
    (LONG, "[hh]:mm:ss.0", "#VALUE!"),
    (LONG, "[mm]:ss.0", "#VALUE!"),
    (LONG, "[ss].000", "#VALUE!"),
];

#[test]
fn negative_elapsed_times_with_other_time_codes_are_value_errors() {
    let mut bad = Vec::new();
    for &(v, code, want) in CASES {
        let got = text_function(&Value::Number(v), code, DateSystem::D1900).map_err(|e| e.to_string());
        if got.as_deref().unwrap_or_else(|e| e) != want {
            bad.push(format!("TEXT({v}, {code:?}): got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), CASES.len(), bad.join("\n"));
}

#[test]
fn negative_values_with_clock_and_date_formats_stay_errors() {
    for code in ["h:mm:ss", "yyyy-mm-dd", "[h]:mm d"] {
        let got = text_function(&Value::Number(SHORT), code, DateSystem::D1900);
        assert!(got.is_err(), "TEXT({SHORT}, {code:?}) should stay an error, got {got:?}");
    }
}
