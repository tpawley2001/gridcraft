//! Excel worksheet functions GridCraft doesn't evaluate, in a reference-only argument slot: Microsoft
//! 365 Excel refuses to open a workbook holding each "refused" formula and opens each "opens" one.
//! Measured one formula per file.

use gridcraft_formula::{grammar_violation, parse};

fn violation(f: &str) -> Option<String> {
    grammar_violation(&parse(f).unwrap_or_else(|e| panic!("{f} parses: {e:?}")))
}

/// Excel refused to open each of these files.
#[test]
fn unimplemented_value_functions_are_refused_in_reference_slots() {
    for f in [
        "ROW(FIELDVALUE(P3,\"x\"))",
        "ROW(_xlfn.FIELDVALUE(P3,\"x\"))",
        "ROW(STOCKHISTORY(\"MSFT\",P3))",
        "ROW(TRANSLATE(P3,\"en\",\"fr\"))",
        "ROW(DETECTLANGUAGE(P3))",
        "ROW(CALL(\"x\",\"y\",\"J\"))",
        "ROW(REGISTER.ID(\"x\",\"y\"))",
        "ROW(PY(0,1))",
        "AREAS(fieldvalue(P3,\"x\"))",
    ] {
        assert!(violation(f).is_some(), "{f} must be refused");
    }
}

/// Excel opened each of these files: a name it doesn't know may still be a reference.
#[test]
fn unknown_names_stay_allowed_in_reference_slots() {
    for f in ["ROW(NOSUCHFN(P3))", "ROW(_xlfn.NOSUCHFN(P3))", "ROW(COPILOT(P3))", "ROW(INDIRECT(\"P3\"))", "ROW(ANCHORARRAY(P3))"] {
        assert_eq!(violation(f), None, "{f} must be allowed");
    }
}
