//! CELL("format"), CELL("color") and CELL("parentheses") over 69 number format codes as written in the
//! file (bare `$`, `€` and `(` included), measured in Microsoft 365 Excel (en-US, CalculateFull) on a
//! synthetic probe workbook with 1.5 in the formatted cell. Excel reads a bare currency sign as a
//! literal (as if escaped) and a bare `(` in the first section like an escaped one.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, NumFmt, Style, Workbook};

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

fn show(v: &Value) -> String {
    match v {
        Value::Number(n) => format!("{n}"),
        Value::Text(t) => t.to_string(),
        other => format!("{other:?}"),
    }
}

#[test]
fn cell_format_color_parentheses_match_excel_1205g() {
    // (format code as stored, "format|color|parentheses" as Excel answered)
    let rows: &[(&str, &str)] = &[
        (r#"General"#, r#"G|0|0"#),
        (r#"0"#, r#"F0|0|0"#),
        (r#"0.00"#, r#"F2|0|0"#),
        (r#"#,##0"#, r#",0|0|0"#),
        (r#"#,##0.00"#, r#",2|0|0"#),
        (r#"$#,##0_);($#,##0)"#, r#",0|0|0"#),
        (r#"$#,##0_);[Red]($#,##0)"#, r#",0-|1|0"#),
        (r#"$#,##0.00_);($#,##0.00)"#, r#",2|0|0"#),
        (r#"$#,##0.00_);[Red]($#,##0.00)"#, r#",2-|1|0"#),
        (r#"0%"#, r#"P0|0|0"#),
        (r#"0.00%"#, r#"P2|0|0"#),
        (r#"0.00E+00"#, r#"S2|0|0"#),
        (r#"# ?/?"#, r#"G|0|0"#),
        (r#"# ??/??"#, r#"G|0|0"#),
        (r#"m/d/yy"#, r#"D4|0|0"#),
        (r#"d-mmm-yy"#, r#"D1|0|0"#),
        (r#"d-mmm"#, r#"D2|0|0"#),
        (r#"mmm-yy"#, r#"D3|0|0"#),
        (r#"h:mm AM/PM"#, r#"D7|0|0"#),
        (r#"h:mm:ss AM/PM"#, r#"D6|0|0"#),
        (r#"h:mm"#, r#"D9|0|0"#),
        (r#"h:mm:ss"#, r#"D8|0|0"#),
        (r#"m/d/yy h:mm"#, r#"D4|0|0"#),
        (r#"mm:ss"#, r#"G|0|0"#),
        (r#"[h]:mm:ss"#, r#"G|0|0"#),
        (r#"@"#, r#"G|0|0"#),
        (r#"0.0"#, r#"F1|0|0"#),
        (r#"#,##0.000"#, r#",3|0|0"#),
        (r#"[Red]0"#, r#"F0|0|0"#),
        (r#"0;[Red]-0"#, r#"F0-|1|0"#),
        (r#"(0)"#, r#"F0()|0|1"#),
        (r#"0_)"#, r#"F0|0|0"#),
        (r#""abc"0"#, r#"F0|0|0"#),
        (r#"##0.0E+0"#, r#"S1|0|0"#),
        (r#"yyyy-mm-dd"#, r#"G|0|0"#),
        (r#"dddd"#, r#"G|0|0"#),
        (r#"[$-409]mmmm d, yyyy"#, r#"D2|0|0"#),
        (r#";;;"#, r#"H|0|0"#),
        (r#"$#,##0"#, r#",0|0|0"#),
        (r#"#,##0;(#,##0)"#, r#",0|0|0"#),
        (r#"0.00;[Blue]-0.00"#, r#"F2-|1|0"#),
        (r#"[Color10]0"#, r#"F0|0|0"#),
        (r#"0.000%"#, r#"P3|0|0"#),
        (r#"? ?"#, r#"F0|0|0"#),
        (r#"#,##0,,"#, r#",0|0|0"#),
        (r#"mmmm"#, r#"G|0|0"#),
        (r#"General;[Red]General"#, r#"G-|1|0"#),
        (r#"[<100]0;0.00"#, r#"F0|0|0"#),
        (r#"€#,##0.00"#, r#",2|0|0"#),
        (r#"0 "kg""#, r#"F0|0|0"#),
        (r#"hh:mm:ss.000"#, r#"D8|0|0"#),
        (r#"[mm]:ss"#, r#"G|0|0"#),
        (r#"d/m/yyyy"#, r#"D1|0|0"#),
        (r#"mm/dd/yyyy hh:mm"#, r#"D4|0|0"#),
        (r#"0.00000000000000000"#, r#"F15|0|0"#),
        (r#"#,##0.00;[Red]#,##0.00"#, r#",2-|1|0"#),
        (r#"0;-0;;@"#, r#"F0|0|0"#),
        (r#"_(* #,##0_);_(* (#,##0);_(* "-"_);_(@_)"#, r#",0|0|0"#),
        (r#"_($* #,##0.00_);_($* (#,##0.00);_($* "-"??_);_(@_)"#, r#",2|0|0"#),
        (r#"yyyy"#, r#"G|0|0"#),
        (r#"0.0%;(0.0%)"#, r#"P1|0|0"#),
        (r#"-0"#, r#"F0|0|0"#),
        (r#"[Red]General"#, r#"G|0|0"#),
        (r#"mm"#, r#"G|0|0"#),
        (r#"s"#, r#"G|0|0"#),
        (r#"0E+0"#, r#"S0|0|0"#),
        (r#"#"#, r#"F0|0|0"#),
        (r#"0.##"#, r#"F2|0|0"#),
        (r#"#,#"#, r#",0|0|0"#),
    ];
    let mut bad = Vec::new();
    for (code, want) in rows {
        let got =
            ["format", "color", "parentheses"].iter().map(|k| show(&eval_fmt(code, &format!("CELL(\"{k}\",F1)")))).collect::<Vec<_>>().join("|");
        if got != *want {
            bad.push(format!("{code:?}: got {got}, Excel {want}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
