//! The formula grammar's list of built-in functions stays in step with the evaluator: a built-in that
//! can't return a reference is refused in a reference-only argument, a name that isn't built in is not.

use gridcraft_formula::{grammar_violation, parse};

const REFERENCE_RETURNING: &[&str] = &[
    "CHOOSE",
    "IF",
    "IFS",
    "SWITCH",
    "INDEX",
    "INDIRECT",
    "OFFSET",
    "TAKE",
    "DROP",
    "XLOOKUP",
    "LET",
    "LAMBDA",
    "TRIMRANGE",
    "ANCHORARRAY",
    "REDUCE",
    "SINGLE",
];

#[test]
fn every_builtin_is_classified() {
    let names = gridcraft_functions::all().iter().map(|s| s.name).chain(gridcraft_calc::SPECIAL_FUNCTIONS.iter().copied());
    for name in names.filter(|n| !REFERENCE_RETURNING.contains(n)) {
        let f = format!("COUNTBLANK({name}(1))");
        let e = parse(&f).unwrap_or_else(|e| panic!("{f} parses: {e:?}"));
        assert!(grammar_violation(&e).is_some(), "{f} must be refused");
    }
    let e = parse("COUNTBLANK(NOTABUILTIN(1))").expect("parses");
    assert!(!gridcraft_calc::is_known_function("NOTABUILTIN"));
    assert_eq!(grammar_violation(&e), None);
}
