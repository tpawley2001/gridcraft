//! CHISQ.TEST/CHITEST range shapes and COUNTBLANK over references, unions and arrays (1130v)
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
    set(&mut wb, "H1", Cell::value(Value::Number(1.0)));
    set(&mut wb, "I1", Cell::value(Value::Number(2.0)));
    set(&mut wb, "J1", Cell::value(Value::Number(3.0)));
    set(&mut wb, "K1", Cell::formula(Formula::new(r#"=1+1"#)));
    set(&mut wb, "H2", Cell::value(Value::Number(2.0)));
    set(&mut wb, "I2", Cell::value(Value::Number(4.5)));
    set(&mut wb, "J2", Cell::value(Value::Number(5.0)));
    set(&mut wb, "K2", Cell::formula(Formula::new(r#"="""#)));
    set(&mut wb, "H3", Cell::value(Value::Text(r#"t"#.into())));
    set(&mut wb, "I3", Cell::value(Value::Number(6.0)));
    set(&mut wb, "J3", Cell::value(Value::Number(7.0)));
    set(&mut wb, "K3", Cell::value(Value::Text(r#"x"#.into())));
    set(&mut wb, "H4", Cell::value(Value::Number(4.0)));
    set(&mut wb, "J4", Cell::value(Value::Number(2.0)));
    set(&mut wb, "I5", Cell::value(Value::Number(9.0)));
    set(&mut wb, "J5", Cell::value(Value::Number(9.0)));
    set(&mut wb, "K5", Cell::formula(Formula::new(r#"=NA()"#)));
    set(&mut wb, "H6", Cell::value(Value::Number(6.0)));
    set(&mut wb, "I6", Cell::value(Value::Number(13.0)));
    set(&mut wb, "J6", Cell::value(Value::Number(11.0)));
    set(&mut wb, "H7", Cell::value(Value::Bool(true)));
    set(&mut wb, "I7", Cell::value(Value::Number(1.0)));
    set(&mut wb, "J7", Cell::value(Value::Number(4.0)));
    set(&mut wb, "H8", Cell::value(Value::Number(8.0)));
    set(&mut wb, "I8", Cell::value(Value::Number(17.0)));
    set(&mut wb, "J8", Cell::value(Value::Number(6.0)));
    wb
}

#[test]
fn chisq_test_countblank_edges_measured() {
    let rows: &[(&str, &str, Want)] = &[
        ("B67", r#"=CHISQ.TEST(H1:H8,I1:I8)"#, Want::Num(0.16585141852463475)),
        ("B68", r#"=CHISQ.TEST(H1:H8,J1:J8)"#, Want::Num(0.3262246191275236)),
        ("B69", r#"=CHISQ.TEST(J1:J8,J1:J7)"#, Want::Err(r#"#N/A"#)),
        ("B70", r#"=CHISQ.TEST({1,2,"3",4},{2,4,6,9})"#, Want::Num(0.23298930359247655)),
        ("B71", r#"=CHISQ.TEST({1,2,TRUE,4},{2,4,6,9})"#, Want::Num(0.23298930359247655)),
        ("B72", r#"=CHISQ.TEST(J1:J2,J3:J4)"#, Want::Num(0.009189025316176486)),
        ("B73", r#"=CHITEST(H1:H8,I1:I8)"#, Want::Num(0.16585141852463475)),
        ("B74", r#"=CHITEST(H1:H8,J1:J8)"#, Want::Num(0.3262246191275236)),
        ("B75", r#"=CHITEST(J1:J8,J1:J7)"#, Want::Err(r#"#N/A"#)),
        ("B76", r#"=CHITEST({1,2,"3",4},{2,4,6,9})"#, Want::Num(0.23298930359247655)),
        ("B77", r#"=CHITEST({1,2,TRUE,4},{2,4,6,9})"#, Want::Num(0.23298930359247655)),
        ("B78", r#"=CHITEST(J1:J2,J3:J4)"#, Want::Num(0.009189025316176486)),
        ("B83", r#"=CHISQ.TEST({1,2;3,4},{1,2,3,4})"#, Want::Num(1.0)),
        ("B84", r#"=CHISQ.TEST({1,0},{1,0})"#, Want::Err(r#"#DIV/0!"#)),
        ("B85", r#"=CHISQ.TEST({1;2},{1;0})"#, Want::Err(r#"#DIV/0!"#)),
        ("B86", r#"=CHISQ.TEST({5},{5})"#, Want::Err(r#"#N/A"#)),
        ("B103", r#"=COUNTBLANK(K1:K6)"#, Want::Num(3.0)),
        ("B104", r#"=COUNTBLANK(H1:H8)"#, Want::Num(1.0)),
        ("B105", r#"=COUNTBLANK(K2)"#, Want::Num(1.0)),
        ("B106", r#"=COUNTBLANK((K1,K2))"#, Want::Err(r#"#VALUE!"#)),
        ("B107", r#"=COUNTBLANK(Z1:Z3)"#, Want::Num(3.0)),
        ("B108", r#"=COUNTBLANK(IF(1,K1:K6))"#, Want::Num(3.0)),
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
