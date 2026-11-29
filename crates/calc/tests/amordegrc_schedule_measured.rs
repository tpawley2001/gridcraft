//! AMORDEGRC depreciation schedule: coefficient bands by asset life, rounded per-period charges, the last two
//! periods splitting the remainder, the salvage floor and #NUM! for a life of two years or less.
//! Every expected value was measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 1);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn rows() -> Vec<(&'static str, Value)> {
    vec![
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,0,0.2,1)"#, Value::Number(197.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,1,0.2,1)"#, Value::Number(321.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,2,0.2,1)"#, Value::Number(193.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,3,0.2,1)"#, Value::Number(145.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,4,0.2,1)"#, Value::Number(145.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,5,0.2,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,0,0.21,1)"#, Value::Number(207.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,1,0.21,1)"#, Value::Number(333.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,2,0.21,1)"#, Value::Number(193.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,3,0.21,1)"#, Value::Number(133.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,4,0.21,1)"#, Value::Number(133.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,5,0.21,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,0,0.25,1)"#, Value::Number(185.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,1,0.25,1)"#, Value::Number(306.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,2,0.25,1)"#, Value::Number(255.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,3,0.25,1)"#, Value::Number(255.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,4,0.25,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,5,0.25,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,0,0.3,1)"#, Value::Number(222.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,1,0.3,1)"#, Value::Number(350.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,2,0.3,1)"#, Value::Number(214.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,3,0.3,1)"#, Value::Number(214.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,4,0.3,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,5,0.3,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,0,1/3,1)"#, Value::Number(247.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,1,1/3,1)"#, Value::Number(377.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,2,1/3,1)"#, Value::Number(377.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,3,1/3,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,4,1/3,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,5,1/3,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,0,0.34,1)"#, Value::Number(252.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,1,0.34,1)"#, Value::Number(374.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,2,0.34,1)"#, Value::Number(374.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,3,0.34,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,4,0.34,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,5,0.34,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,0,0.4,1)"#, Value::Number(296.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,1,0.4,1)"#, Value::Number(352.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,2,0.4,1)"#, Value::Number(352.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,3,0.4,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,4,0.4,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,5,0.4,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,0,0.45,1)"#, Value::Number(333.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,1,0.45,1)"#, Value::Number(334.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,2,0.45,1)"#, Value::Number(334.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,3,0.45,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,4,0.45,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,5,0.45,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,0,0.4999,1)"#, Value::Number(370.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,1,0.4999,1)"#, Value::Number(315.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,2,0.4999,1)"#, Value::Number(315.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,3,0.4999,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,4,0.4999,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,5,0.4999,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,0,0.5,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,1,0.5,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,2,0.5,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,3,0.5,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,4,0.5,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,5,0.5,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,0,0.75,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,1,0.75,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,2,0.75,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,3,0.75,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,4,0.75,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,5,0.75,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,0,1,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,1,1,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,2,1,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,3,1,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,4,1,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(1000,DATE(2023,1,1),DATE(2023,6,30),100,5,1,1)"#, Value::Error(CellError::Num)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),0,3,0.15,1)"#, Value::Number(303.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),0,4,0.15,1)"#, Value::Number(190.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),0,5,0.15,1)"#, Value::Number(158.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),0,6,0.15,1)"#, Value::Number(158.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),0,7,0.15,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),50,3,0.15,1)"#, Value::Number(303.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),50,4,0.15,1)"#, Value::Number(190.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),50,5,0.15,1)"#, Value::Number(158.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),50,6,0.15,1)"#, Value::Number(158.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),50,7,0.15,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),150,3,0.15,1)"#, Value::Number(303.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),150,4,0.15,1)"#, Value::Number(190.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),150,5,0.15,1)"#, Value::Number(158.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),150,6,0.15,1)"#, Value::Number(158.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),150,7,0.15,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),300,3,0.15,1)"#, Value::Number(303.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),300,4,0.15,1)"#, Value::Number(190.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),300,5,0.15,1)"#, Value::Number(158.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),300,6,0.15,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),300,7,0.15,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),400,3,0.15,1)"#, Value::Number(303.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),400,4,0.15,1)"#, Value::Number(190.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),400,5,0.15,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),400,6,0.15,1)"#, Value::Number(0.0)),
        (r#"=AMORDEGRC(2400,DATE(2008,8,19),DATE(2008,12,31),400,7,0.15,1)"#, Value::Number(0.0)),
    ]
}

#[test]
fn amordegrc_matches_excel_schedule() {
    let mut bad = Vec::new();
    for (f, want) in rows() {
        let got = eval(f);
        if got != want {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows().len(), bad.join("\n"));
}
