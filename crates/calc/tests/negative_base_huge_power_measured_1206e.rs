//! A negative base raised to a whole power of magnitude 4294967295 (2^32 - 1) or more, measured in
//! Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe workbooks: `^`, POWER and SERIESSUM are #NUM!.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    let at = CellRef::new(0, 0);
    sheet.cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn negative_base_with_huge_whole_power_is_num_error() {
    for f in [
        "(-1)^4294967295",
        "(-1)^4294967296",
        "(-1)^(2^32-1)",
        "(-1)^-4294967295",
        "(-1)^-4294967296",
        "(-1)^1E15",
        "(-1)^(1E15+1)",
        "(-1)^(2^53)",
        "(-1)^(2^53+2)",
        "(-1)^1E300",
        "(-1)^-1E300",
        "POWER(-1,4294967295)",
        "POWER(-1,1E300)",
        "(-0.5)^4294967295",
        "(-0.5)^1E300",
        "(-1E-300)^4294967296",
        "(-2)^-4294967295",
        "(-1.5)^-4294967296",
        "(-0.9999999)^1E10",
        "(-1)^4294967295*0",
        "SERIESSUM(-1,1E300,0,{1})",
        "INDEX({-1,1}^4294967296,1,1)",
    ] {
        assert_eq!(eval(f), Value::Error(CellError::Num), "{f}");
    }
}

#[test]
fn whole_powers_below_the_limit_and_other_bases_are_unchanged() {
    for (f, want) in [
        ("(-1)^4294967294", 1.0),
        ("(-1)^(2^32-2)", 1.0),
        ("(-1)^2147483648", 1.0),
        ("(-1)^-2147483648", 1.0),
        ("(-1)^-2147483649", -1.0),
        ("(-1)^(2^31+3)", -1.0),
        ("(-0.5)^(2^31+1)", 0.0),
        ("(-2)^-(2^31+1)", 0.0),
        ("1^1E300", 1.0),
        ("(-0)^4294967296", 0.0),
        ("0^4294967296", 0.0),
        ("(-1E-300)^2", 0.0),
        ("(-8)^(1/3)", -2.0),
        ("INDEX({-1,1}^4294967296,1,2)", 1.0),
    ] {
        assert_eq!(eval(f), Value::Number(want), "{f}");
    }
    for f in ["(-2)^1E16", "(-1)^(4294967296.5)", "(-1.0000001)^1E10"] {
        assert_eq!(eval(f), Value::Error(CellError::Num), "{f}");
    }
}
