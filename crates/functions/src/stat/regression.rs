use super::descriptive::{arg_pairs, intercept, moments, slope};
use super::{Arg, C, CellError, R, Value, arg, array_val, as_array, boolean, has, num, num_val};
use crate::util::known_values;

pub(super) fn forecast(a: &[Arg], _: C) -> R<Value> {
    let x = num(a, 0)?;
    let (ys, xs) = arg_pairs(a, 1, 2)?;
    if ys.is_empty() {
        return Err(CellError::Div0);
    }
    num_val(intercept(&ys, &xs)? + slope(&ys, &xs)? * x)
}

pub(super) fn steyx(a: &[Arg], _: C) -> R<Value> {
    let (ys, xs) = arg_pairs(a, 0, 1)?;
    let n = ys.len() as f64;
    if ys.len() < 3 {
        return Err(CellError::Div0);
    }
    let (sxy, sxx, syy, _, _) = moments(&xs, &ys)?;
    if sxx == 0.0 {
        return Err(CellError::Div0);
    }
    num_val(((syy - sxy * sxy / sxx) / (n - 2.0)).max(0.0).sqrt())
}

pub(super) fn covariance(a: &[Arg], sample: bool) -> R<Value> {
    let (xs, ys) = arg_pairs(a, 0, 1)?;
    let n = xs.len();
    if n == 0 || (sample && n < 2) {
        return Err(CellError::Div0);
    }
    let (sxy, ..) = moments(&xs, &ys)?;
    num_val(sxy / if sample { (n - 1) as f64 } else { n as f64 })
}

// ---------------------------------------------------------------------------------------------
// Regression (LINEST, LOGEST, TREND, GROWTH)
// ---------------------------------------------------------------------------------------------

struct Xy {
    y: Vec<f64>,
    /// n rows of k predictor values.
    x: Vec<Vec<f64>>,
    k: usize,
    y_is_row: bool,
    y_rows: usize,
    y_cols: usize,
}

fn strict_num(v: &Value) -> R<f64> {
    match v {
        Value::Number(n) => Ok(*n),
        Value::Error(e) => Err(*e),
        _ => Err(CellError::Value),
    }
}

/// Most predictor columns LINEST, LOGEST, TREND and GROWTH accept. The fit works on a k×k
/// triangle in O(k³), so an unbounded k (one `SEQUENCE(1,16384)` argument) allocated
/// gigabytes and could abort the process.
pub(super) const MAX_REGRESSORS: usize = 255;

/// Most multiply-adds (rows × k²) a regression may spend on its factorisation.
const MAX_REGRESSION_WORK: usize = 1_000_000_000;

/// Rejects regressions too large to fit: more than [`MAX_REGRESSORS`] predictors is `#VALUE!`,
/// more than [`MAX_REGRESSION_WORK`] multiply-adds is `#NUM!`.
pub(super) fn check_regression_size(n: usize, k: usize) -> R<()> {
    if k > MAX_REGRESSORS {
        return Err(CellError::Value);
    }
    match n.checked_mul(k).and_then(|nk| nk.checked_mul(k)) {
        Some(work) if work <= MAX_REGRESSION_WORK => Ok(()),
        _ => Err(CellError::Num),
    }
}

fn parse_xy(y: &Value, x: Option<&Value>) -> R<Xy> {
    let ya = as_array(y);
    let n = ya.data.len();
    let y_is_row = ya.rows == 1 && ya.cols > 1;
    let yv: Vec<f64> = ya.data.iter().map(strict_num).collect::<R<_>>()?;
    let (xs, k) = match x {
        // One observation (a 1x1 known_y's): each cell in a single row or column of known_x's
        // is its own x variable; a two-dimensional known_x's is a shape mismatch.
        Some(xv) if n == 1 => {
            let xa = as_array(xv);
            if xa.rows > 1 && xa.cols > 1 {
                return Err(CellError::Ref);
            }
            let k = xa.data.len();
            if k == 0 {
                return Err(CellError::Ref);
            }
            check_regression_size(1, k)?;
            (vec![xa.data.iter().map(strict_num).collect::<R<Vec<_>>>()?], k)
        }
        None => ((1..=n).map(|i| vec![i as f64]).collect(), 1),
        Some(xv) => {
            let xa = as_array(xv);
            if xa.rows == ya.rows && xa.cols == ya.cols {
                (xa.data.iter().map(|v| strict_num(v).map(|f| vec![f])).collect::<R<Vec<_>>>()?, 1)
            } else if !y_is_row && xa.rows == n {
                check_regression_size(n, xa.cols)?;
                let mut rows = Vec::with_capacity(n);
                for r in 0..n {
                    rows.push((0..xa.cols).map(|c| strict_num(xa.get(r, c).unwrap_or(&Value::Empty))).collect::<R<Vec<_>>>()?);
                }
                (rows, xa.cols)
            } else if y_is_row && xa.cols == n {
                check_regression_size(n, xa.rows)?;
                let mut rows = Vec::with_capacity(n);
                for c in 0..n {
                    rows.push((0..xa.rows).map(|r| strict_num(xa.get(r, c).unwrap_or(&Value::Empty))).collect::<R<Vec<_>>>()?);
                }
                (rows, xa.rows)
            } else {
                return Err(CellError::Ref);
            }
        }
    };
    Ok(Xy { y: yv, x: xs, k, y_is_row, y_rows: ya.rows, y_cols: ya.cols })
}

struct Fit {
    coef: Vec<f64>,
    b: f64,
    se: Vec<f64>,
    se_b: Option<f64>,
    r2: R<f64>,
    sey: R<f64>,
    f: R<f64>,
    df: f64,
    ssreg: f64,
    ssresid: f64,
}

/// Euclidean norm without intermediate overflow or underflow.
fn norm2(v: &[f64]) -> f64 {
    let m = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    if m == 0.0 || !m.is_finite() {
        return m;
    }
    m * v.iter().map(|x| (x / m) * (x / m)).sum::<f64>().sqrt()
}

/// Result of [`qr_solve`]: the least-squares solution on the kept columns, in the caller's
/// column scale, and what the standard errors need.
struct QrFit {
    coef: Vec<f64>,
    dropped: Vec<bool>,
    /// Residual sum of squares of the fit.
    ssresid: f64,
    /// Diagonal of `(X'X)^-1` over the kept columns (0 for dropped ones).
    diag: Vec<f64>,
    /// `xm' (X'X)^-1 xm` over the kept columns.
    quad: f64,
}

/// Least squares by Householder QR with column pivoting, instead of the normal equations, whose
/// condition number is the square of the data's. At each step the column with the largest part
/// outside the span of the columns already taken is factored next (the later one on an exact
/// tie); a column whose remaining part is under 1e-6 of its own length (the 1e-12 relative pivot
/// of the earlier normal-equation solver, on squares) is collinear: it is dropped, with
/// coefficient and standard error 0, as Excel does. So with `X2 = 2*X1` the longer X2 is kept and
/// X1 dropped, and of two identical columns the later one is kept. Pivoting only decides which
/// columns are kept; the coefficients come back in the caller's column order.
///
/// `constant[j]` says column `j` was constant before centring. Centring it leaves rounding
/// residue, not 0 (`[0.1; 3]` centres to about -1.4e-17): it is collinear with the intercept, so
/// it is dropped up front. Whether a column is constant is decided on its raw values, not by
/// comparing the centred length with the offset: a predictor like `[1e13, 1e13 + 1, 1e13 + 2]`
/// is far smaller than its offset and still varies.
fn qr_solve(mut cols: Vec<Vec<f64>>, mut y: Vec<f64>, xm: &[f64], constant: &[bool]) -> QrFit {
    let n = y.len();
    let k = cols.len();
    // The unreflected data, for the refinement step below.
    let (x0, y0) = (cols.clone(), y.clone());
    let mut dropped = vec![false; k];
    // Each column's own length, the reference for its collinearity tolerance.
    let lens: Vec<f64> = cols.iter().map(|c| norm2(c)).collect();
    for (j, d) in dropped.iter_mut().enumerate() {
        let len = lens.get(j).copied().unwrap_or(0.0);
        if constant.get(j).copied().unwrap_or(false) || !(len > 1e-300 && len.is_finite()) {
            *d = true;
        }
    }
    // Householder vectors (unit norm, acting on rows `at..n`) and the columns of R, in pivot order.
    let mut refl: Vec<(usize, Vec<f64>)> = Vec::new();
    let mut r_cols: Vec<Vec<f64>> = Vec::new();
    let mut kept: Vec<usize> = Vec::new();
    loop {
        let at = refl.len();
        // Largest remaining part among the columns not yet taken or dropped.
        let mut best: Option<(usize, f64)> = None;
        for (j, col) in cols.iter().enumerate() {
            if dropped.get(j).copied().unwrap_or(true) || kept.contains(&j) {
                continue;
            }
            let alpha = norm2(col.get(at..).unwrap_or(&[]));
            let len = lens.get(j).copied().unwrap_or(0.0);
            if alpha.is_nan() || alpha <= 1e-6 * len {
                if let Some(d) = dropped.get_mut(j) {
                    *d = true;
                }
                continue;
            }
            if best.is_none_or(|(_, b)| alpha >= b) {
                best = Some((j, alpha));
            }
        }
        let Some((j, alpha)) = best else { break };
        let Some(col) = cols.get(j) else { break };
        let tail = col.get(at..).unwrap_or(&[]);
        let sign = if tail.first().is_some_and(|t| *t < 0.0) { -1.0 } else { 1.0 };
        let mut v: Vec<f64> = tail.to_vec();
        if let Some(h) = v.first_mut() {
            *h += sign * alpha;
        }
        let vn = norm2(&v);
        v.iter_mut().for_each(|x| *x /= vn);
        let mut rc: Vec<f64> = col.get(..at).unwrap_or(&[]).to_vec();
        rc.push(-sign * alpha);
        r_cols.push(rc);
        kept.push(j);
        // Reflect the columns still in play.
        for (jj, other) in cols.iter_mut().enumerate() {
            if !dropped.get(jj).copied().unwrap_or(true) && !kept.contains(&jj) {
                apply_reflector(at, &v, other);
            }
        }
        refl.push((at, v));
    }
    for (at, v) in &refl {
        apply_reflector(*at, v, &mut y);
    }
    let r = kept.len();
    // Back substitution R c = rhs[..r].
    let back = |rhs: &[f64]| {
        let mut c = vec![0.0; r];
        for i in (0..r).rev() {
            let mut t = rhs.get(i).copied().unwrap_or(0.0);
            for jj in i + 1..r {
                t -= r_cols.get(jj).and_then(|rc| rc.get(i)).copied().unwrap_or(0.0) * c.get(jj).copied().unwrap_or(0.0);
            }
            if let Some(ci) = c.get_mut(i) {
                *ci = t / r_cols.get(i).and_then(|rc| rc.get(i)).copied().unwrap_or(f64::NAN);
            }
        }
        c
    };
    // Residual y - X c computed directly on the unreflected data.
    let resid = |c: &[f64]| {
        let mut res = y0.clone();
        for (i, &j) in kept.iter().enumerate() {
            let ci = c.get(i).copied().unwrap_or(0.0);
            if let Some(col) = x0.get(j) {
                res.iter_mut().zip(col).for_each(|(rv, xv)| *rv -= xv * ci);
            }
        }
        res
    };
    let mut c = back(&y);
    let mut ssresid = y.get(r..n).unwrap_or(&[]).iter().map(|v| v * v).sum::<f64>();
    // One step of iterative refinement: the reflections of y leave rounding noise in c and in the
    // residual, so an exact fit would report a tiny nonzero residual. Solve the same R system for
    // the correction from the direct residual, and keep the refined solution when its direct
    // residual is no larger.
    if r > 0 {
        let res = resid(&c);
        let mut qr = res.clone();
        for (at, v) in &refl {
            apply_reflector(*at, v, &mut qr);
        }
        let dc = back(&qr);
        let refined: Vec<f64> = c.iter().zip(&dc).map(|(a, d)| a + d).collect();
        let res2 = resid(&refined);
        let ss1 = res.iter().map(|v| v * v).sum::<f64>();
        let ss2 = res2.iter().map(|v| v * v).sum::<f64>();
        if refined.iter().all(|v| v.is_finite()) && ss2.is_finite() && ss2 <= ss1 {
            c = refined;
            ssresid = ss2;
        }
    }
    // R^-1 (upper triangular), row i of the inverse at rinv[i].
    let rij = |i: usize, j: usize| r_cols.get(j).and_then(|rc| rc.get(i)).copied().unwrap_or(0.0);
    let mut rinv = vec![vec![0.0; r]; r];
    for t in 0..r {
        for i in (0..=t).rev() {
            let mut v = if i == t { 1.0 } else { 0.0 };
            for jj in i + 1..=t {
                v -= rij(i, jj) * rinv.get(jj).and_then(|row| row.get(t)).copied().unwrap_or(0.0);
            }
            if let Some(cell) = rinv.get_mut(i).and_then(|row| row.get_mut(t)) {
                *cell = v / rij(i, i);
            }
        }
    }
    let mut coef = vec![0.0; k];
    let mut diag = vec![0.0; k];
    for (i, &j) in kept.iter().enumerate() {
        if let Some(v) = coef.get_mut(j) {
            *v = c.get(i).copied().unwrap_or(0.0);
        }
        let row = rinv.get(i);
        if let Some(v) = diag.get_mut(j) {
            *v = row.map_or(0.0, |rw| rw.iter().map(|x| x * x).sum::<f64>());
        }
    }
    // xm' (R'R)^-1 xm = |R^-T xm|², over the kept columns in pivot order.
    let w: Vec<f64> = kept.iter().map(|&j| xm.get(j).copied().unwrap_or(0.0)).collect();
    let quad = (0..r)
        .map(|t| {
            (0..=t).map(|i| rinv.get(i).and_then(|row| row.get(t)).copied().unwrap_or(0.0) * w.get(i).copied().unwrap_or(0.0)).sum::<f64>().powi(2)
        })
        .sum::<f64>();
    QrFit { coef, dropped, ssresid, diag, quad }
}

/// Applies the Householder reflection `I - 2vv'` on rows `at..` of `x`.
fn apply_reflector(at: usize, v: &[f64], x: &mut [f64]) {
    let Some(tail) = x.get_mut(at..) else { return };
    let dot: f64 = v.iter().zip(tail.iter()).map(|(a, b)| a * b).sum();
    tail.iter_mut().zip(v).for_each(|(t, a)| *t -= 2.0 * dot * a);
}

/// Residual sum of squares Excel reports when a constant x column is dropped next to the intercept.
///
/// Excel factors `[1, x1, .., xk]` by Householder QR: the intercept column first, then the kept
/// columns in their given order. A constant column is collinear with the intercept, so it gets
/// coefficient 0, but it still takes up one row of `Q'y`. The residual is the sum of squares of
/// `Q'y` below row `1 + kept + constant`, so each constant column moves one more component of the
/// residual into ssreg. That component lies along a direction the intercept and kept reflectors
/// leave behind. It does not depend on the constant's value, and it is not 0 for a constant column
/// alone. The kept columns' coefficients are the ordinary fit's. A non-constant column dropped as
/// collinear takes up no row, just as it does not count in df. `cols` and `y` are centred. The
/// intercept's reflector gives the same rows after the first on centred data as on raw data.
fn constant_column_ssresid(cols: &[Vec<f64>], mut y: Vec<f64>, dropped: &[bool], constant: &[bool]) -> f64 {
    let n = y.len();
    let mut basis: Vec<Vec<f64>> = vec![vec![1.0; n]];
    basis.extend(cols.iter().zip(dropped).filter(|(_, d)| !**d).map(|(c, _)| c.clone()));
    let extra = constant.iter().zip(dropped).filter(|(c, d)| **c && **d).count();
    let mut at = 0;
    while at < basis.len() {
        let (head, rest) = basis.split_at_mut(at + 1);
        let tail = head.last().and_then(|c| c.get(at..)).unwrap_or(&[]);
        let alpha = norm2(tail);
        let sign = if tail.first().is_some_and(|t| *t < 0.0) { -1.0 } else { 1.0 };
        let mut v: Vec<f64> = tail.to_vec();
        if let Some(h) = v.first_mut() {
            *h += sign * alpha;
        }
        let vn = norm2(&v);
        if vn > 0.0 && vn.is_finite() {
            v.iter_mut().for_each(|x| *x /= vn);
            rest.iter_mut().for_each(|c| apply_reflector(at, &v, c));
            apply_reflector(at, &v, &mut y);
        }
        at += 1;
    }
    y.get(at + extra..).unwrap_or(&[]).iter().map(|v| v * v).sum()
}

fn regress(y: &[f64], x: &[Vec<f64>], k: usize, constant: bool) -> R<Fit> {
    let n = y.len();
    if n == 0 || x.len() != n {
        return Err(CellError::Value);
    }
    check_regression_size(n, k)?;
    let nf = n as f64;
    let (xm, ym) = if constant {
        let xm: Vec<f64> = (0..k).map(|j| x.iter().map(|r| r.get(j).copied().unwrap_or(0.0)).sum::<f64>() / nf).collect();
        (xm, y.iter().sum::<f64>() / nf)
    } else {
        (vec![0.0; k], 0.0)
    };
    // (Centred) predictor columns and response.
    let cols: Vec<Vec<f64>> =
        (0..k).map(|j| x.iter().map(|r| r.get(j).copied().unwrap_or(0.0) - xm.get(j).copied().unwrap_or(0.0)).collect()).collect();
    let yc: Vec<f64> = y.iter().map(|v| v - ym).collect();
    let sstot: f64 = if constant { yc.iter().map(|v| v * v).sum() } else { y.iter().map(|v| v * v).sum() };
    // Only centring leaves rounding residue behind; without an intercept a constant column is data.
    // Constant means every raw value is the same double: distinct values, however close, vary.
    let constant_cols: Vec<bool> = (0..k)
        .map(|j| {
            let mut col = x.iter().map(|r| r.get(j).copied().unwrap_or(0.0));
            let first = col.next();
            constant && first.is_some_and(|f| col.all(|v| v == f))
        })
        .collect();
    let keep_for_ss = (n > 1 && constant_cols.contains(&true)).then(|| (cols.clone(), yc.clone()));
    let QrFit { mut coef, mut dropped, mut ssresid, diag, quad } = qr_solve(cols, yc, &xm, &constant_cols);
    if let Some((cols, yc)) = keep_for_ss {
        ssresid = constant_column_ssresid(&cols, yc, &dropped, &constant_cols);
    }
    if n == 1 && !constant {
        // One observation without a constant: the whole fit goes to the x variable with the largest absolute value
        // (the first one on a tie), as Excel does; every other slope is 0. (With a constant the centred data are all
        // zero, so every slope is already 0 and the intercept is y.) The statistics rows LINEST/LOGEST give for one
        // observation are not measured against Excel; they are whatever the code below derives.
        let (row, yv) = (x.first().map(Vec::as_slice).unwrap_or(&[]), y.first().copied().unwrap_or(0.0));
        let mut best: Option<(usize, f64)> = None;
        for (j, v) in row.iter().take(k).enumerate() {
            if *v != 0.0 && best.is_none_or(|(_, b)| v.abs() > b.abs()) {
                best = Some((j, *v));
            }
        }
        for (j, (c, d)) in coef.iter_mut().zip(dropped.iter_mut()).enumerate() {
            match best {
                Some((bj, bv)) if bj == j => {
                    *c = yv / bv;
                    *d = false;
                }
                _ => {
                    *c = 0.0;
                    *d = true;
                }
            }
        }
    }
    let b = if constant { ym - coef.iter().zip(&xm).map(|(c, m)| c * m).sum::<f64>() } else { 0.0 };
    // A constant x column (with an intercept) gets coefficient 0 but still counts against df, as in
    // Excel; a dropped collinear column does not.
    let constant_dropped = if n > 1 { constant_cols.iter().zip(&dropped).filter(|(c, d)| **c && **d).count() } else { 0 };
    let used = dropped.iter().filter(|d| !**d).count() + usize::from(constant) + constant_dropped;
    let df = nf - used as f64;
    let ssreg = sstot - ssresid;
    // A constant y fitted exactly explains all of its (zero) variation.
    let r2 = if sstot == 0.0 { if ssresid == 0.0 { Ok(1.0) } else { Err(CellError::Num) } } else { Ok(ssreg / sstot) };
    let sey2 = if df > 0.0 { Ok(ssresid / df) } else { Err(CellError::Num) };
    // With no degrees of freedom the fit is exact and Excel reports a standard error of y of 0.
    let sey = if df == 0.0 && ssresid == 0.0 { Ok(0.0) } else { sey2.map(f64::sqrt) };
    let v1 = if constant { nf - df - 1.0 } else { nf - df };
    let f = match sey2 {
        Ok(s2) if s2 > 0.0 && v1 > 0.0 => Ok((ssreg / v1) / s2),
        _ => Err(CellError::Num),
    };
    let s2 = sey2.unwrap_or(f64::NAN);
    let se: Vec<f64> =
        (0..k).map(|i| if dropped.get(i).copied().unwrap_or(true) { 0.0 } else { (diag.get(i).copied().unwrap_or(0.0) * s2).sqrt() }).collect();
    let se_b = if constant { Some((s2 * (1.0 / nf + quad)).sqrt()) } else { None };
    Ok(Fit { coef, b, se, se_b, r2, sey, f, df, ssreg, ssresid })
}

fn const_arg(a: &[Arg], i: usize) -> R<bool> {
    if has(a, i) { boolean(a, i) } else { Ok(true) }
}

/// Parses known_y's and known_x's (an error element of a reference or an array is `#VALUE!`). For
/// LOGEST and GROWTH (`log`) the y elements are checked in order: a non-positive y before any
/// error is `#NUM!`.
fn known_xy(a: &[Arg], log: bool) -> R<Xy> {
    let y = known_values(arg(a, 0)?);
    if log {
        let ya = as_array(&y);
        for v in &ya.data {
            match v {
                Value::Number(n) if *n <= 0.0 => return Err(CellError::Num),
                Value::Number(_) => {}
                _ => break,
            }
        }
    }
    let x = if has(a, 1) { a.get(1).map(known_values) } else { None };
    let xy = parse_xy(&y, x.as_deref())?;
    if log && xy.y.iter().any(|&v| v <= 0.0) {
        return Err(CellError::Num);
    }
    Ok(xy)
}

fn opt_value(a: &[Arg], i: usize) -> Option<&Value> {
    if has(a, i) { a.get(i).map(|x| &x.value) } else { None }
}

pub(super) fn linest_impl(a: &[Arg], log: bool) -> R<Value> {
    let mut xy = known_xy(a, log)?;
    if log {
        xy.y.iter_mut().for_each(|v| *v = v.ln());
    }
    let constant = const_arg(a, 2)?;
    let stats = if has(a, 3) { boolean(a, 3)? } else { false };
    let fit = regress(&xy.y, &xy.x, xy.k, constant)?;
    let tr = |v: f64| if log { v.exp() } else { v };
    let cols = xy.k + 1;
    let mut data: Vec<Value> = Vec::new();
    for c in fit.coef.iter().rev() {
        data.push(Value::number(tr(*c)));
    }
    data.push(Value::number(tr(fit.b)));
    if stats {
        let rv = |r: R<f64>| r.map(Value::number).unwrap_or_else(Value::Error);
        let na = Value::Error(CellError::NA);
        for s in fit.se.iter().rev() {
            data.push(Value::number(*s));
        }
        data.push(fit.se_b.map(Value::number).unwrap_or(na.clone()));
        let rows: [[Value; 2]; 3] =
            [[rv(fit.r2), rv(fit.sey)], [rv(fit.f), Value::number(fit.df)], [Value::number(fit.ssreg), Value::number(fit.ssresid)]];
        for [p, q] in rows {
            data.push(p);
            if cols > 1 {
                data.push(q);
            }
            for _ in 2..cols {
                data.push(na.clone());
            }
        }
        return array_val(5, cols, data);
    }
    array_val(1, cols, data)
}

pub(super) fn trend_impl(a: &[Arg], log: bool) -> R<Value> {
    let mut xy = known_xy(a, log)?;
    if log {
        xy.y.iter_mut().for_each(|v| *v = v.ln());
    }
    let constant = const_arg(a, 3)?;
    let fit = regress(&xy.y, &xy.x, xy.k, constant)?;
    let predict = |row: &[f64]| -> Value {
        let v = fit.b + fit.coef.iter().zip(row).map(|(c, x)| c * x).sum::<f64>();
        Value::number(if log { v.exp() } else { v })
    };
    match opt_value(a, 2) {
        None => {
            let data: Vec<Value> = xy.x.iter().map(|r| predict(r)).collect();
            array_val(xy.y_rows, xy.y_cols, data)
        }
        Some(nv) => {
            let na = as_array(nv);
            if xy.k == 1 {
                let data = na.data.iter().map(|v| strict_num(v).map(|x| predict(&[x]))).collect::<R<Vec<_>>>()?;
                array_val(na.rows, na.cols, data)
            } else if xy.y.len() == 1 {
                // One observation: new_x's is one observation too, with one cell per x variable (any shape).
                if na.data.len() != xy.k {
                    return Err(CellError::Ref);
                }
                let row = na.data.iter().map(strict_num).collect::<R<Vec<_>>>()?;
                array_val(1, 1, vec![predict(&row)])
            } else if !xy.y_is_row && na.cols == xy.k {
                let mut data = Vec::with_capacity(na.rows);
                for r in 0..na.rows {
                    let row = (0..na.cols).map(|c| strict_num(na.get(r, c).unwrap_or(&Value::Empty))).collect::<R<Vec<_>>>()?;
                    data.push(predict(&row));
                }
                array_val(na.rows, 1, data)
            } else if xy.y_is_row && na.rows == xy.k {
                let mut data = Vec::with_capacity(na.cols);
                for c in 0..na.cols {
                    let row = (0..na.rows).map(|r| strict_num(na.get(r, c).unwrap_or(&Value::Empty))).collect::<R<Vec<_>>>()?;
                    data.push(predict(&row));
                }
                array_val(1, na.cols, data)
            } else {
                Err(CellError::Ref)
            }
        }
    }
}
