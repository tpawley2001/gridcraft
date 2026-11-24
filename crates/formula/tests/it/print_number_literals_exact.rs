//! A number literal read from a file prints back to exactly the same value, in A1 and R1C1. Behaviour from
//! storytold/gridcraft#4298 (denstu473): the short 15-digit spelling is used only when it is exact.

use gridcraft_core::CellRef;
use gridcraft_formula::{Expr, parse, print, print_r1c1};

#[test]
fn long_literals_print_back_to_the_same_value() {
    let at = CellRef::new(0, 0);
    for input in [
        "=1234567890123456",
        "=-1234567890123456",
        "=0.6666666666666666",
        "=0.30000000000000004",
        "=1.234567890123456E+3",
        "=A1+1234567890123456",
        "=9007199254740993+0.1234567890123456789",
    ] {
        let expr = parse(input).unwrap();
        let printed = print(&expr);
        let back = parse(&printed).unwrap_or_else(|e| panic!("{input} printed as {printed}: {e:?}"));
        assert_eq!(back, expr, "{input} printed as {printed}");
        // R1C1 spells the literals the same way (A1 seen from A1 is RC); `parse` reads A1 only.
        assert_eq!(print_r1c1(&expr, at), printed.replace("A1", "RC"), "{input} in R1C1");
    }
}

#[test]
fn exact_number_values_print_back_exactly() {
    for n in [1234567890123456.0, 0.30000000000000004, 2.0 / 3.0, 0.1 + 0.7, f64::MAX, -f64::MAX] {
        let printed = print(&Expr::Number(n));
        assert_eq!(printed.trim_start_matches('=').parse::<f64>().ok(), Some(n), "{n:?} printed as {printed}");
    }
}

#[test]
fn short_literals_keep_their_short_spelling() {
    for (input, want) in [("=0.3", "0.3"), ("=1E+15", "1E+15"), ("=123", "123"), ("=0.5", "0.5"), ("=A1*1.5", "A1*1.5")] {
        let printed = print(&parse(input).unwrap());
        assert_eq!(printed.trim_start_matches('='), want, "{input}");
    }
}
