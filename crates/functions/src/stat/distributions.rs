use super::descriptive::{arg_nums, arg_pairs, mean, var_s};
use super::{
    Arg, C, CellError, R, Value, arg, as_array, boolean, erf, gamma, has, invert, ln_beta, ln_gamma, norm_cdf, norm_inv, norm_pdf, num, num_val,
    reg_gamma_p, reg_gamma_p_front, reg_gamma_q, reg_gamma_q_front, reg_inc_beta, reg_inc_beta_front, reg_inc_beta_split, solve_monotone,
};
use gridcraft_core::arith::flush_subnormal;
use std::f64::consts::PI;

// ---------------------------------------------------------------------------------------------
// Distributions
// ---------------------------------------------------------------------------------------------

fn ln_comb(n: f64, k: f64) -> f64 {
    ln_gamma(n + 1.0) - ln_gamma(k + 1.0) - ln_gamma(n - k + 1.0)
}

/// `ln(Γ(z + 1/2) / Γ(z))`, by its asymptotic series for a large `z` (where the two log-gammas, each
/// near `z ln z`, would cancel away the digits a huge degrees of freedom needs).
fn ln_gamma_half_ratio(z: f64) -> f64 {
    if z >= 16.0 {
        // Σ (2^(1-n) - 2) B_n / (n (n-1) z^(n-1)) over even n (Bernoulli numbers B_n); the first
        // omitted term is below 3e-18 at z = 16.
        let inv_z = 1.0 / z;
        let w = inv_z * inv_z;
        0.5 * z.ln()
            - inv_z * (1.0 / 8.0 - w * (1.0 / 192.0 - w * (1.0 / 640.0 - w * (17.0 / 14_336.0 - w * (31.0 / 18_432.0 - w * (691.0 / 180_224.0))))))
    } else {
        ln_gamma(z + 0.5) - ln_gamma(z)
    }
}

/// P(T > t) for t ≥ 0. The beta argument `v/(v+t²)` and its complement `t²/(v+t²)` are each formed
/// from `t²/v` (neither as one minus the other), and `ln B(v/2, 1/2)` through
/// [`ln_gamma_half_ratio`], so a huge `v` keeps its digits. One degree of freedom (Cauchy) is the
/// closed form `atan(1/t)/π`.
fn t_upper(t: f64, v: f64) -> f64 {
    if t.is_nan() || v.is_nan() {
        return f64::NAN;
    }
    if t <= 0.0 {
        return 0.5;
    }
    if v == 1.0 {
        return (1.0 / t).atan() / PI;
    }
    let r = t / v * t;
    if !r.is_finite() {
        return 0.0;
    }
    let (a, b) = (v / 2.0, 0.5);
    let x = 1.0 / (1.0 + r);
    let y = if r > 1.0 { 1.0 / (1.0 + 1.0 / r) } else { r / (1.0 + r) };
    let l1 = r.ln_1p();
    let ln_bt = -a * l1 + b * (r.ln() - l1) - (0.5 * PI.ln() - ln_gamma_half_ratio(a));
    0.5 * reg_inc_beta_split(x, y, a, b, ln_bt.exp())
}

fn t_cdf(t: f64, v: f64) -> f64 {
    if t >= 0.0 { 1.0 - t_upper(t, v) } else { t_upper(-t, v) }
}

fn t_pdf(t: f64, v: f64) -> f64 {
    (ln_gamma_half_ratio(v / 2.0) - 0.5 * (v.ln() + PI.ln()) - (v + 1.0) / 2.0 * (t * t / v).ln_1p()).exp()
}

/// t ≥ 0 with P(T > t) = q, q in (0, 0.5]. One degree of freedom is the closed form `cot(π q)`; otherwise
/// Newton on `ln P(T > t)` in `ln t`, from the smaller of a Cornish–Fisher start and the tail asymptote
/// `P(T > t) ≈ K v^((v-1)/2) t^-v` with `K = Γ((v+1)/2) / (√(vπ) Γ(v/2))` (which bounds the root above).
fn t_inv_upper(q: f64, v: f64) -> f64 {
    if q >= 0.5 {
        return 0.0;
    }
    if q.is_nan() || q <= 0.0 {
        return f64::NAN;
    }
    if v == 1.0 {
        return if q > 0.25 { (PI * (0.5 - q)).tan() } else { 1.0 / (PI * q).tan() };
    }
    let z = -norm_inv(q);
    let near = z + (z * z * z + z) / (4.0 * v);
    let ln_k = ln_gamma_half_ratio(v / 2.0) - 0.5 * (v * PI).ln();
    let tail = ((ln_k + 0.5 * (v - 1.0) * v.ln() - q.ln()) / v).exp();
    let start = if near > 0.0 { near.min(tail) } else { tail };
    let lq = q.ln();
    solve_monotone(
        |t| {
            let u = t_upper(t, v);
            (u.ln() - lq, -t_pdf(t, v) / u)
        },
        start,
        false,
        true,
    )
}

/// `e^-x x^a / Γ(a)`, the incomplete-gamma prefactor. From a shape of one up it goes through Stirling's
/// error and the deviance [`bd0`], so a large `a` keeps the digits the plain `a ln x - x - ln Γ(a)`
/// cancels away.
fn gamma_front(a: f64, x: f64) -> f64 {
    if x.is_nan() || x <= 0.0 || x.is_infinite() {
        return 0.0;
    }
    if a >= 1.0 { (a / (2.0 * PI)).sqrt() * (-stirlerr(a) - bd0(a, x)).exp() } else { (-x + a * x.ln() - ln_gamma(a)).exp() }
}

/// The `x` with `P(a, x) = p` and `Q(a, x) = q` for the standard gamma of shape `a`; `q = 1 - p` comes
/// separately so the smaller tail, the one inverted, keeps all its digits. Newton on the log of that
/// tail (in `ln x` for the lower tail, which behaves like `x^a / Γ(a+1)`), from the Wilson–Hilferty
/// start or, far in the lower tail, from that power law.
fn gamma_quantile(a: f64, p: f64, q: f64) -> f64 {
    if p.is_nan() || q.is_nan() || a.is_nan() || a <= 0.0 {
        return f64::NAN;
    }
    if p <= 0.0 {
        return 0.0;
    }
    if q <= 0.0 {
        return f64::INFINITY;
    }
    let lower = p <= q;
    let z = if lower { norm_inv(p) } else { -norm_inv(q) };
    let c = 1.0 / (9.0 * a);
    let wh = a * (1.0 - c + z * c.sqrt()).powi(3);
    if lower {
        // P(a, x) ≤ x^a / Γ(a + 1), so this start is at or below the root.
        let small = ((p.ln() + ln_gamma(a + 1.0)) / a).exp();
        let start = if wh > small { wh } else { small };
        let lp = p.ln();
        solve_monotone(
            |x| {
                let f = gamma_front(a, x);
                let pv = reg_gamma_p_front(a, x, f);
                (pv.ln() - lp, f / (x * pv))
            },
            start,
            true,
            true,
        )
    } else {
        let start = if wh > 0.0 { wh } else { a.max(1.0) };
        let lq = q.ln();
        solve_monotone(
            |x| {
                let f = gamma_front(a, x);
                let qv = reg_gamma_q_front(a, x, f);
                (qv.ln() - lq, -f / (x * qv))
            },
            start,
            false,
            false,
        )
    }
}

fn chi_inv(p: f64, v: f64) -> f64 {
    if p <= 0.0 {
        return 0.0;
    }
    2.0 * gamma_quantile(v / 2.0, p, 1.0 - p)
}

fn chi_inv_rt(q: f64, v: f64) -> f64 {
    if q >= 1.0 {
        return 0.0;
    }
    2.0 * gamma_quantile(v / 2.0, 1.0 - q, q)
}

/// The beta argument of the F distribution at `x` and its complement, `r/(1+r)` and `1/(1+r)` with
/// `r = d1 x / d2`, each to full relative precision (the complement is not formed as `1 - y`).
fn f_beta_args(x: f64, d1: f64, d2: f64) -> (f64, f64) {
    let r = d1 * x / d2;
    if r > 1.0 {
        let s = d2 / (d1 * x);
        (1.0 / (1.0 + s), s / (1.0 + s))
    } else {
        (r / (1.0 + r), 1.0 / (1.0 + r))
    }
}

/// `y^a q^b / B(a, b)` for `q = 1 - y` given separately, by Loader's saddle-point form: the large
/// log-gamma terms cancel analytically (Stirling remainders and deviances), so the relative error stays
/// near 1e-15 even when `a` or `b` is in the billions.
fn beta_front(y: f64, q: f64, a: f64, b: f64) -> f64 {
    if y <= 0.0 || q <= 0.0 {
        return 0.0;
    }
    let n = a + b;
    let lc = stirlerr(n) - stirlerr(a) - stirlerr(b) - bd0(a, n * y) - bd0(b, n * q);
    (a / std::f64::consts::TAU * (b / n)).sqrt() * lc.exp()
}

fn f_cdf(x: f64, d1: f64, d2: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x == 1.0 && d1 == d2 {
        return 0.5;
    }
    let (y, q) = f_beta_args(x, d1, d2);
    let (a, b) = (d1 / 2.0, d2 / 2.0);
    reg_inc_beta_split(y, q, a, b, beta_front(y, q, a, b))
}

fn f_upper(x: f64, d1: f64, d2: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    if x == 1.0 && d1 == d2 {
        return 0.5;
    }
    let (y, q) = f_beta_args(x, d1, d2);
    let (a, b) = (d1 / 2.0, d2 / 2.0);
    reg_inc_beta_split(q, y, b, a, beta_front(y, q, a, b))
}

fn f_pdf(x: f64, d1: f64, d2: f64) -> f64 {
    if x == 0.0 {
        return if d1 < 2.0 {
            f64::INFINITY
        } else if d1 == 2.0 {
            1.0
        } else {
            0.0
        };
    }
    // With y = d1 x / (d1 x + d2), the density is the beta density of y times dy/dx, which reduces to
    // y^a (1-y)^b / B(a, b) / x.
    let (y, q) = f_beta_args(x, d1, d2);
    beta_front(y, q, d1 / 2.0, d2 / 2.0) / x
}

const MAX_BINOM_TRIALS: f64 = 2_147_483_646.0;

/// Stirling-series error `ln n! - ((n + 1/2) ln n - n + ln(2π)/2)` for `n > 0`. For an integer, an exact
/// table (computed with 60-digit Decimal arithmetic) up to 30, then the series, whose first
/// omitted term is below 1e-19 there. A fractional `n` takes the series above 10 (first omitted
/// term below 1e-16) and the recurrence below it.
fn stirlerr(n: f64) -> f64 {
    const TABLE: [f64; 31] = [
        0.0,
        0.08106146679532726,
        0.0413406959554093,
        0.02767792568499834,
        0.020790672103765093,
        0.016644691189821193,
        0.013876128823070748,
        0.01189670994589177,
        0.010411265261972096,
        0.009255462182712733,
        0.00833056343336287,
        0.007573675487951841,
        0.00694284010720953,
        0.006408994188004207,
        0.0059513701127588475,
        0.005554733551962801,
        0.0052076559196096404,
        0.004901395948434738,
        0.004629153749334028,
        0.004385560249232324,
        0.004166319691996922,
        0.00396795421864086,
        0.0037876180684444346,
        0.0036229602246830948,
        0.003472021382978767,
        0.003333155636728093,
        0.003204970228055038,
        0.0030862786826087773,
        0.002976063983550409,
        0.0028734493623524663,
        0.0027776749297526936,
    ];
    if n <= 30.0 && n.fract() == 0.0 {
        return TABLE.get(n as usize).copied().unwrap_or(0.0);
    }
    if n <= 10.0 {
        // A fractional n (half a degree of freedom, say): step up with
        // stirlerr(n) = stirlerr(n + 1) + (n + 1/2) ln(1 + 1/n) - 1 until the series is accurate.
        if n.is_nan() || n <= 0.0 {
            return f64::NAN;
        }
        return stirlerr(n + 1.0) + (n + 0.5) * (1.0 / n).ln_1p() - 1.0;
    }
    let r = 1.0 / n;
    let r2 = r * r;
    r * (1.0 / 12.0
        - r2 * (1.0 / 360.0
            - r2 * (1.0 / 1260.0
                - r2 * (1.0 / 1680.0 - r2 * (1.0 / 1188.0 - r2 * (691.0 / 360_360.0 - r2 * (1.0 / 156.0 - r2 * (3617.0 / 122_400.0))))))))
}

/// `x ln(x/np) + np - x` without the cancellation of the direct formula when `x` is near `np`
/// (Loader, 2000).
fn bd0(x: f64, np: f64) -> f64 {
    if (x - np).abs() < 0.1 * (x + np) {
        let v = (x - np) / (x + np);
        let mut s = (x - np) * v;
        if s.abs() < f64::MIN_POSITIVE {
            return s;
        }
        let mut ej = 2.0 * x * v;
        let v2 = v * v;
        for j in 1..1000 {
            ej *= v2;
            let s1 = s + ej / f64::from(2 * j + 1);
            if s1 == s {
                return s1;
            }
            s = s1;
        }
    }
    x * (x / np).ln() + np - x
}

/// `(1 - p)^e` with the rounding error of `1 - p` (it is not exact for `p < 1/2`) folded back in,
/// which `e` would otherwise multiply.
fn pow_one_minus(p: f64, e: f64) -> f64 {
    let hi = 1.0 - p;
    let lo = (1.0 - hi) - p;
    let r = hi.powf(e) * (e * (lo / hi).ln_1p()).exp();
    // An exponent so large that the two factors under- and overflow: the plain form is enough.
    if r.is_nan() { (e * (-p).ln_1p()).exp() } else { r }
}

/// `C(n, k)` for a small `k` as a product of `k` ratios.
fn choose_small(n: f64, k: f64) -> f64 {
    let mut c = 1.0;
    let mut j = 0.0;
    while j < k {
        c *= (n - j) / (j + 1.0);
        j += 1.0;
    }
    c
}

/// Binomial mass at integer `k`, `0 <= k <= n`, by Loader's saddle-point formula: no log-gamma
/// of large numbers, so the relative error stays near 1e-15 for any `n`.
fn binom_pmf(k: f64, n: f64, p: f64) -> f64 {
    if k < 0.0 || k > n {
        return 0.0;
    }
    if p == 0.0 {
        return if k == 0.0 { 1.0 } else { 0.0 };
    }
    if p == 1.0 {
        return if k == n { 1.0 } else { 0.0 };
    }
    if k == 0.0 {
        return if n == 0.0 { 1.0 } else { pow_one_minus(p, n) };
    }
    if k == n {
        return p.powf(n);
    }
    // A few successes or a few failures: the product form has no large cancelling terms.
    // (Not for astronomically large n, or when either power underflows: the
    // saddle-point form below handles those through logs.)
    if n < 1e30 && p.powf(k) > 1e-280 {
        if k < 16.0 {
            let rest = pow_one_minus(p, n - k);
            if rest >= f64::MIN_POSITIVE {
                return choose_small(n, k) * p.powi(k as i32) * rest;
            }
        }
        if n - k < 16.0 {
            return choose_small(n, n - k) * p.powf(k) * pow_one_minus(p, n - k);
        }
    }
    let q = 1.0 - p;
    let lc = stirlerr(n) - stirlerr(k) - stirlerr(n - k) - bd0(k, n * p) - bd0(n - k, n * q);
    let lf = std::f64::consts::TAU.ln() + k.ln() + (-k / n).ln_1p();
    (lc - 0.5 * lf).exp()
}

/// Sum of the binomial masses 0..=k for `n <= 10_000`: starts at the term nearest the mode
/// (accurate by the formula above) and walks away from it by the ratio of neighbouring masses,
/// one multiply per term, stopping once the terms no longer matter. Above the mode it sums the
/// upper tail instead and subtracts it from 1.
fn binom_cdf_sum(k: f64, n: f64, p: f64) -> f64 {
    let q = 1.0 - p;
    if p == 0.0 {
        return 1.0;
    }
    if p == 1.0 {
        return 0.0;
    }
    if k <= n * p {
        // mass(i - 1) = mass(i) * i / (n - i + 1) * q / p
        let mut t = binom_pmf(k, n, p);
        let mut s = t;
        let mut i = k;
        while i >= 1.0 && t > s * 1e-18 {
            t *= i / (n - i + 1.0) * (q / p);
            s += t;
            i -= 1.0;
        }
        s.min(1.0)
    } else {
        // mass(i + 1) = mass(i) * (n - i) / (i + 1) * p / q
        let mut t = binom_pmf(k + 1.0, n, p);
        let mut s = t;
        let mut i = k + 1.0;
        while i < n && t > s * 1e-18 {
            t *= (n - i) / (i + 1.0) * (p / q);
            s += t;
            i += 1.0;
        }
        (1.0 - s).max(0.0)
    }
}

fn binom_cdf(k: f64, n: f64, p: f64) -> f64 {
    if k < 0.0 {
        return 0.0;
    }
    if k >= n {
        return 1.0;
    }
    if n <= 10_000.0 {
        return binom_cdf_sum(k, n, p);
    }
    if p == 0.0 {
        return 1.0;
    }
    if p == 1.0 {
        return 0.0;
    }
    // I_(1-p)(n-k, k+1) has prefactor (n-k) p mass(k).
    reg_inc_beta_front(1.0 - p, n - k, k + 1.0, (n - k) * p * binom_pmf(k, n, p))
}

/// Poisson mass at integer `x >= 0` by Loader's formula.
fn poisson_pmf(x: f64, m: f64) -> f64 {
    if m == 0.0 {
        return if x == 0.0 { 1.0 } else { 0.0 };
    }
    if x == 0.0 {
        return (-m).exp();
    }
    (-stirlerr(x) - bd0(x, m)).exp() / (std::f64::consts::TAU * x).sqrt()
}

fn poisson_cdf(x: f64, m: f64) -> f64 {
    if m == 0.0 {
        return 1.0;
    }
    if x <= 1000.0 {
        if x <= m {
            // mass(i - 1) = mass(i) * i / m, downwards from x while the terms matter
            let mut t = poisson_pmf(x, m);
            let mut s = t;
            let mut i = x;
            while i >= 1.0 && t > s * 1e-18 {
                t *= i / m;
                s += t;
                i -= 1.0;
            }
            return s.min(1.0);
        }
        // Above the mean: 1 minus the upper tail, mass(i + 1) = mass(i) * m / (i + 1).
        let mut t = poisson_pmf(x + 1.0, m);
        let mut s = t;
        let mut i = x + 1.0;
        while t > s * 1e-18 {
            t *= m / (i + 1.0);
            s += t;
            i += 1.0;
        }
        return (1.0 - s).max(0.0);
    }
    // Q(x+1, m) has prefactor m mass(x).
    reg_gamma_q_front(x + 1.0, m, m * poisson_pmf(x, m))
}

pub(super) fn norm_dist(a: &[Arg], _: C) -> R<Value> {
    let (x, m, sd, cum) = (num(a, 0)?, num(a, 1)?, num(a, 2)?, boolean(a, 3)?);
    if sd <= 0.0 {
        return Err(CellError::Num);
    }
    let z = (x - m) / sd;
    // Excel forms z first: a difference or quotient that overflows is #NUM!, even where the
    // cumulative would be 0 or 1. Its density squares z: a square that overflows is #NUM! too.
    if !z.is_finite() || (!cum && !(z * z).is_finite()) {
        return Err(CellError::Num);
    }
    // Excel returns 0 where the result would be subnormal (`NORM.DIST(38,0,1,FALSE)=0` is TRUE).
    num_val(flush_subnormal(if cum { norm_cdf(z) } else { norm_pdf(z) / sd }))
}

pub(super) fn norm_inv_fn(a: &[Arg], _: C) -> R<Value> {
    let (p, m, sd) = (num(a, 0)?, num(a, 1)?, num(a, 2)?);
    if !(p > 0.0 && p < 1.0) || sd <= 0.0 {
        return Err(CellError::Num);
    }
    num_val(m + sd * norm_inv(p))
}

pub(super) fn norm_s_dist(a: &[Arg], _: C) -> R<Value> {
    let z = num(a, 0)?;
    let cum = if a.len() > 1 { boolean(a, 1)? } else { true };
    if cum {
        return num_val(flush_subnormal(norm_cdf(z)));
    }
    // As NORM.DIST: the density is formed through z², so a z whose square overflows is #NUM!.
    if !(z * z).is_finite() {
        return Err(CellError::Num);
    }
    num_val(flush_subnormal(norm_pdf(z)))
}

/// PHI(x): the standard normal density, #NUM! when `x²` overflows (as NORM.S.DIST(x, FALSE)).
pub(super) fn phi(a: &[Arg], _: C) -> R<Value> {
    let x = num(a, 0)?;
    if !(x * x).is_finite() {
        return Err(CellError::Num);
    }
    num_val(norm_pdf(x))
}

pub(super) fn norm_s_inv(a: &[Arg], _: C) -> R<Value> {
    let p = num(a, 0)?;
    if !(p > 0.0 && p < 1.0) {
        return Err(CellError::Num);
    }
    num_val(norm_inv(p))
}

fn df_arg(a: &[Arg], i: usize) -> R<f64> {
    let v = num(a, i)?.trunc();
    if v < 1.0 {
        return Err(CellError::Num);
    }
    Ok(v)
}

/// Excel's Student t probabilities take degrees of freedom up to 1E10, and work through `x²`: an `x`
/// whose square overflows is #NUM!.
fn t_prob_args(x: f64, v: f64) -> R<()> {
    if v > 1e10 || !(x * x).is_finite() {
        return Err(CellError::Num);
    }
    Ok(())
}

pub(super) fn t_dist(a: &[Arg], _: C) -> R<Value> {
    let x = num(a, 0)?;
    let v = num(a, 1)?.trunc();
    let cum = boolean(a, 2)?;
    if v == 0.0 {
        return Err(if cum { CellError::Num } else { CellError::Div0 });
    }
    if v < 0.0 || !(x * x).is_finite() || (cum && v > 1e10) {
        return Err(CellError::Num);
    }
    num_val(if cum { t_cdf(x, v) } else { t_pdf(x, v) })
}

pub(super) fn t_dist_2t(a: &[Arg], _: C) -> R<Value> {
    let x = num(a, 0)?;
    let v = df_arg(a, 1)?;
    t_prob_args(x, v)?;
    if x < 0.0 {
        return Err(CellError::Num);
    }
    num_val(2.0 * t_upper(x, v))
}

pub(super) fn t_dist_rt(a: &[Arg], _: C) -> R<Value> {
    let x = num(a, 0)?;
    let v = df_arg(a, 1)?;
    t_prob_args(x, v)?;
    num_val(if x >= 0.0 { t_upper(x, v) } else { 1.0 - t_upper(-x, v) })
}

pub(super) fn tdist_legacy(a: &[Arg], _: C) -> R<Value> {
    let x = num(a, 0)?;
    let v = df_arg(a, 1)?;
    let tails = num(a, 2)?.trunc();
    t_prob_args(x, v)?;
    if x < 0.0 || !(tails == 1.0 || tails == 2.0) {
        return Err(CellError::Num);
    }
    num_val(tails * t_upper(x, v))
}

pub(super) fn t_inv(a: &[Arg], _: C) -> R<Value> {
    let p = num(a, 0)?;
    let v = df_arg(a, 1)?;
    // Measured Excel behaviour: a zero probability is #DIV/0! only with one degree of
    // freedom (after truncation); two or more give #NUM!.
    if p == 0.0 && v == 1.0 {
        return Err(CellError::Div0);
    }
    if !(p > 0.0 && p < 1.0) {
        return Err(CellError::Num);
    }
    num_val(if p < 0.5 { -t_inv_upper(p, v) } else { t_inv_upper(1.0 - p, v) })
}

pub(super) fn t_inv_2t(a: &[Arg], _: C) -> R<Value> {
    let p = num(a, 0)?;
    let v = df_arg(a, 1)?;
    // Measured Excel behaviour: a zero probability with one degree of freedom is #DIV/0!
    // (other degrees stay #NUM!), and a probability just above one keeps the signed two-tailed
    // relation P(T > t) = p / 2, giving a negative t. Probabilities of two or more stay #NUM!.
    if p == 0.0 && v == 1.0 {
        return Err(CellError::Div0);
    }
    if !(p > 0.0 && p < 2.0) {
        return Err(CellError::Num);
    }
    if p <= 1.0 {
        return num_val(t_inv_upper(p / 2.0, v));
    }
    // Above one, solve P(|T| < |t|) = p - 1 directly (exact for p near 1) instead of the upper
    // tail near one half, which would lose digits for t close to zero.
    let central = |t: f64| reg_inc_beta(t * t / (v + t * t), 0.5, v / 2.0);
    num_val(-invert(central, p - 1.0, 0.0, 1.0, 1e60))
}

pub(super) fn t_test(a: &[Arg], _: C) -> R<Value> {
    let tails = num(a, 2)?.trunc();
    let ty = num(a, 3)?.trunc();
    if !(tails == 1.0 || tails == 2.0) || !(1.0..=3.0).contains(&ty) {
        return Err(CellError::Num);
    }
    let (t, v) = if ty == 1.0 {
        let (x, y) = arg_pairs(a, 0, 1)?;
        let d: Vec<f64> = x.iter().zip(&y).map(|(p, q)| p - q).collect();
        let n = d.len() as f64;
        let sd = var_s(&d)?.sqrt();
        if sd == 0.0 {
            return Err(CellError::Div0);
        }
        (mean(&d)? / (sd / n.sqrt()), n - 1.0)
    } else {
        let x = arg_nums(a, 0)?;
        let y = arg_nums(a, 1)?;
        let (n1, n2) = (x.len() as f64, y.len() as f64);
        let (v1, v2) = (var_s(&x)?, var_s(&y)?);
        let diff = mean(&x)? - mean(&y)?;
        if ty == 2.0 {
            let df = n1 + n2 - 2.0;
            let sp = ((n1 - 1.0) * v1 + (n2 - 1.0) * v2) / df;
            let se = (sp * (1.0 / n1 + 1.0 / n2)).sqrt();
            if se == 0.0 {
                return Err(CellError::Div0);
            }
            (diff / se, df)
        } else {
            let (a1, a2) = (v1 / n1, v2 / n2);
            let se = (a1 + a2).sqrt();
            if se == 0.0 {
                return Err(CellError::Div0);
            }
            let df = (a1 + a2).powi(2) / (a1 * a1 / (n1 - 1.0) + a2 * a2 / (n2 - 1.0));
            (diff / se, df)
        }
    };
    num_val(tails * t_upper(t.abs(), v))
}

pub(super) fn chisq_dist(a: &[Arg], _: C) -> R<Value> {
    let x = num(a, 0)?;
    let v = df_arg(a, 1)?;
    let cum = boolean(a, 2)?;
    if x < 0.0 || v > 1e10 {
        return Err(CellError::Num);
    }
    if cum {
        return num_val(reg_gamma_p(v / 2.0, x / 2.0));
    }
    if x == 0.0 {
        return if v == 2.0 {
            num_val(0.5)
        } else if v < 2.0 {
            Err(CellError::Num)
        } else {
            num_val(0.0)
        };
    }
    num_val(((v / 2.0 - 1.0) * x.ln() - x / 2.0 - (v / 2.0) * 2f64.ln() - ln_gamma(v / 2.0)).exp())
}

pub(super) fn chisq_dist_rt(a: &[Arg], _: C) -> R<Value> {
    let x = num(a, 0)?;
    let v = df_arg(a, 1)?;
    if x < 0.0 || v > 1e10 {
        return Err(CellError::Num);
    }
    num_val(reg_gamma_q(v / 2.0, x / 2.0))
}

pub(super) fn chisq_inv(a: &[Arg], _: C) -> R<Value> {
    let p = num(a, 0)?;
    let v = df_arg(a, 1)?;
    if !(0.0..1.0).contains(&p) || v > 1e10 {
        return Err(CellError::Num);
    }
    num_val(chi_inv(p, v))
}

pub(super) fn chisq_inv_rt(a: &[Arg], _: C) -> R<Value> {
    let p = num(a, 0)?;
    let v = df_arg(a, 1)?;
    if !(p > 0.0 && p <= 1.0) || v > 1e10 {
        return Err(CellError::Num);
    }
    // Measured: at df 1E10 a quantile below 1E10 is returned (p 0.5, 0.999) and one above it is #NUM!
    // (p 0.05); Excel's search stays within the CHISQ.DIST range. Only df near 1E10 can reach it.
    let x = chi_inv_rt(p, v);
    if x > 1e10 {
        return Err(CellError::Num);
    }
    num_val(x)
}

pub(super) fn chisq_test(a: &[Arg], _: C) -> R<Value> {
    let act = as_array(&arg(a, 0)?.value).into_owned();
    let exp = as_array(&arg(a, 1)?.value).into_owned();
    // Ranges of the same element count pair up in row-major order even when their shapes differ
    // (a 2x2 against a 1x4); the degrees of freedom follow the actual range's shape.
    if act.data.len() != exp.data.len() {
        return Err(CellError::NA);
    }
    let mut x2 = 0.0;
    for (o, e) in act.data.iter().zip(&exp.data) {
        if let Value::Error(err) = o {
            return Err(*err);
        }
        if let Value::Error(err) = e {
            return Err(*err);
        }
        if let (Value::Number(o), Value::Number(e)) = (o, e) {
            if *e == 0.0 {
                return Err(CellError::Div0);
            }
            x2 += (o - e).powi(2) / e;
        }
    }
    let df = if act.rows > 1 && act.cols > 1 { ((act.rows - 1) * (act.cols - 1)) as f64 } else { (act.data.len().saturating_sub(1)) as f64 };
    if df < 1.0 {
        return Err(CellError::NA);
    }
    num_val(reg_gamma_q(df / 2.0, x2 / 2.0))
}

fn f_args(a: &[Arg]) -> R<(f64, f64, f64)> {
    let x = num(a, 0)?;
    let d1 = num(a, 1)?.trunc();
    let d2 = num(a, 2)?.trunc();
    if d1 < 1.0 || d2 < 1.0 || d1 > 1e10 || d2 > 1e10 {
        return Err(CellError::Num);
    }
    Ok((x, d1, d2))
}

pub(super) fn f_dist(a: &[Arg], _: C) -> R<Value> {
    let (x, d1, d2) = f_args(a)?;
    let cum = boolean(a, 3)?;
    if x < 0.0 {
        return Err(CellError::Num);
    }
    num_val(if cum { f_cdf(x, d1, d2) } else { f_pdf(x, d1, d2) })
}

pub(super) fn f_dist_rt(a: &[Arg], _: C) -> R<Value> {
    let (x, d1, d2) = f_args(a)?;
    if x < 0.0 {
        return Err(CellError::Num);
    }
    num_val(f_upper(x, d1, d2))
}

pub(super) fn f_inv(a: &[Arg], _: C) -> R<Value> {
    let (p, d1, d2) = f_args(a)?;
    if !(0.0..1.0).contains(&p) {
        return Err(CellError::Num);
    }
    if p == 0.0 {
        return num_val(0.0);
    }
    let value = if p < 0.5 { f_quantile(p, d1, d2, false) } else { f_quantile(1.0 - p, d1, d2, true) };
    num_val(value)
}

pub(super) fn f_inv_rt(a: &[Arg], _: C) -> R<Value> {
    let (p, d1, d2) = f_args(a)?;
    if !(p > 0.0 && p <= 1.0) {
        return Err(CellError::Num);
    }
    if p == 1.0 {
        return num_val(0.0);
    }
    num_val(f_quantile(p, d1, d2, true))
}

/// The `x` whose F tail probability is `p`: the right tail `P(F > x)` when `upper`, else the left tail
/// `P(F <= x)`. The tail is evaluated directly (never as `1 - p`), the search starts from the tail's
/// leading-order asymptote and runs in log x, so it reaches probabilities near the smallest double
/// (answers from about 1e-308 to 1e308; beyond that #NUM!).
fn f_quantile(p: f64, d1: f64, d2: f64, upper: bool) -> f64 {
    let tail = |x: f64| if upper { f_upper(x, d1, d2) } else { f_cdf(x, d1, d2) };
    // `below(x)`: x lies below the answer.
    let below = |x: f64| if upper { tail(x) > p } else { tail(x) < p };
    // Leading-order tails: P(F > x) ~ (d1 x / d2)^(-d2/2) / (d2/2 B) and P(F <= x) ~ (d1 x / d2)^(d1/2) / (d1/2 B).
    let lb = ln_beta(d1 / 2.0, d2 / 2.0);
    let ln_guess =
        if upper { (d2 / d1).ln() - 2.0 / d2 * (p.ln() + (d2 / 2.0).ln() + lb) } else { (d2 / d1).ln() + 2.0 / d1 * (p.ln() + (d1 / 2.0).ln() + lb) };
    let guess = ln_guess.exp();
    let guess = if guess.is_finite() && guess > 0.0 { guess.clamp(1e-300, 1e300) } else { 1.0 };
    // Bracket by widening a geometric window around the guess (the factor squares each step).
    let (min, max) = (f64::MIN_POSITIVE, f64::MAX);
    let (mut lo, mut hi) = (guess / 2.0, guess * 2.0);
    let mut factor = 2.0_f64;
    let mut lo_ok = below(lo);
    let mut hi_ok = !below(hi);
    let mut guard = 0;
    while !(lo_ok && hi_ok) && guard < 64 {
        factor = (factor * factor).min(1e300);
        if !lo_ok {
            hi = lo;
            lo = if lo <= min * factor { min } else { lo / factor };
            lo_ok = below(lo);
            if !lo_ok && lo == min {
                return min;
            }
        } else {
            lo = hi;
            hi = if hi >= max / factor { max } else { hi * factor };
            hi_ok = !below(hi);
            if !hi_ok && hi == max {
                return f64::NAN;
            }
        }
        guard += 1;
    }
    if !(lo_ok && hi_ok) {
        return f64::NAN;
    }
    // Bisect: geometrically while the bracket is wide, arithmetically once it is within a factor of 2.
    for _ in 0..400 {
        let mid = if hi / lo > 2.0 { lo.sqrt() * hi.sqrt() } else { lo + 0.5 * (hi - lo) };
        if mid <= lo || mid >= hi {
            break;
        }
        if below(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo + 0.5 * (hi - lo)
}

pub(super) fn f_test(a: &[Arg], _: C) -> R<Value> {
    let x = arg_nums(a, 0)?;
    let y = arg_nums(a, 1)?;
    let (v1, v2) = (var_s(&x)?, var_s(&y)?);
    if v1 == 0.0 || v2 == 0.0 {
        return Err(CellError::Div0);
    }
    let f = v1 / v2;
    let (d1, d2) = ((x.len() - 1) as f64, (y.len() - 1) as f64);
    let c = f_cdf(f, d1, d2);
    num_val((2.0 * c.min(1.0 - c)).min(1.0))
}

/// A count argument: negative as given is #NUM! (even -0.5, which would truncate to 0), otherwise truncated.
fn count(a: &[Arg], i: usize) -> R<f64> {
    let v = num(a, i)?;
    if v < 0.0 {
        return Err(CellError::Num);
    }
    Ok(v.trunc())
}

pub(super) fn binom_dist(a: &[Arg], _: C) -> R<Value> {
    let k = count(a, 0)?;
    let n = count(a, 1)?;
    let p = num(a, 2)?;
    let cum = boolean(a, 3)?;
    if k < 0.0 || n > MAX_BINOM_TRIALS || k > n || !(0.0..=1.0).contains(&p) {
        return Err(CellError::Num);
    }
    num_val(if cum { binom_cdf(k, n, p) } else { binom_pmf(k, n, p) })
}

pub(super) fn binom_dist_range(a: &[Arg], _: C) -> R<Value> {
    let n = count(a, 0)?;
    let p = num(a, 1)?;
    let s1 = count(a, 2)?;
    let s2 = if has(a, 3) { count(a, 3)? } else { s1 };
    if !(0.0..=MAX_BINOM_TRIALS).contains(&n) || !(0.0..=1.0).contains(&p) || s1 < 0.0 || s1 > n || s2 < s1 || s2 > n {
        return Err(CellError::Num);
    }
    if s2 - s1 > 10_000.0 {
        return num_val(binom_cdf(s2, n, p) - binom_cdf(s1 - 1.0, n, p));
    }
    let mut s = 0.0;
    let mut k = s1;
    while k <= s2 {
        s += binom_pmf(k, n, p);
        k += 1.0;
    }
    num_val(s)
}

pub(super) fn binom_inv(a: &[Arg], _: C) -> R<Value> {
    let n = num(a, 0)?.trunc();
    let p = num(a, 1)?;
    let alpha = num(a, 2)?;
    // Excel: probability_s and alpha must both lie strictly between 0 and 1.
    if n < 0.0 || p <= 0.0 || p >= 1.0 || alpha <= 0.0 || alpha >= 1.0 {
        return Err(CellError::Num);
    }
    // Smallest k with cdf(k) ≥ alpha, by bisection on the integer k.
    let (mut lo, mut hi) = (0.0f64, n);
    if binom_cdf(0.0, n, p) >= alpha {
        return num_val(0.0);
    }
    while hi - lo > 1.0 {
        let mid = ((lo + hi) / 2.0).floor();
        // Above 2^53 adjacent f64 values are more than 1 apart, so the gap can stop shrinking.
        if mid <= lo || mid >= hi {
            break;
        }
        if binom_cdf(mid, n, p) >= alpha {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    num_val(hi)
}

pub(super) fn poisson_dist(a: &[Arg], _: C) -> R<Value> {
    let x = count(a, 0)?;
    let m = num(a, 1)?;
    let cum = boolean(a, 2)?;
    if x < 0.0 || m < 0.0 {
        return Err(CellError::Num);
    }
    num_val(if cum { poisson_cdf(x, m) } else { poisson_pmf(x, m) })
}

pub(super) fn expon_dist(a: &[Arg], _: C) -> R<Value> {
    let (x, l, cum) = (num(a, 0)?, num(a, 1)?, boolean(a, 2)?);
    if x < 0.0 || l <= 0.0 {
        return Err(CellError::Num);
    }
    // Excel returns 0 where the density would be subnormal (`EXPON.DIST(710,1,FALSE)=0` is TRUE).
    num_val(flush_subnormal(if cum { -(-l * x).exp_m1() } else { l * (-l * x).exp() }))
}

pub(super) fn gamma_fn(a: &[Arg], _: C) -> R<Value> {
    let x = num(a, 0)?;
    let g = gamma(x);
    if !g.is_finite() {
        return Err(CellError::Num);
    }
    num_val(g)
}

pub(super) fn gamma_dist(a: &[Arg], _: C) -> R<Value> {
    let (x, al, be, cum) = (num(a, 0)?, num(a, 1)?, num(a, 2)?, boolean(a, 3)?);
    if x < 0.0 || al <= 0.0 || be <= 0.0 {
        return Err(CellError::Num);
    }
    if cum {
        return num_val(reg_gamma_p(al, x / be));
    }
    if x == 0.0 {
        return if al <= 1.0 { Err(CellError::Num) } else { num_val(0.0) };
    }
    num_val(((al - 1.0) * x.ln() - x / be - al * be.ln() - ln_gamma(al)).exp())
}

pub(super) fn gamma_inv(a: &[Arg], _: C) -> R<Value> {
    let (p, al, be) = (num(a, 0)?, num(a, 1)?, num(a, 2)?);
    if !(0.0..1.0).contains(&p) || al <= 0.0 || be <= 0.0 {
        return Err(CellError::Num);
    }
    if p == 0.0 {
        return num_val(0.0);
    }
    num_val(be * gamma_quantile(al, p, 1.0 - p))
}

pub(super) fn gammaln(a: &[Arg], _: C) -> R<Value> {
    let x = num(a, 0)?;
    if x <= 0.0 {
        return Err(CellError::Num);
    }
    num_val(ln_gamma(x))
}

fn beta_bounds(a: &[Arg], i: usize) -> R<(f64, f64)> {
    let lo = if has(a, i) { num(a, i)? } else { 0.0 };
    let hi = if has(a, i + 1) { num(a, i + 1)? } else { 1.0 };
    if lo >= hi {
        return Err(CellError::Num);
    }
    Ok((lo, hi))
}

pub(super) fn beta_dist(a: &[Arg], _: C) -> R<Value> {
    let (x, al, be, cum) = (num(a, 0)?, num(a, 1)?, num(a, 2)?, boolean(a, 3)?);
    let (lo, hi) = beta_bounds(a, 4)?;
    if al <= 0.0 || be <= 0.0 || x < lo || x > hi {
        return Err(CellError::Num);
    }
    let z = (x - lo) / (hi - lo);
    if cum {
        return num_val(reg_inc_beta(z, al, be));
    }
    if (z == 0.0 && al <= 1.0) || (z == 1.0 && be <= 1.0) {
        return Err(CellError::Num);
    }
    let lp = if z == 0.0 || z == 1.0 {
        let base = if z == 0.0 { al } else { be };
        if base == 1.0 { -ln_beta(al, be) } else { f64::NEG_INFINITY }
    } else {
        (al - 1.0) * z.ln() + (be - 1.0) * (1.0 - z).ln() - ln_beta(al, be)
    };
    num_val(lp.exp() / (hi - lo))
}

pub(super) fn betadist_legacy(a: &[Arg], _: C) -> R<Value> {
    let (x, al, be) = (num(a, 0)?, num(a, 1)?, num(a, 2)?);
    let (lo, hi) = beta_bounds(a, 3)?;
    if al <= 0.0 || be <= 0.0 || x < lo || x > hi {
        return Err(CellError::Num);
    }
    num_val(reg_inc_beta((x - lo) / (hi - lo), al, be))
}

pub(super) fn beta_inv(a: &[Arg], _: C) -> R<Value> {
    let (p, al, be) = (num(a, 0)?, num(a, 1)?, num(a, 2)?);
    let (lo, hi) = beta_bounds(a, 3)?;
    // Excel: probability 0 and 1 are both #NUM!.
    if al <= 0.0 || be <= 0.0 || p <= 0.0 || p >= 1.0 {
        return Err(CellError::Num);
    }
    // Above the median, the lower-tail residual has no digits left near 1, so invert the upper tail
    // through 1 - I_x(a, b) = I_{1-x}(b, a), where 1 - p is exact.
    let z = if p > 0.5 { 1.0 - beta_lower_quantile(1.0 - p, be, al) } else { beta_lower_quantile(p, al, be) };
    num_val(lo + z * (hi - lo))
}

/// `x` with `I_x(a, b) = p` for `p <= 0.5`: bisection for a start, then Newton on the residual (the
/// beta density as the slope) kept inside the bracket, to a relative step near 1e-15. The prefactor
/// comes from [`beta_front`], so huge shapes keep their digits.
fn beta_lower_quantile(p: f64, a: f64, b: f64) -> f64 {
    let cdf = |x: f64| reg_inc_beta_split(x, 1.0 - x, a, b, beta_front(x, 1.0 - x, a, b));
    let mut x = invert(cdf, p, 0.0, 1.0, 1.0);
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..50 {
        if !(x > 0.0 && x < 1.0) {
            break;
        }
        let r = cdf(x) - p;
        if r == 0.0 || r.is_nan() {
            break;
        }
        if r < 0.0 {
            lo = x;
        } else {
            hi = x;
        }
        let density = beta_front(x, 1.0 - x, a, b) / (x * (1.0 - x));
        let mut next = x - r / density;
        if !(next.is_finite() && next > lo && next < hi) {
            next = 0.5 * (lo + hi);
        }
        let done = (next - x).abs() <= 1e-15 * x;
        x = next;
        if done {
            break;
        }
    }
    x
}

pub(super) fn lognorm_dist(a: &[Arg], _: C) -> R<Value> {
    let (x, m, sd) = (num(a, 0)?, num(a, 1)?, num(a, 2)?);
    let cum = if a.len() > 3 { boolean(a, 3)? } else { true };
    if x <= 0.0 || sd <= 0.0 {
        return Err(CellError::Num);
    }
    // Excel's density divides by 2 sd^2: a variance that underflows to zero or a subnormal is #DIV/0!.
    if !cum && sd * sd < f64::MIN_POSITIVE {
        return Err(CellError::Div0);
    }
    let z = (x.ln() - m) / sd;
    if cum {
        return num_val(norm_cdf(z));
    }
    // Excel's density divides by 2 sd^2 and squares z: a 2 sd^2 that overflows is #DIV/0!, a z^2
    // that overflows is #NUM!.
    if !(2.0 * sd * sd).is_finite() {
        return Err(CellError::Div0);
    }
    if !(z * z).is_finite() {
        return Err(CellError::Num);
    }
    // A vanishing exponential is a zero density, even where x * sd underflows to zero.
    let pdf = norm_pdf(z);
    if pdf == 0.0 {
        return num_val(0.0);
    }
    num_val(pdf / (x * sd))
}

pub(super) fn lognorm_inv(a: &[Arg], _: C) -> R<Value> {
    let (p, m, sd) = (num(a, 0)?, num(a, 1)?, num(a, 2)?);
    if !(p > 0.0 && p < 1.0) || sd <= 0.0 {
        return Err(CellError::Num);
    }
    num_val((m + sd * norm_inv(p)).exp())
}

pub(super) fn weibull_dist(a: &[Arg], _: C) -> R<Value> {
    let (x, al, be, cum) = (num(a, 0)?, num(a, 1)?, num(a, 2)?, boolean(a, 3)?);
    if x < 0.0 || al <= 0.0 || be <= 0.0 {
        return Err(CellError::Num);
    }
    if x == 0.0 {
        return num_val(0.0);
    }
    let t = (x / be).powf(al);
    // (x/beta)^alpha that overflows is #NUM!, even where the result would round to 0 or 1 (as Excel).
    if !t.is_finite() {
        return Err(CellError::Num);
    }
    num_val(if cum { -(-t).exp_m1() } else { al / be.powf(al) * x.powf(al - 1.0) * (-t).exp() })
}

pub(super) fn hypgeom_dist(a: &[Arg], _: C) -> R<Value> {
    let k = count(a, 0)?;
    let n = count(a, 1)?;
    let kk = count(a, 2)?;
    let nn = count(a, 3)?;
    let cum = if a.len() > 4 { boolean(a, 4)? } else { false };
    if n > nn || kk > nn {
        return Err(CellError::Num);
    }
    // A count the draw can't produce has density 0; its cumulative is 0 below the support and
    // 1 above it, as Excel.
    if k < (n - nn + kk).max(0.0) {
        return num_val(0.0);
    }
    if k > n.min(kk) {
        return num_val(if cum { 1.0 } else { 0.0 });
    }
    let pmf = |i: f64| (ln_comb(kk, i) + ln_comb(nn - kk, n - i) - ln_comb(nn, n)).exp();
    if !cum {
        return num_val(pmf(k));
    }
    let mut s = 0.0;
    let mut i = (n - nn + kk).max(0.0);
    if k - i > 1e6 || i + 1.0 == i {
        return Err(CellError::Num);
    }
    while i <= k {
        s += pmf(i);
        i += 1.0;
    }
    num_val(s.min(1.0))
}

pub(super) fn negbinom_dist(a: &[Arg], _: C) -> R<Value> {
    let f = num(a, 0)?.trunc();
    let s = num(a, 1)?.trunc();
    let p = num(a, 2)?;
    let cum = if a.len() > 3 { boolean(a, 3)? } else { false };
    // Excel: probability_s must lie strictly between 0 and 1.
    if f < 0.0 || s < 1.0 || p <= 0.0 || p >= 1.0 {
        return Err(CellError::Num);
    }
    if cum {
        return num_val(reg_inc_beta(p, s, f + 1.0));
    }
    num_val((ln_comb(f + s - 1.0, s - 1.0) + s * p.ln() + f * (1.0 - p).ln()).exp())
}

pub(super) fn confidence_norm(a: &[Arg], _: C) -> R<Value> {
    let (al, sd, n) = (num(a, 0)?, num(a, 1)?, num(a, 2)?.trunc());
    if !(al > 0.0 && al < 1.0) || sd <= 0.0 || n < 1.0 {
        return Err(CellError::Num);
    }
    num_val(norm_inv(1.0 - al / 2.0) * (sd / n.sqrt()))
}

pub(super) fn confidence_t(a: &[Arg], _: C) -> R<Value> {
    let (al, sd, n) = (num(a, 0)?, num(a, 1)?, num(a, 2)?.trunc());
    if !(al > 0.0 && al < 1.0) || sd <= 0.0 || n < 1.0 {
        return Err(CellError::Num);
    }
    if n == 1.0 {
        return Err(CellError::Div0);
    }
    num_val(t_inv_upper(al / 2.0, n - 1.0) * (sd / n.sqrt()))
}

pub(super) fn z_test(a: &[Arg], _: C) -> R<Value> {
    let v = arg_nums(a, 0)?;
    let x = num(a, 1)?;
    if v.is_empty() {
        return Err(CellError::NA);
    }
    // One number has no spread to test against, even with sigma given.
    if v.len() < 2 {
        return Err(CellError::Div0);
    }
    let sd = if has(a, 2) { num(a, 2)? } else { var_s(&v)?.sqrt() };
    if sd <= 0.0 {
        return Err(if has(a, 2) { CellError::Num } else { CellError::Div0 });
    }
    let z = (mean(&v)? - x) / (sd / (v.len() as f64).sqrt());
    num_val(1.0 - norm_cdf(z))
}

pub(super) fn fisher(a: &[Arg], _: C) -> R<Value> {
    let x = num(a, 0)?;
    if x <= -1.0 || x >= 1.0 {
        return Err(CellError::Num);
    }
    num_val(0.5 * ((1.0 + x) / (1.0 - x)).ln())
}

pub(super) fn gauss(a: &[Arg], _: C) -> R<Value> {
    let z = num(a, 0)?;
    // Φ(z) − 0.5 = erf(z/√2)/2, accurate near zero.
    num_val(0.5 * erf(z / std::f64::consts::SQRT_2))
}
