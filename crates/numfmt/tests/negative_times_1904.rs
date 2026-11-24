//! Negative times in 1904 workbooks show as a signed duration; under 1900 they overflow.
//! From storytold/gridcraft#3362 by chamber074 (display part).

use gridcraft_core::{DateSystem, Value};
use gridcraft_numfmt::{NumberFormat, format_value};

fn show(code: &str, v: f64, sys: DateSystem) -> String {
    format_value(&Value::Number(v), &NumberFormat::parse(code), sys).text
}

#[test]
fn negative_time_only_sections_show_a_minus_in_1904() {
    assert_eq!(show("[h]:mm", -1.5, DateSystem::D1904), "-36:00");
    assert_eq!(show("h:mm", -0.25, DateSystem::D1904), "-6:00");
    assert_eq!(show("[mm]:ss", -1.0 / 1440.0, DateSystem::D1904), "-01:00");
}

#[test]
fn negative_times_still_overflow_in_1900() {
    assert_eq!(show("[h]:mm", -1.5, DateSystem::D1900), "########");
    assert_eq!(show("h:mm", -0.25, DateSystem::D1900), "########");
}

#[test]
fn controls_positive_values_and_an_own_negative_section() {
    assert_eq!(show("[h]:mm", 1.5, DateSystem::D1904), "36:00");
    assert_eq!(show("h:mm", 0.25, DateSystem::D1904), "6:00");
    assert_eq!(show("[h]:mm", 1.5, DateSystem::D1900), "36:00");
    assert_eq!(show("[h]:mm;\"neg\"", -1.5, DateSystem::D1904), "neg");
}
