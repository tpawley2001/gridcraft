use super::{Arg, CellError, Ctx, PI, R, Value, num, num_val};

// ---------------------------------------------------------------------------------------------
// Bessel functions

const MAX_BESSEL_POINTS: f64 = 4_000_000.0;

/// J_n(x) for integer n ≥ 0 via Bessel's integral, J_n(x) = (1/2π)∫₀^{2π} cos(nτ − x sin τ) dτ,
/// evaluated with the trapezoid rule, which converges exponentially for periodic integrands.
fn bessel_j(n: u32, x: f64) -> Option<f64> {
    let pts = (2.0 * (x.abs() + n as f64) + 64.0).ceil();
    if pts > MAX_BESSEL_POINTS {
        return if x.abs() > 1e6 { hankel(n, x.abs()).map(|(j, _)| if x < 0.0 && n % 2 == 1 { -j } else { j }) } else { None };
    }
    let m = pts as usize;
    let h = 2.0 * PI / m as f64;
    let nf = n as f64;
    let mut sum = 0.0;
    for k in 0..m {
        let t = k as f64 * h;
        sum += (nf * t - x * t.sin()).cos();
    }
    Some(sum / m as f64)
}

/// Hankel asymptotic expansion: (J_n(x), Y_n(x)) for large x.
fn hankel(n: u32, x: f64) -> Option<(f64, f64)> {
    let mu = 4.0 * (n as f64) * (n as f64);
    let mut p = 0.0;
    let mut q = 0.0;
    let mut term: f64 = 1.0;
    let mut last = f64::INFINITY;
    for k in 0..200 {
        if term.abs() > last {
            break;
        }
        let t = if k % 4 < 2 { term } else { -term };
        if k % 2 == 0 {
            p += t;
        } else {
            q += t;
        }
        last = term.abs();
        if last < 1e-17 {
            break;
        }
        let kk = (k + 1) as f64;
        let odd = 2.0 * kk - 1.0;
        term *= (mu - odd * odd) / (kk * 8.0 * x);
    }
    let chi = x - (n as f64 / 2.0 + 0.25) * PI;
    let f = (2.0 / (PI * x)).sqrt();
    let j = f * (p * chi.cos() - q * chi.sin());
    let y = f * (p * chi.sin() + q * chi.cos());
    if j.is_finite() && y.is_finite() { Some((j, y)) } else { None }
}

const EULER: f64 = std::f64::consts::EULER_GAMMA;

/// J_0..J_m(x) for 0 < x ≤ ~100 by Miller's backward recurrence, normalised with
/// J_0 + 2ΣJ_{2k} = 1.
fn bessel_j_all(x: f64) -> Vec<f64> {
    let top = x.ceil() as usize + 30 + (40.0 * x.max(1.0)).sqrt() as usize;
    let m = top + top % 2;
    let mut j = vec![0.0f64; m + 2];
    if let Some(v) = j.get_mut(m) {
        *v = 1e-30;
    }
    for k in (1..=m).rev() {
        let jk = j.get(k).copied().unwrap_or(0.0);
        let jk1 = j.get(k + 1).copied().unwrap_or(0.0);
        let mut prev = 2.0 * k as f64 / x * jk - jk1;
        if prev.abs() > 1e250 {
            for v in j.iter_mut() {
                *v *= 1e-250;
            }
            prev *= 1e-250;
        }
        if let Some(v) = j.get_mut(k - 1) {
            *v = prev;
        }
    }
    let norm: f64 = j.first().copied().unwrap_or(0.0) + 2.0 * j.iter().skip(2).step_by(2).sum::<f64>();
    if norm != 0.0 {
        for v in j.iter_mut() {
            *v /= norm;
        }
    }
    j
}

/// Y_0 and Y_1 by Neumann series over J_k (x ≤ 25) or the asymptotic expansion.
fn bessel_y01(x: f64) -> Option<(f64, f64)> {
    if x > 25.0 {
        let (_, y0) = hankel(0, x)?;
        let (_, y1) = hankel(1, x)?;
        return Some((y0, y1));
    }
    let j = bessel_j_all(x);
    let jj = |k: usize| j.get(k).copied().unwrap_or(0.0);
    let l = (x / 2.0).ln() + EULER;
    // Y0 = (2/π)(L J0) − (4/π) Σ (−1)^k J_{2k}/k
    // Y1 = −Y0' = −(2/π)(J0/x − L J1) + (2/π) Σ (−1)^k (J_{2k−1} − J_{2k+1})/k
    let mut s0 = 0.0;
    let mut s1 = 0.0;
    let mut k = 1usize;
    while 2 * k + 1 < j.len() {
        let sign = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        s0 += sign * jj(2 * k) / k as f64;
        s1 += sign * (jj(2 * k - 1) - jj(2 * k + 1)) / k as f64;
        k += 1;
    }
    let y0 = (2.0 / PI) * l * jj(0) - (4.0 / PI) * s0;
    let y1 = -(2.0 / PI) * (jj(0) / x - l * jj(1)) + (2.0 / PI) * s1;
    if y0.is_finite() && y1.is_finite() { Some((y0, y1)) } else { None }
}

fn bessel_y(n: u32, x: f64) -> Option<f64> {
    let (y0, y1) = bessel_y01(x)?;
    if n == 0 {
        return Some(y0);
    }
    let (mut a, mut b) = (y0, y1);
    for k in 1..n {
        let c = 2.0 * k as f64 / x * b - a;
        a = b;
        b = c;
        if !b.is_finite() {
            return None;
        }
    }
    Some(b)
}

/// Polynomial c[0] + c[1]·t + c[2]·t² + … by Horner's rule.
fn horner(t: f64, c: &[f64]) -> f64 {
    c.iter().rev().fold(0.0, |acc, &k| acc * t + k)
}

/// e^a / √a without overflowing before the division (a ≥ 3.75 here).
fn exp_over_sqrt(a: f64) -> f64 {
    if a < 700.0 {
        a.exp() / a.sqrt()
    } else {
        let half = (a / 2.0).exp();
        half * (half / a.sqrt())
    }
}

// Abramowitz & Stegun 9.8.1–9.8.8, with the coefficients as printed there (Excel uses these, so
// its results differ from the exact functions from about the 8th significant digit).

/// I_0(x), A&S 9.8.1 / 9.8.2.
fn bessel_i0(x: f64) -> f64 {
    let ax = x.abs();
    if ax < 3.75 {
        let t = (x / 3.75) * (x / 3.75);
        horner(t, &[1.0, 3.5156229, 3.0899424, 1.2067492, 0.2659732, 0.0360768, 0.0045813])
    } else {
        let y = 3.75 / ax;
        exp_over_sqrt(ax)
            * horner(y, &[0.39894228, 0.01328592, 0.00225319, -0.00157565, 0.00916281, -0.02057706, 0.02635537, -0.01647633, 0.00392377])
    }
}

/// I_1(x), A&S 9.8.3 / 9.8.4 (odd in x).
fn bessel_i1(x: f64) -> f64 {
    let ax = x.abs();
    let r = if ax < 3.75 {
        let t = (x / 3.75) * (x / 3.75);
        ax * horner(t, &[0.5, 0.87890594, 0.51498869, 0.15084934, 0.02658733, 0.00301532, 0.00032411])
    } else {
        let y = 3.75 / ax;
        exp_over_sqrt(ax)
            * horner(y, &[0.39894228, -0.03988024, -0.00362018, 0.00163801, -0.01031555, 0.02282967, -0.02895312, 0.01787654, -0.00420059])
    };
    if x < 0.0 { -r } else { r }
}

/// Euler's constant to the 8 digits A&S prints in 9.8.5 (0.57721566), which Excel uses; written as
/// an exact quotient (correctly rounded to the same double as the literal).
const AS_EULER_GAMMA: f64 = 57_721_566.0 / 100_000_000.0;

/// K_0(x) for x > 0, A&S 9.8.5 / 9.8.6.
fn bessel_k0(x: f64) -> f64 {
    if x <= 2.0 {
        let t = x * x / 4.0;
        -(x / 2.0).ln() * bessel_i0(x) + horner(t, &[-AS_EULER_GAMMA, 0.42278420, 0.23069756, 0.03488590, 0.00262698, 0.00010750, 0.00000740])
    } else {
        let y = 2.0 / x;
        (-x).exp() / x.sqrt() * horner(y, &[1.25331414, -0.07832358, 0.02189568, -0.01062446, 0.00587872, -0.00251540, 0.00053208])
    }
}

/// K_1(x) for x > 0, A&S 9.8.7 / 9.8.8.
fn bessel_k1(x: f64) -> f64 {
    if x <= 2.0 {
        let t = x * x / 4.0;
        (x / 2.0).ln() * bessel_i1(x) + (1.0 / x) * horner(t, &[1.0, 0.15443144, -0.67278579, -0.18156897, -0.01919402, -0.00110404, -0.00004686])
    } else {
        let y = 2.0 / x;
        (-x).exp() / x.sqrt() * horner(y, &[1.25331414, 0.23498619, -0.03655620, 0.01504268, -0.00780353, 0.00325614, -0.00068245])
    }
}

/// I_n(x) as Excel computes it: the A&S I_0 / I_1 for orders 0 and 1, and for n ≥ 2 Miller's
/// downward recurrence I_{j−1} = I_{j+1} + (2j/x)·I_j from a start well above n, normalised by I_0.
fn bessel_i(n: u32, x: f64) -> Option<f64> {
    let r = match n {
        0 => bessel_i0(x),
        1 => bessel_i1(x),
        _ if x == 0.0 => 0.0,
        _ => {
            let tox = 2.0 / x.abs();
            let nf = f64::from(n);
            let start = 2 * (u64::from(n) + (40.0 * nf).sqrt().floor() as u64);
            let (mut bip, mut bi, mut ans) = (0.0f64, 1.0f64, 0.0f64);
            for j in (1..=start).rev() {
                let bim = bip + j as f64 * tox * bi;
                bip = bi;
                bi = bim;
                if bi.abs() > 1e10 {
                    ans *= 1e-10;
                    bi *= 1e-10;
                    bip *= 1e-10;
                }
                if j == u64::from(n) {
                    ans = bip;
                }
            }
            let r = ans * bessel_i0(x) / bi;
            if x < 0.0 && n % 2 == 1 { -r } else { r }
        }
    };
    if r.is_finite() { Some(r) } else { None }
}

/// K_n(x) for x > 0 as Excel computes it: the A&S K_0 / K_1, then upward recurrence
/// K_{j+1} = K_{j−1} + (2j/x)·K_j.
fn bessel_k(n: u32, x: f64) -> Option<f64> {
    let k0 = bessel_k0(x);
    if n == 0 {
        return if k0.is_finite() { Some(k0) } else { None };
    }
    let tox = 2.0 / x;
    let (mut a, mut b) = (k0, bessel_k1(x));
    for j in 1..n {
        let c = a + f64::from(j) * tox * b;
        a = b;
        b = c;
        if !b.is_finite() {
            return None;
        }
    }
    if b.is_finite() { Some(b) } else { None }
}

fn bessel_args(a: &[Arg]) -> R<(f64, u32)> {
    let x = num(a, 0)?;
    let n = num(a, 1)?.trunc();
    if n < 0.0 {
        return Err(CellError::Num);
    }
    if n > 100_000.0 {
        return Err(CellError::Num);
    }
    Ok((x, n as u32))
}

pub(super) fn besselj(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (x, n) = bessel_args(a)?;
    num_val(bessel_j(n, x).ok_or(CellError::Num)?)
}

pub(super) fn bessely(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (x, n) = bessel_args(a)?;
    if x <= 0.0 {
        return Err(CellError::Num);
    }
    num_val(bessel_y(n, x).ok_or(CellError::Num)?)
}

pub(super) fn besseli(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (x, n) = bessel_args(a)?;
    num_val(bessel_i(n, x).ok_or(CellError::Num)?)
}

pub(super) fn besselk(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (x, n) = bessel_args(a)?;
    if x <= 0.0 {
        return Err(CellError::Num);
    }
    num_val(bessel_k(n, x).ok_or(CellError::Num)?)
}
