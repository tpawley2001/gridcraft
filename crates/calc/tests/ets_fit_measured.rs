//! FORECAST.ETS, FORECAST.ETS.STAT, FORECAST.ETS.CONFINT and FORECAST.ETS.SEASONALITY over eight synthetic
//! series (trendy, linear, alternating, period 8 and 4 with trend, sine plus trend, noisy trend, six points).
//! Expected values were measured in Microsoft 365 Excel (en-US, CalculateFull) on a synthetic probe workbook
//! (calcprobes1130h, 2026-11-30); no workbook bytes are embedded.

use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};

#[derive(Clone, Copy)]
enum Tol {
    /// Smoothing parameters: Excel reports them on its search grid.
    Abs,
    /// Error statistics, forecasts, fitted values, confidence intervals.
    Rel,
    /// Step and seasonality.
    Exact,
}

const N: usize = 24;

fn series(col: char) -> Vec<f64> {
    match col {
        'F' => vec![
            112.0, 118.0, 132.0, 129.0, 121.0, 135.0, 148.0, 148.0, 136.0, 119.0, 104.0, 118.0, 115.0, 126.0, 141.0, 135.0, 125.0, 149.0, 170.0,
            170.0, 158.0, 133.0, 114.0, 140.0,
        ],
        'G' => (0..N).map(|t| 10.0 + 2.0 * t as f64).collect(),
        'H' => (0..N).map(|t| 100.0 + if t % 2 == 1 { 5.0 } else { -5.0 }).collect(),
        'I' => (0..N).map(|t| 50.0 + 0.5 * t as f64 + [3.0, -1.0, 4.0, -1.0, 5.0, -9.0, 2.0, -6.0][t % 8] * 0.1).collect(),
        'J' => (0..N).map(|t| 200.0 + [20.0, 5.0, -10.0, -15.0][t % 4] + 1.5 * t as f64).collect(),
        'K' => (0..N).map(|t| ((100.0 + 10.0 * (t as f64 / 3.0).sin() + t as f64) * 1e6).round() / 1e6).collect(),
        'L' => vec![
            100.0, 103.0, 99.0, 107.0, 111.0, 108.0, 115.0, 121.0, 118.0, 124.0, 131.0, 127.0, 133.0, 140.0, 138.0, 145.0, 151.0, 149.0, 156.0,
            160.0, 158.0, 166.0, 171.0, 169.0,
        ],
        'M' => vec![5.0, 7.0, 6.0, 9.0, 8.0, 11.0],
        _ => unreachable!(),
    }
}

const CASES: &[(&str, f64, Tol)] = &[
    ("=FORECAST.ETS.STAT(F1:F24,E1:E24,1)", 0.9, Tol::Abs),
    ("=FORECAST.ETS.STAT(F1:F24,E1:E24,2)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(F1:F24,E1:E24,3)", 2.220446049250313e-16, Tol::Abs),
    ("=FORECAST.ETS.STAT(F1:F24,E1:E24,4)", 1.587330173130389, Tol::Rel),
    ("=FORECAST.ETS.STAT(F1:F24,E1:E24,5)", 0.11733359703302397, Tol::Rel),
    ("=FORECAST.ETS.STAT(F1:F24,E1:E24,6)", 16.440205364564743, Tol::Rel),
    ("=FORECAST.ETS.STAT(F1:F24,E1:E24,7)", 18.502643289824206, Tol::Rel),
    ("=FORECAST.ETS.STAT(F1:F24,E1:E24,8)", 1.0, Tol::Exact),
    ("=FORECAST.ETS(24+1,F1:F24,E1:E24)", 138.69607025814878, Tol::Rel),
    ("=FORECAST.ETS(24+2,F1:F24,E1:E24)", 139.66999674029452, Tol::Rel),
    ("=FORECAST.ETS(24+7,F1:F24,E1:E24)", 144.53962915102315, Tol::Rel),
    ("=FORECAST.ETS.CONFINT(24+1,F1:F24,E1:E24,0.95)", 28.342985095907473, Tol::Rel),
    ("=FORECAST.ETS(1,F1:F24,E1:E24)", 115.32183468665134, Tol::Rel),
    ("=FORECAST.ETS(12,F1:F24,E1:E24)", 126.03502599025434, Tol::Rel),
    ("=FORECAST.ETS.SEASONALITY(F1:F24,E1:E24)", 0.0, Tol::Exact),
    ("=FORECAST.ETS.STAT(G1:G24,E1:E24,1)", 0.9, Tol::Abs),
    ("=FORECAST.ETS.STAT(G1:G24,E1:E24,2)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(G1:G24,E1:E24,3)", 2.220446049250313e-16, Tol::Abs),
    ("=FORECAST.ETS.STAT(G1:G24,E1:E24,4)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(G1:G24,E1:E24,5)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(G1:G24,E1:E24,6)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(G1:G24,E1:E24,7)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(G1:G24,E1:E24,8)", 1.0, Tol::Exact),
    ("=FORECAST.ETS(24+1,G1:G24,E1:E24)", 58.0, Tol::Rel),
    ("=FORECAST.ETS(24+2,G1:G24,E1:E24)", 60.0, Tol::Rel),
    ("=FORECAST.ETS(24+7,G1:G24,E1:E24)", 70.0, Tol::Rel),
    ("=FORECAST.ETS.CONFINT(24+1,G1:G24,E1:E24,0.95)", 0.0, Tol::Rel),
    ("=FORECAST.ETS(1,G1:G24,E1:E24)", 10.0, Tol::Rel),
    ("=FORECAST.ETS(12,G1:G24,E1:E24)", 32.0, Tol::Rel),
    ("=FORECAST.ETS.SEASONALITY(G1:G24,E1:E24)", 0.0, Tol::Exact),
    ("=FORECAST.ETS.STAT(H1:H24,E1:E24,1)", 0.751, Tol::Abs),
    ("=FORECAST.ETS.STAT(H1:H24,E1:E24,2)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(H1:H24,E1:E24,3)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(H1:H24,E1:E24,4)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(H1:H24,E1:E24,5)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(H1:H24,E1:E24,6)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(H1:H24,E1:E24,7)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(H1:H24,E1:E24,8)", 1.0, Tol::Exact),
    ("=FORECAST.ETS(24+1,H1:H24,E1:E24)", 95.0, Tol::Rel),
    ("=FORECAST.ETS(24+2,H1:H24,E1:E24)", 105.0, Tol::Rel),
    ("=FORECAST.ETS(24+7,H1:H24,E1:E24)", 95.0, Tol::Rel),
    ("=FORECAST.ETS.CONFINT(24+1,H1:H24,E1:E24,0.95)", 0.0, Tol::Rel),
    ("=FORECAST.ETS(1,H1:H24,E1:E24)", 95.0, Tol::Rel),
    ("=FORECAST.ETS(12,H1:H24,E1:E24)", 105.0, Tol::Rel),
    ("=FORECAST.ETS.SEASONALITY(H1:H24,E1:E24)", 2.0, Tol::Exact),
    ("=FORECAST.ETS.STAT(I1:I24,E1:E24,1)", 0.751, Tol::Abs),
    ("=FORECAST.ETS.STAT(I1:I24,E1:E24,2)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(I1:I24,E1:E24,3)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(I1:I24,E1:E24,4)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(I1:I24,E1:E24,5)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(I1:I24,E1:E24,6)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(I1:I24,E1:E24,7)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(I1:I24,E1:E24,8)", 1.0, Tol::Exact),
    ("=FORECAST.ETS(24+1,I1:I24,E1:E24)", 62.3, Tol::Rel),
    ("=FORECAST.ETS(24+2,I1:I24,E1:E24)", 62.39999999999999, Tol::Rel),
    ("=FORECAST.ETS(24+7,I1:I24,E1:E24)", 65.19999999999997, Tol::Rel),
    ("=FORECAST.ETS.CONFINT(24+1,I1:I24,E1:E24,0.95)", 0.0, Tol::Rel),
    ("=FORECAST.ETS(1,I1:I24,E1:E24)", 50.30000000000005, Tol::Rel),
    ("=FORECAST.ETS(12,I1:I24,E1:E24)", 55.40000000000003, Tol::Rel),
    ("=FORECAST.ETS.SEASONALITY(I1:I24,E1:E24)", 8.0, Tol::Exact),
    ("=FORECAST.ETS.STAT(J1:J24,E1:E24,1)", 0.751, Tol::Abs),
    ("=FORECAST.ETS.STAT(J1:J24,E1:E24,2)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(J1:J24,E1:E24,3)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(J1:J24,E1:E24,4)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(J1:J24,E1:E24,5)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(J1:J24,E1:E24,6)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(J1:J24,E1:E24,7)", 0.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(J1:J24,E1:E24,8)", 1.0, Tol::Exact),
    ("=FORECAST.ETS(24+1,J1:J24,E1:E24)", 256.0, Tol::Rel),
    ("=FORECAST.ETS(24+2,J1:J24,E1:E24)", 242.5, Tol::Rel),
    ("=FORECAST.ETS(24+7,J1:J24,E1:E24)", 235.0, Tol::Rel),
    ("=FORECAST.ETS.CONFINT(24+1,J1:J24,E1:E24,0.95)", 0.0, Tol::Rel),
    ("=FORECAST.ETS(1,J1:J24,E1:E24)", 220.0, Tol::Rel),
    ("=FORECAST.ETS(12,J1:J24,E1:E24)", 201.5, Tol::Rel),
    ("=FORECAST.ETS.SEASONALITY(J1:J24,E1:E24)", 4.0, Tol::Exact),
    ("=FORECAST.ETS.STAT(K1:K24,E1:E24,1)", 0.1, Tol::Abs),
    ("=FORECAST.ETS.STAT(K1:K24,E1:E24,2)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(K1:K24,E1:E24,3)", 2.220446049250313e-16, Tol::Abs),
    ("=FORECAST.ETS.STAT(K1:K24,E1:E24,4)", 3.585574530551424, Tol::Rel),
    ("=FORECAST.ETS.STAT(K1:K24,E1:E24,5)", 0.057344213487181855, Tol::Rel),
    ("=FORECAST.ETS.STAT(K1:K24,E1:E24,6)", 6.85784386363546, Tol::Rel),
    ("=FORECAST.ETS.STAT(K1:K24,E1:E24,7)", 7.7429549182446875, Tol::Rel),
    ("=FORECAST.ETS.STAT(K1:K24,E1:E24,8)", 1.0, Tol::Exact),
    ("=FORECAST.ETS(24+1,K1:K24,E1:E24)", 123.17099879596849, Tol::Rel),
    ("=FORECAST.ETS(24+2,K1:K24,E1:E24)", 123.98623841610608, Tol::Rel),
    ("=FORECAST.ETS(24+7,K1:K24,E1:E24)", 128.062436516794, Tol::Rel),
    ("=FORECAST.ETS.CONFINT(24+1,K1:K24,E1:E24,0.95)", 13.79128934666653, Tol::Rel),
    ("=FORECAST.ETS(1,K1:K24,E1:E24)", 103.60524791266641, Tol::Rel),
    ("=FORECAST.ETS(12,K1:K24,E1:E24)", 112.57288373417987, Tol::Rel),
    ("=FORECAST.ETS.SEASONALITY(K1:K24,E1:E24)", 0.0, Tol::Exact),
    ("=FORECAST.ETS.STAT(L1:L24,E1:E24,1)", 0.666667, Tol::Abs),
    ("=FORECAST.ETS.STAT(L1:L24,E1:E24,2)", 0.166667, Tol::Abs),
    ("=FORECAST.ETS.STAT(L1:L24,E1:E24,3)", 0.166667, Tol::Abs),
    ("=FORECAST.ETS.STAT(L1:L24,E1:E24,4)", 0.13944883749650722, Tol::Rel),
    ("=FORECAST.ETS.STAT(L1:L24,E1:E24,5)", 0.004364425979847897, Tol::Rel),
    ("=FORECAST.ETS.STAT(L1:L24,E1:E24,6)", 0.6972441874825361, Tol::Rel),
    ("=FORECAST.ETS.STAT(L1:L24,E1:E24,7)", 0.9910493043455, Tol::Rel),
    ("=FORECAST.ETS.STAT(L1:L24,E1:E24,8)", 1.0, Tol::Exact),
    ("=FORECAST.ETS(24+1,L1:L24,E1:E24)", 176.12406624294061, Tol::Rel),
    ("=FORECAST.ETS(24+2,L1:L24,E1:E24)", 181.67160594542315, Tol::Rel),
    ("=FORECAST.ETS(24+7,L1:L24,E1:E24)", 196.93256468239323, Tol::Rel),
    ("=FORECAST.ETS.CONFINT(24+1,L1:L24,E1:E24,0.95)", 2.312614770746527, Tol::Rel),
    ("=FORECAST.ETS(1,L1:L24,E1:E24)", 92.89007248513012, Tol::Rel),
    ("=FORECAST.ETS(12,L1:L24,E1:E24)", 127.31717088731614, Tol::Rel),
    ("=FORECAST.ETS.SEASONALITY(L1:L24,E1:E24)", 3.0, Tol::Exact),
    ("=FORECAST.ETS.STAT(M1:M6,E1:E6,1)", 0.751, Tol::Abs),
    ("=FORECAST.ETS.STAT(M1:M6,E1:E6,2)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(M1:M6,E1:E6,3)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(M1:M6,E1:E6,4)", 0.16130462721504787, Tol::Rel),
    ("=FORECAST.ETS.STAT(M1:M6,E1:E6,5)", 0.04111341299421591, Tol::Rel),
    ("=FORECAST.ETS.STAT(M1:M6,E1:E6,6)", 0.32260925443009575, Tol::Rel),
    ("=FORECAST.ETS.STAT(M1:M6,E1:E6,7)", 0.36744711092255095, Tol::Rel),
    ("=FORECAST.ETS.STAT(M1:M6,E1:E6,8)", 1.0, Tol::Exact),
    ("=FORECAST.ETS(6+1,M1:M6,E1:E6)", 10.193076406246876, Tol::Rel),
    ("=FORECAST.ETS(6+2,M1:M6,E1:E6)", 12.738138546719465, Tol::Rel),
    ("=FORECAST.ETS(6+7,M1:M6,E1:E6)", 15.708371030208646, Tol::Rel),
    ("=FORECAST.ETS.CONFINT(6+1,M1:M6,E1:E6,0.95)", 0.720183103631494, Tol::Rel),
    ("=FORECAST.ETS(1,M1:M6,E1:E6)", 4.677781782285106, Tol::Rel),
    ("=FORECAST.ETS(3,M1:M6,E1:E6)", 6.5162133236056965, Tol::Rel),
    ("=FORECAST.ETS.SEASONALITY(M1:M6,E1:E6)", 2.0, Tol::Exact),
    ("=FORECAST.ETS.STAT(J1:J24,E1:E24,1,4)", 0.751, Tol::Abs),
    ("=FORECAST.ETS.STAT(J1:J24,E1:E24,2,4)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(J1:J24,E1:E24,3,4)", 0.001, Tol::Abs),
    ("=FORECAST.ETS(25,J1:J24,E1:E24,4)", 256.0, Tol::Rel),
    ("=FORECAST.ETS(25,J1:J24,E1:E24,12)", 256.0, Tol::Rel),
    ("=FORECAST.ETS.STAT(F1:F24,E1:E24,1,4)", 0.9, Tol::Abs),
    ("=FORECAST.ETS.STAT(F1:F24,E1:E24,2,4)", 0.001, Tol::Abs),
    ("=FORECAST.ETS.STAT(F1:F24,E1:E24,3,4)", 0.099, Tol::Abs),
    ("=FORECAST.ETS(25,F1:F24,E1:E24,4)", 129.67401352357595, Tol::Rel),
    ("=FORECAST.ETS(25,F1:F24,E1:E24,12)", 138.8186663320144, Tol::Rel),
];

fn workbook() -> Workbook {
    let mut wb = Workbook::new();
    let sheet = wb.sheet_mut(0).unwrap();
    for t in 0..N {
        let r = u32::try_from(t).unwrap();
        sheet.cells.set(CellRef::new(r, 4), Cell::value(Value::Number(t as f64 + 1.0)));
    }
    for (i, col) in ['F', 'G', 'H', 'I', 'J', 'K', 'L', 'M'].into_iter().enumerate() {
        for (t, y) in series(col).into_iter().enumerate() {
            let r = u32::try_from(t).unwrap();
            sheet.cells.set(CellRef::new(r, 5 + u32::try_from(i).unwrap()), Cell::value(Value::Number(y)));
        }
    }
    for (k, (f, _, _)) in CASES.iter().enumerate() {
        sheet.cells.set(CellRef::new(u32::try_from(k).unwrap(), 1), Cell::formula(Formula::new(f)));
    }
    wb
}

fn check(filter: &str) {
    let mut wb = workbook();
    Calc::new().recalc_all(&mut wb);
    let sheet = wb.sheet(0).unwrap();
    let mut bad = Vec::new();
    for (k, (f, want, tol)) in CASES.iter().enumerate() {
        if !f.contains(filter) {
            continue;
        }
        let got = sheet.value(CellRef::new(u32::try_from(k).unwrap(), 1));
        let ok = match got {
            Value::Number(n) => match tol {
                Tol::Abs => (n - want).abs() <= 1e-6,
                Tol::Rel => (n - want).abs() <= (want.abs() * 1e-6).max(1e-9),
                Tol::Exact => n == *want,
            },
            _ => false,
        };
        if !ok {
            bad.push(format!("{f}: Excel {want}, got {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{} mismatches:\n{}", bad.len(), bad.join("\n"));
}

#[test]
#[ignore = "held as P02-327: Excel's seasonal alpha/beta/gamma search (and the initial states for series under four seasons) is not identified yet"]
fn trendy_series_f_matches_excel() {
    check("(F1:F24");
}

#[test]
fn linear_series_g_matches_excel() {
    check("(G1:G24");
}

#[test]
fn alternating_series_h_matches_excel() {
    check("(H1:H24");
}

#[test]
fn period_eight_series_i_matches_excel() {
    check("(I1:I24");
}

#[test]
fn period_four_series_j_matches_excel() {
    check("(J1:J24");
}

#[test]
fn sine_series_k_matches_excel() {
    check("(K1:K24");
}

#[test]
#[ignore = "held as P02-327: Excel's seasonal alpha/beta/gamma search (and the initial states for series under four seasons) is not identified yet"]
fn noisy_trend_series_l_matches_excel() {
    check("(L1:L24");
}

#[test]
#[ignore = "held as P02-327: Excel's seasonal alpha/beta/gamma search (and the initial states for series under four seasons) is not identified yet"]
fn six_point_series_m_matches_excel() {
    check("(M1:M6");
}

#[test]
#[ignore = "held as P02-327: Excel's seasonal alpha/beta/gamma search (and the initial states for series under four seasons) is not identified yet"]
fn explicit_seasonality_argument_matches_excel() {
    check(",4)");
    check(",12)");
}
