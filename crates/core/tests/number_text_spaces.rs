//! Only plain spaces around the digits are dropped. A no-break space, a tab or a line break keeps
//! the text as text in typed entry, in arithmetic and in the Number Stored as Text check, as
//! observed in Excel, where `=A1*1` and `VALUE(A1)` give #VALUE! for these (storytold/gridcraft#3522).

use gridcraft_core::parse::{number_stored_as_text, parse_input, parse_number_text};
use gridcraft_core::{DateSystem, Value};

fn typed(s: &str) -> Value {
    parse_input(s, DateSystem::D1900).value
}

#[test]
fn only_plain_spaces_around_a_number_are_dropped() {
    for s in ["42817", "42817 ", " 42817", "  42817  "] {
        assert_eq!(typed(s), Value::number(42817.0), "{s:?}");
        assert_eq!(parse_number_text(s), Some(42817.0), "{s:?}");
        assert_eq!(number_stored_as_text(s), Some(42817.0), "{s:?}");
    }
    for s in ["42817\u{a0}", "\u{a0}42817", "\u{a0}42817\u{a0}", "42817\t", "42817\n", "1\u{a0}234"] {
        assert_eq!(typed(s), Value::text(s), "{s:?}");
        assert_eq!(parse_number_text(s), None, "{s:?}");
        assert_eq!(number_stored_as_text(s), None, "{s:?}");
    }
}
