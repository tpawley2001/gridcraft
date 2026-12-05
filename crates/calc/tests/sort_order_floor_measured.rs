//! SORT and SORTBY take sort_order (and SORT its sort_index) as the floor of the number after snapping values within
//! a tiny distance of an integer. Expected values measured from Excel's CalculateFull results of a synthetic probe
//! workbook; no Excel-produced bytes are included.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

/// D1:D3 = 2, 3, 1; E1:E3 = "b", "a", "c". Each formula is TEXTJOIN'd, with "E" standing for an error.
fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (i, (d, e)) in [(2.0, "b"), (3.0, "a"), (1.0, "c")].into_iter().enumerate() {
        sheet.cells.set(CellRef::new(i as u32, 3), Cell::value(Value::Number(d)));
        sheet.cells.set(CellRef::new(i as u32, 4), Cell::value(Value::from(e)));
    }
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("={formula}"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

const ROWS: &[(&str, &str)] = &[
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-2.5),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-2.5),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-2.5),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-2.4),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-2.4),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-2.4),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-2.3),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-2.3),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-2.3),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-2.2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-2.2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-2.2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-2.1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-2.1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-2.1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1.9),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1.9),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1.9),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1.8),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1.8),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1.8),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1.7),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1.7),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1.7),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1.6),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1.6),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1.6),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1.5),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1.5),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1.5),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1.4),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1.4),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1.4),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1.3),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1.3),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1.3),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1.2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1.2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1.2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1.1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1.1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1.1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-0.9),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-0.9),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-0.9),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-0.8),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-0.8),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-0.8),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-0.7),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-0.7),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-0.7),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-0.6),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-0.6),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-0.6),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-0.5),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-0.5),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-0.5),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-0.4),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-0.4),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-0.4),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-0.3),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-0.3),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-0.3),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-0.2),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-0.2),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-0.2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-0.1),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-0.1),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-0.1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,0),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,0),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,0),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,0.1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,0.1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,0.1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,0.2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,0.2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,0.2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,0.3),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,0.3),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,0.3),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,0.4),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,0.4),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,0.4),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,0.5),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,0.5),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,0.5),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,0.6),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,0.6),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,0.6),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,0.7),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,0.7),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,0.7),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,0.8),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,0.8),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,0.8),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,0.9),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,0.9),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,0.9),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1.1),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1.1),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1.1),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1.2),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1.2),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1.2),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1.3),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1.3),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1.3),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1.4),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1.4),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1.4),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1.5),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1.5),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1.5),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1.6),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1.6),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1.6),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1.7),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1.7),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1.7),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1.8),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1.8),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1.8),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1.9),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1.9),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1.9),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,2),\"E\"))", "3|a|2|b|1|c"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,2.1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,2.1),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,2.1),\"E\"))", "3|a|2|b|1|c"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,2.2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,2.2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,2.2),\"E\"))", "3|a|2|b|1|c"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,2.3),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,2.3),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,2.3),\"E\"))", "3|a|2|b|1|c"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,2.4),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,2.4),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,2.4),\"E\"))", "3|a|2|b|1|c"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,2.5),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,2.5),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,2.5),\"E\"))", "3|a|2|b|1|c"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1.9999999),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1.9999999),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1.9999999),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1.5000001),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1.5000001),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1.5000001),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1.4999999),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1.4999999),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1.4999999),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1.4999999),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1.4999999),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1.4999999),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1.5000001),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1.5000001),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1.5000001),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1.9999999),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1.9999999),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1.9999999),\"E\"))", "3|a|2|b|1|c"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,2.0000001),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,2.0000001),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,2.0000001),\"E\"))", "3|a|2|b|1|c"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-0.0000001),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-0.0000001),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-0.0000001),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,0.0000001),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,0.0000001),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,0.0000001),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,1E-300),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,1E-300),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,1E-300),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-1E-300),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-1E-300),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-1E-300),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,FALSE),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,FALSE),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,FALSE),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,-TRUE),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,-TRUE),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,-TRUE),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,\"\"),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,\"\"),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,\"\"),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,\" 1\"),\"E\"))", "1|2|3"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,\" 1\"),\"E\"))", "3|2|1"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,\" 1\"),\"E\"))", "1|c|2|b|3|a"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:D3,1,E2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORTBY(D1:D3,E1:E3,E2),\"E\"))", "E"),
    ("TEXTJOIN(\"|\",FALSE,IFERROR(SORT(D1:E3,E2),\"E\"))", "E"),
];

#[test]
fn measured_rows() {
    let mut bad = Vec::new();
    for (formula, want) in ROWS {
        let got = eval(formula);
        if !matches!(&got, Value::Text(t) if t.as_ref() == *want) {
            bad.push(format!("{formula}: got {got:?}, Excel {want}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), ROWS.len(), bad.join("\n"));
}

/// SEQUENCE's rows argument takes the same snap-then-floor reading (1204zzn): 2.9999999 is 3 rows, -0.5 is #VALUE! (floored
/// to -1, not truncated to 0 = #CALC!). Wrapped as TEXTJOIN of the values, "@", ROWS "x" COLUMNS; "E<n>" = ERROR.TYPE n.
const SEQUENCE_ROWS: &[(&str, &str)] = &[
    (
        "IFERROR(TEXTJOIN(\"|\",FALSE,IFERROR(SEQUENCE(1.9,2),\"e\"))&\"@\"&ROWS(SEQUENCE(1.9,2))&\"x\"&COLUMNS(SEQUENCE(1.9,2)),\"E\"&ERROR.TYPE(SEQUENCE(1.9,2)))",
        "1|2@1x2",
    ),
    (
        "IFERROR(TEXTJOIN(\"|\",FALSE,IFERROR(SEQUENCE(-1.9,2),\"e\"))&\"@\"&ROWS(SEQUENCE(-1.9,2))&\"x\"&COLUMNS(SEQUENCE(-1.9,2)),\"E\"&ERROR.TYPE(SEQUENCE(-1.9,2)))",
        "E3",
    ),
    (
        "IFERROR(TEXTJOIN(\"|\",FALSE,IFERROR(SEQUENCE(0.5,2),\"e\"))&\"@\"&ROWS(SEQUENCE(0.5,2))&\"x\"&COLUMNS(SEQUENCE(0.5,2)),\"E\"&ERROR.TYPE(SEQUENCE(0.5,2)))",
        "E14",
    ),
    (
        "IFERROR(TEXTJOIN(\"|\",FALSE,IFERROR(SEQUENCE(-0.5,2),\"e\"))&\"@\"&ROWS(SEQUENCE(-0.5,2))&\"x\"&COLUMNS(SEQUENCE(-0.5,2)),\"E\"&ERROR.TYPE(SEQUENCE(-0.5,2)))",
        "E3",
    ),
    (
        "IFERROR(TEXTJOIN(\"|\",FALSE,IFERROR(SEQUENCE(2.9999999,2),\"e\"))&\"@\"&ROWS(SEQUENCE(2.9999999,2))&\"x\"&COLUMNS(SEQUENCE(2.9999999,2)),\"E\"&ERROR.TYPE(SEQUENCE(2.9999999,2)))",
        "1|2|3|4|5|6@3x2",
    ),
];

#[test]
fn sequence_rows_snap_then_floor() {
    let mut bad = Vec::new();
    for (formula, want) in SEQUENCE_ROWS {
        let got = eval(formula);
        if !matches!(&got, Value::Text(t) if t.as_ref() == *want) {
            bad.push(format!("{formula}: got {got:?}, Excel {want}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), SEQUENCE_ROWS.len(), bad.join("\n"));
}
