//! The range operator `:` between a function call that can't return a reference and a reference: Microsoft 365
//! Excel refuses to open a workbook holding such a cell formula, so entry refuses it. Measured one formula
//! (`ROWS(<x>:N6)`) per file in Excel 365; no Excel-produced bytes are included.

use gridcraft_formula::{grammar_violation, parse};

fn violation(f: &str) -> Option<String> {
    grammar_violation(&parse(f).unwrap_or_else(|e| panic!("{f} parses: {e:?}")))
}

/// Excel refused to open each of these files.
const REFUSED: &[&str] = &[
    "CHOOSEROWS(N1:O6,2)",
    "CHOOSEROWS(N1:O6,-1)",
    "CHOOSEROWS(N1:O6,2,3)",
    "CHOOSEROWS(N2,1)",
    "CHOOSECOLS(N1:O6,2)",
    "CHOOSECOLS(N1:O6,-2)",
    "TOCOL(N2)",
    "TOCOL(N1:N6)",
    "TOCOL(N1:O2)",
    "TOROW(N2:O2)",
    "VSTACK(N2)",
    "VSTACK(N2:N4)",
    "HSTACK(N2:O2)",
    "EXPAND(N2:N3,2)",
    "EXPAND(N2,1,1)",
    "FILTER(N2:N3,TRUE)",
    "SORT(N2)",
    "SORTBY(N2,1)",
    "UNIQUE(N2)",
    "IFERROR(N2,0)",
    "IFNA(N2,0)",
    "LOOKUP(1,N1:N3,N1:N3)",
    "HLOOKUP(1,N2:O2,1)",
    "VLOOKUP(1,N1:O6,1,0)",
    "MAP(N2,LAMBDA(x,x))",
    "TRANSPOSE(N2)",
    "WRAPROWS(N2,1)",
    "MIN(N2:N3):N4",
];

/// Excel opened each of these files.
const ALLOWED: &[&str] = &[
    "TRIMRANGE(N1:N9)",
    "IFS(TRUE,N2)",
    "SWITCH(1,1,N2)",
    "IF(TRUE,N2)",
    "CHOOSE(2,N1,N2)",
    "LET(a,N2,a)",
    "LAMBDA(x,x)(N2)",
    "OFFSET(N1,1,0)",
    "INDIRECT(\"N2\")",
    "XLOOKUP(1,N1:N3,N1:N3)",
    "SINGLE(N2:N4)",
    "TAKE(DROP(N1:N6,1),2)",
    "DROP(TAKE(N1:N6,3),1)",
    "INDEX(TAKE(N1:O6,3),2,2)",
    "TAKE(INDEX(N1:O6,0,1),-2)",
];

#[test]
fn range_operator_next_to_a_non_reference_call_is_refused() {
    let missed: Vec<String> = REFUSED.iter().map(|x| format!("ROWS({x}:N6)")).filter(|f| violation(f).is_none()).collect();
    assert!(missed.is_empty(), "Excel can't open a file holding these; entry must refuse them:\n{}", missed.join("\n"));
}

#[test]
fn range_operator_between_references_stays_allowed() {
    let refused: Vec<String> = ALLOWED
        .iter()
        .map(|x| format!("ROWS({x}:N6)"))
        .chain(
            ["SUM(A1:B3)", "COUNTIF($D$1:INDEX($D:$D,ROW(D1)),D1)", "SUM(N6:TAKE(N1:N6,-1))", "SUM((A1):B2)", "SUM(A1:B2:C3)", "SUM(A1.:.B5)"]
                .map(String::from),
        )
        .filter(|f| violation(f).is_some())
        .collect();
    assert!(refused.is_empty(), "Excel opens files holding these; entry must accept them:\n{}", refused.join("\n"));
}

/// The union, intersection and trim-range operators need references on both sides too (measured the same way,
/// one formula per file): Excel refused the first list and opened the second.
#[test]
fn union_intersection_and_trim_next_to_a_non_reference_call_are_refused() {
    let refused = [
        "SUM((CHOOSEROWS(N1:N6,2),N1))",
        "SUM((N1,TOCOL(N2)))",
        "SUM((MIN(N1:N2),N1))",
        "SUM(TOCOL(N1:N6) N1:N6)",
        "SUM(N1:N6 IFERROR(N2,0))",
        "SUM(N1:N6 SORT(N1:N6))",
        "ISREF(TOCOL(N1:N6).:.N6)",
    ];
    let missed: Vec<&str> = refused.into_iter().filter(|f| violation(f).is_none()).collect();
    assert!(missed.is_empty(), "Excel can't open a file holding these; entry must refuse them:\n{}", missed.join("\n"));
    let allowed =
        ["SUM((TAKE(N1:N6,2),N1))", "SUM(TAKE(N1:N6,2) N1:N6)", "SUM((IF(TRUE,N1),N2))", "SUM(@TOCOL(N1:N6))", "SUM((A1,B2))", "SUM(A1:B3 B1:B3)"];
    let refused: Vec<&str> = allowed.into_iter().filter(|f| violation(f).is_some()).collect();
    assert!(refused.is_empty(), "Excel opens files holding these; entry must accept them:\n{}", refused.join("\n"));
}
