//! Vertical (stacked) text, `alignment@textRotation="255"`, prints one upright grapheme per line,
//! centred in the cell under General alignment, at the pitch of wrapped lines, and bottom-aligned
//! by default, as measured from Excel's own PDF (Calibri 11, default column width, row 85.5 pt,
//! "Rust": glyph centres on the content box centre, pitch 13.32 pt like a wrapped "Text\nWrap",
//! last baseline ~1.6 pt below a plain bottom-aligned line in the same row).
use serde_json::json;

use super::*;

fn pdf_text(s: &mut Session) -> String {
    let r = s.execute("file.exportPdf", json!({})).unwrap();
    String::from_utf8_lossy(&crate::io::base64_decode(r["base64"].as_str().unwrap()).unwrap()).into_owned()
}

/// The text matrix (x, y) of every `(text) Tj` equal to `text`, in file order.
fn positions(pdf: &str, text: &str) -> Vec<(f32, f32)> {
    let marker = format!("({text}) Tj");
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = pdf[from..].find(&marker) {
        let at = from + i;
        let tm = pdf[..at].lines().rev().find(|l| l.ends_with(" Tm")).unwrap();
        let v: Vec<f32> = tm.split_whitespace().take(6).map(|n| n.parse().unwrap()).collect();
        out.push((v[4], v[5]));
        from = at + marker.len();
    }
    out
}

fn one(pdf: &str, text: &str) -> (f32, f32) {
    let p = positions(pdf, text);
    assert_eq!(p.len(), 1, "expected one ({text}) Tj, got {p:?}");
    p[0]
}

/// A3 = "Rust" stacked in an 85.5 pt row, with optional extra alignment; B3 = "Wb" plain
/// (bottom-aligned by default) in the same row; A4 = "R" centred; A5 = "Text\nWrap" wrapped.
fn sheet(extra: serde_json::Value) -> Session {
    let mut s = Session::new();
    s.new_workbook();
    for (cell, input) in [("A3", "Rust"), ("B3", "Wb"), ("A4", "R"), ("A5", "Text\nWrap")] {
        s.execute("cell.set", json!({"cell": cell, "input": input})).unwrap();
    }
    let mut align = json!({"rotation": 255});
    if let (Some(a), Some(e)) = (align.as_object_mut(), extra.as_object()) {
        a.extend(e.clone());
    }
    s.execute("home.formatCells", json!({"range": "A3", "style": {"align": align}})).unwrap();
    s.execute("home.formatCells", json!({"range": "A4", "style": {"align": {"h": "Center"}}})).unwrap();
    s.execute("home.formatCells", json!({"range": "A5", "style": {"align": {"wrap": true}}})).unwrap();
    s.execute("home.rowHeight", json!({"rows": "3:3", "points": 85.5})).unwrap();
    s.execute("home.rowHeight", json!({"rows": "5:5", "points": 30})).unwrap();
    s
}

#[test]
fn stacked_text_prints_one_upright_grapheme_per_line_at_the_wrapped_line_pitch() {
    let pdf = pdf_text(&mut sheet(json!({})));
    let glyphs: Vec<(f32, f32)> = ["u", "s", "t"].iter().map(|g| one(&pdf, g)).collect();
    // "R" appears twice: stacked A3 and the centred A4.
    let r = positions(&pdf, "R");
    assert_eq!(r.len(), 2, "{r:?}");
    let stacked_r = r.iter().copied().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap(); // PDF y grows upwards: A3 is above A4
    let (text, wrap) = (one(&pdf, "Text"), one(&pdf, "Wrap"));
    let pitch = text.1 - wrap.1;
    assert!(pitch > 10.0, "wrapped pitch {pitch}");
    let mut ys = vec![stacked_r.1];
    ys.extend(glyphs.iter().map(|g| g.1));
    for w in ys.windows(2) {
        assert!(((w[0] - w[1]) - pitch).abs() < 0.1, "stacked pitch {} vs wrapped {pitch}: {ys:?}", w[0] - w[1]);
    }
}

#[test]
fn general_stacked_text_is_centred_like_center_aligned_text() {
    let pdf = pdf_text(&mut sheet(json!({})));
    let r = positions(&pdf, "R");
    assert_eq!(r.len(), 2, "{r:?}");
    let (lo, hi) = (r[0].0.min(r[1].0), r[0].0.max(r[1].0));
    assert!(hi - lo < 0.25, "stacked R x vs centred R x: {r:?}");
}

#[test]
fn stacked_text_is_bottom_aligned_by_default() {
    let pdf = pdf_text(&mut sheet(json!({})));
    let last = one(&pdf, "t").1;
    let plain = one(&pdf, "Wb").1;
    // Excel: the last glyph's baseline is ~1.6 pt below the plain bottom-aligned baseline.
    assert!((last - plain).abs() < 2.0, "last stacked baseline {last} vs plain bottom baseline {plain}");
}

#[test]
fn top_aligned_stacked_text_starts_at_the_top() {
    let pdf = pdf_text(&mut sheet(json!({"v": "Top"})));
    let last = one(&pdf, "t").1;
    let plain = one(&pdf, "Wb").1;
    // Four glyphs from the top of an 85.5 pt row end well above the bottom baseline.
    assert!(last - plain > 20.0, "top-aligned block ends at {last}, bottom baseline {plain}");
}
