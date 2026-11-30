//! NPER when `1 + rate` rounds to 1, and the 30/360 day count at serials 0 and 60 of the 1900 date system.
//! "measured" rows were measured in Microsoft 365 Excel (en-US, CalculateFull); the serial 0/1 basis-4 rows are
//! Excel 16.0 values quoted in upstream issue #4071 (they agree with the measured rows where both exist).

use gridcraft_calc::Calc;
use gridcraft_core::{CellError, CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

fn eval(formula: &str) -> Value {
    let mut wb = Workbook::new();
    let at = CellRef::new(0, 1);
    wb.sheet_mut(0).unwrap().cells.set(at, Cell::formula(Formula::new(formula)));
    Calc::new().recalc_all(&mut wb);
    wb.sheet(0).unwrap().value(at)
}

fn check(rows: &[(String, f64)]) {
    let mut bad = Vec::new();
    for (f, want) in rows {
        let got = eval(f);
        let ok = matches!(got, Value::Number(n) if (n - want).abs() <= 1e-10 * want.abs().max(1e-300));
        if !ok {
            bad.push(format!("{f}: got {got:?}, expected {want:e}"));
        }
    }
    assert!(bad.is_empty(), "{} mismatches:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn nper_is_div0_when_one_plus_rate_rounds_to_one() {
    // measured
    for f in
        ["=NPER(1E-17,-100,1000)", "=NPER(1E-16,-100,1000)", "=NPER(-1E-17,-100,1000)", "=NPER(1E-17,-100,1000,-500)", "=NPER(1E-17,-100,1000,0,1)"]
    {
        assert_eq!(eval(f), Value::Error(CellError::Div0), "{f}");
    }
    // unchanged neighbours
    check(&[("=NPER(0,-100,1200)".to_string(), 12.0), ("=NPER(0.01,-100,1200)".to_string(), 12.847147838223293)]);
}

/// (serial, DISC, INTRATE (= YIELDDISC), PRICEDISC, ACCRINTM, PRICEMAT, YIELDMAT)
type Row = (f64, f64, f64, f64, f64, f64, f64);

fn rows_for(basis: u32, table: &[Row]) -> Vec<(String, f64)> {
    let m = "DATE(2025,6,30)";
    let s = "DATE(2024,1,15)";
    let mut out = Vec::new();
    for &(x, disc, intrate, pricedisc, accrintm, pricemat, yieldmat) in table {
        out.push((format!("=DISC({x},{m},95,100,{basis})"), disc));
        out.push((format!("=INTRATE({x},{m},95,100,{basis})"), intrate));
        out.push((format!("=YIELDDISC({x},{m},95,100,{basis})"), intrate));
        out.push((format!("=PRICEDISC({x},{m},0.05,100,{basis})"), pricedisc));
        out.push((format!("=ACCRINTM({x},{m},0.05,1000,{basis})"), accrintm));
        out.push((format!("=PRICEMAT({s},{m},{x},0.05,0.04,{basis})"), pricemat));
        out.push((format!("=YIELDMAT({s},{m},{x},0.05,100,{basis})"), yieldmat));
    }
    out
}

#[test]
fn us_30_360_does_not_end_february_on_serial_60() {
    // measured (basis 0); serial 59 is 1900-02-28 (end of February), 60 the fictitious 1900-02-29.
    check(&rows_for(
        0,
        &[
            (59.0, 0.00039893617021276626, 0.0004199328107502799, -526.6666666666666, 6266.666666666666, 67.23917322834643, 0.00695047784535181),
            (60.0, 0.00039892732873828186, 0.0004199235039350332, -526.6805555555555, 6266.805555555556, 67.23840769903757, 0.006950343655880791),
            (61.0, 0.00039894501207916877, 0.000419942117978072, -526.6527777777778, 6266.527777777777, 67.23993875765541, 0.006950612040004662),
        ],
    ));
}

#[test]
fn thirty_360_counts_serial_0_as_day_0() {
    // basis 4; serial 0 is 1900-01-00, one day before serial 1 (upstream issue #4071 values).
    check(&rows_for(
        4,
        &[
            (0.0, 0.00039840637450199237, 0.0004193751310547284, -527.5, 6275.0, 67.19324146981614, 0.006942435637836217),
            (1.0, 0.00039841519289935626, 0.00041938441357826936, -527.4861111111111, 6274.861111111111, 67.19400699912501, 0.0069425695221197415),
            (59.0, 0.0003989184876556894, 0.0004199141975323042, -526.6944444444445, 6266.944444444444, 67.2376421697287, 0.006950209471590961),
            (60.0, 0.00039892732873828186, 0.0004199235039350332, -526.6805555555555, 6266.805555555556, 67.23840769903757, 0.006950343655880791),
            (61.0, 0.00039894501207916877, 0.000419942117978072, -526.6527777777778, 6266.527777777777, 67.23993875765541, 0.006950612040004662),
        ],
    ));
}
