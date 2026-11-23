//! Copy as HTML (`edit.copy {"html": true}`) writes a cell's rich text runs as `<span style>`
//! pieces inside its `<td>`, so another app pastes the mixed formatting; plain cells, and runs
//! that don't fit the displayed text, copy exactly as before.

use gridcraft_core::CellRef;
use gridcraft_model::{Run, RunColor, RunFont, Underline, VertAlign};
use serde_json::json;

use super::s;
use crate::Session;

fn set_runs(s: &mut Session, cell: &str, runs: Vec<Run>) {
    let sh = std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().wb).sheet_mut(0).unwrap();
    sh.cell_runs.insert(CellRef::parse(cell).unwrap(), runs);
}

fn html(s: &mut Session, range: &str) -> String {
    let copied = s.execute("edit.copy", json!({"range": range, "html": true})).unwrap();
    copied["html"].as_str().expect("copy publishes HTML").to_string()
}

fn run(len: u32, font: RunFont) -> Run {
    Run { len, font }
}

#[test]
fn bold_and_red_runs_copy_as_spans() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "A1", "input": "big red deal"})).unwrap();
    let red = RunFont { color: Some(RunColor { rgb: Some("FFFF0000".into()), ..RunColor::default() }), ..RunFont::default() };
    set_runs(&mut s, "A1", vec![run(4, RunFont { bold: Some(true), ..RunFont::default() }), run(4, red), run(4, RunFont::default())]);
    let h = html(&mut s, "A1");
    assert!(h.contains("<span style=\"font-weight:bold;\">big </span>"), "{h}");
    assert!(h.contains("<span style=\"color:#FF0000;\">red </span>"), "{h}");
    assert!(h.contains("</span>deal</td>"), "a run that sets nothing has no span: {h}");
    assert_eq!(h.matches("<span").count(), 2, "{h}");
}

#[test]
fn stated_off_values_and_every_property_have_css() {
    let mut s = s();
    s.execute("cell.set", json!({"cell": "A1", "input": "abcdef"})).unwrap();
    s.execute("home.bold", json!({"range": "A1", "on": true})).unwrap();
    set_runs(
        &mut s,
        "A1",
        vec![
            run(1, RunFont { bold: Some(false), ..RunFont::default() }),
            run(1, RunFont { italic: Some(true), ..RunFont::default() }),
            run(1, RunFont { underline: Some(Underline::Double), strike: Some(true), ..RunFont::default() }),
            run(1, RunFont { size: Some(10.5), ..RunFont::default() }),
            run(1, RunFont { name: Some("Times <New> Roman".into()), ..RunFont::default() }),
            run(
                1,
                RunFont {
                    vert_align: Some(VertAlign::Superscript),
                    color: Some(RunColor { auto: Some(true), ..RunColor::default() }),
                    ..RunFont::default()
                },
            ),
        ],
    );
    let h = html(&mut s, "A1");
    for piece in [
        "<span style=\"font-weight:normal;\">a</span>",
        "<span style=\"font-style:italic;\">b</span>",
        "<span style=\"text-decoration:underline line-through;text-decoration-style:double;\">c</span>",
        "<span style=\"font-size:10.5pt;\">d</span>",
        "<span style=\"font-family:'Times New Roman';\">e</span>",
        "<span style=\"color:#000000;vertical-align:super;\">f</span>",
    ] {
        assert!(h.contains(piece), "missing {piece} in {h}");
    }
}

#[test]
fn text_inside_a_span_is_escaped_and_keeps_line_breaks() {
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1", "values": [["<b>&\nx"]]})).unwrap();
    set_runs(&mut s, "A1", vec![run(4, RunFont { italic: Some(true), ..RunFont::default() }), run(2, RunFont::default())]);
    let h = html(&mut s, "A1");
    assert!(h.contains("<span style=\"font-style:italic;\">&lt;b&gt;&amp;</span><br>x</td>"), "{h}");
}

#[test]
fn runs_that_do_not_fit_the_displayed_text_copy_flat() {
    let mut s = s();
    // A number format with literals changes the displayed text, so the runs no longer fit it.
    s.execute("cell.set", json!({"cell": "A1", "input": "word"})).unwrap();
    s.execute("home.numberFormat", json!({"range": "A1", "code": "\"pre \"@"})).unwrap();
    set_runs(&mut s, "A1", vec![run(2, RunFont { bold: Some(true), ..RunFont::default() }), run(2, RunFont::default())]);
    // Runs longer than the text.
    s.execute("cell.set", json!({"cell": "A2", "input": "ab"})).unwrap();
    set_runs(&mut s, "A2", vec![run(5, RunFont { bold: Some(true), ..RunFont::default() })]);
    let h = html(&mut s, "A1:A2");
    assert!(!h.contains("<span"), "{h}");
    assert!(h.contains("pre word</td>"), "{h}");
}

#[test]
fn a_plain_range_copies_byte_for_byte_as_before() {
    let mut s = s();
    s.execute("range.setValues", json!({"range": "A1", "values": [["one", 2], ["three", "four"]]})).unwrap();
    let before = html(&mut s, "A1:B2");
    s.execute("cell.set", json!({"cell": "D9", "input": "elsewhere"})).unwrap();
    set_runs(&mut s, "D9", vec![run(4, RunFont { bold: Some(true), ..RunFont::default() }), run(5, RunFont::default())]);
    assert_eq!(html(&mut s, "A1:B2"), before);
    assert!(!before.contains("<span"));
}
