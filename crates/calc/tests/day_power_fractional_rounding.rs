//! Exact rounding observations from the task's developer-created synthetic probes.
//! No workbook or other application-produced bytes are included.
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

#[test]
fn positive_fractional_powers_match_measured_bits() {
    // Separate from the protected acceptance test; exact bits distinguish the kernels.
    for (formula, expected) in [
        ("=2^0.5", "1.4142135623730951"),
        ("=POWER(2,0.5)", "1.4142135623730951"),
        ("=4^0.5", "2.0"),
        ("=10^0.5", "3.1622776601683795"),
        ("=9^0.5", "3.0"),
        ("=100^0.5", "10.0"),
        ("=10^7.5", "31622776.601683889"),
        ("=10^7.25", "17782794.100389261"),
        ("=10^2.5", "316.22776601683825"),
        ("=10^15.5", "3162277660168383.0"),
        ("=3^7.5", "3787.9951161531353"),
        ("=10^-7.5", "3.1622776601683699E-8"),
        ("=0.5^3.3", "0.10153154954452946"),
        ("=0.1^2.7", "1.9952623149688798E-3"),
        ("=9^1.5", "27.0"),
    ] {
        let mut wb = Workbook::new();
        let at = CellRef::new(0, 0);
        wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
        Calc::new().recalc_all(&mut wb);
        let actual = wb.sheet(0).unwrap().value(at);
        let Value::Number(actual) = actual else {
            panic!("{formula}: expected a number, got {actual:?}");
        };
        let expected: f64 = expected.parse().unwrap();
        assert_eq!(actual.to_bits(), expected.to_bits(), "{formula}: got {actual}");
    }
}
