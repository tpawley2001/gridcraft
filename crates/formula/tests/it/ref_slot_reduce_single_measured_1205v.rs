//! REDUCE and SINGLE in a reference-only argument slot: Microsoft 365 Excel opens a workbook holding
//! each "opens" formula and refuses (repair prompt) each "refused" one. Measured one formula per file.

use gridcraft_formula::{grammar_violation, parse};

fn violation(f: &str) -> Option<String> {
    grammar_violation(&parse(f).unwrap_or_else(|e| panic!("{f} parses: {e:?}")))
}

/// Excel opened each of these files.
#[test]
fn reduce_and_single_are_allowed_in_reference_slots() {
    for f in [
        "ROW(REDUCE(P2,{1},LAMBDA(a,b,OFFSET(a,1,0))))",
        "AREAS(REDUCE(P2,{1},LAMBDA(a,b,a)))",
        "SUM(OFFSET(REDUCE(P2,{1,2},LAMBDA(a,b,OFFSET(a,1,0))),0,0))",
        "CELL(\"row\",REDUCE(P2,{1},LAMBDA(a,b,OFFSET(a,1,0))))",
        "SUMIF(REDUCE(P2,{1},LAMBDA(a,b,a:P5)),\">15\")",
        "SUM(REDUCE(P2,{1},LAMBDA(a,b,a)):P4)",
        "ROW(SINGLE(P2:P5))",
    ] {
        assert_eq!(violation(f), None, "{f} must be allowed");
    }
}

/// Excel refused to open each of these files.
#[test]
fn other_calls_stay_refused_in_reference_slots() {
    for f in [
        "ROW(SCAN(P2,{1},LAMBDA(a,b,a)))",
        "ROW(BYROW(P2:P3,LAMBDA(a,a)))",
        "ROW(LOOKUP(20,P2:P5,P2:P5))",
        "ROW(VLOOKUP(20,P2:P5,1,0))",
        "ROW(HYPERLINK(\"#P3\"))",
        "ROW(XMATCH(20,P2:P5))",
        "ROW(SORTBY(P2:P3,P2:P3))",
        "ROW(IFNA(P3,0))",
        "AREAS(IFNA((P2,P5),0))",
        "SUMIF(IFNA(P2:P5,0),\">15\")",
        "ROW(IFERROR(P3,0))",
        "AREAS(IFERROR((P2,P5),0))",
        "SUMIF(IFERROR(P2:P5,0),\">15\")",
    ] {
        assert!(violation(f).is_some(), "{f} must be refused");
    }
}
