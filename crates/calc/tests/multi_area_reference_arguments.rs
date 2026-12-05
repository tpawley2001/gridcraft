//! Multi-area (union) references passed where one range or one value is needed: lookups #N/A, ROW/COLUMN/FILTER
//! #REF!, value and array parameters #VALUE!, N/T keep the first area's top-left cell, and TYPE intersects in a
//! legacy formula. Expected values measured from Microsoft 365 Excel's CalculateFull results of a synthetic probe
//! workbook (legacy formulas, each probe in column B of the row given); no Excel-produced bytes are included.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// E2=30, E3=45, E4 blank, E5=30, E6=52, E7=30, E8=18; F2:F8 = a,b,c,a,d,e,f; formula in B<row> as a legacy formula.
fn eval_at(row: u32, formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (r, v) in [(2u32, 30.0), (3, 45.0), (5, 30.0), (6, 52.0), (7, 30.0), (8, 18.0)] {
        sheet.cells.set(CellRef::new(r - 1, 4), Cell::value(Value::Number(v)));
    }
    for (i, t) in ["a", "b", "c", "a", "d", "e", "f"].iter().enumerate() {
        sheet.cells.set(CellRef::new(i as u32 + 1, 5), Cell::value(Value::from(*t)));
    }
    let at = CellRef::new(row - 1, 1);
    let mut f = Formula::new(&format!("=IFERROR(({formula})&\"\",\"E\"&ERROR.TYPE({formula}))"));
    f.legacy = true;
    sheet.cells.set(at, Cell::formula(f));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

/// (row, probe expression, Excel's text of IFERROR((expr)&"","E"&ERROR.TYPE(expr)))
const ROWS: &[(u32, &str, &str)] = &[
    (1, r#"IFERROR((MATCH(30,(E2:E3,E7:E8),0))&"","E"&ERROR.TYPE(MATCH(30,(E2:E3,E7:E8),0)))"#, r#"E7"#),
    (2, r#"IFERROR((MATCH(30,(E2:E3,E7:E8),1))&"","E"&ERROR.TYPE(MATCH(30,(E2:E3,E7:E8),1)))"#, r#"E7"#),
    (3, r#"IFERROR((MATCH(30,(E2:E3,E7:E8),-1))&"","E"&ERROR.TYPE(MATCH(30,(E2:E3,E7:E8),-1)))"#, r#"E7"#),
    (4, r#"IFERROR((MATCH(30,(E2:E3,E2:E3),0))&"","E"&ERROR.TYPE(MATCH(30,(E2:E3,E2:E3),0)))"#, r#"E7"#),
    (5, r#"IFERROR((MATCH(30,(E2:E3),0))&"","E"&ERROR.TYPE(MATCH(30,(E2:E3),0)))"#, r#"1"#),
    (6, r#"IFERROR((MATCH(30,(E2:E3,E7),0))&"","E"&ERROR.TYPE(MATCH(30,(E2:E3,E7),0)))"#, r#"E7"#),
    (7, r#"IFERROR((MATCH("a",(F2:F3,F5),0))&"","E"&ERROR.TYPE(MATCH("a",(F2:F3,F5),0)))"#, r#"E7"#),
    (8, r#"IFERROR((MATCH(99,(E2:E3,E7:E8),0))&"","E"&ERROR.TYPE(MATCH(99,(E2:E3,E7:E8),0)))"#, r#"E7"#),
    (9, r#"IFERROR((XMATCH(30,(E2:E3,E7:E8)))&"","E"&ERROR.TYPE(XMATCH(30,(E2:E3,E7:E8))))"#, r#"E7"#),
    (10, r#"IFERROR((XLOOKUP(30,(E2:E3,E7:E8),F2:F5))&"","E"&ERROR.TYPE(XLOOKUP(30,(E2:E3,E7:E8),F2:F5)))"#, r#"E7"#),
    (11, r#"IFERROR((XLOOKUP(30,E2:E5,(F2:F3,F4:F5)))&"","E"&ERROR.TYPE(XLOOKUP(30,E2:E5,(F2:F3,F4:F5))))"#, r#"E7"#),
    (12, r#"IFERROR((VLOOKUP(30,(E2:F3,E7:F8),2,FALSE))&"","E"&ERROR.TYPE(VLOOKUP(30,(E2:F3,E7:F8),2,FALSE)))"#, r#"E7"#),
    (13, r#"IFERROR((HLOOKUP(30,(E2:F3,E7:F8),1,FALSE))&"","E"&ERROR.TYPE(HLOOKUP(30,(E2:F3,E7:F8),1,FALSE)))"#, r#"E7"#),
    (14, r#"IFERROR((LOOKUP(30,(E2:E3,E7:E8)))&"","E"&ERROR.TYPE(LOOKUP(30,(E2:E3,E7:E8))))"#, r#"E7"#),
    (15, r#"IFERROR((LOOKUP(30,E2:E3,(F2:F3,F4)))&"","E"&ERROR.TYPE(LOOKUP(30,E2:E3,(F2:F3,F4))))"#, r#"E7"#),
    (16, r#"IFERROR((COUNTIF((E2:E3,E7:E8),30))&"","E"&ERROR.TYPE(COUNTIF((E2:E3,E7:E8),30)))"#, r#"E3"#),
    (17, r#"IFERROR((SUMIF((E2:E3,E7:E8),30))&"","E"&ERROR.TYPE(SUMIF((E2:E3,E7:E8),30)))"#, r#"E3"#),
    (18, r#"IFERROR((COUNTIFS((E2:E3,E7:E8),30))&"","E"&ERROR.TYPE(COUNTIFS((E2:E3,E7:E8),30)))"#, r#"E3"#),
    (19, r#"IFERROR((TYPE((E2,E3)))&"","E"&ERROR.TYPE(TYPE((E2,E3))))"#, r#"16"#),
    (20, r#"IFERROR((TYPE((E2:E3,E7:E8)))&"","E"&ERROR.TYPE(TYPE((E2:E3,E7:E8))))"#, r#"16"#),
    (21, r#"IFERROR((TYPE((E2:E3)))&"","E"&ERROR.TYPE(TYPE((E2:E3))))"#, r#"16"#),
    (22, r#"IFERROR((TYPE(E2:E3))&"","E"&ERROR.TYPE(TYPE(E2:E3)))"#, r#"16"#),
    (23, r#"IFERROR((TYPE(E2 E2:E3))&"","E"&ERROR.TYPE(TYPE(E2 E2:E3)))"#, r#"1"#),
    (24, r#"IFERROR((TYPE((E2:E3,E2:E3)))&"","E"&ERROR.TYPE(TYPE((E2:E3,E2:E3))))"#, r#"16"#),
    (25, r#"IFERROR((TYPE(INDEX((E2:E3,E7:E8),,,2)))&"","E"&ERROR.TYPE(TYPE(INDEX((E2:E3,E7:E8),,,2))))"#, r#"16"#),
    (26, r#"IFERROR((TYPE((E2:E3 E2)))&"","E"&ERROR.TYPE(TYPE((E2:E3 E2))))"#, r#"1"#),
    (27, r#"IFERROR((ERROR.TYPE((E2,E3)))&"","E"&ERROR.TYPE(ERROR.TYPE((E2,E3))))"#, r#"3"#),
    (28, r#"IFERROR((ISERROR((E2,E3)))&"","E"&ERROR.TYPE(ISERROR((E2,E3))))"#, r#"TRUE"#),
    (29, r#"IFERROR((ISNUMBER((E2,E3)))&"","E"&ERROR.TYPE(ISNUMBER((E2,E3))))"#, r#"FALSE"#),
    (30, r#"IFERROR((ISREF((E2,E3)))&"","E"&ERROR.TYPE(ISREF((E2,E3))))"#, r#"TRUE"#),
    (31, r#"IFERROR((ISTEXT((F2,F3)))&"","E"&ERROR.TYPE(ISTEXT((F2,F3))))"#, r#"FALSE"#),
    (32, r#"IFERROR((N((E2,E3)))&"","E"&ERROR.TYPE(N((E2,E3))))"#, r#"30"#),
    (33, r#"IFERROR((T((F2,F3)))&"","E"&ERROR.TYPE(T((F2,F3))))"#, r#"a"#),
    (34, r#"IFERROR((ROW((E2:E3,E7:E8)))&"","E"&ERROR.TYPE(ROW((E2:E3,E7:E8))))"#, r#"E4"#),
    (35, r#"IFERROR((COLUMN((E2:E3,G7:G8)))&"","E"&ERROR.TYPE(COLUMN((E2:E3,G7:G8))))"#, r#"E4"#),
    (36, r#"IFERROR((ROWS((E2:E3,E7:E8)))&"","E"&ERROR.TYPE(ROWS((E2:E3,E7:E8))))"#, r#"E4"#),
    (38, r#"IFERROR((CELL("contents",(E2,E3)))&"","E"&ERROR.TYPE(CELL("contents",(E2,E3))))"#, r#"30"#),
    (39, r#"IFERROR((SUM((E2,E3),E4))&"","E"&ERROR.TYPE(SUM((E2,E3),E4)))"#, r#"75"#),
    (40, r#"IFERROR((IF(TRUE,(E2,E3)))&"","E"&ERROR.TYPE(IF(TRUE,(E2,E3))))"#, r#"E3"#),
    (41, r#"IFERROR((CHOOSE(1,(E2,E3)))&"","E"&ERROR.TYPE(CHOOSE(1,(E2,E3))))"#, r#"E3"#),
    (42, r#"IFERROR((INDEX(CHOOSE(1,(E2,E3)),1,1,2))&"","E"&ERROR.TYPE(INDEX(CHOOSE(1,(E2,E3)),1,1,2)))"#, r#"45"#),
    (43, r#"IFERROR((XLOOKUP("a",(F2,F3),(E2,E3)))&"","E"&ERROR.TYPE(XLOOKUP("a",(F2,F3),(E2,E3))))"#, r#"E7"#),
    (44, r#"IFERROR((FILTER((E2:E3,E7:E8),TRUE))&"","E"&ERROR.TYPE(FILTER((E2:E3,E7:E8),TRUE)))"#, r#"E4"#),
    (45, r#"IFERROR((SORT((E2:E3,E7:E8)))&"","E"&ERROR.TYPE(SORT((E2:E3,E7:E8))))"#, r#"E3"#),
    (46, r#"IFERROR((UNIQUE((E2:E3,E7:E8)))&"","E"&ERROR.TYPE(UNIQUE((E2:E3,E7:E8))))"#, r#"E3"#),
    (47, r#"IFERROR((TRANSPOSE((E2:E3,E7:E8)))&"","E"&ERROR.TYPE(TRANSPOSE((E2:E3,E7:E8))))"#, r#"E3"#),
    (50, r#"IFERROR((TEXTJOIN(",",TRUE,(E2:E3,E7:E8)))&"","E"&ERROR.TYPE(TEXTJOIN(",",TRUE,(E2:E3,E7:E8))))"#, r#"E3"#),
    (51, r#"IFERROR((CONCAT((F2:F3,F5)))&"","E"&ERROR.TYPE(CONCAT((F2:F3,F5))))"#, r#"E3"#),
    (52, r#"IFERROR((SUMPRODUCT((E2:E3,E7:E8),(E2:E3,E7:E8)))&"","E"&ERROR.TYPE(SUMPRODUCT((E2:E3,E7:E8),(E2:E3,E7:E8))))"#, r#"E3"#),
    (53, r#"IFERROR((MMULT((E2,E3),1))&"","E"&ERROR.TYPE(MMULT((E2,E3),1)))"#, r#"E3"#),
    (54, r#"IFERROR((INDEX((E2:E3,E7:E8),1))&"","E"&ERROR.TYPE(INDEX((E2:E3,E7:E8),1)))"#, r#"30"#),
    (55, r#"IFERROR((OFFSET((E2,E3),1,0))&"","E"&ERROR.TYPE(OFFSET((E2,E3),1,0)))"#, r#"E3"#),
    (56, r#"IFERROR((INDIRECT("(E2,E3)"))&"","E"&ERROR.TYPE(INDIRECT("(E2,E3)")))"#, r#"E4"#),
    (57, r#"IFERROR((SUM(INDIRECT("E2,E3")))&"","E"&ERROR.TYPE(SUM(INDIRECT("E2,E3"))))"#, r#"E4"#),
    (58, r#"IFERROR((AREAS(INDIRECT("E2:E3")))&"","E"&ERROR.TYPE(AREAS(INDIRECT("E2:E3"))))"#, r#"1"#),
    (59, r#"IFERROR((MODE((E2:E3,E7:E8)))&"","E"&ERROR.TYPE(MODE((E2:E3,E7:E8))))"#, r#"E3"#),
    (60, r#"IFERROR((RANK.EQ(30,(E2:E3,E7:E8)))&"","E"&ERROR.TYPE(RANK.EQ(30,(E2:E3,E7:E8))))"#, r#"2"#),
    (61, r#"IFERROR((PERCENTRANK((E2:E3,E7:E8),30))&"","E"&ERROR.TYPE(PERCENTRANK((E2:E3,E7:E8),30)))"#, r#"0.333"#),
    (62, r#"IFERROR((STDEV((E2:E3,E7:E8)))&"","E"&ERROR.TYPE(STDEV((E2:E3,E7:E8))))"#, r#"11.056672193748"#),
    (63, r#"IFERROR((PRODUCT((E2:E3,E7:E8)))&"","E"&ERROR.TYPE(PRODUCT((E2:E3,E7:E8))))"#, r#"729000"#),
];

#[test]
fn multi_area_reference_arguments_match_excel() {
    let mut bad = Vec::new();
    for &(row, formula, want) in ROWS {
        let got = eval_at(row, formula);
        if got != Value::from(want) {
            bad.push(format!("B{row} {formula}: want {want:?}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), ROWS.len(), bad.join("\n"));
}

#[test]
fn dynamic_type_of_a_range_is_still_64() {
    let mut wb = Workbook::new();
    let at = CellRef::new(21, 1);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new("=TYPE(E2:E3)")));
    Calc::new().recalc_all(&mut wb);
    assert_eq!(wb.sheet(0).unwrap().value(at), Value::Number(64.0));
}
