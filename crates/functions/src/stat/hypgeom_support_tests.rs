//! HYPGEOM.DIST / HYPGEOMDIST at and past the edges of the sample's support, measured in Excel 365
//! (CalculateFull): a sample count the draw can't produce gives density 0 and cumulative 0 below
//! the support or 1 above it; only k < 0, n > N or K > N are #NUM!.
use crate::util::testutil::*;
use gridcraft_core::{CellError, Value};

/// (function, [sample_s, number_sample, population_s, number_pop], cumulative, Excel's value;
/// None = #NUM!).
const EXCEL: &[(&str, [f64; 4], Option<bool>, Option<f64>)] = &[
    ("HYPGEOM.DIST", [0.0, 15.0, 10.0, 20.0], Some(false), Some(0.0)),
    ("HYPGEOM.DIST", [0.0, 15.0, 10.0, 20.0], Some(true), Some(0.0)),
    ("HYPGEOMDIST", [0.0, 15.0, 10.0, 20.0], None, Some(0.0)),
    ("HYPGEOM.DIST", [4.0, 15.0, 10.0, 20.0], Some(false), Some(0.0)),
    ("HYPGEOM.DIST", [4.0, 15.0, 10.0, 20.0], Some(true), Some(0.0)),
    ("HYPGEOMDIST", [4.0, 15.0, 10.0, 20.0], None, Some(0.0)),
    ("HYPGEOM.DIST", [5.0, 15.0, 10.0, 20.0], Some(false), Some(0.01625386996904025)),
    ("HYPGEOM.DIST", [5.0, 15.0, 10.0, 20.0], Some(true), Some(0.01625386996904025)),
    ("HYPGEOMDIST", [5.0, 15.0, 10.0, 20.0], None, Some(0.01625386996904025)),
    ("HYPGEOM.DIST", [11.0, 15.0, 10.0, 20.0], Some(false), Some(0.0)),
    ("HYPGEOM.DIST", [11.0, 15.0, 10.0, 20.0], Some(true), Some(1.0)),
    ("HYPGEOMDIST", [11.0, 15.0, 10.0, 20.0], None, Some(0.0)),
    ("HYPGEOM.DIST", [10.0, 15.0, 10.0, 20.0], Some(false), Some(0.01625386996904025)),
    ("HYPGEOM.DIST", [10.0, 15.0, 10.0, 20.0], Some(true), Some(1.0)),
    ("HYPGEOMDIST", [10.0, 15.0, 10.0, 20.0], None, Some(0.01625386996904025)),
    ("HYPGEOM.DIST", [0.0, 0.0, 3.0, 20.0], Some(false), Some(1.0)),
    ("HYPGEOM.DIST", [0.0, 0.0, 3.0, 20.0], Some(true), Some(1.0)),
    ("HYPGEOMDIST", [0.0, 0.0, 3.0, 20.0], None, Some(1.0)),
    ("HYPGEOM.DIST", [0.0, 5.0, 0.0, 20.0], Some(false), Some(1.0)),
    ("HYPGEOM.DIST", [0.0, 5.0, 0.0, 20.0], Some(true), Some(1.0)),
    ("HYPGEOMDIST", [0.0, 5.0, 0.0, 20.0], None, Some(1.0)),
    ("HYPGEOM.DIST", [1.0, 5.0, 0.0, 20.0], Some(false), Some(0.0)),
    ("HYPGEOM.DIST", [1.0, 5.0, 0.0, 20.0], Some(true), Some(1.0)),
    ("HYPGEOMDIST", [1.0, 5.0, 0.0, 20.0], None, Some(0.0)),
    ("HYPGEOM.DIST", [0.0, 0.0, 0.0, 0.0], Some(false), Some(1.0)),
    ("HYPGEOM.DIST", [0.0, 0.0, 0.0, 0.0], Some(true), Some(1.0)),
    ("HYPGEOMDIST", [0.0, 0.0, 0.0, 0.0], None, Some(1.0)),
    ("HYPGEOM.DIST", [3.0, 5.0, 10.0, 20.0], Some(false), Some(0.34829721362229116)),
    ("HYPGEOM.DIST", [3.0, 5.0, 10.0, 20.0], Some(true), Some(0.8482972136222909)),
    ("HYPGEOMDIST", [3.0, 5.0, 10.0, 20.0], None, Some(0.34829721362229116)),
    ("HYPGEOM.DIST", [6.0, 5.0, 10.0, 20.0], Some(false), Some(0.0)),
    ("HYPGEOM.DIST", [6.0, 5.0, 10.0, 20.0], Some(true), Some(1.0)),
    ("HYPGEOMDIST", [6.0, 5.0, 10.0, 20.0], None, Some(0.0)),
    ("HYPGEOM.DIST", [-1.0, 5.0, 10.0, 20.0], Some(false), None),
    ("HYPGEOM.DIST", [-1.0, 5.0, 10.0, 20.0], Some(true), None),
    ("HYPGEOMDIST", [-1.0, 5.0, 10.0, 20.0], None, None),
    ("HYPGEOM.DIST", [2.0, 25.0, 10.0, 20.0], Some(false), None),
    ("HYPGEOM.DIST", [2.0, 25.0, 10.0, 20.0], Some(true), None),
    ("HYPGEOMDIST", [2.0, 25.0, 10.0, 20.0], None, None),
    ("HYPGEOM.DIST", [2.0, 5.0, 25.0, 20.0], Some(false), None),
    ("HYPGEOM.DIST", [2.0, 5.0, 25.0, 20.0], Some(true), None),
    ("HYPGEOMDIST", [2.0, 5.0, 25.0, 20.0], None, None),
    ("HYPGEOM.DIST", [0.0, 20.0, 10.0, 20.0], Some(false), Some(0.0)),
    ("HYPGEOM.DIST", [0.0, 20.0, 10.0, 20.0], Some(true), Some(0.0)),
    ("HYPGEOMDIST", [0.0, 20.0, 10.0, 20.0], None, Some(0.0)),
    ("HYPGEOM.DIST", [10.0, 20.0, 10.0, 20.0], Some(false), Some(1.0)),
    ("HYPGEOM.DIST", [10.0, 20.0, 10.0, 20.0], Some(true), Some(1.0)),
    ("HYPGEOMDIST", [10.0, 20.0, 10.0, 20.0], None, Some(1.0)),
    ("HYPGEOM.DIST", [9.0, 20.0, 10.0, 20.0], Some(false), Some(0.0)),
    ("HYPGEOM.DIST", [9.0, 20.0, 10.0, 20.0], Some(true), Some(0.0)),
    ("HYPGEOMDIST", [9.0, 20.0, 10.0, 20.0], None, Some(0.0)),
];

#[test]
fn hypergeometric_support_edges_match_excel() {
    let mut bad = Vec::new();
    for &(f, [k, n_s, k_pop, n_pop], cum, want) in EXCEL {
        let mut args = vec![n(k), n(n_s), n(k_pop), n(n_pop)];
        if let Some(c) = cum {
            args.push(b(c));
        }
        let got = ev(f, args);
        let ok = match (want, &got) {
            (Some(w), Value::Number(g)) => (g - w).abs() <= 1e-12 * w.abs().max(1.0),
            (None, Value::Error(CellError::Num)) => true,
            _ => false,
        };
        if !ok {
            bad.push(format!("{f}({k},{n_s},{k_pop},{n_pop},{cum:?}) = {got:?}, Excel {want:?}"));
        }
    }
    assert!(bad.is_empty(), "{} of {} differ:\n{}", bad.len(), EXCEL.len(), bad.join("\n"));
}
