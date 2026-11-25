//! A number stored as text gets Excel's green corner and a warning button whose menu converts it (#1994).

use egui_kittest::kittest::Queryable as _;
use gridcraft_engine::Session;
use gridcraft_ui_egui::SheetApp;
use serde_json::json;

type Harness = egui_kittest::Harness<'static, SheetApp>;

fn harness(active: &str) -> Harness {
    let mut s = Session::new();
    s.new_workbook();
    s.execute("cell.set", json!({"cell": "B2", "input": "'123"})).unwrap();
    s.execute("cell.set", json!({"cell": "B3", "input": "'abc"})).unwrap();
    s.execute("selection.set", json!({"cell": active})).unwrap();
    let mut h = crate::common::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        crate::common::app(s),
    );
    h.run_steps(4);
    h
}

#[test]
fn the_warning_button_converts_a_number_stored_as_text() {
    let mut h = harness("B2");
    h.get_by_label("Error checking options").click();
    h.run_steps(3);
    h.get_by_label("Convert to Number").click();
    h.run_steps(3);
    let v = h.state_mut().session.execute("cell.get", json!({"cell": "B2"})).unwrap()["value"].clone();
    assert_eq!(v, json!(123.0));
    assert!(h.query_by_label("Error checking options").is_none(), "the button goes once the number is a number");
}

#[test]
fn text_that_is_not_a_number_gets_no_button() {
    let h = harness("B3");
    assert!(h.query_by_label("Error checking options").is_none());
}

/// A formula that evaluates to an error gets the same button, naming the error, with Show
/// Calculation Steps; `#N/A` is not flagged, as in Excel.
#[test]
fn a_formula_that_evaluates_to_an_error_gets_the_button() {
    let mut h = harness("B2");
    h.state_mut().session.execute("cell.set", json!({"cell": "B5", "input": "=1/0"})).unwrap();
    h.state_mut().session.execute("cell.set", json!({"cell": "B6", "input": "=NA()"})).unwrap();
    h.state_mut().session.execute("selection.set", json!({"cell": "B6"})).unwrap();
    h.run_steps(3);
    assert!(h.query_by_label("Error checking options").is_none(), "#N/A is not flagged");
    h.state_mut().session.execute("selection.set", json!({"cell": "B5"})).unwrap();
    h.run_steps(3);
    h.get_by_label("Error checking options").click();
    h.run_steps(3);
    assert!(h.query_by_label("Division by Zero (#DIV/0!)").is_some());
    assert!(h.query_by_label("Convert to Number").is_none());
    h.get_by_label("Show Calculation Steps…").click();
    h.run_steps(3);
    let dialog = h.state().dialog.as_ref().map(|d| d.name().to_string());
    assert_eq!(dialog.as_deref(), Some("evaluateFormula"));
}

/// A sheet's `<ignoredErrors>` turns a rule off for its cells: no corner button for a formula error
/// ignored for `evalError`, nor for a number stored as text ignored for `numberStoredAsText`; a cell
/// ignored for the other rule only is still flagged.
#[test]
fn cells_the_sheet_ignores_for_a_rule_get_no_button() {
    use gridcraft_engine::core::RangeRef;
    use gridcraft_engine::model::{IgnoredError, IgnoredErrorRules};
    let mut h = harness("B3");
    h.state_mut().session.execute("cell.set", json!({"cell": "B5", "input": "=1/0"})).unwrap();
    h.state_mut().session.execute("cell.set", json!({"cell": "B7", "input": "=SQRT(-1)"})).unwrap();
    {
        let sh = std::sync::Arc::make_mut(&mut h.state_mut().session.doc_mut().unwrap().wb).sheet_mut(0).unwrap();
        let eval = IgnoredErrorRules::named("evalError").unwrap();
        let text = IgnoredErrorRules::named("numberStoredAsText").unwrap();
        sh.ignored_errors.push(IgnoredError { ranges: vec![RangeRef::parse("B5").unwrap()], rules: eval });
        sh.ignored_errors.push(IgnoredError { ranges: vec![RangeRef::parse("B2").unwrap(), RangeRef::parse("B7").unwrap()], rules: text });
    }
    for (cell, flagged) in [("B5", false), ("B2", false), ("B7", true)] {
        h.state_mut().session.execute("selection.set", json!({"cell": cell})).unwrap();
        h.run_steps(3);
        assert_eq!(h.query_by_label("Error checking options").is_some(), flagged, "{cell}");
    }
}
