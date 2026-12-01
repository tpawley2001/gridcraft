//! ODDFPRICE/ODDFYIELD over long and short odd first periods, settlement in every quasi-coupon period, all bases (1130r)
//! Expected values measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

#[allow(dead_code)]
enum Want {
    Num(f64),
    Text(&'static str),
    Bool(bool),
    Err(&'static str),
}

fn set(wb: &mut Workbook, a1: &str, c: Cell) {
    wb.sheet_mut(0).unwrap().cells.set(CellRef::parse(a1).unwrap(), c);
}

fn book() -> Workbook {
    #[allow(unused_mut)]
    let mut wb = Workbook::new();
    set(
        &mut wb,
        "C1",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,12,15),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C2",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,12,15),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C3",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,12,15),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C4",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,12,15),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C5",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,12,15),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C6",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2008,12,15),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,98.5,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C7",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C8",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C9",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C10",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C11",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C12",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,98.5,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C13",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,8,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C14",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,8,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C15",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,8,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C16",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,8,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C17",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,8,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C18",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2008,8,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,98.5,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C19",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2007,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C20",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2007,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C21",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2007,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C22",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2007,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C23",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2007,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C24",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2007,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,98.5,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C25",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,1,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,6.25%,100,2,0)"#.into())),
    );
    set(
        &mut wb,
        "C26",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,1,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,6.25%,100,2,1)"#.into())),
    );
    set(
        &mut wb,
        "C27",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,1,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,6.25%,100,2,2)"#.into())),
    );
    set(
        &mut wb,
        "C28",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,1,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,6.25%,100,2,3)"#.into())),
    );
    set(
        &mut wb,
        "C29",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2008,1,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,6.25%,100,2,4)"#.into())),
    );
    set(
        &mut wb,
        "C30",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2008,1,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,98.5,100,2,1)"#.into())),
    );
    set(
        &mut wb,
        "C31",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2006,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,1,0)"#.into())),
    );
    set(
        &mut wb,
        "C32",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2006,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,1,1)"#.into())),
    );
    set(
        &mut wb,
        "C33",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2006,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,1,2)"#.into())),
    );
    set(
        &mut wb,
        "C34",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2006,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,1,3)"#.into())),
    );
    set(
        &mut wb,
        "C35",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2006,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,1,4)"#.into())),
    );
    set(
        &mut wb,
        "C36",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2006,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,98.5,100,1,1)"#.into())),
    );
    set(
        &mut wb,
        "C37",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C38",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C39",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C40",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C41",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C42",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,98.5,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C43",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,12,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C44",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,12,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C45",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,12,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C46",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,12,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C47",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,12,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C48",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2023,12,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,98.5,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C49",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,7,15),DATE(2025,8,31),DATE(2023,5,15),DATE(2024,2,29),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C50",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,7,15),DATE(2025,8,31),DATE(2023,5,15),DATE(2024,2,29),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C51",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,7,15),DATE(2025,8,31),DATE(2023,5,15),DATE(2024,2,29),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C52",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,7,15),DATE(2025,8,31),DATE(2023,5,15),DATE(2024,2,29),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C53",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,7,15),DATE(2025,8,31),DATE(2023,5,15),DATE(2024,2,29),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C54",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2023,7,15),DATE(2025,8,31),DATE(2023,5,15),DATE(2024,2,29),7.85%,98.5,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C55",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,28),DATE(2023,8,31),DATE(2024,2,28),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C56",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,28),DATE(2023,8,31),DATE(2024,2,28),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C57",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,28),DATE(2023,8,31),DATE(2024,2,28),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C58",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,28),DATE(2023,8,31),DATE(2024,2,28),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C59",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,28),DATE(2023,8,31),DATE(2024,2,28),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C60",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2023,10,15),DATE(2025,8,28),DATE(2023,8,31),DATE(2024,2,28),7.85%,98.5,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C61",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C62",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C63",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C64",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C65",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C66",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2023,10,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,98.5,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C67",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,7,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C68",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,7,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C69",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,7,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C70",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,7,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C71",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,7,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C72",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2023,7,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,98.5,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C73",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,7,31),DATE(2023,4,1),DATE(2024,1,31),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C74",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,7,31),DATE(2023,4,1),DATE(2024,1,31),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C75",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,7,31),DATE(2023,4,1),DATE(2024,1,31),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C76",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,7,31),DATE(2023,4,1),DATE(2024,1,31),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C77",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,7,31),DATE(2023,4,1),DATE(2024,1,31),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C78",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2023,10,15),DATE(2025,7,31),DATE(2023,4,1),DATE(2024,1,31),7.85%,98.5,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C79",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,9,15),DATE(2025,10,30),DATE(2023,3,1),DATE(2024,4,30),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C80",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,9,15),DATE(2025,10,30),DATE(2023,3,1),DATE(2024,4,30),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C81",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,9,15),DATE(2025,10,30),DATE(2023,3,1),DATE(2024,4,30),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C82",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,9,15),DATE(2025,10,30),DATE(2023,3,1),DATE(2024,4,30),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C83",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,9,15),DATE(2025,10,30),DATE(2023,3,1),DATE(2024,4,30),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C84",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2023,9,15),DATE(2025,10,30),DATE(2023,3,1),DATE(2024,4,30),7.85%,98.5,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C85",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,9,15),DATE(2024,2,29),7.85%,6.25%,100,4,0)"#.into())),
    );
    set(
        &mut wb,
        "C86",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,9,15),DATE(2024,2,29),7.85%,6.25%,100,4,1)"#.into())),
    );
    set(
        &mut wb,
        "C87",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,9,15),DATE(2024,2,29),7.85%,6.25%,100,4,2)"#.into())),
    );
    set(
        &mut wb,
        "C88",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,9,15),DATE(2024,2,29),7.85%,6.25%,100,4,3)"#.into())),
    );
    set(
        &mut wb,
        "C89",
        Cell::value(Value::Text(r#"ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,9,15),DATE(2024,2,29),7.85%,6.25%,100,4,4)"#.into())),
    );
    set(
        &mut wb,
        "C90",
        Cell::value(Value::Text(r#"ODDFYIELD(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,9,15),DATE(2024,2,29),7.85%,98.5,100,4,1)"#.into())),
    );
    wb
}

#[test]
fn odd_first_quasi_periods_measured() {
    let rows: &[(&str, &str, Want)] = &[
        ("B1", r#"=ODDFPRICE(DATE(2008,12,15),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,0)"#, Want::Num(113.37603817338004)),
        ("B2", r#"=ODDFPRICE(DATE(2008,12,15),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,1)"#, Want::Num(113.37590103512285)),
        ("B3", r#"=ODDFPRICE(DATE(2008,12,15),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,2)"#, Want::Num(113.13589343541888)),
        ("B4", r#"=ODDFPRICE(DATE(2008,12,15),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,3)"#, Want::Num(113.38199987793841)),
        ("B5", r#"=ODDFPRICE(DATE(2008,12,15),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,4)"#, Want::Num(113.37603817338004)),
        ("B6", r#"=ODDFYIELD(DATE(2008,12,15),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,98.5,100,4,1)"#, Want::Num(0.08007516774229602)),
        ("B7", r#"=ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,0)"#, Want::Num(113.35598004464211)),
        ("B8", r#"=ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,1)"#, Want::Num(113.35589787619001)),
        ("B9", r#"=ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,2)"#, Want::Num(113.11570961823966)),
        ("B10", r#"=ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,3)"#, Want::Num(113.33447159317097)),
        ("B11", r#"=ODDFPRICE(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,4)"#, Want::Num(113.35598004464211)),
        ("B12", r#"=ODDFYIELD(DATE(2008,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,98.5,100,4,1)"#, Want::Num(0.07992123809941525)),
        ("B13", r#"=ODDFPRICE(DATE(2008,8,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,0)"#, Want::Num(113.3242812063485)),
        ("B14", r#"=ODDFPRICE(DATE(2008,8,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,1)"#, Want::Num(113.32382543425064)),
        ("B15", r#"=ODDFPRICE(DATE(2008,8,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,2)"#, Want::Num(113.10530454326)),
        ("B16", r#"=ODDFPRICE(DATE(2008,8,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,3)"#, Want::Num(113.29700581274794)),
        ("B17", r#"=ODDFPRICE(DATE(2008,8,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,4)"#, Want::Num(113.3242812063485)),
        ("B18", r#"=ODDFYIELD(DATE(2008,8,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,98.5,100,4,1)"#, Want::Num(0.07955721761424708)),
        ("B19", r#"=ODDFPRICE(DATE(2007,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,0)"#, Want::Num(113.41138384686722)),
        ("B20", r#"=ODDFPRICE(DATE(2007,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,1)"#, Want::Num(113.4103844355224)),
        ("B21", r#"=ODDFPRICE(DATE(2007,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,2)"#, Want::Num(113.30066013683842)),
        ("B22", r#"=ODDFPRICE(DATE(2007,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,3)"#, Want::Num(113.41055608637164)),
        ("B23", r#"=ODDFPRICE(DATE(2007,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,4,4)"#, Want::Num(113.41138384686722)),
        ("B24", r#"=ODDFYIELD(DATE(2007,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,98.5,100,4,1)"#, Want::Num(0.07885396807391715)),
        ("B25", r#"=ODDFPRICE(DATE(2008,1,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,6.25%,100,2,0)"#, Want::Num(113.90197097170586)),
        ("B26", r#"=ODDFPRICE(DATE(2008,1,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,6.25%,100,2,1)"#, Want::Num(113.9001526658369)),
        ("B27", r#"=ODDFPRICE(DATE(2008,1,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,6.25%,100,2,2)"#, Want::Num(113.89901889092182)),
        ("B28", r#"=ODDFPRICE(DATE(2008,1,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,6.25%,100,2,3)"#, Want::Num(113.90043149363609)),
        ("B29", r#"=ODDFPRICE(DATE(2008,1,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,6.25%,100,2,4)"#, Want::Num(113.90197097170586)),
        ("B30", r#"=ODDFYIELD(DATE(2008,1,11),DATE(2021,3,1),DATE(2007,10,15),DATE(2009,3,1),7.85%,98.5,100,2,1)"#, Want::Num(0.07990413561622936)),
        ("B31", r#"=ODDFPRICE(DATE(2006,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,1,0)"#, Want::Num(114.12543195493312)),
        ("B32", r#"=ODDFPRICE(DATE(2006,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,1,1)"#, Want::Num(114.1241713631753)),
        ("B33", r#"=ODDFPRICE(DATE(2006,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,1,2)"#, Want::Num(114.12258753414605)),
        ("B34", r#"=ODDFPRICE(DATE(2006,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,1,3)"#, Want::Num(114.1241713631753)),
        ("B35", r#"=ODDFPRICE(DATE(2006,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,6.25%,100,1,4)"#, Want::Num(114.12543195493312)),
        ("B36", r#"=ODDFYIELD(DATE(2006,11,11),DATE(2021,3,1),DATE(2006,10,15),DATE(2009,3,1),7.85%,98.5,100,1,1)"#, Want::Num(0.07923855305554728)),
        ("B37", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,0)"#, Want::Num(101.15923629985284)),
        ("B38", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,1)"#, Want::Num(101.15180426481407)),
        ("B39", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,2)"#, Want::Num(101.16261512176081)),
        ("B40", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,3)"#, Want::Num(101.16128568693381)),
        ("B41", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,4)"#, Want::Num(101.15923629985284)),
        ("B42", r#"=ODDFYIELD(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,98.5,100,4,1)"#, Want::Num(0.07585862084655054)),
        ("B43", r#"=ODDFPRICE(DATE(2023,12,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,0)"#, Want::Num(100.91211469512501)),
        ("B44", r#"=ODDFPRICE(DATE(2023,12,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,1)"#, Want::Num(100.91735385741424)),
        ("B45", r#"=ODDFPRICE(DATE(2023,12,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,2)"#, Want::Num(100.89372306651336)),
        ("B46", r#"=ODDFPRICE(DATE(2023,12,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,3)"#, Want::Num(100.91776688979027)),
        ("B47", r#"=ODDFPRICE(DATE(2023,12,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,6.25%,100,4,4)"#, Want::Num(100.91211469512501)),
        ("B48", r#"=ODDFYIELD(DATE(2023,12,15),DATE(2025,8,31),DATE(2023,8,31),DATE(2024,2,29),7.85%,98.5,100,4,1)"#, Want::Num(0.07563404650096135)),
        ("B49", r#"=ODDFPRICE(DATE(2023,7,15),DATE(2025,8,31),DATE(2023,5,15),DATE(2024,2,29),7.85%,6.25%,100,4,0)"#, Want::Num(101.42941161449957)),
        ("B50", r#"=ODDFPRICE(DATE(2023,7,15),DATE(2025,8,31),DATE(2023,5,15),DATE(2024,2,29),7.85%,6.25%,100,4,1)"#, Want::Num(101.41257335536301)),
        ("B51", r#"=ODDFPRICE(DATE(2023,7,15),DATE(2025,8,31),DATE(2023,5,15),DATE(2024,2,29),7.85%,6.25%,100,4,2)"#, Want::Num(101.37221515244195)),
        ("B52", r#"=ODDFPRICE(DATE(2023,7,15),DATE(2025,8,31),DATE(2023,5,15),DATE(2024,2,29),7.85%,6.25%,100,4,3)"#, Want::Num(101.39786778470607)),
        ("B53", r#"=ODDFPRICE(DATE(2023,7,15),DATE(2025,8,31),DATE(2023,5,15),DATE(2024,2,29),7.85%,6.25%,100,4,4)"#, Want::Num(101.42941161449957)),
        ("B54", r#"=ODDFYIELD(DATE(2023,7,15),DATE(2025,8,31),DATE(2023,5,15),DATE(2024,2,29),7.85%,98.5,100,4,1)"#, Want::Num(0.0756476846014496)),
        ("B55", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,28),DATE(2023,8,31),DATE(2024,2,28),7.85%,6.25%,100,4,0)"#, Want::Num(102.76961701236364)),
        ("B56", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,28),DATE(2023,8,31),DATE(2024,2,28),7.85%,6.25%,100,4,1)"#, Want::Num(102.77024985476123)),
        ("B57", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,28),DATE(2023,8,31),DATE(2024,2,28),7.85%,6.25%,100,4,2)"#, Want::Num(102.77305348189975)),
        ("B58", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,28),DATE(2023,8,31),DATE(2024,2,28),7.85%,6.25%,100,4,3)"#, Want::Num(102.77128806789598)),
        ("B59", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,28),DATE(2023,8,31),DATE(2024,2,28),7.85%,6.25%,100,4,4)"#, Want::Num(102.76961701236364)),
        ("B60", r#"=ODDFYIELD(DATE(2023,10,15),DATE(2025,8,28),DATE(2023,8,31),DATE(2024,2,28),7.85%,98.5,100,4,1)"#, Want::Num(0.08701915205844525)),
        ("B61", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,0)"#, Want::Num(102.06206110547076)),
        ("B62", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,1)"#, Want::Num(102.06345733826001)),
        ("B63", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,2)"#, Want::Num(102.00036608976853)),
        ("B64", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,3)"#, Want::Num(102.05202603753968)),
        ("B65", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,4)"#, Want::Num(102.06206110547076)),
        ("B66", r#"=ODDFYIELD(DATE(2023,10,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,98.5,100,4,1)"#, Want::Num(0.08890568340419792)),
        ("B67", r#"=ODDFPRICE(DATE(2023,7,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,0)"#, Want::Num(102.40942255854898)),
        ("B68", r#"=ODDFPRICE(DATE(2023,7,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,1)"#, Want::Num(102.41230032048352)),
        ("B69", r#"=ODDFPRICE(DATE(2023,7,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,2)"#, Want::Num(102.37381424430005)),
        ("B70", r#"=ODDFPRICE(DATE(2023,7,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,3)"#, Want::Num(102.39806543962936)),
        ("B71", r#"=ODDFPRICE(DATE(2023,7,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,6.25%,100,4,4)"#, Want::Num(102.40942255854898)),
        ("B72", r#"=ODDFYIELD(DATE(2023,7,15),DATE(2025,3,15),DATE(2023,6,1),DATE(2024,3,15),7.85%,98.5,100,4,1)"#, Want::Num(0.08732437698502594)),
        ("B73", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,7,31),DATE(2023,4,1),DATE(2024,1,31),7.85%,6.25%,100,4,0)"#, Want::Num(102.6134190054525)),
        ("B74", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,7,31),DATE(2023,4,1),DATE(2024,1,31),7.85%,6.25%,100,4,1)"#, Want::Num(102.61563689274223)),
        ("B75", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,7,31),DATE(2023,4,1),DATE(2024,1,31),7.85%,6.25%,100,4,2)"#, Want::Num(102.52959809512349)),
        ("B76", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,7,31),DATE(2023,4,1),DATE(2024,1,31),7.85%,6.25%,100,4,3)"#, Want::Num(102.58397070353651)),
        ("B77", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,7,31),DATE(2023,4,1),DATE(2024,1,31),7.85%,6.25%,100,4,4)"#, Want::Num(102.6134190054525)),
        ("B78", r#"=ODDFYIELD(DATE(2023,10,15),DATE(2025,7,31),DATE(2023,4,1),DATE(2024,1,31),7.85%,98.5,100,4,1)"#, Want::Num(0.0869582066010079)),
        ("B79", r#"=ODDFPRICE(DATE(2023,9,15),DATE(2025,10,30),DATE(2023,3,1),DATE(2024,4,30),7.85%,6.25%,100,4,0)"#, Want::Num(101.29573241349915)),
        ("B80", r#"=ODDFPRICE(DATE(2023,9,15),DATE(2025,10,30),DATE(2023,3,1),DATE(2024,4,30),7.85%,6.25%,100,4,1)"#, Want::Num(101.27324915282257)),
        ("B81", r#"=ODDFPRICE(DATE(2023,9,15),DATE(2025,10,30),DATE(2023,3,1),DATE(2024,4,30),7.85%,6.25%,100,4,2)"#, Want::Num(101.21098318318913)),
        ("B82", r#"=ODDFPRICE(DATE(2023,9,15),DATE(2025,10,30),DATE(2023,3,1),DATE(2024,4,30),7.85%,6.25%,100,4,3)"#, Want::Num(101.264608405817)),
        ("B83", r#"=ODDFPRICE(DATE(2023,9,15),DATE(2025,10,30),DATE(2023,3,1),DATE(2024,4,30),7.85%,6.25%,100,4,4)"#, Want::Num(101.29573241349915)),
        ("B84", r#"=ODDFYIELD(DATE(2023,9,15),DATE(2025,10,30),DATE(2023,3,1),DATE(2024,4,30),7.85%,98.5,100,4,1)"#, Want::Num(0.07488545639417438)),
        ("B85", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,9,15),DATE(2024,2,29),7.85%,6.25%,100,4,0)"#, Want::Num(101.17167164564474)),
        ("B86", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,9,15),DATE(2024,2,29),7.85%,6.25%,100,4,1)"#, Want::Num(101.1639954973672)),
        ("B87", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,9,15),DATE(2024,2,29),7.85%,6.25%,100,4,2)"#, Want::Num(101.17510466689629)),
        ("B88", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,9,15),DATE(2024,2,29),7.85%,6.25%,100,4,3)"#, Want::Num(101.17357045832148)),
        ("B89", r#"=ODDFPRICE(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,9,15),DATE(2024,2,29),7.85%,6.25%,100,4,4)"#, Want::Num(101.17167164564474)),
        ("B90", r#"=ODDFYIELD(DATE(2023,10,15),DATE(2025,8,31),DATE(2023,9,15),DATE(2024,2,29),7.85%,98.5,100,4,1)"#, Want::Num(0.0759339535066913)),
    ];
    let mut wb = book();
    for (cell, f, _) in rows {
        set(&mut wb, cell, Cell::formula(Formula::new(f)));
    }
    Calc::new().recalc_all(&mut wb);
    let mut bad = Vec::new();
    for (cell, f, want) in rows {
        let got = wb.sheet(0).unwrap().value(CellRef::parse(cell).unwrap());
        let ok = match (want, &got) {
            // ODDFYIELD is solved iteratively and Excel's solver stops up to ~1e-10 short of the
            // exact root (direction varies by row), so yields are compared to 1e-9 absolute, as in
            // `day_odd_coupon_schedules`. Prices stay at 1e-9 relative.
            (Want::Num(w), Value::Number(g)) if f.contains("ODDFYIELD") => (w - g).abs() <= 1e-9,
            (Want::Num(w), Value::Number(g)) => (w - g).abs() <= 1e-9 * w.abs().max(1e-300) || w == g,
            (Want::Text(w), Value::Text(g)) => &**g == *w,
            (Want::Bool(w), Value::Bool(g)) => w == g,
            (Want::Err(w), Value::Error(e)) => CellError::parse(w) == Some(*e),
            _ => false,
        };
        if !ok {
            bad.push(format!("{cell} {f}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
