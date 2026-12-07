//! Save as Excel Binary Workbook (`.xlsb`, [MS-XLSB]): the core writer. Every test writes a workbook
//! built in code with `write_xlsb`, reads it back with our own `read_xlsb`, and compares.

use std::sync::Arc;

use gridcraft_core::{CellError, CellRef, RangeRef, Value};
use gridcraft_model::*;

use crate::package::Package;
use crate::{read_xlsb, write_xlsb, xlsb_save_losses};

fn at(a: &str) -> CellRef {
    CellRef::parse(a).unwrap()
}

fn rr(a: &str) -> RangeRef {
    RangeRef::parse(a).unwrap()
}

fn round_trip(wb: &Workbook) -> Workbook {
    let bytes = write_xlsb(wb).expect("write_xlsb");
    read_xlsb(&bytes).expect("read_xlsb of our own .xlsb").0
}

fn formula_text(sheet: &Sheet, a: &str) -> Option<String> {
    sheet.cells.get(at(a)).and_then(|c| c.formula.as_ref()).map(|f| f.text.trim_start_matches('=').to_string())
}

fn note(text: &str) -> Comment {
    Comment {
        author: "A".into(),
        text: text.into(),
        replies: vec![],
        threaded: false,
        resolved: false,
        visible: false,
        dates: vec![],
        note_box: None,
        picture_fill: None,
        note_shape: None,
        note_runs: None,
    }
}

#[test]
fn package_parts_are_binary() {
    let mut wb = Workbook::new();
    wb.sheet_mut(0).unwrap().set_value(at("A1"), Value::text("x"));
    let bytes = write_xlsb(&wb).unwrap();
    let pkg = Package::open(&bytes).unwrap();
    for part in ["xl/workbook.bin", "xl/worksheets/sheet1.bin", "xl/styles.bin", "xl/sharedStrings.bin"] {
        assert!(pkg.has(part), "{part} missing; parts: {:?}", pkg.names());
    }
    assert!(!pkg.has("xl/workbook.xml"));
}

#[test]
fn values_sheets_and_visibility_round_trip() {
    let mut wb = Workbook::new();
    let cases: Vec<(&str, Value)> = vec![
        ("A1", Value::Number(100.0)),     // fits an RK
        ("A2", Value::Number(1.5)),       // RK with the x100 flag or a real
        ("A3", Value::Number(-0.000123)), // a real
        ("A4", Value::Number(1e300)),
        ("A5", Value::Number(123456789.0)),
        ("B1", Value::text("Region")),
        ("B2", Value::text("ünïcødé 漢字 😀")),
        ("B3", Value::text("line\nbreak")),
        ("B4", Value::text("Region")), // a repeated shared string
        ("C1", Value::Bool(true)),
        ("C2", Value::Bool(false)),
        ("D1", Value::Error(CellError::NA)),
        ("D2", Value::Error(CellError::Div0)),
        ("D3", Value::Error(CellError::Ref)),
        ("D4", Value::Error(CellError::Value)),
        ("D5", Value::Error(CellError::Name)),
        ("D6", Value::Error(CellError::Num)),
        ("D7", Value::Error(CellError::Null)),
    ];
    {
        let s = wb.sheet_mut(0).unwrap();
        for (a, v) in &cases {
            s.set_value(at(a), v.clone());
        }
    }
    let mut hidden = Sheet::new("Hidden one");
    hidden.visibility = Visibility::Hidden;
    hidden.set_value(at("XFD1048576"), Value::Number(5.0));
    wb.sheets.push(Arc::new(hidden));
    let mut very = Sheet::new("2024");
    very.visibility = Visibility::VeryHidden;
    wb.sheets.push(Arc::new(very));

    let back = round_trip(&wb);
    assert_eq!(back.sheets.len(), 3);
    for (a, v) in &cases {
        assert_eq!(back.sheets[0].value(at(a)), *v, "{a}");
    }
    assert_eq!(back.sheets[1].name, "Hidden one");
    assert_eq!(back.sheets[1].visibility, Visibility::Hidden);
    assert_eq!(back.sheets[1].value(at("XFD1048576")), Value::Number(5.0));
    assert_eq!(back.sheets[2].name, "2024");
    assert_eq!(back.sheets[2].visibility, Visibility::VeryHidden);
}

#[test]
fn formulas_round_trip_with_cached_values() {
    let mut wb = Workbook::new();
    wb.names.push(DefinedName { name: "Rate".into(), scope: None, formula: "0.07".into(), comment: String::new(), hidden: false });
    let mut two = Sheet::new("Sheet2");
    two.set_value(at("A1"), Value::Number(7.0));
    // (cell, formula, cached value)
    let formulas: Vec<(&str, &str, Value)> = vec![
        ("B1", "SUM(A1:A3)*2", Value::Number(12.0)),
        ("B2", "A1+$A$2-A$3/$A3", Value::Number(1.0)),
        ("B3", "Sheet2!A1", Value::Number(7.0)),
        ("B4", "IF(A1>1,\"yes\",\"no\")", Value::text("yes")),
        ("B5", "ISNUMBER(A1)", Value::Bool(true)),
        ("B6", "1/0", Value::Error(CellError::Div0)),
        ("B7", "Rate*2", Value::Number(0.14)),
        ("B8", "SUM({1,2;3,4})", Value::Number(10.0)),
        ("B9", "-A1%", Value::Number(-0.01)),
        ("B10", "SUM(A1:A2 A2:A3)", Value::Number(2.0)),
        ("B11", "SUM((A1,A3))", Value::Number(4.0)),
        ("B12", "CONCATENATE(\"a\",\"b\")&TEXT(1,\"0.0\")", Value::text("ab1.0")),
        ("B13", "ROUND(2.567,1)", Value::Number(2.6)),
        ("B14", "IFERROR(1/0,)", Value::Number(0.0)),
        ("B15", "SUMIFS(A1:A3,A1:A3,\">1\")", Value::Number(5.0)), // Ftab beyond BIFF8 (_xlfn-free in Excel 2007)
        ("B16", "_xlfn.CONCAT(\"a\",\"b\")", Value::text("ab")),   // a future function
        ("B17", "Sheet2!$A$1:$A$2", Value::Number(7.0)),
    ];
    {
        let s = wb.sheet_mut(0).unwrap();
        for (i, v) in [1.0, 2.0, 3.0].into_iter().enumerate() {
            s.set_value(CellRef::new(i as u32, 0), Value::Number(v));
        }
        for (a, f, v) in &formulas {
            let mut c = Cell::formula(Formula::new(f));
            c.value = v.clone();
            s.cells.set(at(a), c);
        }
    }
    wb.sheets.push(Arc::new(two));
    assert!(xlsb_save_losses(&wb).is_empty(), "{:?}", xlsb_save_losses(&wb));

    let back = round_trip(&wb);
    for (a, f, v) in &formulas {
        // A future function may come back with or without its `_xlfn.` prefix, as the reader shows it.
        let got = formula_text(&back.sheets[0], a);
        assert_eq!(got.as_deref().map(|t| t.replace("_xlfn.", "")), Some(f.replace("_xlfn.", "")), "{a}: formula {f}");
        assert_eq!(back.sheets[0].value(at(a)), *v, "{a}: cached value of {f}");
    }
    assert_eq!(back.names.iter().find(|n| n.name == "Rate").map(|n| n.formula.as_str()), Some("0.07"));
}

#[test]
fn single_cell_array_formula_round_trips() {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    s.set_value(at("A1"), Value::Number(1.0));
    s.set_value(at("A2"), Value::Number(2.0));
    let mut arr = Formula::new("SUM(A1:A2*2)");
    arr.array = Some(rr("C1:C1"));
    let mut c = Cell::formula(arr);
    c.value = Value::Number(6.0);
    s.cells.set(at("C1"), c);
    let back = round_trip(&wb);
    let f = back.sheets[0].cells.get(at("C1")).and_then(|c| c.formula.clone()).expect("array formula kept");
    assert_eq!(f.text.trim_start_matches('='), "SUM(A1:A2*2)");
    assert_eq!(f.array, Some(rr("C1:C1")));
    assert_eq!(back.sheets[0].value(at("C1")), Value::Number(6.0));
}

/// Measured with Excel (2026-12-06): an array formula record over more than one cell, written
/// the way this writer wrote it, makes Excel fail to open the file. Until the multi-cell layout
/// is verified against Excel, such a formula is saved as its values and listed as a loss.
#[test]
fn multi_cell_array_formula_is_saved_as_values_and_listed() {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    s.set_value(at("A1"), Value::Number(1.0));
    s.set_value(at("A2"), Value::Number(2.0));
    let mut arr = Formula::new("A1:A2*2");
    arr.array = Some(rr("C1:C2"));
    let mut c = Cell::formula(arr);
    c.value = Value::Number(2.0);
    s.cells.set(at("C1"), c);
    s.set_value(at("C2"), Value::Number(4.0));
    assert_eq!(xlsb_save_losses(&wb).len(), 1, "the formula saved as its values is the one loss");
    let back = round_trip(&wb);
    assert_eq!(formula_text(&back.sheets[0], "C1"), None);
    assert_eq!(back.sheets[0].value(at("C1")), Value::Number(2.0));
    assert_eq!(back.sheets[0].value(at("C2")), Value::Number(4.0));
}

#[test]
fn styles_round_trip() {
    let mut wb = Workbook::new();
    let bold_red = wb.styles.derive(StyleId::DEFAULT, |s| {
        s.font.bold = true;
        s.font.italic = true;
        s.font.size = 14.0;
        s.font.name = "Arial".into();
        s.font.color = Color::Rgb(0xFF0000);
        s.borders.bottom = BorderLine { style: BorderStyle::Double, color: Color::Rgb(0x0000FF) };
    });
    let money = wb.styles.derive(StyleId::DEFAULT, |s| s.num_fmt = NumFmt::new("#,##0.00 \"€\""));
    let pct = wb.styles.derive(StyleId::DEFAULT, |s| s.num_fmt = NumFmt::new("0.00%"));
    let themed = wb.styles.derive(StyleId::DEFAULT, |s| s.font.color = Color::Theme(4, 400));
    {
        let s = wb.sheet_mut(0).unwrap();
        for (a, st) in [("A1", bold_red), ("A2", money), ("A3", pct), ("A4", themed)] {
            s.cells.set(at(a), Cell { value: Value::Number(1.0), formula: None, style: st, py: None });
        }
    }
    let back = round_trip(&wb);
    let style_at = |a: &str| back.styles.get(back.sheets[0].cells.get(at(a)).map(|c| c.style).unwrap_or(StyleId::DEFAULT)).clone();
    let a1 = style_at("A1");
    let want = wb.styles.get(bold_red);
    assert!(a1.font.bold && a1.font.italic);
    assert_eq!(a1.font.size, 14.0);
    assert_eq!(a1.font.name, "Arial");
    assert_eq!(a1.font.color, want.font.color);
    assert_eq!(a1.borders.bottom, want.borders.bottom);
    assert_eq!(style_at("A2").num_fmt, wb.styles.get(money).num_fmt);
    assert_eq!(style_at("A3").num_fmt, wb.styles.get(pct).num_fmt);
    assert_eq!(style_at("A4").font.color, Color::Theme(4, 400));
}

#[test]
fn layout_names_and_print_setup_round_trip() {
    let mut wb = Workbook::new();
    wb.sheets.push(Arc::new(Sheet::new("Two")));
    wb.names.push(DefinedName { name: "Local".into(), scope: Some(1), formula: "Two!$A$1".into(), comment: String::new(), hidden: true });
    wb.names.push(DefinedName { name: "Block".into(), scope: None, formula: "Sheet1!$A$1:$B$4".into(), comment: String::new(), hidden: false });
    {
        let s = wb.sheet_mut(0).unwrap();
        s.set_value(at("A1"), Value::Number(1.0));
        s.cols.insert(1, LineInfo { size: Some(100.0), custom: true, ..Default::default() });
        s.cols.insert(3, LineInfo { hidden: true, outline: 1, ..Default::default() });
        s.rows.insert(0, LineInfo { size: Some(30.0), ..Default::default() });
        s.rows.insert(9, LineInfo { hidden: true, ..Default::default() });
        s.merges.push(rr("A20:C21"));
        s.freeze = Some((1, 2));
        s.tab_color = Some(Color::Rgb(0x00B050));
        s.print.orientation = Orientation::Landscape;
        s.print.margins = [0.5, 0.6, 0.7, 0.8, 0.2, 0.25];
    }
    let back = round_trip(&wb);
    let (a, b) = (&wb.sheets[0], &back.sheets[0]);
    assert_eq!(b.cols.get(&1).and_then(|c| c.size), Some(100.0));
    assert!(b.cols.get(&3).is_some_and(|c| c.hidden && c.outline == 1));
    assert_eq!(b.rows.get(&0).and_then(|r| r.size), Some(30.0));
    assert!(b.rows.get(&9).is_some_and(|r| r.hidden));
    assert_eq!(b.merges, a.merges);
    assert_eq!(b.freeze, a.freeze);
    assert_eq!(b.tab_color, a.tab_color);
    assert_eq!(b.print.orientation, Orientation::Landscape);
    assert_eq!(b.print.margins, a.print.margins);
    let local = back.names.iter().find(|n| n.name == "Local").expect("sheet-scoped name kept");
    assert_eq!((local.scope, local.hidden, local.formula.as_str()), (Some(1), true, "Two!$A$1"));
    assert_eq!(back.names.iter().find(|n| n.name == "Block").map(|n| n.formula.as_str()), Some("Sheet1!$A$1:$B$4"));
}

#[test]
fn content_not_written_yet_is_listed_and_the_rest_is_saved() {
    let mut wb = Workbook::new();
    {
        let s = wb.sheet_mut(0).unwrap();
        s.set_value(at("A1"), Value::Number(3.0));
        s.comments.insert(at("A1"), note("a note"));
        let mut lambda = Cell::formula(Formula::new("LAMBDA(x,x+1)(2)"));
        lambda.value = Value::Number(3.0);
        s.cells.set(at("B1"), lambda);
    }
    let losses = xlsb_save_losses(&wb);
    assert!(losses.len() >= 2, "a note and an unencodable formula are two kinds: {losses:?}");
    let mut dedup = losses.clone();
    dedup.dedup();
    assert_eq!(dedup, losses, "each kind listed once");
    let back = round_trip(&wb);
    assert_eq!(back.sheets[0].value(at("A1")), Value::Number(3.0));
    // The formula the encoder can't write is kept as its value, never half-written.
    assert_eq!(back.sheets[0].value(at("B1")), Value::Number(3.0));
    assert_eq!(formula_text(&back.sheets[0], "B1"), None);

    let mut plain = Workbook::new();
    plain.sheet_mut(0).unwrap().set_value(at("A1"), Value::Number(1.0));
    assert!(xlsb_save_losses(&plain).is_empty());
}
