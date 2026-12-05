//! RRI and PDURATION signs, as measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic
//! probe workbook (140 cells): RRI is #NUM! whenever pv and fv have opposite signs, whatever nper.
//! Formulas and values only; no workbook bytes.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

enum X {
    N(f64),
    E(CellError),
}

#[test]
fn rri_and_pduration_signs_match_excel() {
    let rows: &[(&str, X)] = &[
        ("=RRI(1,-2,-4)", X::N(1.0)),
        ("=RRI(1,-2,-1)", X::N(-0.5)),
        ("=RRI(1,-2,0)", X::N(-1.0)),
        ("=RRI(1,-2,1)", X::E(CellError::Num)),
        ("=RRI(1,-2,4)", X::E(CellError::Num)),
        ("=RRI(1,-1,-4)", X::N(3.0)),
        ("=RRI(1,-1,-1)", X::N(0.0)),
        ("=RRI(1,-1,0)", X::N(-1.0)),
        ("=RRI(1,-1,1)", X::E(CellError::Num)),
        ("=RRI(1,-1,4)", X::E(CellError::Num)),
        ("=RRI(1,1,-4)", X::E(CellError::Num)),
        ("=RRI(1,1,-1)", X::E(CellError::Num)),
        ("=RRI(1,1,0)", X::N(-1.0)),
        ("=RRI(1,1,1)", X::N(0.0)),
        ("=RRI(1,1,4)", X::N(3.0)),
        ("=RRI(1,2,-4)", X::E(CellError::Num)),
        ("=RRI(1,2,-1)", X::E(CellError::Num)),
        ("=RRI(1,2,0)", X::N(-1.0)),
        ("=RRI(1,2,1)", X::N(-0.5)),
        ("=RRI(1,2,4)", X::N(1.0)),
        ("=RRI(2,-2,-4)", X::N(0.414213562373095)),
        ("=RRI(2,-2,-1)", X::N(-0.292893218813452)),
        ("=RRI(2,-2,0)", X::N(-1.0)),
        ("=RRI(2,-2,1)", X::E(CellError::Num)),
        ("=RRI(2,-2,4)", X::E(CellError::Num)),
        ("=RRI(2,-1,-4)", X::N(1.0)),
        ("=RRI(2,-1,-1)", X::N(0.0)),
        ("=RRI(2,-1,0)", X::N(-1.0)),
        ("=RRI(2,-1,1)", X::E(CellError::Num)),
        ("=RRI(2,-1,4)", X::E(CellError::Num)),
        ("=RRI(2,1,-4)", X::E(CellError::Num)),
        ("=RRI(2,1,-1)", X::E(CellError::Num)),
        ("=RRI(2,1,0)", X::N(-1.0)),
        ("=RRI(2,1,1)", X::N(0.0)),
        ("=RRI(2,1,4)", X::N(1.0)),
        ("=RRI(2,2,-4)", X::E(CellError::Num)),
        ("=RRI(2,2,-1)", X::E(CellError::Num)),
        ("=RRI(2,2,0)", X::N(-1.0)),
        ("=RRI(2,2,1)", X::N(-0.292893218813452)),
        ("=RRI(2,2,4)", X::N(0.414213562373095)),
        ("=RRI(3,-2,-4)", X::N(0.259921049894873)),
        ("=RRI(3,-2,-1)", X::N(-0.2062994740159)),
        ("=RRI(3,-2,0)", X::N(-1.0)),
        ("=RRI(3,-2,1)", X::E(CellError::Num)),
        ("=RRI(3,-2,4)", X::E(CellError::Num)),
        ("=RRI(3,-1,-4)", X::N(0.587401051968199)),
        ("=RRI(3,-1,-1)", X::N(0.0)),
        ("=RRI(3,-1,0)", X::N(-1.0)),
        ("=RRI(3,-1,1)", X::E(CellError::Num)),
        ("=RRI(3,-1,4)", X::E(CellError::Num)),
        ("=RRI(3,1,-4)", X::E(CellError::Num)),
        ("=RRI(3,1,-1)", X::E(CellError::Num)),
        ("=RRI(3,1,0)", X::N(-1.0)),
        ("=RRI(3,1,1)", X::N(0.0)),
        ("=RRI(3,1,4)", X::N(0.587401051968199)),
        ("=RRI(3,2,-4)", X::E(CellError::Num)),
        ("=RRI(3,2,-1)", X::E(CellError::Num)),
        ("=RRI(3,2,0)", X::N(-1.0)),
        ("=RRI(3,2,1)", X::N(-0.2062994740159)),
        ("=RRI(3,2,4)", X::N(0.259921049894873)),
        ("=RRI(0.5,-2,-4)", X::N(3.0)),
        ("=RRI(0.5,-2,-1)", X::N(-0.75)),
        ("=RRI(0.5,-2,0)", X::N(-1.0)),
        ("=RRI(0.5,-2,1)", X::E(CellError::Num)),
        ("=RRI(0.5,-2,4)", X::E(CellError::Num)),
        ("=RRI(0.5,-1,-4)", X::N(15.0)),
        ("=RRI(0.5,-1,-1)", X::N(0.0)),
        ("=RRI(0.5,-1,0)", X::N(-1.0)),
        ("=RRI(0.5,-1,1)", X::E(CellError::Num)),
        ("=RRI(0.5,-1,4)", X::E(CellError::Num)),
        ("=RRI(0.5,1,-4)", X::E(CellError::Num)),
        ("=RRI(0.5,1,-1)", X::E(CellError::Num)),
        ("=RRI(0.5,1,0)", X::N(-1.0)),
        ("=RRI(0.5,1,1)", X::N(0.0)),
        ("=RRI(0.5,1,4)", X::N(15.0)),
        ("=RRI(0.5,2,-4)", X::E(CellError::Num)),
        ("=RRI(0.5,2,-1)", X::E(CellError::Num)),
        ("=RRI(0.5,2,0)", X::N(-1.0)),
        ("=RRI(0.5,2,1)", X::N(-0.75)),
        ("=RRI(0.5,2,4)", X::N(3.0)),
        ("=RRI(-1,-2,-4)", X::E(CellError::Num)),
        ("=RRI(-1,-2,-1)", X::E(CellError::Num)),
        ("=RRI(-1,-2,0)", X::E(CellError::Num)),
        ("=RRI(-1,-2,1)", X::E(CellError::Num)),
        ("=RRI(-1,-2,4)", X::E(CellError::Num)),
        ("=RRI(-1,-1,-4)", X::E(CellError::Num)),
        ("=RRI(-1,-1,-1)", X::E(CellError::Num)),
        ("=RRI(-1,-1,0)", X::E(CellError::Num)),
        ("=RRI(-1,-1,1)", X::E(CellError::Num)),
        ("=RRI(-1,-1,4)", X::E(CellError::Num)),
        ("=RRI(-1,1,-4)", X::E(CellError::Num)),
        ("=RRI(-1,1,-1)", X::E(CellError::Num)),
        ("=RRI(-1,1,0)", X::E(CellError::Num)),
        ("=RRI(-1,1,1)", X::E(CellError::Num)),
        ("=RRI(-1,1,4)", X::E(CellError::Num)),
        ("=RRI(-1,2,-4)", X::E(CellError::Num)),
        ("=RRI(-1,2,-1)", X::E(CellError::Num)),
        ("=RRI(-1,2,0)", X::E(CellError::Num)),
        ("=RRI(-1,2,1)", X::E(CellError::Num)),
        ("=RRI(-1,2,4)", X::E(CellError::Num)),
        ("=RRI(-2,-2,-4)", X::E(CellError::Num)),
        ("=RRI(-2,-2,-1)", X::E(CellError::Num)),
        ("=RRI(-2,-2,0)", X::E(CellError::Num)),
        ("=RRI(-2,-2,1)", X::E(CellError::Num)),
        ("=RRI(-2,-2,4)", X::E(CellError::Num)),
        ("=RRI(-2,-1,-4)", X::E(CellError::Num)),
        ("=RRI(-2,-1,-1)", X::E(CellError::Num)),
        ("=RRI(-2,-1,0)", X::E(CellError::Num)),
        ("=RRI(-2,-1,1)", X::E(CellError::Num)),
        ("=RRI(-2,-1,4)", X::E(CellError::Num)),
        ("=RRI(-2,1,-4)", X::E(CellError::Num)),
        ("=RRI(-2,1,-1)", X::E(CellError::Num)),
        ("=RRI(-2,1,0)", X::E(CellError::Num)),
        ("=RRI(-2,1,1)", X::E(CellError::Num)),
        ("=RRI(-2,1,4)", X::E(CellError::Num)),
        ("=RRI(-2,2,-4)", X::E(CellError::Num)),
        ("=RRI(-2,2,-1)", X::E(CellError::Num)),
        ("=RRI(-2,2,0)", X::E(CellError::Num)),
        ("=RRI(-2,2,1)", X::E(CellError::Num)),
        ("=RRI(-2,2,4)", X::E(CellError::Num)),
        ("=PDURATION(0.1,-2,-4)", X::E(CellError::Num)),
        ("=PDURATION(0.1,-2,4)", X::E(CellError::Num)),
        ("=PDURATION(0.1,1,-4)", X::E(CellError::Num)),
        ("=PDURATION(0.1,1,4)", X::N(14.5450817946834)),
        ("=PDURATION(-0.1,-2,-4)", X::E(CellError::Num)),
        ("=PDURATION(-0.1,-2,4)", X::E(CellError::Num)),
        ("=PDURATION(-0.1,1,-4)", X::E(CellError::Num)),
        ("=PDURATION(-0.1,1,4)", X::E(CellError::Num)),
        ("=PDURATION(-0.5,-2,-4)", X::E(CellError::Num)),
        ("=PDURATION(-0.5,-2,4)", X::E(CellError::Num)),
        ("=PDURATION(-0.5,1,-4)", X::E(CellError::Num)),
        ("=PDURATION(-0.5,1,4)", X::E(CellError::Num)),
        ("=PDURATION(-1,-2,-4)", X::E(CellError::Num)),
        ("=PDURATION(-1,-2,4)", X::E(CellError::Num)),
        ("=PDURATION(-1,1,-4)", X::E(CellError::Num)),
        ("=PDURATION(-1,1,4)", X::E(CellError::Num)),
        ("=PDURATION(-2,-2,-4)", X::E(CellError::Num)),
        ("=PDURATION(-2,-2,4)", X::E(CellError::Num)),
        ("=PDURATION(-2,1,-4)", X::E(CellError::Num)),
        ("=PDURATION(-2,1,4)", X::E(CellError::Num)),
    ];
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        let ok = match (want, &got) {
            (X::N(w), Value::Number(g)) => (w - g).abs() <= 1e-12 * w.abs().max(1.0),
            (X::E(w), Value::Error(g)) => w == g,
            _ => false,
        };
        if !ok {
            let want = match want {
                X::N(w) => w.to_string(),
                X::E(e) => format!("{e:?}"),
            };
            bad.push(format!("{f}: want {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
