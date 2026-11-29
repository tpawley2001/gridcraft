//! CELL("parentheses"), the "()" suffix of CELL("format"), CELL("color") on a coloured first section and the
//! two-item CELL("width") array, as measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe
//! workbooks. Format codes are given as stored in the file (backslash escapes kept).

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, LineInfo, NumFmt, Style, Workbook};

/// Puts 1.5 in F1 with the given number format, then evaluates `formula` in A1.
fn eval_fmt(code: &str, formula: &str) -> Value {
    let mut wb = Workbook::new();
    let id = wb.styles.intern(Style { num_fmt: NumFmt::new(code), ..Default::default() });
    let target = CellRef::new(0, 5);
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(target, Cell::value(Value::Number(1.5)));
    sheet.set_style(target, id);
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn parentheses_format_and_color_match_excel() {
    let rows: &[(&str, &str)] = &[
        (r#"\(0\)"#, "1|F0()|0"),
        (r#"\(0\);\(0\)"#, "1|F0()|0"),
        (r#"\(0.00\)"#, "1|F2()|0"),
        (r#"\(#,##0\)"#, "1|,0()|0"),
        (r#""("0")""#, "0|F0|0"),
        (r#"0;\(0\);\(0\)"#, "0|F0|0"),
        (r#"0;0;\(0\)"#, "0|F0|0"),
        (r#"_(0_);\(0\)"#, "0|F0|0"),
        (r#"_(0_)"#, "0|F0|0"),
        (r#"[Red]\(0\)"#, "1|F0()|0"),
        (r#"\(0\);[Red]\(0\)"#, "1|F0-()|1"),
        (r#"0;[Red]0"#, "0|F0-|1"),
        (r#"[Red]0;0"#, "0|F0-|1"),
        (r#"\(0%\)"#, "1|P0()|0"),
        (r#"\(0.00E+00\)"#, "1|S2()|0"),
        (r#"\(m/d/yy\)"#, "1|D4()|0"),
        (r#"\(\$#,##0\)"#, "1|,0()|0"),
        (r#"\(@\)"#, "0|G|0"),
        (r#"0\)"#, "0|F0|0"),
        (r#"\(0"#, "1|F0()|0"),
        (r#"General;\(General\)"#, "0|G|0"),
        (r#"\(General\)"#, "1|G()|0"),
        (r#"[Blue]\(0\)"#, "1|F0()|0"),
        (r#"0;\-0;\(0\)"#, "0|F0|0"),
    ];
    let f = r#"=CELL("parentheses",F1)&"|"&CELL("format",F1)&"|"&CELL("color",F1)"#;
    for (code, want) in rows {
        assert_eq!(eval_fmt(code, f), Value::text(*want), "format {code}");
    }
}

/// Column F (index 5) set as given (`None` = untouched), then `formula` evaluated in A1.
fn eval_width(col: Option<LineInfo>, formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    if let Some(info) = col {
        sheet.cols.insert(5, info);
    }
    sheet.cells.set(CellRef::new(0, 5), Cell::value(Value::Number(1.0)));
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn width_second_item_is_true_only_for_a_default_width_column() {
    let default_px = Workbook::new().sheet(0).unwrap().default_col_width;
    let cases: &[(Option<LineInfo>, bool)] = &[
        (None, true),
        (Some(LineInfo { size: Some(121.0), custom: true, ..Default::default() }), false),
        (Some(LineInfo { size: Some(default_px), custom: true, ..Default::default() }), false),
        (Some(LineInfo { size: Some(9.0), custom: true, ..Default::default() }), false),
        (Some(LineInfo { size: Some(89.0), hidden: true, custom: true, ..Default::default() }), false),
    ];
    for (info, want) in cases {
        assert_eq!(eval_width(*info, r#"=INDEX(CELL("width",F1),1,2)"#), Value::Bool(*want), "{info:?}");
        assert_eq!(eval_width(*info, r#"=TYPE(INDEX(CELL("width",F1),1,2))"#), Value::Number(4.0), "{info:?}");
    }
}

#[test]
fn width_is_a_one_by_two_array() {
    for f in [r#"=ROWS(CELL("width",F1))*100+COLUMNS(CELL("width",F1))"#, r#"=ROWS(CELL("width",F1:H3))*100+COLUMNS(CELL("width",F1:H3))"#] {
        assert_eq!(eval_width(None, f), Value::Number(102.0), "{f}");
    }
    let first = eval_width(None, r#"=INDEX(CELL("width",F1),1,1)"#);
    assert!(matches!(first, Value::Number(n) if n > 0.0), "item 1 is the width: {first:?}");
    let shown = eval_width(None, r#"=ARRAYTOTEXT(CELL("width",F1),1)"#);
    assert!(matches!(&shown, Value::Text(t) if t.ends_with(",TRUE}")), "{shown:?}");
}
