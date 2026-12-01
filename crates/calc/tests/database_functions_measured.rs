//! D* database functions: criteria ranges, blank criteria rows, header-only criteria, formula criteria.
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
    set(&mut wb, "H1", Cell::value(Value::Text(r#"Name"#.into())));
    set(&mut wb, "I1", Cell::value(Value::Text(r#"Region"#.into())));
    set(&mut wb, "J1", Cell::value(Value::Text(r#"Sales"#.into())));
    set(&mut wb, "K1", Cell::value(Value::Text(r#"Date"#.into())));
    set(&mut wb, "H2", Cell::value(Value::Text(r#"Smith"#.into())));
    set(&mut wb, "I2", Cell::value(Value::Text(r#"East"#.into())));
    set(&mut wb, "J2", Cell::value(Value::Number(100.0)));
    set(&mut wb, "K2", Cell::value(Value::Number(46027.0)));
    set(&mut wb, "H3", Cell::value(Value::Text(r#"Smithson"#.into())));
    set(&mut wb, "I3", Cell::value(Value::Text(r#"West"#.into())));
    set(&mut wb, "J3", Cell::value(Value::Number(200.0)));
    set(&mut wb, "K3", Cell::value(Value::Number(46063.0)));
    set(&mut wb, "H4", Cell::value(Value::Text(r#"smith"#.into())));
    set(&mut wb, "I4", Cell::value(Value::Text(r#"East"#.into())));
    set(&mut wb, "J4", Cell::value(Value::Number(150.0)));
    set(&mut wb, "H5", Cell::value(Value::Text(r#"Jones"#.into())));
    set(&mut wb, "I5", Cell::value(Value::Text(r#"east"#.into())));
    set(&mut wb, "K5", Cell::value(Value::Number(46082.0)));
    set(&mut wb, "I6", Cell::value(Value::Text(r#"West"#.into())));
    set(&mut wb, "J6", Cell::value(Value::Number(50.0)));
    set(&mut wb, "K6", Cell::value(Value::Number(46042.0)));
    set(&mut wb, "H7", Cell::value(Value::Text(r#"J*nes"#.into())));
    set(&mut wb, "I7", Cell::value(Value::Text(r#"North"#.into())));
    set(&mut wb, "J7", Cell::value(Value::Number(300.0)));
    set(&mut wb, "K7", Cell::value(Value::Number(46042.0)));
    set(&mut wb, "H8", Cell::value(Value::Text(r#"Brown"#.into())));
    set(&mut wb, "I8", Cell::value(Value::Text(r#"North"#.into())));
    set(&mut wb, "J8", Cell::value(Value::Text(r#"75"#.into())));
    set(&mut wb, "K8", Cell::value(Value::Number(46113.0)));
    set(&mut wb, "H9", Cell::value(Value::Text(r#"Adams"#.into())));
    set(&mut wb, "I9", Cell::value(Value::Text(r#"South"#.into())));
    set(&mut wb, "J9", Cell::value(Value::Number(-20.0)));
    set(&mut wb, "K9", Cell::value(Value::Number(46147.0)));
    set(&mut wb, "M20", Cell::value(Value::Text(r#"Name"#.into())));
    set(&mut wb, "M21", Cell::value(Value::Text(r#"Smith"#.into())));
    set(&mut wb, "M23", Cell::value(Value::Text(r#"Name"#.into())));
    set(&mut wb, "M24", Cell::formula(Formula::new(r#"="=Smith""#)));
    set(&mut wb, "M26", Cell::value(Value::Text(r#"Name"#.into())));
    set(&mut wb, "M27", Cell::formula(Formula::new(r#"="=""#)));
    set(&mut wb, "M29", Cell::value(Value::Text(r#"Name"#.into())));
    set(&mut wb, "M30", Cell::value(Value::Text(r#"<>"#.into())));
    set(&mut wb, "M32", Cell::value(Value::Text(r#"Region"#.into())));
    set(&mut wb, "M33", Cell::value(Value::Text(r#"east"#.into())));
    set(&mut wb, "M35", Cell::value(Value::Text(r#"Sales"#.into())));
    set(&mut wb, "M36", Cell::value(Value::Text(r#">100"#.into())));
    set(&mut wb, "M38", Cell::value(Value::Text(r#"Sales"#.into())));
    set(&mut wb, "M39", Cell::value(Value::Text(r#"100"#.into())));
    set(&mut wb, "M41", Cell::value(Value::Text(r#"Sales"#.into())));
    set(&mut wb, "M42", Cell::value(Value::Number(100.0)));
    set(&mut wb, "M44", Cell::value(Value::Text(r#"Sales"#.into())));
    set(&mut wb, "N44", Cell::value(Value::Text(r#"Sales"#.into())));
    set(&mut wb, "M45", Cell::value(Value::Text(r#">=100"#.into())));
    set(&mut wb, "N45", Cell::value(Value::Text(r#"<300"#.into())));
    set(&mut wb, "M47", Cell::value(Value::Text(r#"Region"#.into())));
    set(&mut wb, "M48", Cell::value(Value::Text(r#"East"#.into())));
    set(&mut wb, "M49", Cell::value(Value::Text(r#"West"#.into())));
    set(&mut wb, "M51", Cell::value(Value::Text(r#"Region"#.into())));
    set(&mut wb, "N51", Cell::value(Value::Text(r#"Sales"#.into())));
    set(&mut wb, "M52", Cell::value(Value::Text(r#"East"#.into())));
    set(&mut wb, "N52", Cell::value(Value::Text(r#">120"#.into())));
    set(&mut wb, "M54", Cell::value(Value::Text(r#"Name"#.into())));
    set(&mut wb, "M55", Cell::value(Value::Text(r#"J*"#.into())));
    set(&mut wb, "M57", Cell::value(Value::Text(r#"Name"#.into())));
    set(&mut wb, "M58", Cell::value(Value::Text(r#"J~*nes"#.into())));
    set(&mut wb, "M60", Cell::value(Value::Text(r#"Name"#.into())));
    set(&mut wb, "M61", Cell::value(Value::Text(r#"?mith"#.into())));
    set(&mut wb, "M63", Cell::value(Value::Text(r#"Date"#.into())));
    set(&mut wb, "M64", Cell::value(Value::Text(r#">2026-02-01"#.into())));
    set(&mut wb, "M66", Cell::value(Value::Text(r#"Date"#.into())));
    set(&mut wb, "M67", Cell::value(Value::Text(r#">46063"#.into())));
    set(&mut wb, "M69", Cell::value(Value::Text(r#"Sales"#.into())));
    set(&mut wb, "M72", Cell::value(Value::Text(r#"Calc"#.into())));
    set(&mut wb, "M73", Cell::formula(Formula::new(r#"=J2>100"#)));
    set(&mut wb, "M76", Cell::formula(Formula::new(r#"=J2>100"#)));
    set(&mut wb, "M78", Cell::value(Value::Text(r#"sales"#.into())));
    set(&mut wb, "M79", Cell::value(Value::Text(r#">100"#.into())));
    set(&mut wb, "M81", Cell::value(Value::Text(r#"Sales "#.into())));
    set(&mut wb, "M82", Cell::value(Value::Text(r#">100"#.into())));
    set(&mut wb, "M84", Cell::value(Value::Text(r#"Sales"#.into())));
    set(&mut wb, "M85", Cell::value(Value::Text(r#"<>100"#.into())));
    set(&mut wb, "M87", Cell::value(Value::Text(r#"Sales"#.into())));
    set(&mut wb, "M88", Cell::value(Value::Text(r#">=0"#.into())));
    set(&mut wb, "M90", Cell::value(Value::Text(r#"Region"#.into())));
    set(&mut wb, "M91", Cell::value(Value::Text(r#"East"#.into())));
    set(&mut wb, "M94", Cell::value(Value::Text(r#"Region"#.into())));
    set(&mut wb, "M96", Cell::value(Value::Text(r#"Name"#.into())));
    set(&mut wb, "M97", Cell::value(Value::Text(r#"<b"#.into())));
    set(&mut wb, "M99", Cell::value(Value::Text(r#"Sales"#.into())));
    set(&mut wb, "M100", Cell::formula(Formula::new(r#"="=""#)));
    set(&mut wb, "M102", Cell::value(Value::Text(r#"Calc"#.into())));
    set(&mut wb, "M103", Cell::formula(Formula::new(r#"=ISTEXT(J2)"#)));
    set(&mut wb, "M105", Cell::value(Value::Text(r#"Calc"#.into())));
    set(&mut wb, "M106", Cell::formula(Formula::new(r#"=J2>$J$3"#)));
    wb
}

#[test]
fn database_functions_match_excel() {
    let rows: &[(&str, &str, Want)] = &[
        ("B1", r#"=DSUM($H$1:$K$9,"Sales",$M$20:$M$21)"#, Want::Num(450.0)),
        ("B2", r#"=DCOUNT($H$1:$K$9,"Sales",$M$20:$M$21)"#, Want::Num(3.0)),
        ("B3", r#"=DCOUNTA($H$1:$K$9,"Name",$M$20:$M$21)"#, Want::Num(3.0)),
        ("B4", r#"=DSUM($H$1:$K$9,"Sales",$M$23:$M$24)"#, Want::Num(250.0)),
        ("B5", r#"=DCOUNT($H$1:$K$9,"Sales",$M$23:$M$24)"#, Want::Num(2.0)),
        ("B6", r#"=DCOUNTA($H$1:$K$9,"Name",$M$23:$M$24)"#, Want::Num(2.0)),
        ("B7", r#"=DSUM($H$1:$K$9,"Sales",$M$26:$M$27)"#, Want::Num(50.0)),
        ("B8", r#"=DCOUNT($H$1:$K$9,"Sales",$M$26:$M$27)"#, Want::Num(1.0)),
        ("B9", r#"=DCOUNTA($H$1:$K$9,"Name",$M$26:$M$27)"#, Want::Num(0.0)),
        ("B10", r#"=DSUM($H$1:$K$9,"Sales",$M$29:$M$30)"#, Want::Num(730.0)),
        ("B11", r#"=DCOUNT($H$1:$K$9,"Sales",$M$29:$M$30)"#, Want::Num(5.0)),
        ("B12", r#"=DCOUNTA($H$1:$K$9,"Name",$M$29:$M$30)"#, Want::Num(7.0)),
        ("B13", r#"=DSUM($H$1:$K$9,"Sales",$M$32:$M$33)"#, Want::Num(250.0)),
        ("B14", r#"=DCOUNT($H$1:$K$9,"Sales",$M$32:$M$33)"#, Want::Num(2.0)),
        ("B15", r#"=DCOUNTA($H$1:$K$9,"Name",$M$32:$M$33)"#, Want::Num(3.0)),
        ("B16", r#"=DSUM($H$1:$K$9,"Sales",$M$35:$M$36)"#, Want::Num(650.0)),
        ("B17", r#"=DCOUNT($H$1:$K$9,"Sales",$M$35:$M$36)"#, Want::Num(3.0)),
        ("B18", r#"=DCOUNTA($H$1:$K$9,"Name",$M$35:$M$36)"#, Want::Num(3.0)),
        ("B19", r#"=DSUM($H$1:$K$9,"Sales",$M$38:$M$39)"#, Want::Num(100.0)),
        ("B20", r#"=DCOUNT($H$1:$K$9,"Sales",$M$38:$M$39)"#, Want::Num(1.0)),
        ("B21", r#"=DCOUNTA($H$1:$K$9,"Name",$M$38:$M$39)"#, Want::Num(1.0)),
        ("B22", r#"=DSUM($H$1:$K$9,"Sales",$M$41:$M$42)"#, Want::Num(100.0)),
        ("B23", r#"=DCOUNT($H$1:$K$9,"Sales",$M$41:$M$42)"#, Want::Num(1.0)),
        ("B24", r#"=DCOUNTA($H$1:$K$9,"Name",$M$41:$M$42)"#, Want::Num(1.0)),
        ("B25", r#"=DSUM($H$1:$K$9,"Sales",$M$44:$N$45)"#, Want::Num(450.0)),
        ("B26", r#"=DCOUNT($H$1:$K$9,"Sales",$M$44:$N$45)"#, Want::Num(3.0)),
        ("B27", r#"=DCOUNTA($H$1:$K$9,"Name",$M$44:$N$45)"#, Want::Num(3.0)),
        ("B28", r#"=DSUM($H$1:$K$9,"Sales",$M$47:$M$49)"#, Want::Num(500.0)),
        ("B29", r#"=DCOUNT($H$1:$K$9,"Sales",$M$47:$M$49)"#, Want::Num(4.0)),
        ("B30", r#"=DCOUNTA($H$1:$K$9,"Name",$M$47:$M$49)"#, Want::Num(4.0)),
        ("B31", r#"=DSUM($H$1:$K$9,"Sales",$M$51:$N$52)"#, Want::Num(150.0)),
        ("B32", r#"=DCOUNT($H$1:$K$9,"Sales",$M$51:$N$52)"#, Want::Num(1.0)),
        ("B33", r#"=DCOUNTA($H$1:$K$9,"Name",$M$51:$N$52)"#, Want::Num(1.0)),
        ("B34", r#"=DSUM($H$1:$K$9,"Sales",$M$54:$M$55)"#, Want::Num(300.0)),
        ("B35", r#"=DCOUNT($H$1:$K$9,"Sales",$M$54:$M$55)"#, Want::Num(1.0)),
        ("B36", r#"=DCOUNTA($H$1:$K$9,"Name",$M$54:$M$55)"#, Want::Num(2.0)),
        ("B37", r#"=DSUM($H$1:$K$9,"Sales",$M$57:$M$58)"#, Want::Num(300.0)),
        ("B38", r#"=DCOUNT($H$1:$K$9,"Sales",$M$57:$M$58)"#, Want::Num(1.0)),
        ("B39", r#"=DCOUNTA($H$1:$K$9,"Name",$M$57:$M$58)"#, Want::Num(1.0)),
        ("B40", r#"=DSUM($H$1:$K$9,"Sales",$M$60:$M$61)"#, Want::Num(450.0)),
        ("B41", r#"=DCOUNT($H$1:$K$9,"Sales",$M$60:$M$61)"#, Want::Num(3.0)),
        ("B42", r#"=DCOUNTA($H$1:$K$9,"Name",$M$60:$M$61)"#, Want::Num(3.0)),
        ("B43", r#"=DSUM($H$1:$K$9,"Sales",$M$63:$M$64)"#, Want::Num(180.0)),
        ("B44", r#"=DCOUNT($H$1:$K$9,"Sales",$M$63:$M$64)"#, Want::Num(2.0)),
        ("B45", r#"=DCOUNTA($H$1:$K$9,"Name",$M$63:$M$64)"#, Want::Num(4.0)),
        ("B46", r#"=DSUM($H$1:$K$9,"Sales",$M$66:$M$67)"#, Want::Num(-20.0)),
        ("B47", r#"=DCOUNT($H$1:$K$9,"Sales",$M$66:$M$67)"#, Want::Num(1.0)),
        ("B48", r#"=DCOUNTA($H$1:$K$9,"Name",$M$66:$M$67)"#, Want::Num(3.0)),
        ("B49", r#"=DSUM($H$1:$K$9,"Sales",$M$69:$M$70)"#, Want::Num(780.0)),
        ("B50", r#"=DCOUNT($H$1:$K$9,"Sales",$M$69:$M$70)"#, Want::Num(6.0)),
        ("B51", r#"=DCOUNTA($H$1:$K$9,"Name",$M$69:$M$70)"#, Want::Num(7.0)),
        ("B52", r#"=DSUM($H$1:$K$9,"Sales",$M$72:$M$73)"#, Want::Num(650.0)),
        ("B53", r#"=DCOUNT($H$1:$K$9,"Sales",$M$72:$M$73)"#, Want::Num(3.0)),
        ("B54", r#"=DCOUNTA($H$1:$K$9,"Name",$M$72:$M$73)"#, Want::Num(4.0)),
        ("B55", r#"=DSUM($H$1:$K$9,"Sales",$M$75:$M$76)"#, Want::Num(650.0)),
        ("B56", r#"=DCOUNT($H$1:$K$9,"Sales",$M$75:$M$76)"#, Want::Num(3.0)),
        ("B57", r#"=DCOUNTA($H$1:$K$9,"Name",$M$75:$M$76)"#, Want::Num(4.0)),
        ("B58", r#"=DSUM($H$1:$K$9,"Sales",$M$78:$M$79)"#, Want::Num(650.0)),
        ("B59", r#"=DCOUNT($H$1:$K$9,"Sales",$M$78:$M$79)"#, Want::Num(3.0)),
        ("B60", r#"=DCOUNTA($H$1:$K$9,"Name",$M$78:$M$79)"#, Want::Num(3.0)),
        ("B61", r#"=DSUM($H$1:$K$9,"Sales",$M$81:$M$82)"#, Want::Num(0.0)),
        ("B62", r#"=DCOUNT($H$1:$K$9,"Sales",$M$81:$M$82)"#, Want::Num(0.0)),
        ("B63", r#"=DCOUNTA($H$1:$K$9,"Name",$M$81:$M$82)"#, Want::Num(0.0)),
        ("B64", r#"=DSUM($H$1:$K$9,"Sales",$M$84:$M$85)"#, Want::Num(680.0)),
        ("B65", r#"=DCOUNT($H$1:$K$9,"Sales",$M$84:$M$85)"#, Want::Num(5.0)),
        ("B66", r#"=DCOUNTA($H$1:$K$9,"Name",$M$84:$M$85)"#, Want::Num(6.0)),
        ("B67", r#"=DSUM($H$1:$K$9,"Sales",$M$87:$M$88)"#, Want::Num(800.0)),
        ("B68", r#"=DCOUNT($H$1:$K$9,"Sales",$M$87:$M$88)"#, Want::Num(5.0)),
        ("B69", r#"=DCOUNTA($H$1:$K$9,"Name",$M$87:$M$88)"#, Want::Num(4.0)),
        ("B70", r#"=DSUM($H$1:$K$9,"Sales",$M$90:$M$92)"#, Want::Num(780.0)),
        ("B71", r#"=DCOUNT($H$1:$K$9,"Sales",$M$90:$M$92)"#, Want::Num(6.0)),
        ("B72", r#"=DCOUNTA($H$1:$K$9,"Name",$M$90:$M$92)"#, Want::Num(7.0)),
        ("B73", r#"=DSUM($H$1:$K$9,"Sales",$M$94:$M$94)"#, Want::Err(r#"#VALUE!"#)),
        ("B74", r#"=DCOUNT($H$1:$K$9,"Sales",$M$94:$M$94)"#, Want::Err(r#"#VALUE!"#)),
        ("B75", r#"=DCOUNTA($H$1:$K$9,"Name",$M$94:$M$94)"#, Want::Err(r#"#VALUE!"#)),
        ("B76", r#"=DSUM($H$1:$K$9,"Sales",$M$96:$M$97)"#, Want::Num(-20.0)),
        ("B77", r#"=DCOUNT($H$1:$K$9,"Sales",$M$96:$M$97)"#, Want::Num(1.0)),
        ("B78", r#"=DCOUNTA($H$1:$K$9,"Name",$M$96:$M$97)"#, Want::Num(1.0)),
        ("B79", r#"=DSUM($H$1:$K$9,"Sales",$M$99:$M$100)"#, Want::Num(0.0)),
        ("B80", r#"=DCOUNT($H$1:$K$9,"Sales",$M$99:$M$100)"#, Want::Num(0.0)),
        ("B81", r#"=DCOUNTA($H$1:$K$9,"Name",$M$99:$M$100)"#, Want::Num(1.0)),
        ("B82", r#"=DSUM($H$1:$K$9,"Sales",$M$102:$M$103)"#, Want::Num(0.0)),
        ("B83", r#"=DCOUNT($H$1:$K$9,"Sales",$M$102:$M$103)"#, Want::Num(0.0)),
        ("B84", r#"=DCOUNTA($H$1:$K$9,"Name",$M$102:$M$103)"#, Want::Num(1.0)),
        ("B85", r#"=DSUM($H$1:$K$9,"Sales",$M$105:$M$106)"#, Want::Num(300.0)),
        ("B86", r#"=DCOUNT($H$1:$K$9,"Sales",$M$105:$M$106)"#, Want::Num(1.0)),
        ("B87", r#"=DCOUNTA($H$1:$K$9,"Name",$M$105:$M$106)"#, Want::Num(2.0)),
        ("B88", r#"=DSUM($H$1:$K$9,3,$M$20:$M$21)"#, Want::Num(450.0)),
        ("B89", r#"=DSUM($H$1:$K$9,"sales",$M$20:$M$21)"#, Want::Num(450.0)),
        ("B90", r#"=DSUM($H$1:$K$9,0,$M$20:$M$21)"#, Want::Err(r#"#VALUE!"#)),
        ("B91", r#"=DSUM($H$1:$K$9,5,$M$20:$M$21)"#, Want::Err(r#"#VALUE!"#)),
        ("B92", r#"=DSUM($H$1:$K$9,"Nope",$M$20:$M$21)"#, Want::Err(r#"#VALUE!"#)),
        ("B93", r#"=DSUM($H$1:$K$9,3.7,$M$20:$M$21)"#, Want::Num(450.0)),
        ("B94", r#"=DSUM($H$1:$K$9,"3",$M$20:$M$21)"#, Want::Err(r#"#VALUE!"#)),
        ("B95", r#"=DCOUNT($H$1:$K$9,,$M$20:$M$21)"#, Want::Num(3.0)),
        ("B96", r#"=DCOUNTA($H$1:$K$9,,$M$20:$M$21)"#, Want::Num(3.0)),
        ("B97", r#"=DGET($H$1:$K$9,"Sales",$M$23:$M$24)"#, Want::Err(r#"#NUM!"#)),
        ("B98", r#"=DGET($H$1:$K$9,"Sales",$M$57:$M$58)"#, Want::Num(300.0)),
        ("B99", r#"=DGET($H$1:$K$9,"Sales",$M$81:$M$82)"#, Want::Err(r#"#VALUE!"#)),
        ("B100", r#"=DGET($H$1:$K$9,"Date",$M$57:$M$58)"#, Want::Num(46042.0)),
        ("B101", r#"=DGET($H$1:$K$9,"Region",$M$60:$M$61)"#, Want::Err(r#"#NUM!"#)),
        ("B102", r#"=DAVERAGE($H$1:$K$9,"Sales",$M$81:$M$82)"#, Want::Err(r#"#DIV/0!"#)),
        ("B103", r#"=DMAX($H$1:$K$9,"Sales",$M$81:$M$82)"#, Want::Num(0.0)),
        ("B104", r#"=DMIN($H$1:$K$9,"Date",$M$35:$M$36)"#, Want::Num(46042.0)),
        ("B105", r#"=DPRODUCT($H$1:$K$9,"Sales",$M$81:$M$82)"#, Want::Num(0.0)),
        ("B106", r#"=DSTDEV($H$1:$K$9,"Sales",$M$57:$M$58)"#, Want::Err(r#"#DIV/0!"#)),
        ("B107", r#"=DSTDEVP($H$1:$K$9,"Sales",$M$57:$M$58)"#, Want::Num(0.0)),
        ("B108", r#"=DVAR($H$1:$K$9,"Sales",$M$35:$M$36)"#, Want::Num(5833.3333333333285)),
        ("B109", r#"=DVARP($H$1:$K$9,"Sales",$M$35:$M$36)"#, Want::Num(3888.8888888888887)),
        ("B110", r#"=DAVERAGE($H$1:$K$9,"Name",$M$20:$M$21)"#, Want::Err(r#"#DIV/0!"#)),
        ("B111", r#"=DMAX($H$1:$K$9,"Name",$M$20:$M$21)"#, Want::Num(0.0)),
        ("B112", r#"=DSUM($H$1:$K$9,"Sales",$H$1:$K$9)"#, Want::Num(780.0)),
        ("B113", r#"=DCOUNT($H$1:$K$9,"Sales",H1:K1)"#, Want::Err(r#"#VALUE!"#)),
        ("B114", r#"=DSUM(H1:K1,"Sales",$M$20:$M$21)"#, Want::Err(r#"#VALUE!"#)),
        ("B115", r#"=DSUM($H$1:$K$9,"Sales",M1:N1)"#, Want::Err(r#"#VALUE!"#)),
        ("B116", r#"=DSUM(H2:K9,"Sales",$M$20:$M$21)"#, Want::Err(r#"#VALUE!"#)),
        ("B117", r#"=DCOUNTA($H$1:$K$9,"Date",$M$47:$M$49)"#, Want::Num(4.0)),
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
