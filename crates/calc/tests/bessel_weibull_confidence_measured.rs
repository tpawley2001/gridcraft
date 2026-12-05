//! BESSEL boolean x and the 2^27 cutoff, WEIBULL.DIST power overflow and CONFIDENCE evaluation order, as measured
//! in Microsoft 365 Excel (en-US, CalculateFull) on synthetic probe workbooks. Formulas and Excel's cached values only.

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    wb.sheet_mut(0).unwrap().cells.set(CellRef::new(0, 3), Cell::value(Value::Bool(true)));
    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn close(f: &str, want: f64) {
    match eval(f) {
        Value::Number(n) => assert!((n - want).abs() <= 1e-9 * want.abs().max(1e-300), "{f}: {n} vs {want}"),
        v => panic!("{f}: {v:?}"),
    }
}

fn err(f: &str, want: CellError) {
    assert_eq!(eval(f), Value::Error(want), "{f}");
}

#[test]
fn bessel_boolean_x_is_value() {
    for name in ["BESSELI", "BESSELJ", "BESSELK", "BESSELY"] {
        for f in [
            format!("={name}(TRUE,1)"),
            format!("={name}(D1,1)"),
            format!("={name}(FALSE,1)"),
            format!("={name}(1,TRUE)"),
            format!("={name}(1.5,FALSE)"),
        ] {
            err(&f, CellError::Value);
        }
    }
}

#[test]
fn besselj_y_cut_off_at_2_pow_27() {
    close("=BESSELJ(134217727,2)", 6.084_365_200_759_893e-5);
    close("=BESSELY(134217727,0)", -3.226_820_274_027_69e-5);
    close("=BESSELJ(134217727,0)", -6.084_365_248_843_263e-5);
    for x in ["134217728", "2^27", "2^27+1", "1E+9", "1E+10", "1E+15", "1E+100", "-1E+10"] {
        err(&format!("=BESSELJ({x},2)"), CellError::Num);
        err(&format!("=BESSELY({x},0)"), CellError::Num);
    }
    err("=BESSELJ(1E+9,0)", CellError::Num);
}

#[test]
fn weibull_power_overflow_is_num() {
    close("=WEIBULL.DIST(1.3E+154,2,1,TRUE)", 1.0);
    close("=WEIBULL.DIST(1E+300,1,1,TRUE)", 1.0);
    close("=WEIBULL.DIST(9.99E+307,1,1,TRUE)", 1.0);
    assert_eq!(eval("=WEIBULL.DIST(1E+100,3,1,FALSE)"), Value::Number(0.0));
    for f in [
        "=WEIBULL.DIST(1.35E+154,2,1,TRUE)",
        "=WEIBULL.DIST(1E+200,2,1,TRUE)",
        "=WEIBULL.DIST(1E+300,2,1,TRUE)",
        "=WEIBULL.DIST(1E+103,3,1,FALSE)",
        "=WEIBULL.DIST(1E+200,3,1,FALSE)",
    ] {
        err(f, CellError::Num);
    }
}

#[test]
fn confidence_divides_before_multiplying() {
    close("=CONFIDENCE.NORM(0.05,9.99E+307,10)", 6.191752372722568e307);
    close("=CONFIDENCE(0.05,9.99E+307,10)", 6.191752372722568e307);
    close("=CONFIDENCE.T(0.05,9.99E+307,10)", 7.146415490646942e307);
    close("=CONFIDENCE.NORM(0.05,9E+307,1)", 1.7639675860860483e308);
    close("=CONFIDENCE.NORM(0.05,1E+300,10)", 6.197_950_323_045_614e299);
    err("=CONFIDENCE.NORM(0.05,9.99E+307,1)", CellError::Num);
}
