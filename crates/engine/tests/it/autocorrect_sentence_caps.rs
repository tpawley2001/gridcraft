//! AutoCorrect's "Capitalize first letter of sentences" and its First Letter exceptions list.
//! Excel capitalizes a word only when sentence-ending punctuation and whitespace precede it,
//! so the first word of a cell is left as typed.

use gridcraft_engine::autocorrect::AutoCorrect;

fn on() -> AutoCorrect {
    AutoCorrect::default()
}

fn with(words: &[&str]) -> AutoCorrect {
    AutoCorrect { first_letter_exceptions: words.iter().map(|w| w.to_string()).collect(), ..AutoCorrect::default() }
}

#[test]
fn on_by_default_with_an_empty_exception_list() {
    let a = on();
    assert!(a.sentence_caps);
    assert!(a.first_letter_exceptions.is_empty());
}

#[test]
fn the_first_word_of_the_cell_is_left_as_typed() {
    assert_eq!(on().correct("hello world"), "hello world");
    assert_eq!(on().correct("hello"), "hello");
}

#[test]
fn a_word_after_sentence_punctuation_and_a_space_is_capitalized() {
    let a = on();
    assert_eq!(a.correct("hello. world"), "hello. World");
    assert_eq!(a.correct("one. two. three"), "one. Two. Three");
    assert_eq!(a.correct("really? yes! fine"), "really? Yes! Fine");
    assert_eq!(a.correct("end.   next"), "end.   Next");
}

#[test]
fn no_whitespace_after_the_punctuation_changes_nothing() {
    let a = on();
    assert_eq!(a.correct("see example.com now"), "see example.com now");
    assert_eq!(a.correct("a.b c"), "a.b c");
    assert_eq!(a.correct("weight 3.5kg total"), "weight 3.5kg total");
}

#[test]
fn only_a_leading_lowercase_letter_changes() {
    let a = on();
    assert_eq!(a.correct("buy. iPhone"), "buy. IPhone");
    assert_eq!(a.correct("ok. 5 apples"), "ok. 5 apples");
    assert_eq!(a.correct("ok. Done"), "ok. Done");
}

#[test]
fn first_letter_exceptions_suppress_the_capital() {
    let a = with(&["approx."]);
    assert_eq!(a.correct("costs approx. ten"), "costs approx. ten");
    assert_eq!(a.correct("costs Approx. ten"), "costs Approx. ten");
    assert_eq!(a.correct("done. ten"), "done. Ten");
    assert_eq!(on().correct("costs approx. ten"), "costs approx. Ten");
}

#[test]
fn the_rule_can_be_turned_off() {
    let a = AutoCorrect { sentence_caps: false, ..on() };
    assert_eq!(a.correct("hello. world"), "hello. world");
    assert_eq!(a.correct("hello. monday"), "hello. Monday");
}

#[test]
fn other_rules_still_apply_and_formulas_and_values_are_untouched() {
    let a = on();
    assert_eq!(a.correct("start. COlumn"), "start. Column");
    assert_eq!(a.correct("start. teh end"), "start. the end");
    assert_eq!(a.correct("=\"a. b\""), "=\"a. b\"");
    assert_eq!(a.correct("'a. b"), "'a. b");
}
