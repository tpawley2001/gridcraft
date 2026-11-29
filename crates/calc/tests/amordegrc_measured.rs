//! AMORDEGRC as Microsoft 365 Excel computes it (en-US, CalculateFull) on synthetic probe workbooks: every
//! distinct AMORDEGRC formula measured so far, with Excel's value. Formulas and values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let s = wb.sheet_mut(0).unwrap();
    let at = CellRef::new(0, 1);
    s.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn same(got: &Value, want: &Value) -> bool {
    match (got, want) {
        (Value::Number(g), Value::Number(w)) => (g - w).abs() <= 1e-9 * w.abs().max(1.0),
        _ => got == want,
    }
}

#[test]
fn amordegrc_matches_excel() {
    let rows: &[(&str, Value)] = &[
        (r#"=AMORDEGRC(2400,DATE(2008,2,15),DATE(YEAR(DATE(2008,2,15)),12,31),300,1,0.15,0)"#, Value::Number(604.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,2,15),DATE(YEAR(DATE(2008,2,15)),12,31),300,1,0.15,1)"#, Value::Number(605.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,2,15),DATE(YEAR(DATE(2008,2,15)),12,31),300,1,0.15,2)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(2400,DATE(2008,2,15),DATE(YEAR(DATE(2008,2,15)),12,31),300,1,0.15,3)"#, Value::Number(604.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,2,15),DATE(YEAR(DATE(2008,2,15)),12,31),300,1,0.15,4)"#, Value::Number(605.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,29),DATE(YEAR(DATE(2024,2,29)),12,31),300,1,0.15,0)"#, Value::Number(618.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,29),DATE(YEAR(DATE(2024,2,29)),12,31),300,1,0.15,1)"#, Value::Number(617.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,29),DATE(YEAR(DATE(2024,2,29)),12,31),300,1,0.15,2)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,29),DATE(YEAR(DATE(2024,2,29)),12,31),300,1,0.15,3)"#, Value::Number(616.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,29),DATE(YEAR(DATE(2024,2,29)),12,31),300,1,0.15,4)"#, Value::Number(618.0)),
        (r#"=AMORDEGRC(2400,DATE(2025,5,15),DATE(YEAR(DATE(2025,5,15)),12,31),300,1,0.15,0)"#, Value::Number(688.0)),
        (r#"=AMORDEGRC(2400,DATE(2025,5,15),DATE(YEAR(DATE(2025,5,15)),12,31),300,1,0.15,1)"#, Value::Number(687.0)),
        (r#"=AMORDEGRC(2400,DATE(2025,5,15),DATE(YEAR(DATE(2025,5,15)),12,31),300,1,0.15,2)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(2400,DATE(2025,5,15),DATE(YEAR(DATE(2025,5,15)),12,31),300,1,0.15,3)"#, Value::Number(687.0)),
        (r#"=AMORDEGRC(2400,DATE(2025,5,15),DATE(YEAR(DATE(2025,5,15)),12,31),300,1,0.15,4)"#, Value::Number(689.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,1,31),DATE(YEAR(DATE(2023,1,31)),12,31),300,1,0.15,0)"#, Value::Number(591.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,1,31),DATE(YEAR(DATE(2023,1,31)),12,31),300,1,0.15,1)"#, Value::Number(591.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,1,31),DATE(YEAR(DATE(2023,1,31)),12,31),300,1,0.15,2)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(2400,DATE(2023,1,31),DATE(YEAR(DATE(2023,1,31)),12,31),300,1,0.15,3)"#, Value::Number(591.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,1,31),DATE(YEAR(DATE(2023,1,31)),12,31),300,1,0.15,4)"#, Value::Number(591.0)),
        (r#"=AMORDEGRC(2400,DATE(2026,11,11),DATE(YEAR(DATE(2026,11,11)),12,31),300,1,0.15,0)"#, Value::Number(853.0)),
        (r#"=AMORDEGRC(2400,DATE(2026,11,11),DATE(YEAR(DATE(2026,11,11)),12,31),300,1,0.15,1)"#, Value::Number(854.0)),
        (r#"=AMORDEGRC(2400,DATE(2026,11,11),DATE(YEAR(DATE(2026,11,11)),12,31),300,1,0.15,2)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(2400,DATE(2026,11,11),DATE(YEAR(DATE(2026,11,11)),12,31),300,1,0.15,3)"#, Value::Number(854.0)),
        (r#"=AMORDEGRC(2400,DATE(2026,11,11),DATE(YEAR(DATE(2026,11,11)),12,31),300,1,0.15,4)"#, Value::Number(854.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),300,1,0.5,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),300,5,0.15,1)"#, Value::Number(158.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,29),DATE(YEAR(DATE(2024,2,29)),12,31),300,0,0.15,0)"#, Value::Number(753.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,29),DATE(YEAR(DATE(2024,2,29)),12,31),300,0,0.15,1)"#, Value::Number(755.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,29),DATE(YEAR(DATE(2024,2,29)),12,31),300,0,0.15,3)"#, Value::Number(757.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,29),DATE(YEAR(DATE(2024,2,29)),12,31),300,0,0.15,4)"#, Value::Number(753.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,28),DATE(YEAR(DATE(2024,2,28)),12,31),300,0,0.15,0)"#, Value::Number(758.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,28),DATE(YEAR(DATE(2024,2,28)),12,31),300,1,0.15,0)"#, Value::Number(616.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,28),DATE(YEAR(DATE(2024,2,28)),12,31),300,0,0.15,1)"#, Value::Number(755.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,28),DATE(YEAR(DATE(2024,2,28)),12,31),300,1,0.15,1)"#, Value::Number(617.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,28),DATE(YEAR(DATE(2024,2,28)),12,31),300,0,0.15,3)"#, Value::Number(757.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,28),DATE(YEAR(DATE(2024,2,28)),12,31),300,1,0.15,3)"#, Value::Number(616.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,28),DATE(YEAR(DATE(2024,2,28)),12,31),300,0,0.15,4)"#, Value::Number(755.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,2,28),DATE(YEAR(DATE(2024,2,28)),12,31),300,1,0.15,4)"#, Value::Number(617.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,3,1),DATE(YEAR(DATE(2024,3,1)),12,31),300,0,0.15,0)"#, Value::Number(750.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,3,1),DATE(YEAR(DATE(2024,3,1)),12,31),300,1,0.15,0)"#, Value::Number(619.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,3,1),DATE(YEAR(DATE(2024,3,1)),12,31),300,0,0.15,1)"#, Value::Number(750.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,3,1),DATE(YEAR(DATE(2024,3,1)),12,31),300,1,0.15,1)"#, Value::Number(619.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,3,1),DATE(YEAR(DATE(2024,3,1)),12,31),300,0,0.15,3)"#, Value::Number(752.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,3,1),DATE(YEAR(DATE(2024,3,1)),12,31),300,1,0.15,3)"#, Value::Number(618.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,3,1),DATE(YEAR(DATE(2024,3,1)),12,31),300,0,0.15,4)"#, Value::Number(748.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,3,1),DATE(YEAR(DATE(2024,3,1)),12,31),300,1,0.15,4)"#, Value::Number(620.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,2,28),DATE(YEAR(DATE(2023,2,28)),12,31),300,0,0.15,0)"#, Value::Number(753.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,2,28),DATE(YEAR(DATE(2023,2,28)),12,31),300,1,0.15,0)"#, Value::Number(618.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,2,28),DATE(YEAR(DATE(2023,2,28)),12,31),300,0,0.15,1)"#, Value::Number(755.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,2,28),DATE(YEAR(DATE(2023,2,28)),12,31),300,1,0.15,1)"#, Value::Number(617.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,2,28),DATE(YEAR(DATE(2023,2,28)),12,31),300,0,0.15,3)"#, Value::Number(755.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,2,28),DATE(YEAR(DATE(2023,2,28)),12,31),300,1,0.15,3)"#, Value::Number(617.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,2,28),DATE(YEAR(DATE(2023,2,28)),12,31),300,0,0.15,4)"#, Value::Number(755.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,2,28),DATE(YEAR(DATE(2023,2,28)),12,31),300,1,0.15,4)"#, Value::Number(617.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,3,1),DATE(YEAR(DATE(2023,3,1)),12,31),300,0,0.15,0)"#, Value::Number(750.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,3,1),DATE(YEAR(DATE(2023,3,1)),12,31),300,1,0.15,0)"#, Value::Number(619.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,3,1),DATE(YEAR(DATE(2023,3,1)),12,31),300,0,0.15,1)"#, Value::Number(752.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,3,1),DATE(YEAR(DATE(2023,3,1)),12,31),300,1,0.15,1)"#, Value::Number(618.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,3,1),DATE(YEAR(DATE(2023,3,1)),12,31),300,0,0.15,3)"#, Value::Number(752.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,3,1),DATE(YEAR(DATE(2023,3,1)),12,31),300,1,0.15,3)"#, Value::Number(618.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,3,1),DATE(YEAR(DATE(2023,3,1)),12,31),300,0,0.15,4)"#, Value::Number(748.0)),
        (r#"=AMORDEGRC(2400,DATE(2023,3,1),DATE(YEAR(DATE(2023,3,1)),12,31),300,1,0.15,4)"#, Value::Number(620.0)),
        (r#"=AMORDEGRC(2400,DATE(2020,2,29),DATE(YEAR(DATE(2020,2,29)),12,31),300,0,0.15,0)"#, Value::Number(753.0)),
        (r#"=AMORDEGRC(2400,DATE(2020,2,29),DATE(YEAR(DATE(2020,2,29)),12,31),300,1,0.15,0)"#, Value::Number(618.0)),
        (r#"=AMORDEGRC(2400,DATE(2020,2,29),DATE(YEAR(DATE(2020,2,29)),12,31),300,0,0.15,1)"#, Value::Number(755.0)),
        (r#"=AMORDEGRC(2400,DATE(2020,2,29),DATE(YEAR(DATE(2020,2,29)),12,31),300,1,0.15,1)"#, Value::Number(617.0)),
        (r#"=AMORDEGRC(2400,DATE(2020,2,29),DATE(YEAR(DATE(2020,2,29)),12,31),300,0,0.15,3)"#, Value::Number(757.0)),
        (r#"=AMORDEGRC(2400,DATE(2020,2,29),DATE(YEAR(DATE(2020,2,29)),12,31),300,1,0.15,3)"#, Value::Number(616.0)),
        (r#"=AMORDEGRC(2400,DATE(2020,2,29),DATE(YEAR(DATE(2020,2,29)),12,31),300,0,0.15,4)"#, Value::Number(753.0)),
        (r#"=AMORDEGRC(2400,DATE(2020,2,29),DATE(YEAR(DATE(2020,2,29)),12,31),300,1,0.15,4)"#, Value::Number(618.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,1,31),DATE(YEAR(DATE(2024,1,31)),12,31),300,0,0.15,0)"#, Value::Number(825.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,1,31),DATE(YEAR(DATE(2024,1,31)),12,31),300,1,0.15,0)"#, Value::Number(591.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,1,31),DATE(YEAR(DATE(2024,1,31)),12,31),300,0,0.15,1)"#, Value::Number(824.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,1,31),DATE(YEAR(DATE(2024,1,31)),12,31),300,1,0.15,1)"#, Value::Number(591.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,1,31),DATE(YEAR(DATE(2024,1,31)),12,31),300,0,0.15,3)"#, Value::Number(826.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,1,31),DATE(YEAR(DATE(2024,1,31)),12,31),300,1,0.15,3)"#, Value::Number(590.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,1,31),DATE(YEAR(DATE(2024,1,31)),12,31),300,0,0.15,4)"#, Value::Number(825.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,1,31),DATE(YEAR(DATE(2024,1,31)),12,31),300,1,0.15,4)"#, Value::Number(591.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,6,30),DATE(YEAR(DATE(2024,6,30)),12,31),300,0,0.15,0)"#, Value::Number(450.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,6,30),DATE(YEAR(DATE(2024,6,30)),12,31),300,1,0.15,0)"#, Value::Number(731.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,6,30),DATE(YEAR(DATE(2024,6,30)),12,31),300,0,0.15,1)"#, Value::Number(452.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,6,30),DATE(YEAR(DATE(2024,6,30)),12,31),300,1,0.15,1)"#, Value::Number(731.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,6,30),DATE(YEAR(DATE(2024,6,30)),12,31),300,0,0.15,3)"#, Value::Number(454.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,6,30),DATE(YEAR(DATE(2024,6,30)),12,31),300,1,0.15,3)"#, Value::Number(730.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,6,30),DATE(YEAR(DATE(2024,6,30)),12,31),300,0,0.15,4)"#, Value::Number(450.0)),
        (r#"=AMORDEGRC(2400,DATE(2024,6,30),DATE(YEAR(DATE(2024,6,30)),12,31),300,1,0.15,4)"#, Value::Number(731.0)),
        (r#"=AMORDEGRC(1,1,1,1,1,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),300,1,0.15,0)"#, Value::Number(776.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),300,1,0.15,1)"#, Value::Number(776.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),300,1,0.15,2)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),300,1,0.15,3)"#, Value::Number(776.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),300,1,0.15,4)"#, Value::Number(777.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2024,1,1),900,0,0.1,3)"#, Value::Number(100.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),900,0,0.1,1)"#, Value::Number(100.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2024,1,1),0,0,0.1,3)"#, Value::Number(250.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),0,0,0.1,1)"#, Value::Number(123.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),0,1,0.1,1)"#, Value::Number(219.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),0,2,0.1,1)"#, Value::Number(164.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),0,3,0.1,1)"#, Value::Number(123.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),0,4,0.1,1)"#, Value::Number(92.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),0,5,0.1,1)"#, Value::Number(69.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),0,6,0.1,1)"#, Value::Number(52.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,7,1),100,-0.5,0.2,0)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,7,1),100,0.5,0.2,0)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,7,1),100,1.5,0.2,0)"#, Value::Number(320.0)),
    ];
    let bad: Vec<String> = rows
        .iter()
        .map(|(f, want)| (f, want, eval(f)))
        .filter(|(_, want, got)| !same(got, want))
        .map(|(f, want, got)| format!("{f}: Excel {want:?}, got {got:?}"))
        .collect();
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
