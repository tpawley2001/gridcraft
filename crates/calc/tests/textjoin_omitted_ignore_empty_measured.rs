//! TEXTJOIN with its ignore_empty argument left empty (`TEXTJOIN("|",,...)`) skips empty texts. Every expected value
//! was measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (r, (n, s)) in [(10.0, "a"), (20.0, "bb"), (30.0, "ccc")].iter().enumerate() {
        sheet.cells.set(CellRef::new(r as u32, 4), Cell::value(Value::Number(*n)));
        sheet.cells.set(CellRef::new(r as u32, 6), Cell::value(Value::Text((*s).into())));
    }
    let at = CellRef::new(9, 1);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn textjoin_omitted_ignore_empty_matches_excel() {
    let rows = [
        ("=TEXTJOIN(\"|\",,IF(E1:E3>15,G1:G3,\"\"))", "bb|ccc"),
        ("=TEXTJOIN(\"|\",,UPPER(G1:G3))", "A|BB|CCC"),
        ("=TEXTJOIN(\"-\",TRUE,\"a\",\"\",\"b\")", "a-b"),
    ];
    let mut bad = Vec::new();
    for (f, want) in &rows {
        let got = eval(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: got {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
