use super::{Arg, CellError, Ctx, MAX_CELLS, R, Value, array_val, as_array, check_size, num, num_val, to_sig_digits};

// ---------------------------------------------------------------------------------------------
// Matrices

/// A numeric matrix (every element must be a number, else `#VALUE!`).
fn matrix(v: &Value) -> R<(usize, usize, Vec<f64>)> {
    let arr = as_array(v);
    let mut out = Vec::with_capacity(arr.data.len());
    for x in arr.iter() {
        match x {
            Value::Number(n) => out.push(*n),
            Value::Error(e) => return Err(*e),
            _ => return Err(CellError::Value),
        }
    }
    Ok((arr.rows, arr.cols, out))
}

/// Flush a subnormal result to zero, as Excel's matrix functions do after every operation.
fn ftz(x: f64) -> f64 {
    if x != 0.0 && x.abs() < f64::MIN_POSITIVE { 0.0 } else { x }
}

/// The whole result is `#NUM!` when any element overflowed.
fn to_value_array(rows: usize, cols: usize, data: Vec<f64>) -> R<Value> {
    if data.iter().any(|x| !x.is_finite()) {
        return Err(CellError::Num);
    }
    array_val(rows, cols, data.into_iter().map(Value::Number).collect())
}

pub(super) fn mmult(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (ar, ac, ad) = matrix(&crate::util::arg(a, 0)?.value)?;
    let (br, bc, bd) = matrix(&crate::util::arg(a, 1)?.value)?;
    if ac != br {
        return Err(CellError::Value);
    }
    if ar.saturating_mul(bc) > MAX_CELLS || ar.saturating_mul(bc).saturating_mul(ac) > 2_000_000_000 {
        return Err(CellError::Num);
    }
    let mut out = vec![0.0; ar * bc];
    for i in 0..ar {
        for k in 0..ac {
            let x = ad.get(i * ac + k).copied().unwrap_or(0.0);
            if x == 0.0 {
                continue;
            }
            for j in 0..bc {
                if let (Some(o), Some(y)) = (out.get_mut(i * bc + j), bd.get(k * bc + j)) {
                    *o = ftz(*o + ftz(x * y));
                }
            }
        }
    }
    to_value_array(ar, bc, out)
}

/// The square matrix argument (`#VALUE!` when not square, `#NUM!` past 2000 rows).
fn square(a: &[Arg]) -> R<(usize, Vec<f64>)> {
    let (r, c, d) = matrix(&crate::util::arg(a, 0)?.value)?;
    if r != c {
        return Err(CellError::Value);
    }
    if r > 2000 {
        return Err(CellError::Num);
    }
    Ok((r, d))
}

/// LU decomposition with partial pivoting (row operations, subnormals flushed to zero).
struct Lu {
    n: usize,
    /// U on and above the diagonal, the multipliers of L below it.
    m: Vec<f64>,
    /// `perm[i]` is the original row now at row `i`.
    perm: Vec<usize>,
    /// Product of the pivots, sign included.
    det: f64,
}

/// Returns `None` when a pivot is exactly zero (the only singular case).
fn lu(n: usize, mut m: Vec<f64>) -> Option<Lu> {
    let mut perm: Vec<usize> = (0..n).collect();
    let mut det = 1.0;
    for col in 0..n {
        let mut piv = col;
        let mut best = 0.0;
        for row in col..n {
            let v = m.get(row * n + col).copied().unwrap_or(0.0).abs();
            if v > best {
                best = v;
                piv = row;
            }
        }
        if best == 0.0 {
            return None;
        }
        if piv != col {
            for k in 0..n {
                m.swap(piv * n + k, col * n + k);
            }
            perm.swap(piv, col);
            det = -det;
        }
        let p = m.get(col * n + col).copied().unwrap_or(0.0);
        det = ftz(det * p);
        for row in col + 1..n {
            let f = ftz(m.get(row * n + col).copied().unwrap_or(0.0) / p);
            if let Some(x) = m.get_mut(row * n + col) {
                *x = f;
            }
            if f == 0.0 {
                continue;
            }
            for k in col + 1..n {
                let v = m.get(col * n + k).copied().unwrap_or(0.0);
                if let Some(x) = m.get_mut(row * n + k) {
                    *x = ftz(*x - ftz(f * v));
                }
            }
        }
    }
    Some(Lu { n, m, perm, det })
}

pub(super) fn mdeterm(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (n, m) = square(a)?;
    let d = lu(n, m).map_or(0.0, |f| f.det);
    if !d.is_finite() {
        return Err(CellError::Num);
    }
    // Tidy results that should be integers (e.g. 0.9999999999999998 → 1).
    num_val(if d.abs() > 1e-300 { to_sig_digits(d, 15) } else { d })
}

pub(super) fn minverse(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (n, m) = square(a)?;
    let Some(Lu { n, m, perm, .. }) = lu(n, m) else {
        return Err(CellError::Num);
    };
    let at = |i: usize, k: usize| m.get(i * n + k).copied().unwrap_or(0.0);
    let mut inv = vec![0.0; n * n];
    let mut y = vec![0.0; n];
    let mut x = vec![0.0; n];
    for j in 0..n {
        // Forward substitution with L (unit diagonal) on the permuted unit vector.
        for i in 0..n {
            let mut s = if perm.get(i) == Some(&j) { 1.0 } else { 0.0 };
            for k in 0..i {
                s = ftz(s - ftz(at(i, k) * y.get(k).copied().unwrap_or(0.0)));
            }
            if let Some(v) = y.get_mut(i) {
                *v = s;
            }
        }
        // Back substitution with U.
        for i in (0..n).rev() {
            let mut s = y.get(i).copied().unwrap_or(0.0);
            for k in i + 1..n {
                s = ftz(s - ftz(at(i, k) * x.get(k).copied().unwrap_or(0.0)));
            }
            let v = ftz(s / at(i, i));
            if !v.is_finite() {
                return Err(CellError::Num);
            }
            if let Some(o) = x.get_mut(i) {
                *o = v;
            }
            if let Some(o) = inv.get_mut(i * n + j) {
                *o = v;
            }
        }
    }
    to_value_array(n, n, inv)
}

/// The dimension is one value: an array argument does not lift MUNIT over its elements; its
/// top-left element is the size (`ROWS(MUNIT({2,3}))` is 2, measured).
pub(super) fn munit(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let n = num(a, 0)?.trunc();
    let (r, _) = check_size(n, n)?;
    let mut data = vec![Value::Number(0.0); r * r];
    for i in 0..r {
        if let Some(x) = data.get_mut(i * r + i) {
            *x = Value::Number(1.0);
        }
    }
    array_val(r, r, data)
}
