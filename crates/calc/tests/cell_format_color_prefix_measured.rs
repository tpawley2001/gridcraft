//! CELL("format"), CELL("color"), CELL("parentheses") and CELL("prefix") over number formats and alignments, as
//! measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook. Format codes are given as
//! stored in the file (backslash escapes kept). Formulas and styles only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, HAlign, NumFmt, Style, Workbook};

/// Puts `value` in F1 with the given number format and alignment, then evaluates `formula` in A1.
fn eval(value: Option<Value>, code: &str, h: HAlign, formula: &str) -> Value {
    let mut wb = Workbook::new();
    let mut style = Style { num_fmt: NumFmt::new(code), ..Default::default() };
    style.align.h = h;
    let id = wb.styles.intern(style);
    let target = CellRef::new(0, 5);
    let sheet = wb.sheet_mut(0).unwrap();
    if let Some(v) = value {
        sheet.cells.set(target, Cell::value(v));
    }
    sheet.set_style(target, id);
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn text(v: Value) -> String {
    match v {
        Value::Text(s) => s.to_string(),
        other => panic!("expected text, got {other:?}"),
    }
}

#[test]
fn cell_format_and_color_match_excel() {
    let rows: &[(&str, &str, Option<f64>)] = &[
        (r#"General"#, r#"G"#, Some(0.0)),
        (r#"0"#, r#"F0"#, None),
        (r#"0.00"#, r#"F2"#, None),
        (r#"#,##0"#, r#",0"#, None),
        (r#"#,##0.00"#, r#",2"#, None),
        (r#"\$#,##0_);\(\$#,##0\)"#, r#",0"#, Some(0.0)),
        (r#"\$#,##0_);[Red]\(\$#,##0\)"#, r#",0-"#, Some(1.0)),
        (r#"\$#,##0.00_);\(\$#,##0.00\)"#, r#",2"#, Some(0.0)),
        (r#"\$#,##0.00_);[Red]\(\$#,##0.00\)"#, r#",2-"#, Some(1.0)),
        (r#"0%"#, r#"P0"#, Some(0.0)),
        (r#"0.00%"#, r#"P2"#, None),
        (r#"0.00E+00"#, r#"S2"#, None),
        (r#"# ?/?"#, r#"G"#, None),
        (r#"# ??/??"#, r#"G"#, None),
        (r#"m/d/yy"#, r#"D4"#, None),
        (r#"d-mmm-yy"#, r#"D1"#, Some(0.0)),
        (r#"d-mmm"#, r#"D2"#, None),
        (r#"mmm-yy"#, r#"D3"#, None),
        (r#"h:mm AM/PM"#, r#"D7"#, None),
        (r#"h:mm:ss AM/PM"#, r#"D6"#, None),
        (r#"h:mm"#, r#"D9"#, None),
        (r#"h:mm:ss"#, r#"D8"#, None),
        (r#"m/d/yy\ h:mm"#, r#"D4"#, None),
        (r#"@"#, r#"G"#, Some(0.0)),
        (r#"[Red]0.00"#, r#"F2"#, None),
        (r#"0.00;\(0.00\)"#, r#"F2"#, Some(0.0)),
        (r#"#,##0;[Red]\-#,##0"#, r#",0-"#, Some(1.0)),
        (r#"yyyy\-mm\-dd"#, r#"G"#, None),
        (r#"mm:ss"#, r#"G"#, None),
        (r#"[h]:mm:ss"#, r#"G"#, None),
        (r#""x"0"#, r#"F0"#, None),
        (r#"0.000"#, r#"F3"#, None),
        (r#"#,##0.000"#, r#",3"#, None),
        (r#"0_);\(0\)"#, r#"F0"#, Some(0.0)),
        (r#";;;"#, r#"H"#, Some(0.0)),
        (r#"##0.0E+0"#, r#"S1"#, None),
        (r#"[$-409]mmmm\ d\,\ yyyy"#, r#"D2"#, None),
        (r#"dd/mm/yyyy"#, r#"D1"#, None),
        (r#"0.0%"#, r#"P1"#, None),
        (r#"[Blue]General"#, r#"G"#, Some(0.0)),
    ];
    let mut bad = Vec::new();
    for &(code, want_format, want_color) in rows {
        let got = text(eval(Some(Value::Number(1.5)), code, HAlign::General, "=CELL(\"format\",F1)"));
        if got != want_format {
            bad.push(format!("format {code:?}: got {got:?}, want {want_format:?}"));
        }
        if let Some(c) = want_color {
            let got = eval(Some(Value::Number(1.5)), code, HAlign::General, "=CELL(\"color\",F1)");
            if got != Value::Number(c) {
                bad.push(format!("color {code:?}: got {got:?}, want {c}"));
            }
        }
        let p = eval(Some(Value::Number(1.5)), code, HAlign::General, "=CELL(\"parentheses\",F1)");
        if p != Value::Number(0.0) {
            bad.push(format!("parentheses {code:?}: got {p:?}, want 0"));
        }
    }
    assert!(bad.is_empty(), "{} mismatches:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn cell_prefix_follows_text_alignment() {
    let t = || Some(Value::Text("p".into()));
    let rows: &[(Option<Value>, HAlign, &str)] = &[
        (t(), HAlign::General, "'"),
        (t(), HAlign::Left, "'"),
        (t(), HAlign::Center, "^"),
        (t(), HAlign::Right, "\""),
        (t(), HAlign::Justify, "'"),
        (t(), HAlign::Fill, "\\"),
        (Some(Value::Number(4.0)), HAlign::Right, ""),
        (None, HAlign::Center, ""),
    ];
    for (v, h, want) in rows {
        assert_eq!(text(eval(v.clone(), "General", *h, "=CELL(\"prefix\",F1)")), *want, "{h:?} {v:?}");
    }
}
