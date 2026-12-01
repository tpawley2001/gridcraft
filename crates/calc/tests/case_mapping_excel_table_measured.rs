//! LOWER/UPPER/PROPER against Excel's case table (measured in Microsoft 365 Excel).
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
fn case_mapping_excel_table_measured() {
    let rows: &[(&str, &str, Want)] = &[
        ("B1", r#"=LOWER("Ⅷ")"#, Want::Text(r#"Ⅷ"#)),
        ("B2", r#"=UPPER("Ⅷ")"#, Want::Text(r#"Ⅷ"#)),
        ("B3", r#"=PROPER("Ⅷ")"#, Want::Text(r#"Ⅷ"#)),
        ("B4", r#"=UNICODE(LOWER("Ⅷ"))"#, Want::Num(8551.0)),
        ("B5", r#"=UNICODE(UPPER("Ⅷ"))"#, Want::Num(8551.0)),
        ("B6", r#"=LEN(UPPER("Ⅷ"))"#, Want::Num(1.0)),
        ("B7", r#"=LOWER("ⅷ")"#, Want::Text(r#"ⅷ"#)),
        ("B8", r#"=UPPER("ⅷ")"#, Want::Text(r#"ⅷ"#)),
        ("B9", r#"=PROPER("ⅷ")"#, Want::Text(r#"ⅷ"#)),
        ("B10", r#"=UNICODE(LOWER("ⅷ"))"#, Want::Num(8567.0)),
        ("B11", r#"=UNICODE(UPPER("ⅷ"))"#, Want::Num(8567.0)),
        ("B12", r#"=LEN(UPPER("ⅷ"))"#, Want::Num(1.0)),
        ("B13", r#"=LOWER("Ⅰ")"#, Want::Text(r#"Ⅰ"#)),
        ("B14", r#"=UPPER("Ⅰ")"#, Want::Text(r#"Ⅰ"#)),
        ("B15", r#"=PROPER("Ⅰ")"#, Want::Text(r#"Ⅰ"#)),
        ("B16", r#"=UNICODE(LOWER("Ⅰ"))"#, Want::Num(8544.0)),
        ("B17", r#"=UNICODE(UPPER("Ⅰ"))"#, Want::Num(8544.0)),
        ("B18", r#"=LEN(UPPER("Ⅰ"))"#, Want::Num(1.0)),
        ("B19", r#"=LOWER("ⅰ")"#, Want::Text(r#"ⅰ"#)),
        ("B20", r#"=UPPER("ⅰ")"#, Want::Text(r#"ⅰ"#)),
        ("B21", r#"=PROPER("ⅰ")"#, Want::Text(r#"ⅰ"#)),
        ("B22", r#"=UNICODE(LOWER("ⅰ"))"#, Want::Num(8560.0)),
        ("B23", r#"=UNICODE(UPPER("ⅰ"))"#, Want::Num(8560.0)),
        ("B24", r#"=LEN(UPPER("ⅰ"))"#, Want::Num(1.0)),
        ("B25", r#"=LOWER("Ⓐ")"#, Want::Text(r#"ⓐ"#)),
        ("B26", r#"=UPPER("Ⓐ")"#, Want::Text(r#"Ⓐ"#)),
        ("B27", r#"=PROPER("Ⓐ")"#, Want::Text(r#"ⓐ"#)),
        ("B28", r#"=UNICODE(LOWER("Ⓐ"))"#, Want::Num(9424.0)),
        ("B29", r#"=UNICODE(UPPER("Ⓐ"))"#, Want::Num(9398.0)),
        ("B30", r#"=LEN(UPPER("Ⓐ"))"#, Want::Num(1.0)),
        ("B31", r#"=LOWER("ⓐ")"#, Want::Text(r#"ⓐ"#)),
        ("B32", r#"=UPPER("ⓐ")"#, Want::Text(r#"Ⓐ"#)),
        ("B33", r#"=PROPER("ⓐ")"#, Want::Text(r#"ⓐ"#)),
        ("B34", r#"=UNICODE(LOWER("ⓐ"))"#, Want::Num(9424.0)),
        ("B35", r#"=UNICODE(UPPER("ⓐ"))"#, Want::Num(9398.0)),
        ("B36", r#"=LEN(UPPER("ⓐ"))"#, Want::Num(1.0)),
        ("B37", r#"=LOWER("ǅ")"#, Want::Text(r#"ǆ"#)),
        ("B38", r#"=UPPER("ǅ")"#, Want::Text(r#"Ǆ"#)),
        ("B39", r#"=PROPER("ǅ")"#, Want::Text(r#"Ǆ"#)),
        ("B40", r#"=UNICODE(LOWER("ǅ"))"#, Want::Num(454.0)),
        ("B41", r#"=UNICODE(UPPER("ǅ"))"#, Want::Num(452.0)),
        ("B42", r#"=LEN(UPPER("ǅ"))"#, Want::Num(1.0)),
        ("B43", r#"=LOWER("ǆ")"#, Want::Text(r#"ǆ"#)),
        ("B44", r#"=UPPER("ǆ")"#, Want::Text(r#"Ǆ"#)),
        ("B45", r#"=PROPER("ǆ")"#, Want::Text(r#"Ǆ"#)),
        ("B46", r#"=UNICODE(LOWER("ǆ"))"#, Want::Num(454.0)),
        ("B47", r#"=UNICODE(UPPER("ǆ"))"#, Want::Num(452.0)),
        ("B48", r#"=LEN(UPPER("ǆ"))"#, Want::Num(1.0)),
        ("B49", r#"=LOWER("Ǆ")"#, Want::Text(r#"ǆ"#)),
        ("B50", r#"=UPPER("Ǆ")"#, Want::Text(r#"Ǆ"#)),
        ("B51", r#"=PROPER("Ǆ")"#, Want::Text(r#"Ǆ"#)),
        ("B52", r#"=UNICODE(LOWER("Ǆ"))"#, Want::Num(454.0)),
        ("B53", r#"=UNICODE(UPPER("Ǆ"))"#, Want::Num(452.0)),
        ("B54", r#"=LEN(UPPER("Ǆ"))"#, Want::Num(1.0)),
        ("B55", r#"=LOWER("ß")"#, Want::Text(r#"ß"#)),
        ("B56", r#"=UPPER("ß")"#, Want::Text(r#"ß"#)),
        ("B57", r#"=PROPER("ß")"#, Want::Text(r#"ß"#)),
        ("B58", r#"=UNICODE(LOWER("ß"))"#, Want::Num(223.0)),
        ("B59", r#"=UNICODE(UPPER("ß"))"#, Want::Num(223.0)),
        ("B60", r#"=LEN(UPPER("ß"))"#, Want::Num(1.0)),
        ("B61", r#"=LOWER("ẞ")"#, Want::Text(r#"ẞ"#)),
        ("B62", r#"=UPPER("ẞ")"#, Want::Text(r#"ẞ"#)),
        ("B63", r#"=PROPER("ẞ")"#, Want::Text(r#"ẞ"#)),
        ("B64", r#"=UNICODE(LOWER("ẞ"))"#, Want::Num(7838.0)),
        ("B65", r#"=UNICODE(UPPER("ẞ"))"#, Want::Num(7838.0)),
        ("B66", r#"=LEN(UPPER("ẞ"))"#, Want::Num(1.0)),
        ("B67", r#"=LOWER("ΐ")"#, Want::Text(r#"ΐ"#)),
        ("B68", r#"=UPPER("ΐ")"#, Want::Text(r#"Ϊ"#)),
        ("B69", r#"=PROPER("ΐ")"#, Want::Text(r#"Ϊ"#)),
        ("B70", r#"=UNICODE(LOWER("ΐ"))"#, Want::Num(912.0)),
        ("B71", r#"=UNICODE(UPPER("ΐ"))"#, Want::Num(938.0)),
        ("B72", r#"=LEN(UPPER("ΐ"))"#, Want::Num(1.0)),
        ("B73", r#"=LOWER("Σ")"#, Want::Text(r#"ς"#)),
        ("B74", r#"=UPPER("Σ")"#, Want::Text(r#"Σ"#)),
        ("B75", r#"=PROPER("Σ")"#, Want::Text(r#"Σ"#)),
        ("B76", r#"=UNICODE(LOWER("Σ"))"#, Want::Num(962.0)),
        ("B77", r#"=UNICODE(UPPER("Σ"))"#, Want::Num(931.0)),
        ("B78", r#"=LEN(UPPER("Σ"))"#, Want::Num(1.0)),
        ("B79", r#"=LOWER("ΑΣ")"#, Want::Text(r#"ας"#)),
        ("B80", r#"=UPPER("ΑΣ")"#, Want::Text(r#"ΑΣ"#)),
        ("B81", r#"=PROPER("ΑΣ")"#, Want::Text(r#"Ας"#)),
        ("B82", r#"=UNICODE(LOWER("ΑΣ"))"#, Want::Num(945.0)),
        ("B83", r#"=UNICODE(UPPER("ΑΣ"))"#, Want::Num(913.0)),
        ("B84", r#"=LEN(UPPER("ΑΣ"))"#, Want::Num(2.0)),
        ("B85", r#"=LOWER("İ")"#, Want::Text(r#"i"#)),
        ("B86", r#"=UPPER("İ")"#, Want::Text(r#"İ"#)),
        ("B87", r#"=PROPER("İ")"#, Want::Text(r#"I"#)),
        ("B88", r#"=UNICODE(LOWER("İ"))"#, Want::Num(105.0)),
        ("B89", r#"=UNICODE(UPPER("İ"))"#, Want::Num(304.0)),
        ("B90", r#"=LEN(UPPER("İ"))"#, Want::Num(1.0)),
        ("B91", r#"=LOWER("ı")"#, Want::Text(r#"ı"#)),
        ("B92", r#"=UPPER("ı")"#, Want::Text(r#"I"#)),
        ("B93", r#"=PROPER("ı")"#, Want::Text(r#"I"#)),
        ("B94", r#"=UNICODE(LOWER("ı"))"#, Want::Num(305.0)),
        ("B95", r#"=UNICODE(UPPER("ı"))"#, Want::Num(73.0)),
        ("B96", r#"=LEN(UPPER("ı"))"#, Want::Num(1.0)),
        ("B97", r#"=LOWER("ﬀ")"#, Want::Text(r#"ﬀ"#)),
        ("B98", r#"=UPPER("ﬀ")"#, Want::Text(r#"ﬀ"#)),
        ("B99", r#"=PROPER("ﬀ")"#, Want::Text(r#"ﬀ"#)),
        ("B100", r#"=UNICODE(LOWER("ﬀ"))"#, Want::Num(64256.0)),
        ("B101", r#"=UNICODE(UPPER("ﬀ"))"#, Want::Num(64256.0)),
        ("B102", r#"=LEN(UPPER("ﬀ"))"#, Want::Num(1.0)),
        ("B103", r#"=LOWER("ŉ")"#, Want::Text(r#"ŉ"#)),
        ("B104", r#"=UPPER("ŉ")"#, Want::Text(r#"ŉ"#)),
        ("B105", r#"=PROPER("ŉ")"#, Want::Text(r#"ŉ"#)),
        ("B106", r#"=UNICODE(LOWER("ŉ"))"#, Want::Num(329.0)),
        ("B107", r#"=UNICODE(UPPER("ŉ"))"#, Want::Num(329.0)),
        ("B108", r#"=LEN(UPPER("ŉ"))"#, Want::Num(1.0)),
        ("B109", r#"=LOWER("Ꭰ")"#, Want::Text(r#"Ꭰ"#)),
        ("B110", r#"=UPPER("Ꭰ")"#, Want::Text(r#"Ꭰ"#)),
        ("B111", r#"=PROPER("Ꭰ")"#, Want::Text(r#"Ꭰ"#)),
        ("B112", r#"=UNICODE(LOWER("Ꭰ"))"#, Want::Num(5024.0)),
        ("B113", r#"=UNICODE(UPPER("Ꭰ"))"#, Want::Num(5024.0)),
        ("B114", r#"=LEN(UPPER("Ꭰ"))"#, Want::Num(1.0)),
        ("B115", r#"=LOWER("ꭰ")"#, Want::Text(r#"ꭰ"#)),
        ("B116", r#"=UPPER("ꭰ")"#, Want::Text(r#"ꭰ"#)),
        ("B117", r#"=PROPER("ꭰ")"#, Want::Text(r#"ꭰ"#)),
        ("B118", r#"=UNICODE(LOWER("ꭰ"))"#, Want::Num(43888.0)),
        ("B119", r#"=UNICODE(UPPER("ꭰ"))"#, Want::Num(43888.0)),
        ("B120", r#"=LEN(UPPER("ꭰ"))"#, Want::Num(1.0)),
        ("B121", r#"=LOWER("Ａ")"#, Want::Text(r#"ａ"#)),
        ("B122", r#"=UPPER("Ａ")"#, Want::Text(r#"Ａ"#)),
        ("B123", r#"=PROPER("Ａ")"#, Want::Text(r#"Ａ"#)),
        ("B124", r#"=UNICODE(LOWER("Ａ"))"#, Want::Num(65345.0)),
        ("B125", r#"=UNICODE(UPPER("Ａ"))"#, Want::Num(65313.0)),
        ("B126", r#"=LEN(UPPER("Ａ"))"#, Want::Num(1.0)),
        ("B127", r#"=LOWER("ａ")"#, Want::Text(r#"ａ"#)),
        ("B128", r#"=UPPER("ａ")"#, Want::Text(r#"Ａ"#)),
        ("B129", r#"=PROPER("ａ")"#, Want::Text(r#"Ａ"#)),
        ("B130", r#"=UNICODE(LOWER("ａ"))"#, Want::Num(65345.0)),
        ("B131", r#"=UNICODE(UPPER("ａ"))"#, Want::Num(65313.0)),
        ("B132", r#"=LEN(UPPER("ａ"))"#, Want::Num(1.0)),
        ("B133", r#"=LOWER("Ω")"#, Want::Text(r#"ω"#)),
        ("B134", r#"=UPPER("Ω")"#, Want::Text(r#"Ω"#)),
        ("B135", r#"=PROPER("Ω")"#, Want::Text(r#"Ω"#)),
        ("B136", r#"=UNICODE(LOWER("Ω"))"#, Want::Num(969.0)),
        ("B137", r#"=UNICODE(UPPER("Ω"))"#, Want::Num(937.0)),
        ("B138", r#"=LEN(UPPER("Ω"))"#, Want::Num(1.0)),
        ("B139", r#"=LOWER("Å")"#, Want::Text(r#"å"#)),
        ("B140", r#"=UPPER("Å")"#, Want::Text(r#"Å"#)),
        ("B141", r#"=PROPER("Å")"#, Want::Text(r#"Å"#)),
        ("B142", r#"=UNICODE(LOWER("Å"))"#, Want::Num(229.0)),
        ("B143", r#"=UNICODE(UPPER("Å"))"#, Want::Num(197.0)),
        ("B144", r#"=LEN(UPPER("Å"))"#, Want::Num(1.0)),
        ("B145", r#"=LOWER("K")"#, Want::Text(r#"k"#)),
        ("B146", r#"=UPPER("K")"#, Want::Text(r#"K"#)),
        ("B147", r#"=PROPER("K")"#, Want::Text(r#"K"#)),
        ("B148", r#"=UNICODE(LOWER("K"))"#, Want::Num(107.0)),
        ("B149", r#"=UNICODE(UPPER("K"))"#, Want::Num(75.0)),
        ("B150", r#"=LEN(UPPER("K"))"#, Want::Num(1.0)),
        ("B151", r#"=LOWER("ℓ")"#, Want::Text(r#"ℓ"#)),
        ("B152", r#"=UPPER("ℓ")"#, Want::Text(r#"ℓ"#)),
        ("B153", r#"=PROPER("ℓ")"#, Want::Text(r#"ℓ"#)),
        ("B154", r#"=UNICODE(LOWER("ℓ"))"#, Want::Num(8467.0)),
        ("B155", r#"=UNICODE(UPPER("ℓ"))"#, Want::Num(8467.0)),
        ("B156", r#"=LEN(UPPER("ℓ"))"#, Want::Num(1.0)),
        ("B157", r#"=LOWER("µ")"#, Want::Text(r#"µ"#)),
        ("B158", r#"=UPPER("µ")"#, Want::Text(r#"µ"#)),
        ("B159", r#"=PROPER("µ")"#, Want::Text(r#"µ"#)),
        ("B160", r#"=UNICODE(LOWER("µ"))"#, Want::Num(181.0)),
        ("B161", r#"=UNICODE(UPPER("µ"))"#, Want::Num(181.0)),
        ("B162", r#"=LEN(UPPER("µ"))"#, Want::Num(1.0)),
        ("B163", r#"=LOWER("ÿ")"#, Want::Text(r#"ÿ"#)),
        ("B164", r#"=UPPER("ÿ")"#, Want::Text(r#"Ÿ"#)),
        ("B165", r#"=PROPER("ÿ")"#, Want::Text(r#"Ÿ"#)),
        ("B166", r#"=UNICODE(LOWER("ÿ"))"#, Want::Num(255.0)),
        ("B167", r#"=UNICODE(UPPER("ÿ"))"#, Want::Num(376.0)),
        ("B168", r#"=LEN(UPPER("ÿ"))"#, Want::Num(1.0)),
        ("B169", r#"=LOWER("Ÿ")"#, Want::Text(r#"ÿ"#)),
        ("B170", r#"=UPPER("Ÿ")"#, Want::Text(r#"Ÿ"#)),
        ("B171", r#"=PROPER("Ÿ")"#, Want::Text(r#"Ÿ"#)),
        ("B172", r#"=UNICODE(LOWER("Ÿ"))"#, Want::Num(255.0)),
        ("B173", r#"=UNICODE(UPPER("Ÿ"))"#, Want::Num(376.0)),
        ("B174", r#"=LEN(UPPER("Ÿ"))"#, Want::Num(1.0)),
        ("B175", r#"=LOWER("ǰ")"#, Want::Text(r#"ǰ"#)),
        ("B176", r#"=UPPER("ǰ")"#, Want::Text(r#"ǰ"#)),
        ("B177", r#"=PROPER("ǰ")"#, Want::Text(r#"ǰ"#)),
        ("B178", r#"=UNICODE(LOWER("ǰ"))"#, Want::Num(496.0)),
        ("B179", r#"=UNICODE(UPPER("ǰ"))"#, Want::Num(496.0)),
        ("B180", r#"=LEN(UPPER("ǰ"))"#, Want::Num(1.0)),
        ("B181", r#"=LOWER("ﬃ")"#, Want::Text(r#"ﬃ"#)),
        ("B182", r#"=UPPER("ﬃ")"#, Want::Text(r#"ﬃ"#)),
        ("B183", r#"=PROPER("ﬃ")"#, Want::Text(r#"ﬃ"#)),
        ("B184", r#"=UNICODE(LOWER("ﬃ"))"#, Want::Num(64259.0)),
        ("B185", r#"=UNICODE(UPPER("ﬃ"))"#, Want::Num(64259.0)),
        ("B186", r#"=LEN(UPPER("ﬃ"))"#, Want::Num(1.0)),
        ("B187", r#"=LOWER("ᾳ")"#, Want::Text(r#"ᾳ"#)),
        ("B188", r#"=UPPER("ᾳ")"#, Want::Text(r#"ᾳ"#)),
        ("B189", r#"=PROPER("ᾳ")"#, Want::Text(r#"ᾳ"#)),
        ("B190", r#"=UNICODE(LOWER("ᾳ"))"#, Want::Num(8115.0)),
        ("B191", r#"=UNICODE(UPPER("ᾳ"))"#, Want::Num(8115.0)),
        ("B192", r#"=LEN(UPPER("ᾳ"))"#, Want::Num(1.0)),
        ("B193", r#"=LOWER("ᾼ")"#, Want::Text(r#"ᾼ"#)),
        ("B194", r#"=UPPER("ᾼ")"#, Want::Text(r#"ᾼ"#)),
        ("B195", r#"=PROPER("ᾼ")"#, Want::Text(r#"ᾼ"#)),
        ("B196", r#"=UNICODE(LOWER("ᾼ"))"#, Want::Num(8124.0)),
        ("B197", r#"=UNICODE(UPPER("ᾼ"))"#, Want::Num(8124.0)),
        ("B198", r#"=LEN(UPPER("ᾼ"))"#, Want::Num(1.0)),
        ("B199", r#"=LOWER("Ⱥ")"#, Want::Text(r#"ⱥ"#)),
        ("B200", r#"=UPPER("Ⱥ")"#, Want::Text(r#"Ⱥ"#)),
        ("B201", r#"=PROPER("Ⱥ")"#, Want::Text(r#"Ⱥ"#)),
        ("B202", r#"=UNICODE(LOWER("Ⱥ"))"#, Want::Num(11365.0)),
        ("B203", r#"=UNICODE(UPPER("Ⱥ"))"#, Want::Num(570.0)),
        ("B204", r#"=LEN(UPPER("Ⱥ"))"#, Want::Num(1.0)),
        ("B205", r#"=LOWER("ⱥ")"#, Want::Text(r#"ⱥ"#)),
        ("B206", r#"=UPPER("ⱥ")"#, Want::Text(r#"Ⱥ"#)),
        ("B207", r#"=PROPER("ⱥ")"#, Want::Text(r#"Ⱥ"#)),
        ("B208", r#"=UNICODE(LOWER("ⱥ"))"#, Want::Num(11365.0)),
        ("B209", r#"=UNICODE(UPPER("ⱥ"))"#, Want::Num(570.0)),
        ("B210", r#"=LEN(UPPER("ⱥ"))"#, Want::Num(1.0)),
        ("B211", r#"=LOWER("Ɐ")"#, Want::Text(r#"Ɐ"#)),
        ("B212", r#"=UPPER("Ɐ")"#, Want::Text(r#"Ɐ"#)),
        ("B213", r#"=PROPER("Ɐ")"#, Want::Text(r#"Ɐ"#)),
        ("B214", r#"=UNICODE(LOWER("Ɐ"))"#, Want::Num(11375.0)),
        ("B215", r#"=UNICODE(UPPER("Ɐ"))"#, Want::Num(11375.0)),
        ("B216", r#"=LEN(UPPER("Ɐ"))"#, Want::Num(1.0)),
        ("B217", r#"=LOWER("𝐀")"#, Want::Text(r#"𝐀"#)),
        ("B218", r#"=UPPER("𝐀")"#, Want::Text(r#"𝐀"#)),
        ("B219", r#"=PROPER("𝐀")"#, Want::Text(r#"𝐀"#)),
        ("B220", r#"=UNICODE(LOWER("𝐀"))"#, Want::Num(119808.0)),
        ("B221", r#"=UNICODE(UPPER("𝐀"))"#, Want::Num(119808.0)),
        ("B222", r#"=LEN(UPPER("𝐀"))"#, Want::Num(2.0)),
        ("B223", r#"=LOWER("𐐀")"#, Want::Text(r#"𐐀"#)),
        ("B224", r#"=UPPER("𐐀")"#, Want::Text(r#"𐐀"#)),
        ("B225", r#"=PROPER("𐐀")"#, Want::Text(r#"𐐀"#)),
        ("B226", r#"=UNICODE(LOWER("𐐀"))"#, Want::Num(66560.0)),
        ("B227", r#"=UNICODE(UPPER("𐐀"))"#, Want::Num(66560.0)),
        ("B228", r#"=LEN(UPPER("𐐀"))"#, Want::Num(2.0)),
        ("B229", r#"=LOWER("𐐨")"#, Want::Text(r#"𐐨"#)),
        ("B230", r#"=UPPER("𐐨")"#, Want::Text(r#"𐐨"#)),
        ("B231", r#"=PROPER("𐐨")"#, Want::Text(r#"𐐨"#)),
        ("B232", r#"=UNICODE(LOWER("𐐨"))"#, Want::Num(66600.0)),
        ("B233", r#"=UNICODE(UPPER("𐐨"))"#, Want::Num(66600.0)),
        ("B234", r#"=LEN(UPPER("𐐨"))"#, Want::Num(2.0)),
        ("B235", r#"=LOWER("Ⴀ")"#, Want::Text(r#"ა"#)),
        ("B236", r#"=UPPER("Ⴀ")"#, Want::Text(r#"Ⴀ"#)),
        ("B237", r#"=PROPER("Ⴀ")"#, Want::Text(r#"ა"#)),
        ("B238", r#"=UNICODE(LOWER("Ⴀ"))"#, Want::Num(4304.0)),
        ("B239", r#"=UNICODE(UPPER("Ⴀ"))"#, Want::Num(4256.0)),
        ("B240", r#"=LEN(UPPER("Ⴀ"))"#, Want::Num(1.0)),
        ("B241", r#"=LOWER("ⴀ")"#, Want::Text(r#"ⴀ"#)),
        ("B242", r#"=UPPER("ⴀ")"#, Want::Text(r#"ⴀ"#)),
        ("B243", r#"=PROPER("ⴀ")"#, Want::Text(r#"ⴀ"#)),
        ("B244", r#"=UNICODE(LOWER("ⴀ"))"#, Want::Num(11520.0)),
        ("B245", r#"=UNICODE(UPPER("ⴀ"))"#, Want::Num(11520.0)),
        ("B246", r#"=LEN(UPPER("ⴀ"))"#, Want::Num(1.0)),
        ("B247", r#"=LOWER("ᲀ")"#, Want::Text(r#"ᲀ"#)),
        ("B248", r#"=UPPER("ᲀ")"#, Want::Text(r#"ᲀ"#)),
        ("B249", r#"=PROPER("ᲀ")"#, Want::Text(r#"ᲀ"#)),
        ("B250", r#"=UNICODE(LOWER("ᲀ"))"#, Want::Num(7296.0)),
        ("B251", r#"=UNICODE(UPPER("ᲀ"))"#, Want::Num(7296.0)),
        ("B252", r#"=LEN(UPPER("ᲀ"))"#, Want::Num(1.0)),
        ("B253", r#"=PROPER("ǆemal ǅ")"#, Want::Text(r#"Ǆemal Ǆ"#)),
        ("B254", r#"=PROPER("ⅷth ⅰ")"#, Want::Text(r#"ⅷth ⅰ"#)),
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
