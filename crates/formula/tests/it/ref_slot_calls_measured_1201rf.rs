//! A function call in a reference-only argument slot: Excel opens a workbook holding it only when the
//! function can return a reference. Measured one formula per file on Microsoft 365 Excel.

use gridcraft_formula::{grammar_violation, parse};

fn violation(f: &str) -> Option<String> {
    grammar_violation(&parse(f).unwrap_or_else(|e| panic!("{f} parses: {e:?}")))
}

/// Excel refused to open each of these files.
#[test]
fn non_reference_calls_in_reference_slots_are_refused() {
    for f in [
        "COUNTBLANK(TOROW(E1:E3,2))",
        "COUNTBLANK(TOCOL(E1:E3))",
        "COUNTBLANK(SORT(E1:E3))",
        "COUNTBLANK(VSTACK(E1:E3))",
        "COUNTIF(TOROW(E1:E3),1)",
        "COUNTIF(UNIQUE(E1:E3),1)",
        "SUMIF(FILTER(E1:E3,E1:E3<>\"\"),\">0\")",
        "RANK(1,SEQUENCE(3))",
        "COUNTIF(ABS(E1:E3),1)",
        "ROW(SEQUENCE(3))",
        "COUNTBLANK(IFERROR(E1:E3,0))",
        "COUNTBLANK(CHOOSECOLS(E1:E3,1))",
    ] {
        assert!(violation(f).is_some(), "{f} must be refused");
    }
}

/// Excel opened each of these files; the grammar's own reference functions stay allowed too.
#[test]
fn reference_returning_calls_stay_allowed() {
    for f in [
        "COUNTBLANK(TAKE(E1:E3,2))",
        "COUNTIF(XLOOKUP(1,E1:E3,E1:E3),1)",
        "COUNTBLANK(LET(r,E1:E3,r))",
        "COUNTBLANK(DROP(E1:E3,1))",
        "COUNTBLANK(TRIMRANGE(E1:E3))",
        "AREAS(ANCHORARRAY(B1))",
        "COUNTBLANK(E1:E3)",
        "COUNTIF(IF(A1,E1:E3,F1:F3),1)",
        "COUNTIF(CHOOSE(2,E1:E3,F1:F3),1)",
        "COUNTIF(INDEX(E1:F3,0,1),1)",
        "COUNTIF(INDIRECT(\"E1:E3\"),1)",
        "COUNTIF(OFFSET(E1,0,0,3),1)",
        "ROW(INDEX(E1:E3,2))",
        "COUNTIF(MYRANGEFN(E1:E3),1)",
    ] {
        assert_eq!(violation(f), None, "{f} must stay allowed");
    }
}

/// Calls outside reference-only slots are untouched.
#[test]
fn calls_elsewhere_are_untouched() {
    for f in ["SUM(UNIQUE(E1:E3))", "COUNTIF(E1:E3,ABS(-1))", "ROWS(SEQUENCE(3))", "SUMIF(E1:E3,\">0\",E1:E3)"] {
        assert_eq!(violation(f), None, "{f}");
    }
}
