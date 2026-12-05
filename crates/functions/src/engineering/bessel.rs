use super::{Arg, CellError, Ctx, PI, R, Value, num_val};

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

// Classic published approximations (Hart et al., "Computer Approximations", 1968, and later
// reference tables): rational functions in x² below x = 8 and five-term asymptotic P/Q series in
// (8/x)² from x = 8, with the phase and prefactor constants rounded to 9 digits. Excel's BESSELJ /
// BESSELY follow these, so its values differ from the exact functions by about 1e-9 .. 6e-7.
// The 9-digit constants are written as exact quotients (correctly rounded to the same double as
// the decimal literal).

/// π/4 as the tables print it.
const TAB_PHASE0: f64 = 785_398_164.0 / 1_000_000_000.0;
/// 3π/4 as the tables print it.
const TAB_PHASE1: f64 = 2_356_194_491.0 / 1_000_000_000.0;
/// 2/π as the tables print it.
const TAB_TWO_OVER_PI: f64 = 636_619_772.0 / 1_000_000_000.0;

const J0_NUM: [f64; 6] = [57568490574.0, -13362590354.0, 651619640.7, -11214424.18, 77392.33017, -184.9052456];
const J0_DEN: [f64; 6] = [57568490411.0, 1029532985.0, 9494680.718, 59272.64853, 267.8532712, 1.0];
const J1_NUM: [f64; 6] = [72362614232.0, -7895059235.0, 242396853.1, -2972611.439, 15704.48260, -30.16036606];
const J1_DEN: [f64; 6] = [144725228442.0, 2300535178.0, 18583304.74, 99447.43394, 376.9991397, 1.0];
const Y0_NUM: [f64; 6] = [-2957821389.0, 7062834065.0, -512359803.6, 10879881.29, -86327.92757, 228.4622733];
const Y0_DEN: [f64; 6] = [40076544269.0, 745249964.8, 7189466.438, 47447.26470, 226.1030244, 1.0];
const Y1_NUM: [f64; 6] = [-0.4900604943e13, 0.1275274390e13, -0.5153438139e11, 0.7349264551e9, -0.4237922726e7, 0.8511937935e4];
const Y1_DEN: [f64; 7] = [0.2499580570e14, 0.4244419664e12, 0.3733650367e10, 0.2245904002e8, 0.1020426050e6, 0.3549632885e3, 1.0];
const ASY_P0: [f64; 5] = [1.0, -0.1098628627e-2, 0.2734510407e-4, -0.2073370639e-5, 0.2093887211e-6];
const ASY_Q0: [f64; 5] = [-0.1562499995e-1, 0.1430488765e-3, -0.6911147651e-5, 0.7621095161e-6, -0.934935152e-7];
const ASY_P1: [f64; 5] = [1.0, 0.183105e-2, -0.3516396496e-4, 0.2457520174e-5, -0.240337019e-6];
/// Excel's BESSELJ uses P0 with the digits of its second coefficient transposed (…8267 for …8627);
/// its BESSELY keeps ASY_P0. Measured: without this J_0 from x = 8 is off by up to 3.5e-10.
const ASY_P0_J: [f64; 5] = [1.0, -0.1098628267e-2, 0.2734510407e-4, -0.2073370639e-5, 0.2093887211e-6];
/// Excel's BESSELJ uses P1 with its third coefficient repeated (six terms); its BESSELY keeps the
/// five-term ASY_P1. Measured: without this J_1 from x = 8 is off by up to 3.4e-5.
const ASY_P1_J: [f64; 6] = [1.0, 0.183105e-2, -0.3516396496e-4, -0.3516396496e-4, 0.2457520174e-5, -0.240337019e-6];
const ASY_Q1: [f64; 5] = [0.04687499995, -0.2002690873e-3, 0.8449199096e-5, -0.88228987e-6, 0.105787412e-6];

/// Asymptotic pieces for x ≥ 8: (prefactor √(2/(πx)), z = 8/x, y = z²).
fn tab_asymptotic(x: f64) -> (f64, f64, f64) {
    let z = 8.0 / x;
    ((TAB_TWO_OVER_PI / x).sqrt(), z, z * z)
}

/// Table J_0 (even in x).
fn tab_j0(x: f64) -> f64 {
    let ax = x.abs();
    if ax < 8.0 {
        let t = x * x;
        horner(t, &J0_NUM) / horner(t, &J0_DEN)
    } else {
        let (s, z, y) = tab_asymptotic(ax);
        let chi = ax - TAB_PHASE0;
        s * (chi.cos() * horner(y, &ASY_P0_J) - z * chi.sin() * horner(y, &ASY_Q0))
    }
}

/// Table J_1 (odd in x).
fn tab_j1(x: f64) -> f64 {
    let ax = x.abs();
    if ax < 8.0 {
        let t = x * x;
        x * horner(t, &J1_NUM) / horner(t, &J1_DEN)
    } else {
        let (s, z, y) = tab_asymptotic(ax);
        let chi = ax - TAB_PHASE1;
        let r = s * (chi.cos() * horner(y, &ASY_P1_J) - z * chi.sin() * horner(y, &ASY_Q1));
        if x < 0.0 { -r } else { r }
    }
}

/// Table (Y_0, Y_1) for x > 0.
fn tab_y01(x: f64) -> (f64, f64) {
    if x < 8.0 {
        let t = x * x;
        let ln = x.ln();
        let y0 = horner(t, &Y0_NUM) / horner(t, &Y0_DEN) + TAB_TWO_OVER_PI * tab_j0(x) * ln;
        let y1 = x * horner(t, &Y1_NUM) / horner(t, &Y1_DEN) + TAB_TWO_OVER_PI * (tab_j1(x) * ln - 1.0 / x);
        (y0, y1)
    } else {
        let (s, z, y) = tab_asymptotic(x);
        let c0 = x - TAB_PHASE0;
        let c1 = x - TAB_PHASE1;
        let y0 = s * (c0.sin() * horner(y, &ASY_P0) + z * c0.cos() * horner(y, &ASY_Q0));
        let y1 = s * (c1.sin() * horner(y, &ASY_P1) + z * c1.cos() * horner(y, &ASY_Q1));
        (y0, y1)
    }
}

/// J_n(x) for n ≥ 2 and x ≠ 0 as Excel computes it: upward recurrence from the table J_0 / J_1
/// when |x| > n, otherwise downward recurrence from a fixed start order, normalised with
/// J_0 + 2ΣJ_{2k} = 1.
fn tab_jn(n: u32, x: f64) -> f64 {
    let ax = x.abs();
    let tox = 2.0 / ax;
    let r = if ax > f64::from(n) {
        let (mut a, mut b) = (tab_j0(ax), tab_j1(ax));
        for k in 1..n {
            let c = f64::from(k) * tox * b - a;
            a = b;
            b = c;
        }
        b
    } else {
        let nf = f64::from(n);
        let start = 2 * ((u64::from(n) + (40.0 * nf).sqrt().floor() as u64) / 2);
        let (mut b_next, mut b, mut ans, mut sum) = (0.0f64, 1.0f64, 0.0f64, 0.0f64);
        let mut add = false;
        for j in (1..=start).rev() {
            let b_prev = j as f64 * tox * b - b_next;
            b_next = b;
            b = b_prev;
            if b.abs() > 1e10 {
                b *= 1e-10;
                b_next *= 1e-10;
                ans *= 1e-10;
                sum *= 1e-10;
            }
            if add {
                sum += b;
            }
            add = !add;
            if j == u64::from(n) {
                ans = b_next;
            }
        }
        ans / (2.0 * sum - b)
    };
    if x < 0.0 && n % 2 == 1 { -r } else { r }
}

/// BESSELJ dispatch: the table forms (with the recurrences for n ≥ 2) up to |x| = 1E6; the integral
/// at x = 0 and for huge |x|.
fn excel_bessel_j(n: u32, x: f64) -> Option<f64> {
    if x == 0.0 || x.abs() > 1e6 {
        return bessel_j(n, x);
    }
    let r = match n {
        0 => tab_j0(x),
        1 => tab_j1(x),
        _ => tab_jn(n, x),
    };
    if r.is_finite() { Some(r) } else { None }
}

/// Y_0 and Y_1 for x > 0: the table forms up to 1E6, the Hankel expansion above.
fn bessel_y01(x: f64) -> Option<(f64, f64)> {
    if x > 1e6 {
        let (_, y0) = hankel(0, x)?;
        let (_, y1) = hankel(1, x)?;
        return Some((y0, y1));
    }
    let (y0, y1) = tab_y01(x);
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

/// BESSELJ and BESSELY refuse |x| >= 2^27 with #NUM! (as Excel).
const JY_X_LIMIT: f64 = 134_217_728.0;

fn bessel_args(a: &[Arg]) -> R<(f64, u32)> {
    // A logical x is #VALUE!, given directly or through a reference.
    let x = crate::util::num_no_bool(a, 0)?;
    // The order refuses a logical (BESSELI(x, TRUE) is #VALUE!).
    let n = super::num_no_logical(a, 1)?.trunc();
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
    if x.abs() >= JY_X_LIMIT {
        return Err(CellError::Num);
    }
    num_val(excel_bessel_j(n, x).ok_or(CellError::Num)?)
}

pub(super) fn bessely(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (x, n) = bessel_args(a)?;
    if x <= 0.0 || x >= JY_X_LIMIT {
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
