//! Number literals as Excel takes them. Behaviour from storytold/gridcraft#2957 (MarekSpodBiedry) and #2781
//! (Harrison-Booth), measured in Excel by their authors.

use gridcraft_formula::lexer::{Tok, tokenize};
use gridcraft_formula::{Expr, parse, print};

/// Excel takes a literal only if it is 0 or between 1E-309 and 9.99999999999999E+307; `=1E+308` written to a
/// file makes Excel refuse the file.
#[test]
fn number_literals_follow_excel_limits() {
    for ok in ["9.99999999999999E+307", "1E-307", "0", "0E-400", "0.000"] {
        assert!(tokenize(ok).is_ok(), "{ok}");
    }
    for bad in ["1E+308", "1.79E+308", "10E+307", "0.1E+309", "1E-310", "5E-310", "9.9E-310", "1E-320", "1E-400"] {
        assert!(tokenize(bad).is_err(), "{bad}");
        assert!(parse(&format!("={bad}")).is_err(), "={bad}");
    }
    assert!(parse("=-1E+308").is_err(), "the minus sign does not hide the literal");
    assert!(parse("=1E+307*10").is_ok(), "run-time results are not limited");
    for zero in ["1E-309", "0.01E-307", "100E-311", "1E-308"] {
        let toks = tokenize(zero).unwrap_or_else(|e| panic!("{zero}: {e:?}"));
        assert!(toks.iter().any(|t| t.tok == Tok::Number(0.0)), "{zero} reads as 0");
    }
}

#[test]
fn accepted_literals_at_the_limits_round_trip() {
    for src in ["=9.999999999999996E+307", "=2.2250738585072014E-308"] {
        let e = parse(src).unwrap();
        let printed = print(&e);
        let back = parse(&printed).unwrap_or_else(|err| panic!("{printed}: {err:?}"));
        assert_eq!(e, back, "{src} printed as {printed}");
    }
}

/// A number from another source (not a typed literal) still prints as a finite value.
#[test]
fn number_near_f64_max_prints_exactly() {
    for n in [f64::MAX, -f64::MAX] {
        let printed = print(&Expr::Number(n));
        assert_eq!(printed.trim_start_matches('=').parse::<f64>().ok(), Some(n), "{printed}");
    }
}

/// Formulas read from a file keep every digit of their literals; only typed entry cuts to 15 digits.
#[test]
fn file_formulas_keep_every_digit() {
    assert_eq!(parse("=0.1234567890123456789"), Ok(Expr::Number(0.12345678901234568)));
    assert_eq!(parse("=0.30000000000000004"), Ok(Expr::Number(0.30000000000000004)));
    assert_eq!(parse("=12345678901234567890"), Ok(Expr::Number(12345678901234567890.0)));
}
