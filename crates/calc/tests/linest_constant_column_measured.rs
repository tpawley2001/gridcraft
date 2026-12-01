//! LINEST/LOGEST with a constant x column next to real ones: value and position of the constant, n, a second x, single constant x (1130t)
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
    set(&mut wb, "C1", Cell::value(Value::Text(r#"LOWER("Ⅷ")"#.into())));
    set(&mut wb, "G1", Cell::value(Value::Number(3.1)));
    set(&mut wb, "H1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "J1", Cell::value(Value::Number(2.5)));
    set(&mut wb, "K1", Cell::value(Value::Number(5.0)));
    set(&mut wb, "L1", Cell::value(Value::Number(0.0)));
    set(&mut wb, "M1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "N1", Cell::value(Value::Number(-3.5)));
    set(&mut wb, "O1", Cell::value(Value::Number(1000.0)));
    set(&mut wb, "P1", Cell::value(Value::Number(5.0)));
    set(&mut wb, "C2", Cell::value(Value::Text(r#"UPPER("Ⅷ")"#.into())));
    set(&mut wb, "G2", Cell::value(Value::Number(4.9)));
    set(&mut wb, "H2", Cell::value(Value::Number(2.0)));
    set(&mut wb, "J2", Cell::value(Value::Number(1.0)));
    set(&mut wb, "K2", Cell::value(Value::Number(5.0)));
    set(&mut wb, "L2", Cell::value(Value::Number(0.0)));
    set(&mut wb, "M2", Cell::value(Value::Number(1.0)));
    set(&mut wb, "N2", Cell::value(Value::Number(-3.5)));
    set(&mut wb, "O2", Cell::value(Value::Number(1000.0)));
    set(&mut wb, "P2", Cell::value(Value::Number(5.0)));
    set(&mut wb, "C3", Cell::value(Value::Text(r#"PROPER("Ⅷ")"#.into())));
    set(&mut wb, "G3", Cell::value(Value::Number(7.2)));
    set(&mut wb, "H3", Cell::value(Value::Number(3.0)));
    set(&mut wb, "J3", Cell::value(Value::Number(4.2)));
    set(&mut wb, "K3", Cell::value(Value::Number(5.0)));
    set(&mut wb, "L3", Cell::value(Value::Number(0.0)));
    set(&mut wb, "M3", Cell::value(Value::Number(1.0)));
    set(&mut wb, "N3", Cell::value(Value::Number(-3.5)));
    set(&mut wb, "O3", Cell::value(Value::Number(1000.0)));
    set(&mut wb, "P3", Cell::value(Value::Number(5.0)));
    set(&mut wb, "C4", Cell::value(Value::Text(r#"UNICODE(LOWER("Ⅷ"))"#.into())));
    set(&mut wb, "G4", Cell::value(Value::Number(8.8)));
    set(&mut wb, "H4", Cell::value(Value::Number(4.0)));
    set(&mut wb, "J4", Cell::value(Value::Number(3.3)));
    set(&mut wb, "K4", Cell::value(Value::Number(5.0)));
    set(&mut wb, "L4", Cell::value(Value::Number(0.0)));
    set(&mut wb, "M4", Cell::value(Value::Number(1.0)));
    set(&mut wb, "N4", Cell::value(Value::Number(-3.5)));
    set(&mut wb, "O4", Cell::value(Value::Number(1000.0)));
    set(&mut wb, "P4", Cell::value(Value::Number(5.0)));
    set(&mut wb, "C5", Cell::value(Value::Text(r#"UNICODE(UPPER("Ⅷ"))"#.into())));
    set(&mut wb, "G5", Cell::value(Value::Number(11.3)));
    set(&mut wb, "H5", Cell::value(Value::Number(5.0)));
    set(&mut wb, "J5", Cell::value(Value::Number(5.1)));
    set(&mut wb, "K5", Cell::value(Value::Number(5.0)));
    set(&mut wb, "L5", Cell::value(Value::Number(0.0)));
    set(&mut wb, "M5", Cell::value(Value::Number(1.0)));
    set(&mut wb, "N5", Cell::value(Value::Number(-3.5)));
    set(&mut wb, "O5", Cell::value(Value::Number(1000.0)));
    set(&mut wb, "P5", Cell::value(Value::Number(5.0)));
    set(&mut wb, "C6", Cell::value(Value::Text(r#"LEN(UPPER("Ⅷ"))"#.into())));
    set(&mut wb, "G6", Cell::value(Value::Number(12.9)));
    set(&mut wb, "H6", Cell::value(Value::Number(6.0)));
    set(&mut wb, "J6", Cell::value(Value::Number(2.2)));
    set(&mut wb, "K6", Cell::value(Value::Number(5.0)));
    set(&mut wb, "L6", Cell::value(Value::Number(0.0)));
    set(&mut wb, "M6", Cell::value(Value::Number(1.0)));
    set(&mut wb, "N6", Cell::value(Value::Number(-3.5)));
    set(&mut wb, "O6", Cell::value(Value::Number(1000.0)));
    set(&mut wb, "P6", Cell::value(Value::Number(5.0)));
    set(&mut wb, "C7", Cell::value(Value::Text(r#"LOWER("ⅷ")"#.into())));
    set(&mut wb, "G7", Cell::value(Value::Number(15.2)));
    set(&mut wb, "H7", Cell::value(Value::Number(7.0)));
    set(&mut wb, "J7", Cell::value(Value::Number(6.6)));
    set(&mut wb, "K7", Cell::value(Value::Number(5.0)));
    set(&mut wb, "L7", Cell::value(Value::Number(0.0)));
    set(&mut wb, "M7", Cell::value(Value::Number(1.0)));
    set(&mut wb, "N7", Cell::value(Value::Number(-3.5)));
    set(&mut wb, "O7", Cell::value(Value::Number(1000.0)));
    set(&mut wb, "P7", Cell::value(Value::Number(5.0)));
    set(&mut wb, "C8", Cell::value(Value::Text(r#"UPPER("ⅷ")"#.into())));
    set(&mut wb, "G8", Cell::value(Value::Number(16.8)));
    set(&mut wb, "H8", Cell::value(Value::Number(8.0)));
    set(&mut wb, "J8", Cell::value(Value::Number(4.4)));
    set(&mut wb, "K8", Cell::value(Value::Number(5.0)));
    set(&mut wb, "L8", Cell::value(Value::Number(0.0)));
    set(&mut wb, "M8", Cell::value(Value::Number(1.0)));
    set(&mut wb, "N8", Cell::value(Value::Number(-3.5)));
    set(&mut wb, "O8", Cell::value(Value::Number(1000.0)));
    set(&mut wb, "P8", Cell::value(Value::Number(5.0)));
    set(&mut wb, "C9", Cell::value(Value::Text(r#"PROPER("ⅷ")"#.into())));
    set(&mut wb, "G9", Cell::value(Value::Number(19.1)));
    set(&mut wb, "H9", Cell::value(Value::Number(9.0)));
    set(&mut wb, "J9", Cell::value(Value::Number(7.0)));
    set(&mut wb, "K9", Cell::value(Value::Number(5.0)));
    set(&mut wb, "L9", Cell::value(Value::Number(0.0)));
    set(&mut wb, "M9", Cell::value(Value::Number(1.0)));
    set(&mut wb, "N9", Cell::value(Value::Number(-3.5)));
    set(&mut wb, "O9", Cell::value(Value::Number(1000.0)));
    set(&mut wb, "P9", Cell::value(Value::Number(5.0)));
    set(&mut wb, "C10", Cell::value(Value::Text(r#"UNICODE(LOWER("ⅷ"))"#.into())));
    set(&mut wb, "G10", Cell::value(Value::Number(21.2)));
    set(&mut wb, "H10", Cell::value(Value::Number(10.0)));
    set(&mut wb, "J10", Cell::value(Value::Number(5.5)));
    set(&mut wb, "K10", Cell::value(Value::Number(5.0)));
    set(&mut wb, "L10", Cell::value(Value::Number(0.0)));
    set(&mut wb, "M10", Cell::value(Value::Number(1.0)));
    set(&mut wb, "N10", Cell::value(Value::Number(-3.5)));
    set(&mut wb, "O10", Cell::value(Value::Number(1000.0)));
    set(&mut wb, "P10", Cell::value(Value::Number(5.0)));
    set(&mut wb, "C11", Cell::value(Value::Text(r#"UNICODE(UPPER("ⅷ"))"#.into())));
    set(&mut wb, "C12", Cell::value(Value::Text(r#"LEN(UPPER("ⅷ"))"#.into())));
    set(&mut wb, "C13", Cell::value(Value::Text(r#"LOWER("Ⅰ")"#.into())));
    set(&mut wb, "C14", Cell::value(Value::Text(r#"UPPER("Ⅰ")"#.into())));
    set(&mut wb, "C15", Cell::value(Value::Text(r#"PROPER("Ⅰ")"#.into())));
    set(&mut wb, "C16", Cell::value(Value::Text(r#"UNICODE(LOWER("Ⅰ"))"#.into())));
    set(&mut wb, "C17", Cell::value(Value::Text(r#"UNICODE(UPPER("Ⅰ"))"#.into())));
    set(&mut wb, "C18", Cell::value(Value::Text(r#"LEN(UPPER("Ⅰ"))"#.into())));
    set(&mut wb, "C19", Cell::value(Value::Text(r#"LOWER("ⅰ")"#.into())));
    set(&mut wb, "C20", Cell::value(Value::Text(r#"UPPER("ⅰ")"#.into())));
    set(&mut wb, "C21", Cell::value(Value::Text(r#"PROPER("ⅰ")"#.into())));
    set(&mut wb, "C22", Cell::value(Value::Text(r#"UNICODE(LOWER("ⅰ"))"#.into())));
    set(&mut wb, "C23", Cell::value(Value::Text(r#"UNICODE(UPPER("ⅰ"))"#.into())));
    set(&mut wb, "C24", Cell::value(Value::Text(r#"LEN(UPPER("ⅰ"))"#.into())));
    set(&mut wb, "C25", Cell::value(Value::Text(r#"LOWER("Ⓐ")"#.into())));
    set(&mut wb, "C26", Cell::value(Value::Text(r#"UPPER("Ⓐ")"#.into())));
    set(&mut wb, "C27", Cell::value(Value::Text(r#"PROPER("Ⓐ")"#.into())));
    set(&mut wb, "C28", Cell::value(Value::Text(r#"UNICODE(LOWER("Ⓐ"))"#.into())));
    set(&mut wb, "C29", Cell::value(Value::Text(r#"UNICODE(UPPER("Ⓐ"))"#.into())));
    set(&mut wb, "C30", Cell::value(Value::Text(r#"LEN(UPPER("Ⓐ"))"#.into())));
    set(&mut wb, "C31", Cell::value(Value::Text(r#"LOWER("ⓐ")"#.into())));
    set(&mut wb, "C32", Cell::value(Value::Text(r#"UPPER("ⓐ")"#.into())));
    set(&mut wb, "C33", Cell::value(Value::Text(r#"PROPER("ⓐ")"#.into())));
    set(&mut wb, "C34", Cell::value(Value::Text(r#"UNICODE(LOWER("ⓐ"))"#.into())));
    set(&mut wb, "C35", Cell::value(Value::Text(r#"UNICODE(UPPER("ⓐ"))"#.into())));
    set(&mut wb, "C36", Cell::value(Value::Text(r#"LEN(UPPER("ⓐ"))"#.into())));
    set(&mut wb, "C37", Cell::value(Value::Text(r#"LOWER("ǅ")"#.into())));
    set(&mut wb, "C38", Cell::value(Value::Text(r#"UPPER("ǅ")"#.into())));
    set(&mut wb, "C39", Cell::value(Value::Text(r#"PROPER("ǅ")"#.into())));
    set(&mut wb, "C40", Cell::value(Value::Text(r#"UNICODE(LOWER("ǅ"))"#.into())));
    set(&mut wb, "C41", Cell::value(Value::Text(r#"UNICODE(UPPER("ǅ"))"#.into())));
    set(&mut wb, "C42", Cell::value(Value::Text(r#"LEN(UPPER("ǅ"))"#.into())));
    set(&mut wb, "C43", Cell::value(Value::Text(r#"LOWER("ǆ")"#.into())));
    set(&mut wb, "C44", Cell::value(Value::Text(r#"UPPER("ǆ")"#.into())));
    set(&mut wb, "C45", Cell::value(Value::Text(r#"PROPER("ǆ")"#.into())));
    set(&mut wb, "C46", Cell::value(Value::Text(r#"UNICODE(LOWER("ǆ"))"#.into())));
    set(&mut wb, "C47", Cell::value(Value::Text(r#"UNICODE(UPPER("ǆ"))"#.into())));
    set(&mut wb, "C48", Cell::value(Value::Text(r#"LEN(UPPER("ǆ"))"#.into())));
    set(&mut wb, "C49", Cell::value(Value::Text(r#"LOWER("Ǆ")"#.into())));
    set(&mut wb, "C50", Cell::value(Value::Text(r#"UPPER("Ǆ")"#.into())));
    set(&mut wb, "C51", Cell::value(Value::Text(r#"PROPER("Ǆ")"#.into())));
    set(&mut wb, "C52", Cell::value(Value::Text(r#"UNICODE(LOWER("Ǆ"))"#.into())));
    set(&mut wb, "C53", Cell::value(Value::Text(r#"UNICODE(UPPER("Ǆ"))"#.into())));
    set(&mut wb, "C54", Cell::value(Value::Text(r#"LEN(UPPER("Ǆ"))"#.into())));
    set(&mut wb, "C55", Cell::value(Value::Text(r#"LOWER("ß")"#.into())));
    set(&mut wb, "C56", Cell::value(Value::Text(r#"UPPER("ß")"#.into())));
    set(&mut wb, "C57", Cell::value(Value::Text(r#"PROPER("ß")"#.into())));
    set(&mut wb, "C58", Cell::value(Value::Text(r#"UNICODE(LOWER("ß"))"#.into())));
    set(&mut wb, "C59", Cell::value(Value::Text(r#"UNICODE(UPPER("ß"))"#.into())));
    set(&mut wb, "C60", Cell::value(Value::Text(r#"LEN(UPPER("ß"))"#.into())));
    set(&mut wb, "C61", Cell::value(Value::Text(r#"LOWER("ẞ")"#.into())));
    set(&mut wb, "C62", Cell::value(Value::Text(r#"UPPER("ẞ")"#.into())));
    set(&mut wb, "C63", Cell::value(Value::Text(r#"PROPER("ẞ")"#.into())));
    set(&mut wb, "C64", Cell::value(Value::Text(r#"UNICODE(LOWER("ẞ"))"#.into())));
    set(&mut wb, "C65", Cell::value(Value::Text(r#"UNICODE(UPPER("ẞ"))"#.into())));
    set(&mut wb, "C66", Cell::value(Value::Text(r#"LEN(UPPER("ẞ"))"#.into())));
    set(&mut wb, "C67", Cell::value(Value::Text(r#"LOWER("ΐ")"#.into())));
    set(&mut wb, "C68", Cell::value(Value::Text(r#"UPPER("ΐ")"#.into())));
    set(&mut wb, "C69", Cell::value(Value::Text(r#"PROPER("ΐ")"#.into())));
    set(&mut wb, "C70", Cell::value(Value::Text(r#"UNICODE(LOWER("ΐ"))"#.into())));
    set(&mut wb, "C71", Cell::value(Value::Text(r#"UNICODE(UPPER("ΐ"))"#.into())));
    set(&mut wb, "C72", Cell::value(Value::Text(r#"LEN(UPPER("ΐ"))"#.into())));
    set(&mut wb, "C73", Cell::value(Value::Text(r#"LOWER("Σ")"#.into())));
    set(&mut wb, "C74", Cell::value(Value::Text(r#"UPPER("Σ")"#.into())));
    set(&mut wb, "C75", Cell::value(Value::Text(r#"PROPER("Σ")"#.into())));
    set(&mut wb, "C76", Cell::value(Value::Text(r#"UNICODE(LOWER("Σ"))"#.into())));
    set(&mut wb, "C77", Cell::value(Value::Text(r#"UNICODE(UPPER("Σ"))"#.into())));
    set(&mut wb, "C78", Cell::value(Value::Text(r#"LEN(UPPER("Σ"))"#.into())));
    set(&mut wb, "C79", Cell::value(Value::Text(r#"LOWER("ΑΣ")"#.into())));
    set(&mut wb, "C80", Cell::value(Value::Text(r#"UPPER("ΑΣ")"#.into())));
    set(&mut wb, "C81", Cell::value(Value::Text(r#"PROPER("ΑΣ")"#.into())));
    set(&mut wb, "C82", Cell::value(Value::Text(r#"UNICODE(LOWER("ΑΣ"))"#.into())));
    set(&mut wb, "C83", Cell::value(Value::Text(r#"UNICODE(UPPER("ΑΣ"))"#.into())));
    set(&mut wb, "C84", Cell::value(Value::Text(r#"LEN(UPPER("ΑΣ"))"#.into())));
    set(&mut wb, "C85", Cell::value(Value::Text(r#"LOWER("İ")"#.into())));
    set(&mut wb, "C86", Cell::value(Value::Text(r#"UPPER("İ")"#.into())));
    set(&mut wb, "C87", Cell::value(Value::Text(r#"PROPER("İ")"#.into())));
    set(&mut wb, "C88", Cell::value(Value::Text(r#"UNICODE(LOWER("İ"))"#.into())));
    set(&mut wb, "C89", Cell::value(Value::Text(r#"UNICODE(UPPER("İ"))"#.into())));
    set(&mut wb, "C90", Cell::value(Value::Text(r#"LEN(UPPER("İ"))"#.into())));
    set(&mut wb, "C91", Cell::value(Value::Text(r#"LOWER("ı")"#.into())));
    set(&mut wb, "C92", Cell::value(Value::Text(r#"UPPER("ı")"#.into())));
    set(&mut wb, "C93", Cell::value(Value::Text(r#"PROPER("ı")"#.into())));
    set(&mut wb, "C94", Cell::value(Value::Text(r#"UNICODE(LOWER("ı"))"#.into())));
    set(&mut wb, "C95", Cell::value(Value::Text(r#"UNICODE(UPPER("ı"))"#.into())));
    set(&mut wb, "C96", Cell::value(Value::Text(r#"LEN(UPPER("ı"))"#.into())));
    set(&mut wb, "C97", Cell::value(Value::Text(r#"LOWER("ﬀ")"#.into())));
    set(&mut wb, "C98", Cell::value(Value::Text(r#"UPPER("ﬀ")"#.into())));
    set(&mut wb, "C99", Cell::value(Value::Text(r#"PROPER("ﬀ")"#.into())));
    set(&mut wb, "C100", Cell::value(Value::Text(r#"UNICODE(LOWER("ﬀ"))"#.into())));
    set(&mut wb, "C101", Cell::value(Value::Text(r#"UNICODE(UPPER("ﬀ"))"#.into())));
    set(&mut wb, "C102", Cell::value(Value::Text(r#"LEN(UPPER("ﬀ"))"#.into())));
    set(&mut wb, "C103", Cell::value(Value::Text(r#"LOWER("ŉ")"#.into())));
    set(&mut wb, "C104", Cell::value(Value::Text(r#"UPPER("ŉ")"#.into())));
    set(&mut wb, "C105", Cell::value(Value::Text(r#"PROPER("ŉ")"#.into())));
    set(&mut wb, "C106", Cell::value(Value::Text(r#"UNICODE(LOWER("ŉ"))"#.into())));
    set(&mut wb, "C107", Cell::value(Value::Text(r#"UNICODE(UPPER("ŉ"))"#.into())));
    set(&mut wb, "C108", Cell::value(Value::Text(r#"LEN(UPPER("ŉ"))"#.into())));
    set(&mut wb, "C109", Cell::value(Value::Text(r#"LOWER("Ꭰ")"#.into())));
    set(&mut wb, "C110", Cell::value(Value::Text(r#"UPPER("Ꭰ")"#.into())));
    set(&mut wb, "C111", Cell::value(Value::Text(r#"PROPER("Ꭰ")"#.into())));
    set(&mut wb, "C112", Cell::value(Value::Text(r#"UNICODE(LOWER("Ꭰ"))"#.into())));
    set(&mut wb, "C113", Cell::value(Value::Text(r#"UNICODE(UPPER("Ꭰ"))"#.into())));
    set(&mut wb, "C114", Cell::value(Value::Text(r#"LEN(UPPER("Ꭰ"))"#.into())));
    set(&mut wb, "C115", Cell::value(Value::Text(r#"LOWER("ꭰ")"#.into())));
    set(&mut wb, "C116", Cell::value(Value::Text(r#"UPPER("ꭰ")"#.into())));
    set(&mut wb, "C117", Cell::value(Value::Text(r#"PROPER("ꭰ")"#.into())));
    set(&mut wb, "C118", Cell::value(Value::Text(r#"UNICODE(LOWER("ꭰ"))"#.into())));
    set(&mut wb, "C119", Cell::value(Value::Text(r#"UNICODE(UPPER("ꭰ"))"#.into())));
    set(&mut wb, "C120", Cell::value(Value::Text(r#"LEN(UPPER("ꭰ"))"#.into())));
    set(&mut wb, "C121", Cell::value(Value::Text(r#"LOWER("Ａ")"#.into())));
    set(&mut wb, "C122", Cell::value(Value::Text(r#"UPPER("Ａ")"#.into())));
    set(&mut wb, "C123", Cell::value(Value::Text(r#"PROPER("Ａ")"#.into())));
    set(&mut wb, "C124", Cell::value(Value::Text(r#"UNICODE(LOWER("Ａ"))"#.into())));
    set(&mut wb, "C125", Cell::value(Value::Text(r#"UNICODE(UPPER("Ａ"))"#.into())));
    set(&mut wb, "C126", Cell::value(Value::Text(r#"LEN(UPPER("Ａ"))"#.into())));
    set(&mut wb, "C127", Cell::value(Value::Text(r#"LOWER("ａ")"#.into())));
    set(&mut wb, "C128", Cell::value(Value::Text(r#"UPPER("ａ")"#.into())));
    set(&mut wb, "C129", Cell::value(Value::Text(r#"PROPER("ａ")"#.into())));
    set(&mut wb, "C130", Cell::value(Value::Text(r#"UNICODE(LOWER("ａ"))"#.into())));
    set(&mut wb, "C131", Cell::value(Value::Text(r#"UNICODE(UPPER("ａ"))"#.into())));
    set(&mut wb, "C132", Cell::value(Value::Text(r#"LEN(UPPER("ａ"))"#.into())));
    set(&mut wb, "C133", Cell::value(Value::Text(r#"LOWER("Ω")"#.into())));
    set(&mut wb, "C134", Cell::value(Value::Text(r#"UPPER("Ω")"#.into())));
    set(&mut wb, "C135", Cell::value(Value::Text(r#"PROPER("Ω")"#.into())));
    set(&mut wb, "C136", Cell::value(Value::Text(r#"UNICODE(LOWER("Ω"))"#.into())));
    set(&mut wb, "C137", Cell::value(Value::Text(r#"UNICODE(UPPER("Ω"))"#.into())));
    set(&mut wb, "C138", Cell::value(Value::Text(r#"LEN(UPPER("Ω"))"#.into())));
    set(&mut wb, "C139", Cell::value(Value::Text(r#"LOWER("Å")"#.into())));
    set(&mut wb, "C140", Cell::value(Value::Text(r#"UPPER("Å")"#.into())));
    set(&mut wb, "C141", Cell::value(Value::Text(r#"PROPER("Å")"#.into())));
    set(&mut wb, "C142", Cell::value(Value::Text(r#"UNICODE(LOWER("Å"))"#.into())));
    set(&mut wb, "C143", Cell::value(Value::Text(r#"UNICODE(UPPER("Å"))"#.into())));
    set(&mut wb, "C144", Cell::value(Value::Text(r#"LEN(UPPER("Å"))"#.into())));
    set(&mut wb, "C145", Cell::value(Value::Text(r#"LOWER("K")"#.into())));
    set(&mut wb, "C146", Cell::value(Value::Text(r#"UPPER("K")"#.into())));
    set(&mut wb, "C147", Cell::value(Value::Text(r#"PROPER("K")"#.into())));
    set(&mut wb, "C148", Cell::value(Value::Text(r#"UNICODE(LOWER("K"))"#.into())));
    set(&mut wb, "C149", Cell::value(Value::Text(r#"UNICODE(UPPER("K"))"#.into())));
    set(&mut wb, "C150", Cell::value(Value::Text(r#"LEN(UPPER("K"))"#.into())));
    set(&mut wb, "C151", Cell::value(Value::Text(r#"LOWER("ℓ")"#.into())));
    set(&mut wb, "C152", Cell::value(Value::Text(r#"UPPER("ℓ")"#.into())));
    set(&mut wb, "C153", Cell::value(Value::Text(r#"PROPER("ℓ")"#.into())));
    set(&mut wb, "C154", Cell::value(Value::Text(r#"UNICODE(LOWER("ℓ"))"#.into())));
    set(&mut wb, "C155", Cell::value(Value::Text(r#"UNICODE(UPPER("ℓ"))"#.into())));
    set(&mut wb, "C156", Cell::value(Value::Text(r#"LEN(UPPER("ℓ"))"#.into())));
    set(&mut wb, "C157", Cell::value(Value::Text(r#"LOWER("µ")"#.into())));
    set(&mut wb, "C158", Cell::value(Value::Text(r#"UPPER("µ")"#.into())));
    set(&mut wb, "C159", Cell::value(Value::Text(r#"PROPER("µ")"#.into())));
    set(&mut wb, "C160", Cell::value(Value::Text(r#"UNICODE(LOWER("µ"))"#.into())));
    set(&mut wb, "C161", Cell::value(Value::Text(r#"UNICODE(UPPER("µ"))"#.into())));
    set(&mut wb, "C162", Cell::value(Value::Text(r#"LEN(UPPER("µ"))"#.into())));
    set(&mut wb, "C163", Cell::value(Value::Text(r#"LOWER("ÿ")"#.into())));
    set(&mut wb, "C164", Cell::value(Value::Text(r#"UPPER("ÿ")"#.into())));
    set(&mut wb, "C165", Cell::value(Value::Text(r#"PROPER("ÿ")"#.into())));
    set(&mut wb, "C166", Cell::value(Value::Text(r#"UNICODE(LOWER("ÿ"))"#.into())));
    set(&mut wb, "C167", Cell::value(Value::Text(r#"UNICODE(UPPER("ÿ"))"#.into())));
    set(&mut wb, "C168", Cell::value(Value::Text(r#"LEN(UPPER("ÿ"))"#.into())));
    set(&mut wb, "C169", Cell::value(Value::Text(r#"LOWER("Ÿ")"#.into())));
    set(&mut wb, "C170", Cell::value(Value::Text(r#"UPPER("Ÿ")"#.into())));
    set(&mut wb, "C171", Cell::value(Value::Text(r#"PROPER("Ÿ")"#.into())));
    set(&mut wb, "C172", Cell::value(Value::Text(r#"UNICODE(LOWER("Ÿ"))"#.into())));
    set(&mut wb, "C173", Cell::value(Value::Text(r#"UNICODE(UPPER("Ÿ"))"#.into())));
    set(&mut wb, "C174", Cell::value(Value::Text(r#"LEN(UPPER("Ÿ"))"#.into())));
    set(&mut wb, "C175", Cell::value(Value::Text(r#"LOWER("ǰ")"#.into())));
    set(&mut wb, "C176", Cell::value(Value::Text(r#"UPPER("ǰ")"#.into())));
    set(&mut wb, "C177", Cell::value(Value::Text(r#"PROPER("ǰ")"#.into())));
    set(&mut wb, "C178", Cell::value(Value::Text(r#"UNICODE(LOWER("ǰ"))"#.into())));
    set(&mut wb, "C179", Cell::value(Value::Text(r#"UNICODE(UPPER("ǰ"))"#.into())));
    set(&mut wb, "C180", Cell::value(Value::Text(r#"LEN(UPPER("ǰ"))"#.into())));
    set(&mut wb, "C181", Cell::value(Value::Text(r#"LOWER("ﬃ")"#.into())));
    set(&mut wb, "C182", Cell::value(Value::Text(r#"UPPER("ﬃ")"#.into())));
    set(&mut wb, "C183", Cell::value(Value::Text(r#"PROPER("ﬃ")"#.into())));
    set(&mut wb, "C184", Cell::value(Value::Text(r#"UNICODE(LOWER("ﬃ"))"#.into())));
    set(&mut wb, "C185", Cell::value(Value::Text(r#"UNICODE(UPPER("ﬃ"))"#.into())));
    set(&mut wb, "C186", Cell::value(Value::Text(r#"LEN(UPPER("ﬃ"))"#.into())));
    set(&mut wb, "C187", Cell::value(Value::Text(r#"LOWER("ᾳ")"#.into())));
    set(&mut wb, "C188", Cell::value(Value::Text(r#"UPPER("ᾳ")"#.into())));
    set(&mut wb, "C189", Cell::value(Value::Text(r#"PROPER("ᾳ")"#.into())));
    set(&mut wb, "C190", Cell::value(Value::Text(r#"UNICODE(LOWER("ᾳ"))"#.into())));
    set(&mut wb, "C191", Cell::value(Value::Text(r#"UNICODE(UPPER("ᾳ"))"#.into())));
    set(&mut wb, "C192", Cell::value(Value::Text(r#"LEN(UPPER("ᾳ"))"#.into())));
    set(&mut wb, "C193", Cell::value(Value::Text(r#"LOWER("ᾼ")"#.into())));
    set(&mut wb, "C194", Cell::value(Value::Text(r#"UPPER("ᾼ")"#.into())));
    set(&mut wb, "C195", Cell::value(Value::Text(r#"PROPER("ᾼ")"#.into())));
    set(&mut wb, "C196", Cell::value(Value::Text(r#"UNICODE(LOWER("ᾼ"))"#.into())));
    set(&mut wb, "C197", Cell::value(Value::Text(r#"UNICODE(UPPER("ᾼ"))"#.into())));
    set(&mut wb, "C198", Cell::value(Value::Text(r#"LEN(UPPER("ᾼ"))"#.into())));
    set(&mut wb, "C199", Cell::value(Value::Text(r#"LOWER("Ⱥ")"#.into())));
    set(&mut wb, "C200", Cell::value(Value::Text(r#"UPPER("Ⱥ")"#.into())));
    set(&mut wb, "C201", Cell::value(Value::Text(r#"PROPER("Ⱥ")"#.into())));
    set(&mut wb, "C202", Cell::value(Value::Text(r#"UNICODE(LOWER("Ⱥ"))"#.into())));
    set(&mut wb, "C203", Cell::value(Value::Text(r#"UNICODE(UPPER("Ⱥ"))"#.into())));
    set(&mut wb, "C204", Cell::value(Value::Text(r#"LEN(UPPER("Ⱥ"))"#.into())));
    set(&mut wb, "C205", Cell::value(Value::Text(r#"LOWER("ⱥ")"#.into())));
    set(&mut wb, "C206", Cell::value(Value::Text(r#"UPPER("ⱥ")"#.into())));
    set(&mut wb, "C207", Cell::value(Value::Text(r#"PROPER("ⱥ")"#.into())));
    set(&mut wb, "C208", Cell::value(Value::Text(r#"UNICODE(LOWER("ⱥ"))"#.into())));
    set(&mut wb, "C209", Cell::value(Value::Text(r#"UNICODE(UPPER("ⱥ"))"#.into())));
    set(&mut wb, "C210", Cell::value(Value::Text(r#"LEN(UPPER("ⱥ"))"#.into())));
    set(&mut wb, "C211", Cell::value(Value::Text(r#"LOWER("Ɐ")"#.into())));
    set(&mut wb, "C212", Cell::value(Value::Text(r#"UPPER("Ɐ")"#.into())));
    set(&mut wb, "C213", Cell::value(Value::Text(r#"PROPER("Ɐ")"#.into())));
    set(&mut wb, "C214", Cell::value(Value::Text(r#"UNICODE(LOWER("Ɐ"))"#.into())));
    set(&mut wb, "C215", Cell::value(Value::Text(r#"UNICODE(UPPER("Ɐ"))"#.into())));
    set(&mut wb, "C216", Cell::value(Value::Text(r#"LEN(UPPER("Ɐ"))"#.into())));
    set(&mut wb, "C217", Cell::value(Value::Text(r#"LOWER("𝐀")"#.into())));
    set(&mut wb, "C218", Cell::value(Value::Text(r#"UPPER("𝐀")"#.into())));
    set(&mut wb, "C219", Cell::value(Value::Text(r#"PROPER("𝐀")"#.into())));
    set(&mut wb, "C220", Cell::value(Value::Text(r#"UNICODE(LOWER("𝐀"))"#.into())));
    set(&mut wb, "C221", Cell::value(Value::Text(r#"UNICODE(UPPER("𝐀"))"#.into())));
    set(&mut wb, "C222", Cell::value(Value::Text(r#"LEN(UPPER("𝐀"))"#.into())));
    set(&mut wb, "C223", Cell::value(Value::Text(r#"LOWER("𐐀")"#.into())));
    set(&mut wb, "C224", Cell::value(Value::Text(r#"UPPER("𐐀")"#.into())));
    set(&mut wb, "C225", Cell::value(Value::Text(r#"PROPER("𐐀")"#.into())));
    set(&mut wb, "C226", Cell::value(Value::Text(r#"UNICODE(LOWER("𐐀"))"#.into())));
    set(&mut wb, "C227", Cell::value(Value::Text(r#"UNICODE(UPPER("𐐀"))"#.into())));
    set(&mut wb, "C228", Cell::value(Value::Text(r#"LEN(UPPER("𐐀"))"#.into())));
    set(&mut wb, "C229", Cell::value(Value::Text(r#"LOWER("𐐨")"#.into())));
    set(&mut wb, "C230", Cell::value(Value::Text(r#"UPPER("𐐨")"#.into())));
    set(&mut wb, "C231", Cell::value(Value::Text(r#"PROPER("𐐨")"#.into())));
    set(&mut wb, "C232", Cell::value(Value::Text(r#"UNICODE(LOWER("𐐨"))"#.into())));
    set(&mut wb, "C233", Cell::value(Value::Text(r#"UNICODE(UPPER("𐐨"))"#.into())));
    set(&mut wb, "C234", Cell::value(Value::Text(r#"LEN(UPPER("𐐨"))"#.into())));
    set(&mut wb, "C235", Cell::value(Value::Text(r#"LOWER("Ⴀ")"#.into())));
    set(&mut wb, "C236", Cell::value(Value::Text(r#"UPPER("Ⴀ")"#.into())));
    set(&mut wb, "C237", Cell::value(Value::Text(r#"PROPER("Ⴀ")"#.into())));
    set(&mut wb, "C238", Cell::value(Value::Text(r#"UNICODE(LOWER("Ⴀ"))"#.into())));
    set(&mut wb, "C239", Cell::value(Value::Text(r#"UNICODE(UPPER("Ⴀ"))"#.into())));
    set(&mut wb, "C240", Cell::value(Value::Text(r#"LEN(UPPER("Ⴀ"))"#.into())));
    set(&mut wb, "C241", Cell::value(Value::Text(r#"LOWER("ⴀ")"#.into())));
    set(&mut wb, "C242", Cell::value(Value::Text(r#"UPPER("ⴀ")"#.into())));
    set(&mut wb, "C243", Cell::value(Value::Text(r#"PROPER("ⴀ")"#.into())));
    set(&mut wb, "C244", Cell::value(Value::Text(r#"UNICODE(LOWER("ⴀ"))"#.into())));
    set(&mut wb, "C245", Cell::value(Value::Text(r#"UNICODE(UPPER("ⴀ"))"#.into())));
    set(&mut wb, "C246", Cell::value(Value::Text(r#"LEN(UPPER("ⴀ"))"#.into())));
    set(&mut wb, "C247", Cell::value(Value::Text(r#"LOWER("ᲀ")"#.into())));
    set(&mut wb, "C248", Cell::value(Value::Text(r#"UPPER("ᲀ")"#.into())));
    set(&mut wb, "C249", Cell::value(Value::Text(r#"PROPER("ᲀ")"#.into())));
    set(&mut wb, "C250", Cell::value(Value::Text(r#"UNICODE(LOWER("ᲀ"))"#.into())));
    set(&mut wb, "C251", Cell::value(Value::Text(r#"UNICODE(UPPER("ᲀ"))"#.into())));
    set(&mut wb, "C252", Cell::value(Value::Text(r#"LEN(UPPER("ᲀ"))"#.into())));
    set(&mut wb, "C253", Cell::value(Value::Text(r#"PROPER("ǆemal ǅ")"#.into())));
    set(&mut wb, "C254", Cell::value(Value::Text(r#"PROPER("ⅷth ⅰ")"#.into())));
    set(&mut wb, "C255", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C256", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C257", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C258", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C259", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C260", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C261", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C262", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C263", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C264", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C265", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C266", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C267", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C268", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C269", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C270", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C271", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C272", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C273", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C274", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C275", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C276", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C277", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C278", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C279", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C280", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C281", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C282", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C283", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C284", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C285", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C286", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C287", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C288", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C289", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C290", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C291", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C292", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C293", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C294", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C295", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C296", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C297", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C298", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C299", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C300", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C301", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C302", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C303", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C304", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C305", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C306", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C307", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C308", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C309", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C310", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C311", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C312", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C313", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C314", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C315", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C316", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C317", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C318", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C319", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C320", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C321", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C322", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C323", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C324", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C325", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C326", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C327", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C328", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C329", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C330", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C331", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C332", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C333", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C334", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C335", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C336", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C337", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C338", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C339", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C340", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C341", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C342", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C343", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C344", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C345", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C346", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C347", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C348", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C349", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C350", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C351", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C352", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C353", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C354", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C355", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C356", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C357", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C358", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C359", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C360", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C361", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C362", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C363", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C364", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C365", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C366", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C367", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C368", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C369", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C370", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C371", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C372", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C373", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C374", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C375", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C376", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C377", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C378", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C379", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C380", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C381", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C382", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C383", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C384", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C385", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C386", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C387", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C388", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C389", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C390", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C391", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C392", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C393", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C394", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C395", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C396", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C397", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C398", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C399", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C400", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C401", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C402", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C403", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C404", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C405", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C406", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C407", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C408", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C409", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C410", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C411", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C412", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C413", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C414", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C415", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C416", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C417", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C418", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C419", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C420", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C421", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C422", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C423", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C424", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C425", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C426", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C427", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C428", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C429", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C430", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C431", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C432", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C433", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C434", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C435", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C436", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C437", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C438", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C439", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C440", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C441", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C442", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C443", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C444", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C445", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C446", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C447", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C448", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C449", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C450", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C451", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C452", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C453", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C454", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C455", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C456", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C457", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C458", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C459", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C460", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C461", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C462", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C463", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C464", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C465", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C466", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C467", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C468", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C469", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C470", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C471", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C472", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C473", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C474", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C475", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C476", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C477", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C478", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C479", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C480", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),1,1)"#.into())));
    set(&mut wb, "C481", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),1,2)"#.into())));
    set(&mut wb, "C482", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),2,1)"#.into())));
    set(&mut wb, "C483", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C484", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),3,2)"#.into())));
    set(&mut wb, "C485", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),4,1)"#.into())));
    set(&mut wb, "C486", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C487", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C488", Cell::value(Value::Text(r#"INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C489", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G5,CHOOSE({1,2},J1:J5,K1:K5),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C490", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G5,CHOOSE({1,2},J1:J5,K1:K5),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C491", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G5,CHOOSE({1,2},J1:J5,K1:K5),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C492", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G5,CHOOSE({1,2},J1:J5,K1:K5),TRUE,TRUE),5,2)"#.into())));
    set(&mut wb, "C493", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G7,CHOOSE({1,2},J1:J7,K1:K7),TRUE,TRUE),3,1)"#.into())));
    set(&mut wb, "C494", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G7,CHOOSE({1,2},J1:J7,K1:K7),TRUE,TRUE),4,2)"#.into())));
    set(&mut wb, "C495", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G7,CHOOSE({1,2},J1:J7,K1:K7),TRUE,TRUE),5,1)"#.into())));
    set(&mut wb, "C496", Cell::value(Value::Text(r#"INDEX(LINEST(G1:G7,CHOOSE({1,2},J1:J7,K1:K7),TRUE,TRUE),5,2)"#.into())));
    wb
}

#[test]
fn linest_constant_column_measured() {
    let rows: &[(&str, &str, Want)] = &[
        ("B255", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),1,1)"#, Want::Num(0.0)),
        ("B256", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),1,2)"#, Want::Num(2.312184528700552)),
        ("B257", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B258", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),3,1)"#, Want::Num(0.5870734892208272)),
        ("B259", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),3,2)"#, Want::Num(4.428803925386449)),
        ("B260", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),4,1)"#, Want::Num(4.976084505680358)),
        ("B261", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B262", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),5,1)"#, Want::Num(195.20487053337118)),
        ("B263", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),5,2)"#, Want::Num(137.30012946662887)),
        ("B264", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),1,1)"#, Want::Num(1.0)),
        ("B265", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),1,2)"#, Want::Num(1.2607013738479014)),
        ("B266", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B267", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),3,1)"#, Want::Num(0.5304839466567399)),
        ("B268", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),3,2)"#, Want::Num(0.4844192482754837)),
        ("B269", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),4,1)"#, Want::Num(3.9544841972446325)),
        ("B270", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B271", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),5,1)"#, Want::Num(1.8559344054485811)),
        ("B272", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,K1:K10),TRUE,TRUE),5,2)"#, Want::Num(1.642634056698493)),
        ("B273", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),1,1)"#, Want::Num(2.312184528700552)),
        ("B274", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),1,2)"#, Want::Num(0.0)),
        ("B275", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),2,1)"#, Want::Num(0.7586861370695244)),
        ("B276", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),3,1)"#, Want::Num(0.5870734892208272)),
        ("B277", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),3,2)"#, Want::Num(4.428803925386449)),
        ("B278", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),4,1)"#, Want::Num(4.976084505680358)),
        ("B279", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B280", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),5,1)"#, Want::Num(195.20487053337118)),
        ("B281", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),5,2)"#, Want::Num(137.30012946662887)),
        ("B282", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),1,1)"#, Want::Num(1.2607013738479014)),
        ("B283", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),1,2)"#, Want::Num(1.0)),
        ("B284", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),2,1)"#, Want::Num(0.08298452006185403)),
        ("B285", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),3,1)"#, Want::Num(0.5304839466567399)),
        ("B286", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),3,2)"#, Want::Num(0.4844192482754837)),
        ("B287", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),4,1)"#, Want::Num(3.9544841972446325)),
        ("B288", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B289", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),5,1)"#, Want::Num(1.8559344054485811)),
        ("B290", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},K1:K10,J1:J10),TRUE,TRUE),5,2)"#, Want::Num(1.642634056698493)),
        ("B291", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),1,1)"#, Want::Num(0.0)),
        ("B292", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),1,2)"#, Want::Num(2.312184528700552)),
        ("B293", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B294", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),3,1)"#, Want::Num(0.5870734892208272)),
        ("B295", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),3,2)"#, Want::Num(4.428803925386449)),
        ("B296", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),4,1)"#, Want::Num(4.976084505680358)),
        ("B297", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B298", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),5,1)"#, Want::Num(195.20487053337118)),
        ("B299", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),5,2)"#, Want::Num(137.30012946662887)),
        ("B300", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),1,1)"#, Want::Num(1.0)),
        ("B301", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),1,2)"#, Want::Num(1.2607013738479014)),
        ("B302", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B303", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),3,1)"#, Want::Num(0.5304839466567399)),
        ("B304", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),3,2)"#, Want::Num(0.4844192482754837)),
        ("B305", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),4,1)"#, Want::Num(3.9544841972446325)),
        ("B306", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B307", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),5,1)"#, Want::Num(1.8559344054485811)),
        ("B308", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,L1:L10),TRUE,TRUE),5,2)"#, Want::Num(1.642634056698493)),
        ("B309", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),1,1)"#, Want::Num(2.312184528700552)),
        ("B310", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),1,2)"#, Want::Num(0.0)),
        ("B311", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),2,1)"#, Want::Num(0.7586861370695244)),
        ("B312", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),3,1)"#, Want::Num(0.5870734892208272)),
        ("B313", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),3,2)"#, Want::Num(4.428803925386449)),
        ("B314", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),4,1)"#, Want::Num(4.976084505680358)),
        ("B315", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B316", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),5,1)"#, Want::Num(195.20487053337118)),
        ("B317", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),5,2)"#, Want::Num(137.30012946662887)),
        ("B318", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),1,1)"#, Want::Num(1.2607013738479014)),
        ("B319", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),1,2)"#, Want::Num(1.0)),
        ("B320", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),2,1)"#, Want::Num(0.08298452006185403)),
        ("B321", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),3,1)"#, Want::Num(0.5304839466567399)),
        ("B322", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),3,2)"#, Want::Num(0.4844192482754837)),
        ("B323", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),4,1)"#, Want::Num(3.9544841972446325)),
        ("B324", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B325", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),5,1)"#, Want::Num(1.8559344054485811)),
        ("B326", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},L1:L10,J1:J10),TRUE,TRUE),5,2)"#, Want::Num(1.642634056698493)),
        ("B327", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),1,1)"#, Want::Num(0.0)),
        ("B328", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),1,2)"#, Want::Num(2.312184528700552)),
        ("B329", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B330", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),3,1)"#, Want::Num(0.5870734892208272)),
        ("B331", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),3,2)"#, Want::Num(4.428803925386449)),
        ("B332", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),4,1)"#, Want::Num(4.976084505680358)),
        ("B333", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B334", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),5,1)"#, Want::Num(195.20487053337118)),
        ("B335", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),5,2)"#, Want::Num(137.30012946662887)),
        ("B336", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),1,1)"#, Want::Num(1.0)),
        ("B337", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),1,2)"#, Want::Num(1.2607013738479014)),
        ("B338", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B339", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),3,1)"#, Want::Num(0.5304839466567399)),
        ("B340", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),3,2)"#, Want::Num(0.4844192482754837)),
        ("B341", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),4,1)"#, Want::Num(3.9544841972446325)),
        ("B342", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B343", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),5,1)"#, Want::Num(1.8559344054485811)),
        ("B344", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,M1:M10),TRUE,TRUE),5,2)"#, Want::Num(1.642634056698493)),
        ("B345", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),1,1)"#, Want::Num(2.312184528700552)),
        ("B346", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),1,2)"#, Want::Num(0.0)),
        ("B347", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),2,1)"#, Want::Num(0.7586861370695244)),
        ("B348", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),3,1)"#, Want::Num(0.5870734892208272)),
        ("B349", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),3,2)"#, Want::Num(4.428803925386449)),
        ("B350", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),4,1)"#, Want::Num(4.976084505680358)),
        ("B351", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B352", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),5,1)"#, Want::Num(195.20487053337118)),
        ("B353", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),5,2)"#, Want::Num(137.30012946662887)),
        ("B354", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),1,1)"#, Want::Num(1.2607013738479014)),
        ("B355", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),1,2)"#, Want::Num(1.0)),
        ("B356", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),2,1)"#, Want::Num(0.08298452006185403)),
        ("B357", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),3,1)"#, Want::Num(0.5304839466567399)),
        ("B358", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),3,2)"#, Want::Num(0.4844192482754837)),
        ("B359", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),4,1)"#, Want::Num(3.9544841972446325)),
        ("B360", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B361", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),5,1)"#, Want::Num(1.8559344054485811)),
        ("B362", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},M1:M10,J1:J10),TRUE,TRUE),5,2)"#, Want::Num(1.642634056698493)),
        ("B363", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),1,1)"#, Want::Num(0.0)),
        ("B364", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),1,2)"#, Want::Num(2.312184528700552)),
        ("B365", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B366", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),3,1)"#, Want::Num(0.5870734892208272)),
        ("B367", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),3,2)"#, Want::Num(4.428803925386449)),
        ("B368", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),4,1)"#, Want::Num(4.976084505680358)),
        ("B369", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B370", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),5,1)"#, Want::Num(195.20487053337118)),
        ("B371", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),5,2)"#, Want::Num(137.30012946662887)),
        ("B372", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),1,1)"#, Want::Num(1.0)),
        ("B373", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),1,2)"#, Want::Num(1.2607013738479014)),
        ("B374", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B375", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),3,1)"#, Want::Num(0.5304839466567399)),
        ("B376", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),3,2)"#, Want::Num(0.4844192482754837)),
        ("B377", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),4,1)"#, Want::Num(3.9544841972446325)),
        ("B378", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B379", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),5,1)"#, Want::Num(1.8559344054485811)),
        ("B380", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,N1:N10),TRUE,TRUE),5,2)"#, Want::Num(1.642634056698493)),
        ("B381", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),1,1)"#, Want::Num(2.312184528700552)),
        ("B382", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),1,2)"#, Want::Num(0.0)),
        ("B383", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),2,1)"#, Want::Num(0.7586861370695244)),
        ("B384", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),3,1)"#, Want::Num(0.5870734892208272)),
        ("B385", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),3,2)"#, Want::Num(4.428803925386449)),
        ("B386", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),4,1)"#, Want::Num(4.976084505680358)),
        ("B387", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B388", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),5,1)"#, Want::Num(195.20487053337118)),
        ("B389", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),5,2)"#, Want::Num(137.30012946662887)),
        ("B390", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),1,1)"#, Want::Num(1.2607013738479014)),
        ("B391", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),1,2)"#, Want::Num(1.0)),
        ("B392", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),2,1)"#, Want::Num(0.08298452006185403)),
        ("B393", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),3,1)"#, Want::Num(0.5304839466567399)),
        ("B394", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),3,2)"#, Want::Num(0.4844192482754837)),
        ("B395", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),4,1)"#, Want::Num(3.9544841972446325)),
        ("B396", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B397", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),5,1)"#, Want::Num(1.8559344054485811)),
        ("B398", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},N1:N10,J1:J10),TRUE,TRUE),5,2)"#, Want::Num(1.642634056698493)),
        ("B399", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),1,1)"#, Want::Num(0.0)),
        ("B400", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),1,2)"#, Want::Num(2.312184528700552)),
        ("B401", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B402", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),3,1)"#, Want::Num(0.5870734892208272)),
        ("B403", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),3,2)"#, Want::Num(4.428803925386449)),
        ("B404", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),4,1)"#, Want::Num(4.976084505680358)),
        ("B405", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B406", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),5,1)"#, Want::Num(195.20487053337118)),
        ("B407", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),5,2)"#, Want::Num(137.30012946662887)),
        ("B408", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),1,1)"#, Want::Num(1.0)),
        ("B409", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),1,2)"#, Want::Num(1.2607013738479014)),
        ("B410", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B411", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),3,1)"#, Want::Num(0.5304839466567399)),
        ("B412", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),3,2)"#, Want::Num(0.4844192482754837)),
        ("B413", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),4,1)"#, Want::Num(3.9544841972446325)),
        ("B414", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B415", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),5,1)"#, Want::Num(1.8559344054485811)),
        ("B416", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},J1:J10,O1:O10),TRUE,TRUE),5,2)"#, Want::Num(1.642634056698493)),
        ("B417", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),1,1)"#, Want::Num(2.312184528700552)),
        ("B418", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),1,2)"#, Want::Num(0.0)),
        ("B419", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),2,1)"#, Want::Num(0.7586861370695244)),
        ("B420", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),3,1)"#, Want::Num(0.5870734892208272)),
        ("B421", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),3,2)"#, Want::Num(4.428803925386449)),
        ("B422", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),4,1)"#, Want::Num(4.976084505680358)),
        ("B423", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B424", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),5,1)"#, Want::Num(195.20487053337118)),
        ("B425", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),5,2)"#, Want::Num(137.30012946662887)),
        ("B426", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),1,1)"#, Want::Num(1.2607013738479014)),
        ("B427", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),1,2)"#, Want::Num(1.0)),
        ("B428", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),2,1)"#, Want::Num(0.08298452006185403)),
        ("B429", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),3,1)"#, Want::Num(0.5304839466567399)),
        ("B430", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),3,2)"#, Want::Num(0.4844192482754837)),
        ("B431", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),4,1)"#, Want::Num(3.9544841972446325)),
        ("B432", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),4,2)"#, Want::Num(7.0)),
        ("B433", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),5,1)"#, Want::Num(1.8559344054485811)),
        ("B434", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2},O1:O10,J1:J10),TRUE,TRUE),5,2)"#, Want::Num(1.642634056698493)),
        ("B435", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),1,1)"#, Want::Num(0.0)),
        ("B436", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),1,2)"#, Want::Num(0.09518291673564)),
        ("B437", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B438", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),3,1)"#, Want::Num(0.999693300787075)),
        ("B439", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),3,2)"#, Want::Num(0.13037063945638885)),
        ("B440", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),4,1)"#, Want::Num(6519.047057559566)),
        ("B441", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),4,2)"#, Want::Num(6.0)),
        ("B442", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),5,1)"#, Want::Num(332.4030209782064)),
        ("B443", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),5,2)"#, Want::Num(0.10197902179360643)),
        ("B444", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),1,1)"#, Want::Num(1.0)),
        ("B445", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),1,2)"#, Want::Num(1.0145562157670531)),
        ("B446", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B447", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),3,1)"#, Want::Num(0.9484853276695323)),
        ("B448", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),3,2)"#, Want::Num(0.1733145540884237)),
        ("B449", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),4,1)"#, Want::Num(36.823890544619175)),
        ("B450", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),4,2)"#, Want::Num(6.0)),
        ("B451", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),5,1)"#, Want::Num(3.3183408541938593)),
        ("B452", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},H1:H10,J1:J10,K1:K10),TRUE,TRUE),5,2)"#, Want::Num(0.18022760795321482)),
        ("B453", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),1,1)"#, Want::Num(0.09518291673564)),
        ("B454", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),1,2)"#, Want::Num(1.9622479721900352)),
        ("B455", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),2,1)"#, Want::Num(0.03248186909004649)),
        ("B456", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),3,1)"#, Want::Num(0.999693300787075)),
        ("B457", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),3,2)"#, Want::Num(0.13037063945638885)),
        ("B458", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),4,1)"#, Want::Num(6519.047057559566)),
        ("B459", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),4,2)"#, Want::Num(6.0)),
        ("B460", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),5,1)"#, Want::Num(332.4030209782064)),
        ("B461", r#"=INDEX(LINEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),5,2)"#, Want::Num(0.10197902179360643)),
        ("B462", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),1,1)"#, Want::Num(1.0145562157670531)),
        ("B463", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),1,2)"#, Want::Num(1.2119816194341517)),
        ("B464", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),2,1)"#, Want::Num(0.04318135341495465)),
        ("B465", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),3,1)"#, Want::Num(0.9484853276695323)),
        ("B466", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),3,2)"#, Want::Num(0.1733145540884237)),
        ("B467", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),4,1)"#, Want::Num(36.823890544619175)),
        ("B468", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),4,2)"#, Want::Num(6.0)),
        ("B469", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),5,1)"#, Want::Num(3.3183408541938593)),
        ("B470", r#"=INDEX(LOGEST(G1:G10,CHOOSE({1,2,3},K1:K10,H1:H10,J1:J10),TRUE,TRUE),5,2)"#, Want::Num(0.18022760795321482)),
        ("B471", r#"=INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),1,1)"#, Want::Num(0.0)),
        ("B472", r#"=INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),1,2)"#, Want::Num(12.049999999999999)),
        ("B473", r#"=INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B474", r#"=INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),3,1)"#, Want::Num(0.07517886950638548)),
        ("B475", r#"=INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),3,2)"#, Want::Num(6.1998755027296655)),
        ("B476", r#"=INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),4,1)"#, Want::Num(0.6503213823953998)),
        ("B477", r#"=INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),4,2)"#, Want::Num(8.0)),
        ("B478", r#"=INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),5,1)"#, Want::Num(24.99735000522071)),
        ("B479", r#"=INDEX(LINEST(G1:G10,K1:K10,TRUE,TRUE),5,2)"#, Want::Num(307.50764999477934)),
        ("B480", r#"=INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),1,1)"#, Want::Num(1.0)),
        ("B481", r#"=INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),1,2)"#, Want::Num(10.379019297028641)),
        ("B482", r#"=INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),2,1)"#, Want::Num(0.0)),
        ("B483", r#"=INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),3,1)"#, Want::Num(0.06054320652229863)),
        ("B484", r#"=INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),3,2)"#, Want::Num(0.6409713243596494)),
        ("B485", r#"=INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),4,1)"#, Want::Num(0.5155592631199439)),
        ("B486", r#"=INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),4,2)"#, Want::Num(8.0)),
        ("B487", r#"=INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),5,1)"#, Want::Num(0.21181455293617102)),
        ("B488", r#"=INDEX(LOGEST(G1:G10,K1:K10,TRUE,TRUE),5,2)"#, Want::Num(3.286753909210903)),
        ("B489", r#"=INDEX(LINEST(G1:G5,CHOOSE({1,2},J1:J5,K1:K5),TRUE,TRUE),3,1)"#, Want::Num(0.6138195112666138)),
        ("B490", r#"=INDEX(LINEST(G1:G5,CHOOSE({1,2},J1:J5,K1:K5),TRUE,TRUE),4,2)"#, Want::Num(2.0)),
        ("B491", r#"=INDEX(LINEST(G1:G5,CHOOSE({1,2},J1:J5,K1:K5),TRUE,TRUE),5,1)"#, Want::Num(25.39494082012235)),
        ("B492", r#"=INDEX(LINEST(G1:G5,CHOOSE({1,2},J1:J5,K1:K5),TRUE,TRUE),5,2)"#, Want::Num(15.977059179877658)),
        ("B493", r#"=INDEX(LINEST(G1:G7,CHOOSE({1,2},J1:J7,K1:K7),TRUE,TRUE),3,1)"#, Want::Num(0.4557017636974662)),
        ("B494", r#"=INDEX(LINEST(G1:G7,CHOOSE({1,2},J1:J7,K1:K7),TRUE,TRUE),4,2)"#, Want::Num(4.0)),
        ("B495", r#"=INDEX(LINEST(G1:G7,CHOOSE({1,2},J1:J7,K1:K7),TRUE,TRUE),5,1)"#, Want::Num(51.86667273900646)),
        ("B496", r#"=INDEX(LINEST(G1:G7,CHOOSE({1,2},J1:J7,K1:K7),TRUE,TRUE),5,2)"#, Want::Num(61.950470118136394)),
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
