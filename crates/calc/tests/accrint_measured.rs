//! ACCRINT. Expected results were measured in Microsoft 365 Excel (en-US, CalculateFull) on synthetic
//! probe workbooks (2026-11); no workbook bytes are embedded.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

enum Expect {
    Num(f64),
    Err(&'static str),
}

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 1);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn accrint_matches_excel() {
    let rows: &[(&str, Expect)] = &[
        ("=ACCRINT(DATE(2007,8,15),DATE(2017,11,15),DATE(2008,2,15),0.1,1000,2,0,FALSE)", Expect::Num(-900.0)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2017,11,15),DATE(2008,2,15),0.1,1000,2,0)", Expect::Num(50.0)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2017,11,15),DATE(2008,2,15),0.1,1000,2,1,FALSE)", Expect::Num(-892.663043478261)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2017,11,15),DATE(2008,2,15),0.1,1000,2,1)", Expect::Num(57.33695652173907)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2017,11,15),DATE(2008,2,15),0.1,1000,2,2,FALSE)", Expect::Num(-912.5)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2017,11,15),DATE(2008,2,15),0.1,1000,2,2)", Expect::Num(37.499999999999915)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2017,11,15),DATE(2008,2,15),0.1,1000,2,3,FALSE)", Expect::Num(-900.0)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2017,11,15),DATE(2008,2,15),0.1,1000,2,3)", Expect::Num(49.99999999999997)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2017,11,15),DATE(2008,2,15),0.1,1000,2,4,FALSE)", Expect::Num(-900.0)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2017,11,15),DATE(2008,2,15),0.1,1000,2,4)", Expect::Num(50.0)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2024,3,31),DATE(2023,1,31),0.1,1000,2,0,FALSE)", Expect::Num(-54.166666666666664)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2024,3,31),DATE(2023,1,31),0.1,1000,2,0)", Expect::Num(1545.8333333333335)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2024,3,31),DATE(2023,1,31),0.1,1000,2,1,FALSE)", Expect::Num(-53.551912568306)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2024,3,31),DATE(2023,1,31),0.1,1000,2,1)", Expect::Num(1546.4480874316941)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2024,3,31),DATE(2023,1,31),0.1,1000,2,2,FALSE)", Expect::Num(-54.44444444444445)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2024,3,31),DATE(2023,1,31),0.1,1000,2,2)", Expect::Num(1545.5555555555557)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2024,3,31),DATE(2023,1,31),0.1,1000,2,3,FALSE)", Expect::Num(-53.6986301369863)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2024,3,31),DATE(2023,1,31),0.1,1000,2,3)", Expect::Num(1546.3013698630134)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2024,3,31),DATE(2023,1,31),0.1,1000,2,4,FALSE)", Expect::Num(-54.166666666666664)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2024,3,31),DATE(2023,1,31),0.1,1000,2,4)", Expect::Num(1545.8333333333335)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2027,2,28),DATE(2026,11,11),0.1,1000,2,0,FALSE)", Expect::Num(24.166666666666668)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2027,2,28),DATE(2026,11,11),0.1,1000,2,0)", Expect::Num(1924.1666666666667)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2027,2,28),DATE(2026,11,11),0.1,1000,2,1,FALSE)", Expect::Num(24.23732884938746)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2027,2,28),DATE(2026,11,11),0.1,1000,2,1)", Expect::Num(1924.2373288493877)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2027,2,28),DATE(2026,11,11),0.1,1000,2,2,FALSE)", Expect::Num(24.444444444444446)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2027,2,28),DATE(2026,11,11),0.1,1000,2,2)", Expect::Num(1924.4444444444443)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2027,2,28),DATE(2026,11,11),0.1,1000,2,3,FALSE)", Expect::Num(24.10958904109589)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2027,2,28),DATE(2026,11,11),0.1,1000,2,3)", Expect::Num(1924.1095890410961)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2027,2,28),DATE(2026,11,11),0.1,1000,2,4,FALSE)", Expect::Num(23.843101343101342)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2027,2,28),DATE(2026,11,11),0.1,1000,2,4)", Expect::Num(1923.8431013431016)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2030,8,31),DATE(2024,2,29),0.1,1000,2,0,FALSE)", Expect::Num(-595.5555555555555)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2030,8,31),DATE(2024,2,29),0.1,1000,2,0)", Expect::Num(1654.4444444444443)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2030,8,31),DATE(2024,2,29),0.1,1000,2,1,FALSE)", Expect::Num(-591.0326086956521)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2030,8,31),DATE(2024,2,29),0.1,1000,2,1)", Expect::Num(1658.967391304348)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2030,8,31),DATE(2024,2,29),0.1,1000,2,2,FALSE)", Expect::Num(-604.1666666666667)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2030,8,31),DATE(2024,2,29),0.1,1000,2,2)", Expect::Num(1645.8333333333333)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2030,8,31),DATE(2024,2,29),0.1,1000,2,3,FALSE)", Expect::Num(-595.8904109589041)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2030,8,31),DATE(2024,2,29),0.1,1000,2,3)", Expect::Num(1654.1095890410961)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2030,8,31),DATE(2024,2,29),0.1,1000,2,4,FALSE)", Expect::Num(-595.6013431013431)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2030,8,31),DATE(2024,2,29),0.1,1000,2,4)", Expect::Num(1654.3986568986572)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2035,11,15),DATE(2025,5,15),0.1,1000,2,0,FALSE)", Expect::Num(-975.0)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2035,11,15),DATE(2025,5,15),0.1,1000,2,0)", Expect::Num(1775.0)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2035,11,15),DATE(2025,5,15),0.1,1000,2,1,FALSE)", Expect::Num(-967.3913043478261)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2035,11,15),DATE(2025,5,15),0.1,1000,2,1)", Expect::Num(1782.6086956521738)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2035,11,15),DATE(2025,5,15),0.1,1000,2,2,FALSE)", Expect::Num(-988.8888888888889)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2035,11,15),DATE(2025,5,15),0.1,1000,2,2)", Expect::Num(1761.111111111111)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2035,11,15),DATE(2025,5,15),0.1,1000,2,3,FALSE)", Expect::Num(-975.3424657534247)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2035,11,15),DATE(2025,5,15),0.1,1000,2,3)", Expect::Num(1774.6575342465753)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2035,11,15),DATE(2025,5,15),0.1,1000,2,4,FALSE)", Expect::Num(-975.0)),
        ("=ACCRINT(DATE(2007,8,15),DATE(2035,11,15),DATE(2025,5,15),0.1,1000,2,4)", Expect::Num(1775.0)),
        ("=ACCRINT(DATE(2021,1,1),DATE(2024,7,1),DATE(2023,2,1),0.05,1000,2,0,0)", Expect::Num(-45.83333333333333)),
        ("=ACCRINT(DATE(2021,1,1),DATE(2024,7,1),DATE(2023,2,1),0.05,1000,2,0,1)", Expect::Num(104.16666666666667)),
        ("=ACCRINT(DATE(2021,1,1),DATE(2024,7,1),DATE(2023,2,1),0.05,1000,2,0,FALSE)", Expect::Num(-45.83333333333333)),
        ("=ACCRINT(DATE(2022,1,1),61,DATE(2023,2,1),0.05,1000,2,0,TRUE)", Expect::Num(54.16666666666667)),
        ("=ACCRINT(DATE(2022,1,1),DATE(2023,7,1),DATE(2023,2,1),0.05,1000,2,0,0)", Expect::Num(4.166666666666666)),
        ("=ACCRINT(DATE(2022,1,1),DATE(2023,7,1),DATE(2023,2,1),0.05,1000,2,0,FALSE)", Expect::Num(4.166666666666666)),
        ("=ACCRINT(DATE(2022,1,1),DATE(2023,7,1),DATE(2023,2,1),0.05,1000,2,0,TRUE)", Expect::Num(54.16666666666667)),
        ("=ACCRINT(DATE(2023,1,1),0.5,DATE(2023,2,1),0.05,1000,2,0)", Expect::Err("#NUM!")),
        ("=ACCRINT(DATE(2023,1,1),0.999,DATE(2023,2,1),0.05,1000,2,0)", Expect::Err("#NUM!")),
        ("=ACCRINT(DATE(2023,1,1),0,DATE(2023,2,1),0.05,1000,2,0)", Expect::Err("#NUM!")),
        ("=ACCRINT(DATE(2023,1,1),DATE(2023,7,1),DATE(2023,10,1),0.1,1000,2,1,TRUE)", Expect::Num(75.41436464088397)),
        ("=ACCRINT(DATE(2023,1,1),DATE(2023,7,1),DATE(2023,10,1),0.1,1000,2,2,TRUE)", Expect::Num(75.55555555555556)),
        ("=ACCRINT(DATE(2023,1,1),DATE(2023,7,1),DATE(2023,10,1),0.1,1000,2,3,TRUE)", Expect::Num(75.2054794520548)),
        ("=ACCRINT(DATE(2023,1,1),DATE(2023,7,1),DATE(2023,2,1),0.05,1000,2,0,FALSE)", Expect::Num(4.166666666666666)),
        ("=ACCRINT(DATE(2023,1,1),DATE(2023,7,1),DATE(2023,2,1),0.05,1000,2,0,TRUE)", Expect::Num(4.166666666666666)),
        ("=ERROR.TYPE(ACCRINT(DATE(2009,1,1),DATE(2017,11,15),DATE(2008,2,15),0.1,1000,2,0))", Expect::Num(6.0)),
    ];
    let mut bad = Vec::new();
    for (formula, want) in rows {
        let got = eval(formula);
        let ok = match (want, &got) {
            (Expect::Num(w), Value::Number(g)) => (w - g).abs() <= 1e-9 * w.abs().max(1.0),
            (Expect::Err(w), Value::Error(e)) => e.to_string() == *w,
            _ => false,
        };
        if !ok {
            bad.push(format!("{formula}: got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ from Excel:\n{}", bad.len(), rows.len(), bad.join("\n"));
}
