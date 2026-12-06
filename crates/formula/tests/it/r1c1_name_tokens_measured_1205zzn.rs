//! A name that reads as an R1C1 reference (`c`, `R`, `rc`, `R2C3`) outside a LET/LAMBDA binding: Excel
//! won't open a workbook holding one. Measured one formula per file on Microsoft 365 Excel
//! (probes 1205zzn, 1205zzp, 1205zzq).

use gridcraft_formula::{grammar_violation, parse};

fn violation(f: &str) -> Option<String> {
    grammar_violation(&parse(f).unwrap_or_else(|e| panic!("{f} parses: {e:?}")))
}

/// Excel refused to open each of these files.
#[test]
fn unbound_r1c1_names_are_refused() {
    for f in ["c+1", "r", "C", "R+1", "rc", "RC", "r1c1", "R2C3", "LET(x,1,x+c)", "SUM(c)", "IFERROR(c,5)", "MAKEARRAY(2,1,LAMBDA(r,c))"] {
        assert!(violation(f).is_some(), "{f} should be refused");
    }
}

/// Excel opened each of these files.
#[test]
fn other_names_and_bound_parameters_are_kept() {
    for f in [
        "cc",
        "LET(c,1,c)",
        "MAKEARRAY(0,1,LAMBDA(r,c,r))",
        "MAKEARRAY(2,1,LAMBDA(r,r))",
        "MAP(P2:P3,LAMBDA(c,ROW(c)))",
        "MAP(P2:P3,LAMBDA(c,[d],ISOMITTED(d)))",
        "MAP(P2:P3,LAMBDA(c,MAP(c,LAMBDA(d,ROW(d)))))",
        "BYROW(P2:Q3,LAMBDA(r,COUNTA(r)))",
        // A row number outside 1..=1048576 makes it an ordinary name (probe 1205zzp).
        "R0C0",
        "R1048577C1",
        "LET(rc,1,rc)",
        "XFE1",
        "AAAA1",
        "TRUE1",
        "x1y",
        "a.b",
        "_x",
        "LET(c,1,c)+1",
        "Sheet1!cc",
    ] {
        assert_eq!(violation(f), None, "{f} should be kept");
    }
}
