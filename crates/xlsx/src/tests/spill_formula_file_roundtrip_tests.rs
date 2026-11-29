//! Spill references inside an intersection or range (`_xlfn.ANCHORARRAY(M1) M2`) and ANCHORARRAY
//! over an expression survive reading and saving an .xlsx unchanged. Files have no `#` operator,
//! so text with one must never reach `<f>`.

use crate::fmla::{from_file, to_file};
use gridcraft_model::Formula;

fn round_trip(file: &str) -> String {
    to_file(&Formula::new(&from_file(file)))
}

#[test]
fn spill_ref_in_intersection_or_range_round_trips() {
    for f in [
        "_xlfn.ANCHORARRAY(M1) M2",
        "_xlfn.ANCHORARRAY(Sheet1!M1) M2",
        "_xlfn.ANCHORARRAY(M1) 1:2",
        "SUM(_xlfn.ANCHORARRAY(M1) M2:M9)",
        "M2 _xlfn.ANCHORARRAY(M1)",
    ] {
        let out = round_trip(f);
        assert!(!out.contains('#'), "{f} saved as {out}");
        assert_eq!(out, f, "{f}");
    }
}

#[test]
fn spill_ref_on_the_right_of_a_range_round_trips() {
    // The model prints it `M1:(M1#)`; the file may keep or drop those parentheses.
    for (f, alt) in [("M1:_xlfn.ANCHORARRAY(M1)", "M1:(_xlfn.ANCHORARRAY(M1))"), ("SUM(M2:_xlfn.ANCHORARRAY(M1))", "SUM(M2:(_xlfn.ANCHORARRAY(M1)))")]
    {
        let out = round_trip(f);
        assert!(out == f || out == alt, "{f} saved as {out}");
        assert_eq!(round_trip(&out), out, "{f}: not stable");
    }
}

#[test]
fn anchorarray_over_an_expression_keeps_its_prefix() {
    for f in ["_xlfn.ANCHORARRAY(INDEX(M:M,1))", "SUM(_xlfn.ANCHORARRAY(OFFSET(M1,0,0)))", "ROWS(_xlfn.ANCHORARRAY(INDIRECT(\"M1\")))"] {
        assert_eq!(round_trip(f), f, "{f}");
    }
}
