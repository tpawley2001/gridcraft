//! Rich text runs of a string item (ECMA-376 Part 1, 18.4.4 `r`, 18.4.7 `rPr`, 18.4.8 `si`,
//! 18.4.12 `t`; inline strings 18.3.1.53 `is`): read into the model's run list and written back
//! with the same text split and the same run properties.

use std::fmt::Write as _;

use gridcraft_model::{MAX_RUNS_PER_CELL, Run, RunColor, RunFont, Underline, VertAlign, split_runs};

use crate::xml::{El, decode_xstring, esc_attr, num, t_el};

/// The runs of a string item (`<si>` or `<is>`) whose text is `text` ([`crate::xml::rich_text`]).
/// `None` when the item is plain text, mixes a bare `<t>` with runs, has more than
/// [`MAX_RUNS_PER_CELL`] runs, has a run holding an element a run can't (the schema's `CT_RElt`
/// holds only `rPr` and `t`), or its runs don't add up to `text`: such an item is kept as flat
/// text. A run without `rPr` is a run that sets nothing.
pub fn read_runs(e: &El, text: &str) -> Option<Vec<Run>> {
    runs_of(e, text, false)
}

/// The runs of a shared string item (`<si>`) whose text is `text`
/// ([`crate::xml::shared_string_text`]): each run's `<t>` is trimmed the same way, so the run
/// lengths add up to the trimmed text.
pub fn read_shared_runs(e: &El, text: &str) -> Option<Vec<Run>> {
    runs_of(e, text, true)
}

fn runs_of(e: &El, text: &str, trim: bool) -> Option<Vec<Run>> {
    let mut runs = Vec::new();
    let mut joined = String::new();
    for c in &e.children {
        match c.name.as_str() {
            "t" => return None,
            "r" => {
                if runs.len() >= MAX_RUNS_PER_CELL || c.children.iter().any(|k| !matches!(k.name.as_str(), "rPr" | "t")) {
                    return None;
                }
                let mut raw = String::new();
                for t in c.kids("t") {
                    raw.push_str(crate::xml::t_text(t, trim));
                }
                let piece = decode_xstring(&raw);
                joined.push_str(&piece);
                let len = u32::try_from(piece.len()).ok()?;
                runs.push(Run { len, font: c.child("rPr").map(read_run_font).unwrap_or_default() });
            }
            _ => {}
        }
    }
    (!runs.is_empty() && joined == text).then_some(runs)
}

/// A `<b/>`-style property: no `val` is on, `1`/`true` on, `0`/`false` off; any other value
/// states nothing.
fn flag(e: &El, name: &str) -> Option<bool> {
    let c = e.child(name)?;
    match c.attr("val").map(str::trim) {
        None | Some("1" | "true") => Some(true),
        Some("0" | "false") => Some(false),
        Some(_) => None,
    }
}

fn int(e: &El, name: &str) -> Option<i32> {
    e.child_val(name).and_then(|v| v.trim().parse().ok())
}

/// A run's `rPr`: only what it states.
pub fn read_run_font(rpr: &El) -> RunFont {
    RunFont {
        name: rpr.child_val("rFont").map(str::to_string),
        charset: int(rpr, "charset"),
        family: int(rpr, "family"),
        bold: flag(rpr, "b"),
        italic: flag(rpr, "i"),
        strike: flag(rpr, "strike"),
        outline: flag(rpr, "outline"),
        shadow: flag(rpr, "shadow"),
        condense: flag(rpr, "condense"),
        extend: flag(rpr, "extend"),
        color: rpr.child("color").map(|c| RunColor {
            auto: c.attr("auto").and_then(|v| match v.trim() {
                "1" | "true" => Some(true),
                "0" | "false" => Some(false),
                _ => None,
            }),
            indexed: c.attr_u32("indexed"),
            rgb: c.attr("rgb").map(str::to_string),
            theme: c.attr_u32("theme"),
            tint: c.attr_f64("tint").filter(|v| v.is_finite()),
        }),
        size: rpr.child("sz").and_then(|s| s.attr_f64("val")).filter(|v| v.is_finite()),
        underline: rpr.child("u").map(|u| match u.attr("val").unwrap_or("single") {
            "double" => Underline::Double,
            "singleAccounting" => Underline::SingleAccounting,
            "doubleAccounting" => Underline::DoubleAccounting,
            "none" => Underline::None,
            _ => Underline::Single,
        }),
        vert_align: rpr.child_val("vertAlign").and_then(|v| match v {
            "superscript" => Some(VertAlign::Superscript),
            "subscript" => Some(VertAlign::Subscript),
            "baseline" => Some(VertAlign::Baseline),
            _ => None,
        }),
        scheme: rpr.child_val("scheme").filter(|v| matches!(*v, "none" | "major" | "minor")).map(str::to_string),
    }
}

fn push_flag(s: &mut String, tag: &str, v: Option<bool>) {
    match v {
        Some(true) => {
            let _ = write!(s, "<{tag}/>");
        }
        Some(false) => {
            let _ = write!(s, "<{tag} val=\"0\"/>");
        }
        None => {}
    }
}

/// A run's `<rPr>` with exactly the properties it states, in the schema's order (CT_RPrElt:
/// rFont, charset, family, b, i, strike, outline, shadow, condense, extend, color, sz, u,
/// vertAlign, scheme).
fn push_rpr(s: &mut String, f: &RunFont, default_font: &str) {
    s.push_str("<rPr>");
    if let Some(n) = &f.name {
        let _ = write!(s, "<rFont val=\"{}\"/>", esc_attr(crate::styles::font_name_val(n, default_font)));
    }
    if let Some(v) = f.charset {
        let _ = write!(s, "<charset val=\"{v}\"/>");
    }
    if let Some(v) = f.family {
        let _ = write!(s, "<family val=\"{v}\"/>");
    }
    push_flag(s, "b", f.bold);
    push_flag(s, "i", f.italic);
    push_flag(s, "strike", f.strike);
    push_flag(s, "outline", f.outline);
    push_flag(s, "shadow", f.shadow);
    push_flag(s, "condense", f.condense);
    push_flag(s, "extend", f.extend);
    if let Some(c) = &f.color {
        s.push_str("<color");
        if let Some(a) = c.auto {
            let _ = write!(s, " auto=\"{}\"", if a { 1 } else { 0 });
        }
        if let Some(i) = c.indexed {
            let _ = write!(s, " indexed=\"{i}\"");
        }
        if let Some(rgb) = &c.rgb {
            let _ = write!(s, " rgb=\"{}\"", esc_attr(rgb));
        }
        if let Some(t) = c.theme {
            let _ = write!(s, " theme=\"{t}\"");
        }
        if let Some(t) = c.tint.filter(|t| t.is_finite()) {
            let _ = write!(s, " tint=\"{}\"", num(t));
        }
        s.push_str("/>");
    }
    if let Some(sz) = f.size.filter(|v| v.is_finite()) {
        let _ = write!(s, "<sz val=\"{}\"/>", num(sz));
    }
    match f.underline {
        Some(Underline::Single) => s.push_str("<u/>"),
        Some(Underline::Double) => s.push_str("<u val=\"double\"/>"),
        Some(Underline::SingleAccounting) => s.push_str("<u val=\"singleAccounting\"/>"),
        Some(Underline::DoubleAccounting) => s.push_str("<u val=\"doubleAccounting\"/>"),
        Some(Underline::None) => s.push_str("<u val=\"none\"/>"),
        None => {}
    }
    match f.vert_align {
        Some(VertAlign::Superscript) => s.push_str("<vertAlign val=\"superscript\"/>"),
        Some(VertAlign::Subscript) => s.push_str("<vertAlign val=\"subscript\"/>"),
        Some(VertAlign::Baseline) => s.push_str("<vertAlign val=\"baseline\"/>"),
        None => {}
    }
    if let Some(v) = f.scheme.as_deref().filter(|v| matches!(*v, "none" | "major" | "minor")) {
        let _ = write!(s, "<scheme val=\"{v}\"/>");
    }
    s.push_str("</rPr>");
}

/// The `<r>` elements of `text` split by `runs`; `None` when the runs don't cover the text
/// exactly (the caller writes the plain `<t>`). An empty run font name is written as
/// `default_font`, the workbook's Normal font name.
pub fn runs_xml(text: &str, runs: &[Run], default_font: &str) -> Option<String> {
    let parts = split_runs(text, runs)?;
    let mut s = String::new();
    for (piece, font) in parts {
        s.push_str("<r>");
        if !font.is_empty() {
            push_rpr(&mut s, font, default_font);
        }
        s.push_str(&t_el(piece));
        s.push_str("</r>");
    }
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_properties_are_written_in_schema_order_and_only_as_read() {
        let e = crate::xml::parse(
            br#"<si><r><rPr><scheme val="minor"/><sz val="9.5"/><color theme="4" tint="-0.25"/><b val="0"/><rFont val="Arial"/><family val="2"/></rPr><t>a</t></r><r><t>b</t></r></si>"#,
        )
        .unwrap();
        let runs = read_runs(&e, "ab").unwrap();
        let xml = runs_xml("ab", &runs, "Calibri").unwrap();
        assert_eq!(
            xml,
            r#"<r><rPr><rFont val="Arial"/><family val="2"/><b val="0"/><color theme="4" tint="-0.25"/><sz val="9.5"/><scheme val="minor"/></rPr><t>a</t></r><r><t>b</t></r>"#
        );
    }

    #[test]
    fn run_font_names_are_written_as_excel_accepts_them() {
        let written = |name: &str| {
            let xml = format!(r#"<si><r><rPr><rFont val="{name}"/></rPr><t>a</t></r></si>"#);
            let runs = read_runs(&crate::xml::parse(xml.as_bytes()).unwrap(), "a").unwrap();
            let out = runs_xml("a", &runs, "Cambria").unwrap();
            let start = out.find("<rFont val=\"").unwrap() + 12;
            let end = start + out[start..].find('"').unwrap();
            out[start..end].to_string()
        };
        let long = "F".repeat(40);
        assert_eq!(written(&long), long[..31]);
        // The 31st unit is the first half of a surrogate pair: the whole character goes.
        let split = format!("{}\u{1F600}x", "F".repeat(30));
        assert_eq!(written(&split), "F".repeat(30));
        assert_eq!(written(""), "Cambria");
    }

    #[test]
    fn items_that_are_not_cleanly_split_stay_flat() {
        let plain = crate::xml::parse(br#"<si><t>ab</t></si>"#).unwrap();
        assert!(read_runs(&plain, "ab").is_none());
        let mixed = crate::xml::parse(br#"<si><t>a</t><r><t>b</t></r></si>"#).unwrap();
        assert!(read_runs(&mixed, "ab").is_none());
        let many: String = std::iter::repeat_n("<r><t>x</t></r>", MAX_RUNS_PER_CELL + 1).collect();
        let many = crate::xml::parse(format!("<si>{many}</si>").as_bytes()).unwrap();
        assert!(read_runs(&many, &"x".repeat(MAX_RUNS_PER_CELL + 1)).is_none());
    }
}
