//! CELL("format") on quoted-dollar currency formats and on the system long-date / long-time locale tags, as
//! measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook. Format codes are given
//! as stored in the file.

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

#[test]
fn cell_format_quoted_dollar_and_system_tags_match_excel() {
    let rows: &[(&str, &str)] = &[
        (r##""$"#,##0.00"##, "C2|0|0"),
        (r##""$"#,##0"##, "C0|0|0"),
        (r##"_("$"* #,##0.00_);_("$"* \(#,##0.00\);_("$"* "-"??_);_(@_)"##, "C2|0|0"),
        (r##"[$-F800]dddd\,\ mmmm\ dd\,\ yyyy"##, "G|0|0"),
        (r##"[$-F400]h:mm:ss\ AM/PM"##, "G|0|0"),
        (r##"\$#,##0.00"##, ",2|0|0"),
    ];
    let mut bad = Vec::new();
    for &(code, want) in rows {
        let got = eval_fmt(code, r#"=CELL("format",F1)&"|"&CELL("color",F1)&"|"&CELL("parentheses",F1)"#);
        if got != Value::text(want) {
            bad.push(format!("{code}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
