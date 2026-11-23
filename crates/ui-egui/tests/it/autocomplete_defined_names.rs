//! Formula AutoComplete offers the workbook's defined names (LAMBDA names too) next to the
//! functions, matching case-insensitively and at the start of an `_`/`.`-delimited segment, as
//! Excel's Formula AutoComplete does (P06-176, port of storytold/gridcraft#3590).

use egui::Event;
use gridcraft_engine::Session;
use gridcraft_ui_egui::{SheetApp, i18n::Language};
use serde_json::json;

fn app() -> SheetApp {
    let mut session = Session::new();
    session.new_workbook();
    session.execute("formulas.defineName", json!({"name": "TaxRate", "refersTo": "=Sheet1!$B$1"})).unwrap();
    session
        .execute(
            "formulas.defineName",
            json!({"name": "BI_WDVSchedule", "refersTo": "=LAMBDA(cost,rate,cost*(1-rate))", "comment": "Written-down value"}),
        )
        .unwrap();
    let mut app = crate::common::app(session);
    app.ui.language = Language::En;
    app
}

/// Starts editing with `start`, then types `typed`, and returns the AutoComplete list.
fn offered(start: &str, typed: &str) -> Vec<String> {
    let mut h = crate::common::builder().with_size(egui::vec2(1200.0, 800.0)).build_ui_state(
        |ui, app: &mut SheetApp| {
            let ctx = ui.ctx().clone();
            app.logic(&ctx);
            app.ui(ui);
        },
        app(),
    );
    h.run_steps(4);
    h.state_mut().begin_edit(Some(start.into()), true);
    h.run_steps(4);
    h.input_mut().events.push(Event::Text(typed.into()));
    h.run_steps(4);
    h.state().editor.as_ref().unwrap().autocomplete.clone()
}

#[test]
fn a_defined_name_is_offered_with_the_functions() {
    let list = offered("=Ta", "x");
    assert!(list.iter().any(|n| n == "TaxRate"), "{list:?}");
}

#[test]
fn names_match_case_insensitively() {
    let list = offered("=ta", "x");
    assert!(list.iter().any(|n| n == "TaxRate"), "{list:?}");
}

#[test]
fn a_lambda_name_is_offered_and_matches_a_delimited_segment() {
    let list = offered("=BI_", "W");
    assert!(list.iter().any(|n| n == "BI_WDVSchedule"), "prefix: {list:?}");
    let list = offered("=wd", "v");
    assert!(list.iter().any(|n| n == "BI_WDVSchedule"), "segment after `_`: {list:?}");
}

#[test]
fn functions_are_still_offered() {
    let list = offered("=SU", "M");
    assert!(list.iter().any(|n| n == "SUM"), "{list:?}");
    assert!(!list.iter().any(|n| n == "TaxRate"), "{list:?}");
}
