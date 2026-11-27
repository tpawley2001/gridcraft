//! Original synthetic calculation regressions, specified from saved CalculateFull probes.
//! No Excel-produced file bytes are included. Assertions inspect typed results, not XML.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();

    let at = CellRef::new(0, 0);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

#[test]
fn measured_regressions_and_controls() {
    {
        let formula = "=IMPOWER(\"i\",2)";
        assert_eq!(eval(formula), Value::Text("-1+1.22514845490862E-16i".into()), "{formula}");
    }
    {
        let formula = "=IMDIV(\"-238+240i\",\"10+24i\")";
        assert_eq!(eval(formula), Value::Text("5+12i".into()), "{formula}");
    }
    {
        let formula = "=IMSQRT(\"-4\")";
        assert_eq!(eval(formula), Value::Text("1.22514845490862E-16+2i".into()), "{formula}");
    }
    {
        let formula = "=COMPLEX(3,-4,\"j\")";
        assert_eq!(eval(formula), Value::Text("3-4j".into()), "{formula}");
    }
    {
        let formula = "=IMSUM(\"3+4i\",\"5-3j\")";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#VALUE!", "{formula}"),
            other => panic!("{formula}: expected #VALUE!, got {other:?}"),
        }
    }
    {
        let formula = "=IMARGUMENT(\"0\")";
        match eval(formula) {
            Value::Error(e) => assert_eq!(e.to_string(), "#DIV/0!", "{formula}"),
            other => panic!("{formula}: expected #DIV/0!, got {other:?}"),
        }
    }
    {
        let formula = "=IMLN(\"3+4i\")";
        assert_eq!(eval(formula), Value::Text("1.6094379124341+0.927295218001612i".into()), "{formula}");
    }
    {
        let formula = "=IMSIN(\"4+3i\")";
        assert_eq!(eval(formula), Value::Text("-7.61923172032141-6.548120040911i".into()), "{formula}");
    }
    {
        let formula = "=IMPRODUCT(\"1+2i\",3)";
        assert_eq!(eval(formula), Value::Text("3+6i".into()), "{formula}");
    }
    {
        let formula = "=IMREAL(\"i\")";
        let expected: f64 = 0.0;
        match eval(formula) {
            Value::Number(n) => {
                assert!(n.is_finite() && (n - expected).abs() <= 1e-12_f64.max(expected.abs() * 1e-10), "{formula}: expected {expected}, got {n}")
            }
            other => panic!("{formula}: expected {expected}, got {other:?}"),
        }
    }
}
