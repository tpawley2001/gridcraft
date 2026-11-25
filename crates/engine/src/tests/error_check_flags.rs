//! Background error checking: a formula that evaluates to an error is flagged, except `#N/A`, and a
//! sheet's `<ignoredErrors>` turns a rule off for its cells (ECMA-376 Part 1 §18.3.1.51).

use crate::cmd::formulas::{error_check_ignored, formula_evaluates_to_error};
use gridcraft_core::{CellError, CellRef, RangeRef};
use gridcraft_model::{IgnoredError, IgnoredErrorRules};
use serde_json::json;

/// As observed in Excel: every error a formula evaluates to is flagged, also one passed on from
/// another cell, except `#N/A`; constants and formulas that handle the error are not.
#[test]
fn formulas_that_evaluate_to_an_error_are_flagged_except_na() {
    let mut s = super::s();
    let inputs = [
        ("A1", "=1/0", Some(CellError::Div0)),
        ("A2", "=A1", Some(CellError::Div0)),
        ("A3", "=SUM(A1:A2)", Some(CellError::Div0)),
        ("A4", "=SQRT(-1)", Some(CellError::Num)),
        ("A5", "=\"x\"*1", Some(CellError::Value)),
        ("A6", "=NA()", None),
        ("A7", "#N/A", None),
        ("A8", "#DIV/0!", None),
        ("A9", "=IFERROR(1/0,0)", None),
        ("A10", "=ISERROR(A1)", None),
        ("A11", "=1+1", None),
    ];
    for (cell, input, _) in inputs {
        s.execute("cell.set", json!({"cell": cell, "input": input})).unwrap();
    }
    let sh = s.doc().unwrap().wb.active().unwrap();
    for (cell, input, want) in inputs {
        let c = sh.cell(CellRef::parse(cell).unwrap()).unwrap();
        assert_eq!(formula_evaluates_to_error(c), want, "{cell} {input}");
    }
}

#[test]
fn ignored_errors_turn_a_rule_off_only_for_their_ranges_and_rules() {
    let mut s = super::s();
    s.execute("cell.set", json!({"cell": "A1", "input": "=1/0"})).unwrap();
    let eval = IgnoredErrorRules::named("evalError").unwrap();
    let text = IgnoredErrorRules::named("numberStoredAsText").unwrap();
    {
        let sh = std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().wb).sheet_mut(0).unwrap();
        sh.ignored_errors.push(IgnoredError { ranges: vec![RangeRef::parse("B2:C4").unwrap(), RangeRef::parse("E1").unwrap()], rules: eval });
        sh.ignored_errors.push(IgnoredError { ranges: vec![RangeRef::parse("A1:A3").unwrap()], rules: text });
    }
    let sh = s.doc().unwrap().wb.active().unwrap();
    let at = |a: &str| CellRef::parse(a).unwrap();
    let cases = [
        ("B2", eval, true),
        ("C4", eval, true),
        ("E1", eval, true),
        ("D4", eval, false),
        ("B5", eval, false),
        ("B2", text, false),
        ("A2", text, true),
        ("A2", eval, false),
        ("A4", text, false),
    ];
    for (cell, rule, want) in cases {
        assert_eq!(error_check_ignored(sh, at(cell), rule), want, "{cell} {rule:?}");
    }
}
