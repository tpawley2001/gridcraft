//! FREQUENCY ignores a text or logical scalar argument (and a one-cell reference to an error used
//! as bins) the way it ignores such elements inside an array. Measured in Microsoft 365 Excel
//! (en-US, CalculateFull) on synthetic probe workbooks (probes 1205zw/1205zx). Each row is wrapped
//! as IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f)); "E7" is #N/A. N1 holds =1/0, N2 is empty.
//! Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    sheet.cells.set(CellRef::new(0, 13), Cell::formula(Formula::new("=1/0")));
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn frequency_scalar_arguments_match_excel() {
    let rows: &[(&str, &str)] = &[
        // Ignored scalars (currently wrong).
        ("FREQUENCY({1,2,3},\"a\")", "{0;3}"),
        ("FREQUENCY({1,2,3},\"2\")", "{0;3}"),
        ("FREQUENCY({1,2,3},TRUE)", "{0;3}"),
        ("FREQUENCY({1,2,3},\"\")", "{0;3}"),
        ("FREQUENCY({1,2,3},IF(1,\"a\"))", "{0;3}"),
        ("FREQUENCY({1,2,3},N1)", "{0;3}"),
        ("FREQUENCY(\"a\",{2})", "{0;0}"),
        ("FREQUENCY(TRUE,{2})", "{0;0}"),
        ("ROWS(FREQUENCY({1,2,3},\"a\"))", "{2}"),
        // Already right: keep.
        ("FREQUENCY({1,2,3},N2)", "{0;3}"),
        ("FREQUENCY({1,2,3},#N/A)", "E7"),
        ("FREQUENCY({1,2,3},{\"a\",2})", "{2;1}"),
        ("FREQUENCY({1,2,3},{\"a\";2;TRUE})", "{2;1}"),
        ("FREQUENCY({1,2,3},{\"a\",\"b\"})", "{0;3}"),
        ("FREQUENCY({1,2,3},1.5)", "{1;2}"),
        ("FREQUENCY({1,2,3},{1,#N/A})", "{1;2}"),
        ("FREQUENCY({1,#N/A,3},{2})", "E7"),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if got != Value::text(*want) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
