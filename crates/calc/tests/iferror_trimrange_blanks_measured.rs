//! IFERROR over a TRIMRANGE result turns the reference into values, and its empty cells become 0 there (while
//! TRIMRANGE handed straight to COUNTA or TEXTJOIN keeps them empty). Measured in Microsoft 365 Excel (en-US,
//! CalculateFull) 2026-11-28 on a synthetic probe workbook.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// J1:M3 = 1..12 row by row, K6 = 1, M6 = "t", L7 = 1/0, K8 = 2, J8 = 3; the rest of I4:N10 is empty.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    for i in 0..12u32 {
        s.cells.set(CellRef::new(i / 4, 9 + i % 4), Cell::value(Value::Number(f64::from(i + 1))));
    }
    s.cells.set(CellRef::new(5, 10), Cell::value(Value::Number(1.0)));
    s.cells.set(CellRef::new(5, 12), Cell::value(Value::text("t")));
    s.cells.set(CellRef::new(6, 11), Cell::formula(Formula::new("=1/0")));
    s.cells.set(CellRef::new(7, 10), Cell::value(Value::Number(2.0)));
    s.cells.set(CellRef::new(7, 9), Cell::value(Value::Number(3.0)));
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn iferror_over_trimrange_gives_zero_for_empty_cells() {
    let trimmed = "0|1|0|t|0|0|E|0|3|2|0|0";
    let rows_kept = "0|0|0|0|0|0|0|0|0|1|0|t|0|0|E|0|3|2|0|0|0|0|0|0|0|0|0|0";
    let rows: &[(&str, &str)] = &[
        ("", trimmed),
        (",0", rows_kept),
        (",1", "0|1|0|t|0|0|E|0|3|2|0|0|0|0|0|0|0|0|0|0"),
        (",2", "0|0|0|0|0|0|0|0|0|1|0|t|0|0|E|0|3|2|0|0"),
        (",3", trimmed),
        (",0,3", rows_kept),
        (",,1", "0|1|0|t|0|0|0|E|0|0|3|2|0|0|0"),
    ];
    for (extra, expected) in rows {
        let f = format!("=TEXTJOIN(\"|\",FALSE,IFERROR(TRIMRANGE($I$4:$N$10{extra}),\"E\"))");
        assert_eq!(eval(&f), Value::text(*expected), "{f}");
    }
}
