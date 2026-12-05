//! VSTACK/HSTACK/TOROW/TOCOL/WRAPROWS/CHOOSECOLS given a multi-area reference (a union such as
//! `(P2:P3,P7:P8)`). Excel stacks each area as its own array in written order, scans each area on its
//! own for a by-column TOROW/TOCOL, and refuses a union in WRAPROWS (#VALUE!) and CHOOSECOLS (#REF!).
//! Measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe workbooks (probes 1205zza,
//! 1205zzb). Each row is wrapped as IFERROR(ARRAYTOTEXT(f,1)&"","E"&ERROR.TYPE(f)); "E3" is #VALUE!,
//! "E4" is #REF!. Data: P2:P8 = 10..70, Q2:Q8 = 11..71, R2 = "a", R3:R4 empty. Formulas and values
//! only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(f: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for (i, v) in [10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0].into_iter().enumerate() {
        let row = 1 + i as u32;
        sheet.cells.set(CellRef::new(row, 15), Cell::value(Value::Number(v)));
        sheet.cells.set(CellRef::new(row, 16), Cell::value(Value::Number(v + 1.0)));
    }
    sheet.cells.set(CellRef::new(1, 17), Cell::value(Value::Text("a".into())));
    let at = CellRef::new(29, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(&format!("=IFERROR(ARRAYTOTEXT({f},1)&\"\",\"E\"&ERROR.TYPE({f}))"))));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn check(rows: &[(&str, &str)]) {
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        if got != Value::Text((*want).into()) {
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
fn stacking_a_union_stacks_each_area_like_excel() {
    check(&[
        ("VSTACK((P2:P3,P7:P8))", "{10;20;60;70}"),
        ("HSTACK((P2:P3,P7:P8))", "{10,60;20,70}"),
        ("VSTACK((P2:Q3,P7:P7))", "{10,11;20,21;60,#N/A}"),
        ("HSTACK((P2:Q3,P7:P7))", "{10,11,60;20,21,#N/A}"),
        ("VSTACK((P7:P8,P2:P3))", "{60;70;10;20}"),
        ("VSTACK((P2,P3),1)", "{10;20;1}"),
        ("HSTACK((P2,P3),1)", "{10,20,1}"),
        ("VSTACK({1,2},(P2:Q2,P7))", "{1,2;10,11;60,#N/A}"),
        ("HSTACK((P2:P3,Q2:Q3),(P7,P8))", "{10,11,60,70;20,21,#N/A,#N/A}"),
        ("VSTACK((P2:P3,R3:R4))", "{10;20;;}"),
        ("VSTACK((P2:P3,P2:P3))", "{10;20;10;20}"),
        ("VSTACK((P2:Q3 P3:Q4,P7))", "{20,21;60,#N/A}"),
        ("VSTACK((P2:P3,P7:P8),1/0)", "E2"),
        ("ROWS(VSTACK((P2:P3,P7:P8)))", "{4}"),
        ("COLUMNS(HSTACK((P2:P3,P7:P8)))", "{2}"),
        ("SUM(VSTACK((P2:P3,P7:P8)))", "{160}"),
    ]);
}

#[test]
fn flattening_a_union_scans_each_area_like_excel() {
    check(&[
        ("TOCOL((P2:Q3,P7:Q8))", "{10;11;20;21;60;61;70;71}"),
        ("TOCOL((P2:Q3,P7:Q8),,TRUE)", "{10;20;11;21;60;70;61;71}"),
        ("TOROW((P2:Q3,P7:Q8))", "{10,11,20,21,60,61,70,71}"),
        ("TOROW((P2:Q3,P7:Q8),,TRUE)", "{10,20,11,21,60,70,61,71}"),
        ("TOCOL((P2:P3,R3:R4),1)", "{10;20}"),
        ("TOCOL((P2:P3,P7:P8))", "{10;20;60;70}"),
        ("TOROW((P2,P3))", "{10,20}"),
    ]);
}

#[test]
fn wraprows_and_choosecols_refuse_a_union_like_excel() {
    check(&[
        ("WRAPROWS((P2:P3,P7:P8),2)", "E3"),
        ("WRAPCOLS((P2:P3,P7:P8),2)", "E3"),
        ("CHOOSECOLS((P2:Q3,P7:Q8),1)", "E4"),
        ("SORT((P2:P3,P7:P8))", "E3"),
        ("UNIQUE((P2,P3))", "E3"),
    ]);
}
