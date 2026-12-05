//! CELL("prefix") over every horizontal alignment and over non-text values, as measured in Microsoft 365 Excel
//! (en-US, CalculateFull) on a synthetic probe workbook: Center Across Selection text reports "^", and a cell
//! whose value is the empty text (`=""`) reports no prefix.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, HAlign, Style, Workbook};

/// Puts `cell` in F1 with the given alignment, then evaluates CELL("prefix",F1) in A1.
fn prefix(cell: Option<Cell>, h: HAlign) -> Value {
    let mut wb = Workbook::new();
    let mut style = Style::default();
    style.align.h = h;
    let id = wb.styles.intern(style);
    let target = CellRef::new(0, 5);
    let sheet = wb.sheet_mut(0).unwrap();
    if let Some(c) = cell {
        sheet.cells.set(target, c);
    }
    sheet.set_style(target, id);
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new("CELL(\"prefix\",F1)")));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn text(s: &str) -> Option<Cell> {
    Some(Cell::value(Value::text(s.to_string())))
}

fn formula(f: &str) -> Option<Cell> {
    Some(Cell::formula(Formula::new(f)))
}

#[test]
fn cell_prefix_matches_excel_1205h() {
    use HAlign::*;
    let rows: Vec<(&str, Option<Cell>, HAlign, &str)> = vec![
        ("text left", text("abc"), Left, "'"),
        ("text center", text("abc"), Center, "^"),
        ("text right", text("abc"), Right, "\""),
        ("text fill", text("abc"), Fill, "\\"),
        ("text justify", text("abc"), Justify, "'"),
        ("text center across selection", text("abc"), CenterAcross, "^"),
        ("text distributed", text("abc"), Distributed, "'"),
        ("text general", text("abc"), General, "'"),
        ("number left", Some(Cell::value(Value::Number(12.0))), Left, ""),
        ("number center across selection", Some(Cell::value(Value::Number(12.0))), CenterAcross, ""),
        ("number right", Some(Cell::value(Value::Number(12.0))), Right, ""),
        ("typed 'quoted text", text("quoted"), General, "'"),
        ("=1/0", formula("1/0"), General, ""),
        ("=\"\" (empty text)", formula("\"\""), General, ""),
        ("blank", None, General, ""),
        ("TRUE", Some(Cell::value(Value::Bool(true))), General, ""),
        ("=ROW()", formula("ROW()"), General, ""),
    ];
    let mut bad = Vec::new();
    for (label, cell, h, want) in rows {
        let got = match prefix(cell, h) {
            Value::Text(t) => t.to_string(),
            other => format!("{other:?}"),
        };
        if got != want {
            bad.push(format!("{label} ({h:?}): got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} rows differ:\n{}", bad.len(), bad.join("\n"));
}
