//! AutoCorrect "Capitalize first letter of sentences" and Exceptions > First Letter, edited with
//! commands and persisted with the UI settings.

use egui::{Event, Key};
use gridcraft_engine::{
    Session,
    core::{CellRef, Value},
};
use gridcraft_ui_egui::{SheetApp, UiState};
use serde_json::json;

fn harness() -> crate::common::Harness {
    let mut session = Session::new();
    session.new_workbook();
    crate::common::harness_with(crate::common::builder().with_size(egui::vec2(1200.0, 800.0)), crate::common::app(session), 4)
}

fn enter(h: &mut crate::common::Harness, text: &str) {
    h.input_mut().events.push(Event::Text(text.into()));
    h.run_steps(3);
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert!(h.state().editor.is_none());
}

fn value(app: &SheetApp, address: &str) -> Value {
    app.session.active().unwrap().wb.active().unwrap().cell(CellRef::parse(address).unwrap()).unwrap().value.clone()
}

#[test]
fn typed_sentences_are_capitalized_until_the_option_is_off() {
    let mut h = harness();
    enter(&mut h, "done. next");
    assert_eq!(value(h.state(), "A1"), Value::text("done. Next"));
    let result = h.state_mut().run("options.autoCorrect", json!({"sentenceCaps": false})).unwrap();
    assert_eq!(result["sentenceCaps"], json!(false));
    enter(&mut h, "done. next");
    assert_eq!(value(h.state(), "A2"), Value::text("done. next"));
}

#[test]
fn an_added_exception_applies_and_persists() {
    let mut h = harness();
    assert_eq!(h.state_mut().run("options.autoCorrectFirstLetterExceptions", json!({})).unwrap(), json!([]));
    assert_eq!(h.state_mut().run("options.autoCorrectFirstLetterException.add", json!({"word": "approx."})).unwrap(), json!(["approx."]));
    assert!(h.state_mut().run("options.autoCorrectFirstLetterException.add", json!({"word": "two words"})).is_err());
    let saved = serde_json::to_string(&h.state().ui).unwrap();
    let mut fresh = harness();
    fresh.state_mut().ui = serde_json::from_str::<UiState>(&saved).unwrap();
    assert_eq!(fresh.state_mut().run("options.autoCorrectFirstLetterExceptions", json!({})).unwrap(), json!(["approx."]));
    enter(&mut fresh, "costs approx. ten");
    assert_eq!(value(fresh.state(), "A1"), Value::text("costs approx. ten"));
    assert_eq!(fresh.state_mut().run("options.autoCorrectFirstLetterException.delete", json!({"word": "approx."})).unwrap(), json!([]));
    enter(&mut fresh, "costs approx. ten");
    assert_eq!(value(fresh.state(), "A2"), Value::text("costs approx. Ten"));
}

#[test]
fn older_settings_load_with_the_defaults() {
    for old in ["{}", r#"{"autoCorrect": {"dayNames": true}}"#] {
        let ui = serde_json::from_str::<UiState>(old).unwrap();
        assert!(ui.auto_correct.sentence_caps, "settings {old}");
        assert!(ui.auto_correct.first_letter_exceptions.is_empty(), "settings {old}");
    }
}
