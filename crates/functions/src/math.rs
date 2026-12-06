//! Math & trigonometry functions, plus the criteria aggregates (SUMIF(S), COUNTIF(S),
//! AVERAGEIF(S), MAXIFS, MINIFS).

use std::f64::consts::PI;

use gridcraft_core::arith::flush_subnormal;
use gridcraft_core::{Array, CellError, Value};

use crate::criteria::Criterion;
use crate::util::{
    A, I32_SPAN, MAX_CELLS, R, S, array_val, as_array, check_size, excel_i32_digits, has, num, num_no_bool, num_val, numbers, opt_num,
    round_half_away, text, text_val, to_sig_digits,
};
use crate::{Arg, Ctx, FnSpec, VAR};

mod criteria;
mod matrix;
mod roman_base;

use criteria::{averageif, averageifs, countif, countifs, maxifs, minifs, sumif, sumifs};
use matrix::{mdeterm, minverse, mmult, munit};
use roman_base::{arabic, base, decimal, roman};

// ---------------------------------------------------------------------------------------------
// Lifting tables

const fn alt_table(first_crit: usize) -> [bool; 256] {
    // Criteria positions: first_crit, first_crit + 2, …
    let mut t = [false; 256];
    let mut i = first_crit;
    while i < 256 {
        t[i] = true;
        i += 2;
    }
    t
}
/// COUNTIFS(range, crit, range, crit, …)
static COUNTIFS_SCAL: [bool; 256] = alt_table(1);
/// SUMIFS(sum_range, range, crit, …)
static SUMIFS_SCAL: [bool; 256] = alt_table(2);
const IF2: &[bool] = &[false, true, false];

// ---------------------------------------------------------------------------------------------
// Small helpers

const TRIG_LIMIT: f64 = 134_217_728.0; // 2^27: Excel's argument limit for trig functions

fn unary(a: &[Arg], f: impl Fn(f64) -> R<f64>) -> R<Value> {
    num_val(f(num(a, 0)?)?)
}

fn trig_arg(x: f64) -> R<f64> {
    if x.abs() >= TRIG_LIMIT { Err(CellError::Num) } else { Ok(x) }
}

fn nonzero(x: f64) -> R<f64> {
    if x == 0.0 { Err(CellError::Div0) } else { Ok(x) }
}

/// Removes binary noise before ceil/floor (e.g. 2.0000000000000004 → 2).
fn clean(x: f64) -> f64 {
    to_sig_digits(x, 15)
}

fn digits_arg(a: &[Arg], i: usize) -> R<i32> {
    let d = excel_i32_digits(opt_num(a, i, 0.0)?);
    Ok(d.clamp(-400.0, 400.0) as i32)
}

/// 10^k correctly rounded (`powi` accumulates error at large k, so 1E300 / 10^300 would not be 1).
fn pow10(k: i32) -> f64 {
    format!("1e{k}").parse().unwrap_or(f64::INFINITY)
}

/// Rounds |x| scaled by 10^digits with `op` (ceil / floor), keeping sign.
fn round_dir(x: f64, digits: i32, up: bool) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let ax = clean(x.abs());
    let (scaled, f, neg) = if digits >= 0 {
        let f = pow10(digits);
        (ax * f, f, false)
    } else {
        let f = pow10(-digits);
        (ax / f, f, true)
    };
    if !scaled.is_finite() || scaled >= 1e17 {
        return x;
    }
    let s = clean(scaled);
    let r = if up { s.ceil() } else { s.floor() };
    // Toward zero, r == 0 with an infinite scale would be 0 * inf = NaN (#NUM!); the result is simply
    // zero. Away from zero the true result (10^309 or more) is not a number, so ROUNDUP stays #NUM!.
    let out = if !neg {
        clean(r / f)
    } else if r == 0.0 && !up {
        0.0
    } else {
        r * f
    };
    if x < 0.0 { -out } else { out }
}

// ---------------------------------------------------------------------------------------------
// Sums and products

fn sum(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    num_val(numbers(a)?.iter().sum())
}

/// PERCENTOF(data_subset, data_all) = SUM(data_subset) / SUM(data_all).
fn percentof(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let part = a.get(..1).ok_or(CellError::Value)?;
    let all = a.get(1..2).ok_or(CellError::Value)?;
    let (part, all): (f64, f64) = (numbers(part)?.iter().sum(), numbers(all)?.iter().sum());
    if all == 0.0 {
        return Err(CellError::Div0);
    }
    num_val(part / all)
}

fn sumsq(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // Excel returns 0 where the sum would be subnormal (`SUMSQ(1E-160)`), as for SUMPRODUCT.
    num_val(flush_subnormal(numbers(a)?.iter().map(|x| x * x).sum()))
}

fn product(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let v = numbers(a)?;
    if v.is_empty() {
        return Ok(Value::Number(0.0));
    }
    num_val(flush_subnormal(v.iter().product()))
}

/// SUMPRODUCT: non-numeric entries of arrays and ranges (including one-cell ranges) count as 0,
/// but a literal scalar argument holding text is `#VALUE!` (Microsoft 365 Excel:
/// `SUMPRODUCT(G30:G30,I30:I30)` with G30 = the text "4" is 0).
fn sumproduct(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    reject_empty_cell_refs(a)?;
    // A reference is an array even when it is one cell (`SUMPRODUCT(A1:A1,B1:B1)`), so text in it
    // counts as zero; only a literal scalar argument is `#VALUE!` when it is text.
    let arrays: Vec<_> = a.iter().map(|x| (as_array(&x.value), !x.from_ref && !matches!(x.value, Value::Array(_)))).collect();
    let Some((first, _)) = arrays.first() else { return Err(CellError::Value) };
    let (rows, cols) = (first.rows, first.cols);
    if arrays.iter().any(|(x, _)| x.rows != rows || x.cols != cols) {
        return Err(CellError::Value);
    }
    let mut total = 0.0;
    for i in 0..rows.saturating_mul(cols) {
        let mut p = 1.0;
        for (arr, scalar) in &arrays {
            match arr.data.get(i) {
                Some(Value::Number(n)) => p *= n,
                Some(Value::Error(e)) => return Err(*e),
                Some(Value::Text(_)) if *scalar => return Err(CellError::Value),
                _ => p = 0.0,
            }
        }
        total += p;
    }
    num_val(flush_subnormal(total))
}

/// SUMPRODUCT, SUMX2MY2 and SUMXMY2 are `#VALUE!` when an argument is a reference to one empty
/// cell (`SUMPRODUCT(D6)`, also through INDEX, OFFSET, IF or LET) or a reference of several areas
/// (`SUMPRODUCT((D6,D7))`), as Microsoft 365 Excel computes them. A blank range of several cells,
/// an expression over the empty cell (`D6*1`) or a cell holding `""` is not rejected.
fn reject_empty_cell_refs(a: &[Arg]) -> R<()> {
    if a.iter().any(|x| x.multi_area || (x.from_ref && x.value == Value::Empty)) {
        return Err(CellError::Value);
    }
    Ok(())
}

fn pair_sum(a: &[Arg], f: fn(f64, f64) -> f64) -> R<Value> {
    reject_empty_cell_refs(a)?;
    let x = as_array(&crate::util::arg(a, 0)?.value);
    let y = as_array(&crate::util::arg(a, 1)?.value);
    if x.data.len() != y.data.len() {
        return Err(CellError::NA);
    }
    let mut total = 0.0;
    let mut any = false;
    for (u, v) in x.data.iter().zip(y.data.iter()) {
        if let Value::Error(e) = u {
            return Err(*e);
        }
        if let Value::Error(e) = v {
            return Err(*e);
        }
        if let (Value::Number(p), Value::Number(q)) = (u, v) {
            total += f(*p, *q);
            any = true;
        }
    }
    if !any {
        return Err(CellError::Div0);
    }
    num_val(total)
}

fn sumx2my2(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    pair_sum(a, |x, y| x * x - y * y)
}
fn sumx2py2(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    pair_sum(a, |x, y| x * x + y * y)
}
fn sumxmy2(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    pair_sum(a, |x, y| (x - y) * (x - y))
}

// ---------------------------------------------------------------------------------------------
// Rounding

fn round(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let x = num(a, 0)?;
    // Excel gives 0 for any digits of magnitude 2^31-1 or more, either sign (measured).
    if opt_num(a, 1, 0.0)?.trunc().abs() >= I32_SPAN - 1.0 {
        return num_val(0.0);
    }
    num_val(round_half_away(x, digits_arg(a, 1)?))
}
fn roundup(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    num_val(round_dir(num(a, 0)?, digits_arg(a, 1)?, true))
}
fn rounddown(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    num_val(round_dir(num(a, 0)?, digits_arg(a, 1)?, false))
}
fn trunc(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    num_val(round_dir(num(a, 0)?, digits_arg(a, 1)?, false))
}
/// Rounds down the value taken to 15 significant digits, as Excel (`INT(3-2^-51)` is 3), so it
/// agrees with FLOOR.MATH. Near ±f64::MAX the rounding overflows; the input is whole there.
fn int_fn(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| {
        let c = clean(x);
        Ok(if c.is_finite() { c.floor() } else { x })
    })
}

/// MROUND (ECMA-376 Part 1, 18.17.7). Rule: the count `x / m` is computed in binary, rounded
/// to 14 decimal places, rounded half away from zero to a whole count, and the count is
/// multiplied by `m` with no further cleanup.
///
/// Why 14 places: the binary quotient of a decimal near-tie lands a unit or two in the last place
/// below the half, so the result depends on how far below the half Excel still treats as a tie.
/// Measured ties put that limit at an absolute distance on the count between 3.6e-15 (still a tie:
/// `3.15/0.1` = 31.499999999999996, `0.95/0.1` = 9.499999999999998, `1.15/0.1`) and 7.1e-15 (no
/// longer a tie: `6.05/0.1` = 60.49999999999999, `3.55/0.1`, `8.45/0.1`; and `2.505/0.01` =
/// 250.49999999999997 rounds down while `2.675/0.01` = 267.5 exactly rounds up). Rounding the
/// count to 14 decimal places is a tolerance of 5e-15 and fits every measured row; a significant-
/// digit cut cannot, because 16 digits keep 9.499999999999998 below the half and 15 digits lift
/// 60.49999999999999 to it. The product is left raw because Excel returns `12*0.1` =
/// 1.2000000000000002 for `MROUND(1.15,0.1)`.
fn mround(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (x, m) = (crate::util::num_no_bool(a, 0)?, num(a, 1)?);
    if m == 0.0 || x == 0.0 {
        return Ok(Value::Number(0.0));
    }
    if (x > 0.0) != (m > 0.0) {
        return Err(CellError::Num);
    }
    let count = x / m;
    // Correctly rounded decimal formatting gives the count at 14 decimal places. A whole count
    // (every one at 2^52 and beyond) is kept as is.
    let count = if count.fract() == 0.0 || !count.is_finite() { count } else { format!("{count:.14}").parse::<f64>().unwrap_or(count) };
    num_val(count.round() * m)
}

fn ceiling(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let x = num(a, 0)?;
    let s = num(a, 1)?;
    if x == 0.0 || s == 0.0 {
        return Ok(Value::Number(0.0));
    }
    if x > 0.0 && s < 0.0 {
        return Err(CellError::Num);
    }
    num_val(clean(clean(x / s).ceil() * s))
}

fn floor(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let x = num(a, 0)?;
    let s = num(a, 1)?;
    if s == 0.0 {
        return if x == 0.0 { Ok(Value::Number(0.0)) } else { Err(CellError::Div0) };
    }
    if x == 0.0 {
        return Ok(Value::Number(0.0));
    }
    if x > 0.0 && s < 0.0 {
        return Err(CellError::Num);
    }
    num_val(clean(clean(x / s).floor() * s))
}

/// CEILING.MATH / FLOOR.MATH / *.PRECISE: `up` picks the direction for positive numbers;
/// negative numbers round away from zero when `away`, toward zero otherwise.
fn ceil_floor_math(x: f64, s: f64, up: bool, away: bool) -> R<Value> {
    let s = s.abs();
    if s == 0.0 || x == 0.0 {
        return Ok(Value::Number(0.0));
    }
    let q = x / s;
    // A quotient below the smallest normal double counts as 0 (measured: CEILING.MATH(2.3E-308,3)
    // is 0, while CEILING.MATH(1E-300,3) is 3).
    if q.abs() < f64::MIN_POSITIVE {
        return Ok(Value::Number(0.0));
    }
    let q = clean(q);
    let r = if x >= 0.0 {
        if up { q.ceil() } else { q.floor() }
    } else if away {
        q.floor()
    } else {
        q.ceil()
    };
    num_val(clean(r * s))
}

fn ceiling_math(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let x = num(a, 0)?;
    let s = if has(a, 1) { num(a, 1)? } else { 1.0 };
    let mode = opt_num(a, 2, 0.0)?;
    ceil_floor_math(x, s, true, mode != 0.0)
}
fn floor_math(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let x = num(a, 0)?;
    let s = if has(a, 1) { num(a, 1)? } else { 1.0 };
    let mode = opt_num(a, 2, 0.0)?;
    // Negative numbers: mode 0 rounds away from zero (down), non-zero rounds toward zero.
    ceil_floor_math(x, s, false, mode == 0.0)
}
fn ceiling_precise(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let x = num(a, 0)?;
    let s = if has(a, 1) { num(a, 1)? } else { 1.0 };
    ceil_floor_math(x, s, true, false)
}
fn floor_precise(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let x = num(a, 0)?;
    let s = if has(a, 1) { num(a, 1)? } else { 1.0 };
    ceil_floor_math(x, s, false, true)
}

fn even_odd(x: f64, odd: bool) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    // Excel takes the ceiling of the stored value (EVEN(4+2^-50) is 6). From 2^53 up every
    // double is even and whole, so the 15-digit value is kept there as before.
    let ax = x.abs();
    let mut v = if ax < 9_007_199_254_740_992.0 { ax.ceil() } else { clean(ax).ceil() };
    if odd {
        if v % 2.0 == 0.0 {
            v += 1.0;
        }
    } else if v % 2.0 != 0.0 {
        v += 1.0;
    }
    sign * v
}
fn even(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(even_odd(x, false)))
}
fn odd(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(even_odd(x, true)))
}

// ---------------------------------------------------------------------------------------------
// Arithmetic

fn modulo(x: f64, d: f64) -> R<f64> {
    if d == 0.0 {
        return Err(CellError::Div0);
    }
    // Excel returns #NUM! once the quotient magnitude reaches 1.1259E12 (checked against Excel 16).
    if (x / d).abs() >= 1.1259e12 {
        return Err(CellError::Num);
    }
    // `%` is an exact remainder (truncated), so |r| < |d| even for tiny divisors.
    let r = x % d;
    // Keep the sign of the divisor and avoid returning |d| from rounding.
    let r = if r != 0.0 && (r < 0.0) != (d < 0.0) { r + d } else { r };
    if r.abs() >= d.abs() {
        return Ok(0.0);
    }
    Ok(clean(r))
}
fn mod_fn(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    num_val(modulo(num(a, 0)?, num(a, 1)?)?)
}
fn quotient(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (x, d) = (crate::util::num_no_bool(a, 0)?, crate::util::num_no_bool(a, 1)?);
    num_val(clean(x / nonzero(d)?).trunc())
}
fn abs(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(x.abs()))
}
fn sign(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| {
        Ok(if x > 0.0 {
            1.0
        } else if x < 0.0 {
            -1.0
        } else {
            0.0
        })
    })
}
fn sqrt(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| if x < 0.0 { Err(CellError::Num) } else { Ok(x.sqrt()) })
}
fn sqrtpi(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let x = crate::util::num_no_bool(a, 0)?;
    if x < 0.0 {
        return Err(CellError::Num);
    }
    num_val((x * PI).sqrt())
}

/// `x` raised to `y`, as Excel's `^` operator and POWER compute it.
///
/// A negative base with a fractional power is a real root when the power is the reciprocal of an
/// odd whole number: `(-8)^(1/3)` is -2 and `(-8)^(-1/5)` is about -0.66. Excel reads the
/// reciprocal at 15 significant digits (so `1/3` typed as 0.333333333333333 still counts) and
/// accepts odd numbers below 2147483647. Every other fractional power of a negative base is `#NUM!`.
///
/// A negative base raised to a whole power of magnitude 4294967295 (2^32 - 1) or more is `#NUM!`
/// as measured in Excel, even when the result would be exactly 1, -1 or 0.
pub fn power_of(x: f64, y: f64) -> R<f64> {
    if x == 0.0 {
        if y == 0.0 {
            return Err(CellError::Num);
        }
        if y < 0.0 {
            return Err(CellError::Div0);
        }
        return Ok(0.0);
    }
    if x < 0.0 && y.fract() == 0.0 && y.abs() >= 4_294_967_295.0 {
        return Err(CellError::Num);
    }
    if x < 0.0 && y.fract() != 0.0 {
        let n = crate::util::to_sig_digits(1.0 / y, 15);
        let odd = n.fract() == 0.0 && n.abs() < 2_147_483_647.0 && n.rem_euclid(2.0) == 1.0;
        if !odd {
            return Err(CellError::Num);
        }
        let r = -(-x).powf(y);
        return if r.is_finite() { Ok(flush_subnormal(r)) } else { Err(CellError::Num) };
    }
    // Half powers follow square-root rounding; other positive fractional powers use
    // the measured logarithm-exponential rounding. Keep integer powers on their existing path.
    let r = if x > 0.0 && y.fract() != 0.0 { if y == 0.5 { x.sqrt() } else { (y * x.ln()).exp() } } else { x.powf(y) };
    if r.is_finite() { Ok(flush_subnormal(r)) } else { Err(CellError::Num) }
}
fn power(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    num_val(power_of(num(a, 0)?, num(a, 1)?)?)
}
fn exp(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(x.exp()))
}
fn ln(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| if x <= 0.0 { Err(CellError::Num) } else { Ok(x.ln()) })
}
fn log10(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| if x <= 0.0 { Err(CellError::Num) } else { Ok(x.log10()) })
}
fn log(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let x = num(a, 0)?;
    let base = opt_num(a, 1, 10.0)?;
    if x <= 0.0 || base <= 0.0 {
        return Err(CellError::Num);
    }
    if base == 1.0 {
        return Err(CellError::Div0);
    }
    let r = if base == 10.0 {
        x.log10()
    } else if base == 2.0 {
        x.log2()
    } else {
        x.ln() / base.ln()
    };
    num_val(r)
}
fn pi(_a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    num_val(PI)
}
fn rand(_a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    num_val(c.random())
}
/// RANDBETWEEN, as measured in Excel: an omitted bound is `#N/A`, a logical `#VALUE!`; a bottom
/// above the top is `#NUM!`, and when no whole number lies between fractional bounds the result
/// is the bottom rounded up (`RANDBETWEEN(1.5,1.6)` is 2).
fn randbetween(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let bound = |i: usize| if has(a, i) { num_no_bool(a, i) } else { Err(CellError::NA) };
    let (bottom, top) = (bound(0)?, bound(1)?);
    if bottom > top {
        return Err(CellError::Num);
    }
    let lo = bottom.ceil();
    let hi = top.floor().max(lo);
    let r = c.random().clamp(0.0, 1.0);
    let v = (lo + (r * (hi - lo + 1.0)).floor()).min(hi);
    num_val(v)
}

// ---------------------------------------------------------------------------------------------
// Combinatorics

fn fact_of(n: f64) -> R<f64> {
    let n = n.trunc();
    if n < 0.0 {
        return Err(CellError::Num);
    }
    if n > 170.0 {
        return Err(CellError::Num);
    }
    let mut f = 1.0f64;
    let mut i = 2.0;
    while i <= n {
        f *= i;
        i += 1.0;
    }
    Ok(f)
}
fn fact(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let n = num(a, 0)?;
    // Excel refuses a negative number before truncating it (FACT(-0.5) is #NUM!).
    if n < 0.0 {
        return Err(CellError::Num);
    }
    num_val(fact_of(n)?)
}
fn factdouble(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // The domain check comes before truncation: FACTDOUBLE(-1.5) is #NUM!, FACTDOUBLE(-1) is 1.
    // A logical, typed or from a cell, is #VALUE! (numeric text still converts).
    if matches!(a.first().map(|x| &x.value), Some(Value::Bool(_))) {
        return Err(CellError::Value);
    }
    let x = num(a, 0)?;
    if x < -1.0 {
        return Err(CellError::Num);
    }
    let n = x.trunc();
    if n > 300.0 {
        return Err(CellError::Num);
    }
    let mut f = 1.0f64;
    let mut i = n;
    while i > 1.0 {
        f *= i;
        i -= 2.0;
    }
    num_val(f)
}

fn combin_of(n: f64, k: f64) -> R<f64> {
    let (n, k) = (n.trunc(), k.trunc());
    if n < 0.0 || k < 0.0 || k > n {
        return Err(CellError::Num);
    }
    let k = k.min(n - k);
    if k > 1e7 {
        let r = (crate::special::ln_gamma(n + 1.0) - crate::special::ln_gamma(k + 1.0) - crate::special::ln_gamma(n - k + 1.0)).exp();
        return if r.is_finite() { Ok(r) } else { Err(CellError::Num) };
    }
    let mut r = 1.0f64;
    let mut i = 1.0;
    while i <= k {
        let p = r * (n - k + i);
        if !p.is_finite() {
            // Near the top of the double range the product overflows before the division.
            return combin_divide_first(n, k);
        }
        r = p / i;
        i += 1.0;
    }
    Ok(if r < 9e15 { r.round() } else { r })
}

/// C(n, k) for results near the top of the double range: each step divides before it
/// multiplies, so no intermediate exceeds the result. It runs over the larger of k and n - k
/// (whose rounding matches Excel's last digit) when that is a bounded number of steps.
fn combin_divide_first(n: f64, k: f64) -> R<f64> {
    let steps = if n - k <= 1e7 { n - k } else { k };
    let mut r = 1.0f64;
    let mut i = 1.0;
    while i <= steps {
        r = r / i * (n - steps + i);
        if !r.is_finite() {
            return Err(CellError::Num);
        }
        i += 1.0;
    }
    Ok(r)
}
/// Excel's PERMUT, PERMUTATIONA, COMBIN and COMBINA refuse a (truncated) n of 2^31 - 1 or more
/// (measured: 1E9 works, 2^31 - 1 is #NUM!).
const PERMUT_N_LIMIT: f64 = 2_147_483_647.0;

/// The two arguments of COMBIN, COMBINA and PERMUT: a negative one is #NUM! before
/// truncation (measured: COMBIN(10,-0.5) and PERMUT(-1E-300,0) are #NUM!).
fn non_negative_pair(a: &[Arg]) -> R<(f64, f64)> {
    let (n, k) = (num(a, 0)?, num(a, 1)?);
    if n < 0.0 || k < 0.0 {
        return Err(CellError::Num);
    }
    Ok((n.trunc(), k.trunc()))
}

fn combin(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (n, k) = non_negative_pair(a)?;
    if n >= PERMUT_N_LIMIT {
        return Err(CellError::Num);
    }
    num_val(combin_of(n, k)?)
}
fn combina(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (n, k) = non_negative_pair(a)?;
    // Excel also refuses n + k above 2^31 - 1 (measured: COMBINA(10,2^31-11) is a number,
    // COMBINA(10,2^31-10) is #NUM!).
    if n >= PERMUT_N_LIMIT || n + k > PERMUT_N_LIMIT || n == 0.0 && k > 0.0 {
        return Err(CellError::Num);
    }
    if k == 0.0 {
        return Ok(Value::Number(1.0));
    }
    num_val(combin_of(n + k - 1.0, k)?)
}
fn permut(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (n, k) = non_negative_pair(a)?;
    if n >= PERMUT_N_LIMIT || k > n {
        return Err(CellError::Num);
    }
    let mut r = 1.0f64;
    let mut i = 0.0;
    while i < k {
        r *= n - i;
        if !r.is_finite() {
            return Err(CellError::Num);
        }
        i += 1.0;
    }
    num_val(r)
}
fn permutationa(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // Only the number is checked before truncation: PERMUTATIONA(10,-0.5) is 1 (measured).
    let n = num(a, 0)?;
    let k = num(a, 1)?.trunc();
    if n < 0.0 || k < 0.0 {
        return Err(CellError::Num);
    }
    let n = n.trunc();
    if n >= PERMUT_N_LIMIT {
        return Err(CellError::Num);
    }
    num_val(n.powf(k))
}

/// Operands of GCD and LCM: every direct value, array element and range cell must be a number
/// or text that reads as one; a logical or other text anywhere is #VALUE!. A blank cell inside a
/// multi-cell range counts as 0, but a lone reference to a blank cell (`A1` or `A1:A1`) gives no
/// operand; when such skipping leaves no operand at all, the result is #VALUE! (measured).
fn gcd_operands(a: &[Arg]) -> R<Vec<f64>> {
    let mut out = Vec::new();
    let mut skipped = false;
    for arg in a {
        match &arg.value {
            Value::Array(arr) => {
                if arg.from_ref && arr.data.len() == 1 && matches!(arr.data.first(), Some(Value::Empty)) {
                    skipped = true;
                    continue;
                }
                for v in arr.iter() {
                    out.push(gcd_operand(v)?);
                }
            }
            Value::Empty if arg.from_ref => skipped = true,
            Value::Empty if arg.blank_value => return Err(CellError::Value),
            Value::Empty => {}
            v => out.push(gcd_operand(v)?),
        }
    }
    if skipped && out.is_empty() {
        return Err(CellError::Value);
    }
    Ok(out)
}
fn gcd_operand(v: &Value) -> R<f64> {
    match v {
        Value::Number(n) => Ok(*n),
        Value::Empty => Ok(0.0),
        Value::Text(_) => v.to_number(),
        Value::Error(e) => Err(*e),
        Value::Bool(_) | Value::Array(_) => Err(CellError::Value),
    }
}

fn integer_args(a: &[Arg]) -> R<Vec<u64>> {
    let v = gcd_operands(a)?;
    v.iter()
        .map(|x| {
            let t = x.trunc();
            if !(0.0..=9.007_199_254_740_992e15).contains(x) { Err(CellError::Num) } else { Ok(t as u64) }
        })
        .collect()
}
fn gcd2(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}
fn gcd(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let v = integer_args(a)?;
    num_val(v.iter().fold(0u64, |acc, &x| gcd2(acc, x)) as f64)
}
fn lcm(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let v = integer_args(a)?;
    let mut acc = 1f64;
    for &x in &v {
        if x == 0 {
            return Ok(Value::Number(0.0));
        }
        let accu = acc as u64;
        let g = gcd2(accu, x);
        acc = acc / g as f64 * x as f64;
        if acc >= 9.007_199_254_740_992e15 {
            return Err(CellError::Num);
        }
    }
    num_val(acc)
}
fn multinomial(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // A text or logical value inside a range is #VALUE!, checked before any negative number's #NUM!.
    for x in a {
        if let Value::Array(arr) = &x.value {
            for v in &arr.data {
                match v {
                    Value::Error(e) => return Err(*e),
                    Value::Text(_) | Value::Bool(_) => return Err(CellError::Value),
                    _ => {}
                }
            }
        } else if matches!(x.value, Value::Bool(_)) {
            // A logical argument, given directly or through a single-cell reference, is #VALUE! too.
            return Err(CellError::Value);
        }
    }
    let mut v = Vec::new();
    for x in a {
        match &x.value {
            // A lone cell holding text converts like a number typed as an argument ("5" is 5, "" is #VALUE!).
            Value::Text(t) if x.from_ref => v.push(Value::Text(t.clone()).to_number()?),
            _ => v.extend(numbers(std::slice::from_ref(x))?),
        }
    }
    let mut total = 0.0;
    let mut r = 1.0f64;
    for x in v {
        // A negative number is #NUM! before truncation (MULTINOMIAL(-0.5) is #NUM!).
        if x < 0.0 {
            return Err(CellError::Num);
        }
        let k = x.trunc();
        total += k;
        // Excel forms (sum of the numbers)! first, so a sum above 170 overflows.
        if total > 170.0 {
            return Err(CellError::Num);
        }
        r *= combin_of(total, k)?;
        if !r.is_finite() {
            return Err(CellError::Num);
        }
    }
    num_val(r)
}

// ---------------------------------------------------------------------------------------------
// Trigonometry

fn sin(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(trig_arg(x)?.sin()))
}
fn cos(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(trig_arg(x)?.cos()))
}
fn tan(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(trig_arg(x)?.tan()))
}
fn asin(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| if x.abs() > 1.0 { Err(CellError::Num) } else { Ok(x.asin()) })
}
fn acos(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| if x.abs() > 1.0 { Err(CellError::Num) } else { Ok(x.acos()) })
}
fn atan(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(x.atan()))
}
fn atan2(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (x, y) = (num(a, 0)?, num(a, 1)?);
    if x == 0.0 && y == 0.0 {
        return Err(CellError::Div0);
    }
    // Excel forms the quotient y/x first: #NUM! when it overflows (underflow is fine).
    if x != 0.0 && !(y / x).is_finite() {
        return Err(CellError::Num);
    }
    num_val(y.atan2(x))
}
/// Excel builds SINH/COSH from `exp(|x|)`, so they are #NUM! as soon as that overflows
/// (|x| above ln of the largest double), even where the true result would still fit.
fn exp_overflows(x: f64) -> bool {
    x.abs().exp().is_infinite()
}
fn sinh(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| if exp_overflows(x) { Err(CellError::Num) } else { Ok(x.sinh()) })
}
fn cosh(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| if exp_overflows(x) { Err(CellError::Num) } else { Ok(x.cosh()) })
}
fn tanh(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(x.tanh()))
}
/// ASINH/ACOSH return #NUM! once `x * x` overflows (|x| above sqrt of the
/// largest double), as Excel does; below that the library result is kept.
fn hyp_arg(x: f64) -> R<f64> {
    if (x * x).is_finite() { Ok(x) } else { Err(CellError::Num) }
}
fn asinh(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(hyp_arg(x)?.asinh()))
}
fn acosh(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| if x < 1.0 { Err(CellError::Num) } else { Ok(hyp_arg(x)?.acosh()) })
}
fn atanh(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // Odd, symmetric form: `f64::atanh` loses accuracy for inputs close to -1.
    unary(a, |x| {
        let t = x.abs();
        if t >= 1.0 { Err(CellError::Num) } else { Ok((0.5 * (2.0 * t / (1.0 - t)).ln_1p()).copysign(x)) }
    })
}
fn cot(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(1.0 / nonzero(trig_arg(x)?)?.tan()))
}
fn coth(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(1.0 / nonzero(x)?.tanh()))
}
fn csc(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(1.0 / nonzero(trig_arg(x)?)?.sin()))
}
fn csch(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(flush_subnormal(1.0 / nonzero(x)?.sinh())))
}
fn sec(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(1.0 / trig_arg(x)?.cos()))
}
fn sech(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // Excel's cosh is infinite once `exp(|x|)` overflows, so SECH is exactly 0 there.
    unary(a, |x| if exp_overflows(x) { Ok(0.0) } else { Ok(flush_subnormal(1.0 / x.cosh())) })
}
fn acot(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(PI / 2.0 - x.atan()))
}
fn acoth(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| if x.abs() <= 1.0 { Err(CellError::Num) } else { Ok(0.5 * ((x + 1.0) / (x - 1.0)).ln()) })
}
fn degrees(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(x * (180.0 / PI)))
}
fn radians(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    unary(a, |x| Ok(x * (PI / 180.0)))
}

fn seriessum(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // A logical x, n or m (given directly or through a reference) is #VALUE!.
    let (x, n, m) = (crate::util::num_no_bool(a, 0)?, crate::util::num_no_bool(a, 1)?, crate::util::num_no_bool(a, 2)?);
    let coeffs = as_array(&crate::util::arg(a, 3)?.value);
    let mut total = 0.0;
    for (i, c) in coeffs.iter().enumerate() {
        let c = match c {
            Value::Number(v) => *v,
            Value::Error(e) => return Err(*e),
            _ => return Err(CellError::Value),
        };
        let p = n + i as f64 * m;
        // Zero raised to a negative power in a term is #NUM! here (not #DIV/0! as in POWER).
        if x == 0.0 && p < 0.0 {
            return Err(CellError::Num);
        }
        // A term with no real value (a negative x to a fractional power) adds nothing.
        if x < 0.0 && p.fract() != 0.0 {
            continue;
        }
        total += c * power_of(x, p)?;
    }
    num_val(total)
}

// ---------------------------------------------------------------------------------------------
// Registry

pub(crate) fn specs() -> Vec<FnSpec> {
    vec![
        f!("SUM", 1, VAR, MathTrig, A, "SUM(number1, [number2], ...)", "Adds all the numbers in the arguments.", sum),
        f!(
            "PERCENTOF",
            2,
            2,
            MathTrig,
            A,
            "PERCENTOF(data_subset, data_all)",
            "The sum of a subset as a fraction of the sum of all the values.",
            percentof
        ),
        f!("SUMSQ", 1, VAR, MathTrig, A, "SUMSQ(number1, [number2], ...)", "Adds the squares of the numbers.", sumsq),
        f!(
            "SUMPRODUCT",
            1,
            VAR,
            MathTrig,
            A,
            "SUMPRODUCT(array1, [array2], ...)",
            "Multiplies matching elements of equally sized arrays and adds the products.",
            sumproduct
        ),
        f!("SUMX2MY2", 2, 2, MathTrig, A, "SUMX2MY2(array_x, array_y)", "Sums the differences of squares of matching elements.", sumx2my2),
        f!("SUMX2PY2", 2, 2, MathTrig, A, "SUMX2PY2(array_x, array_y)", "Sums the sums of squares of matching elements.", sumx2py2),
        f!("SUMXMY2", 2, 2, MathTrig, A, "SUMXMY2(array_x, array_y)", "Sums the squared differences of matching elements.", sumxmy2),
        f!("PRODUCT", 1, VAR, MathTrig, A, "PRODUCT(number1, [number2], ...)", "Multiplies all the numbers in the arguments.", product),
        f!("ROUND", 2, 2, MathTrig, S, "ROUND(number, num_digits)", "Rounds a number to a given number of digits, halves away from zero.", round),
        f!("ROUNDUP", 2, 2, MathTrig, S, "ROUNDUP(number, num_digits)", "Rounds a number away from zero to a given number of digits.", roundup),
        f!("ROUNDDOWN", 2, 2, MathTrig, S, "ROUNDDOWN(number, num_digits)", "Rounds a number toward zero to a given number of digits.", rounddown),
        f!("MROUND", 2, 2, MathTrig, S, "MROUND(number, multiple)", "Rounds a number to the nearest multiple.", mround),
        f!("CEILING", 2, 2, Compatibility, S, "CEILING(number, significance)", "Rounds a number up to a multiple of significance.", ceiling),
        f!(
            "ECMA.CEILING",
            2,
            2,
            Compatibility,
            S,
            "ECMA.CEILING(number, significance)",
            "Rounds a number up to a multiple of significance.",
            ceiling
        ),
        f!(
            "CEILING.MATH",
            1,
            3,
            MathTrig,
            S,
            "CEILING.MATH(number, [significance], [mode])",
            "Rounds a number up to the nearest integer or multiple.",
            ceiling_math
        ),
        f!(
            "CEILING.PRECISE",
            1,
            2,
            MathTrig,
            S,
            "CEILING.PRECISE(number, [significance])",
            "Rounds a number toward positive infinity to a multiple.",
            ceiling_precise
        ),
        f!(
            "ISO.CEILING",
            1,
            2,
            MathTrig,
            S,
            "ISO.CEILING(number, [significance])",
            "Rounds a number toward positive infinity to a multiple.",
            ceiling_precise
        ),
        f!("FLOOR", 2, 2, Compatibility, S, "FLOOR(number, significance)", "Rounds a number down to a multiple of significance.", floor),
        f!(
            "FLOOR.MATH",
            1,
            3,
            MathTrig,
            S,
            "FLOOR.MATH(number, [significance], [mode])",
            "Rounds a number down to the nearest integer or multiple.",
            floor_math
        ),
        f!(
            "FLOOR.PRECISE",
            1,
            2,
            MathTrig,
            S,
            "FLOOR.PRECISE(number, [significance])",
            "Rounds a number toward negative infinity to a multiple.",
            floor_precise
        ),
        f!("INT", 1, 1, MathTrig, S, "INT(number)", "Rounds a number down to the nearest integer.", int_fn),
        f!("TRUNC", 1, 2, MathTrig, S, "TRUNC(number, [num_digits])", "Cuts off the fractional part of a number at the given digits.", trunc),
        f!("MOD", 2, 2, MathTrig, S, "MOD(number, divisor)", "Remainder of a division, with the sign of the divisor.", mod_fn),
        f!("QUOTIENT", 2, 2, MathTrig, S, "QUOTIENT(numerator, denominator)", "Integer part of a division.", quotient),
        f!("ABS", 1, 1, MathTrig, S, "ABS(number)", "Absolute value of a number.", abs),
        f!("SIGN", 1, 1, MathTrig, S, "SIGN(number)", "1 for positive, -1 for negative and 0 for zero.", sign),
        f!("SQRT", 1, 1, MathTrig, S, "SQRT(number)", "Positive square root.", sqrt),
        f!("SQRTPI", 1, 1, MathTrig, S, "SQRTPI(number)", "Square root of the number times pi.", sqrtpi),
        f!("POWER", 2, 2, MathTrig, S, "POWER(number, power)", "Raises a number to a power.", power),
        f!("EXP", 1, 1, MathTrig, S, "EXP(number)", "e raised to the given power.", exp),
        f!("LN", 1, 1, MathTrig, S, "LN(number)", "Natural logarithm.", ln),
        f!("LOG", 1, 2, MathTrig, S, "LOG(number, [base])", "Logarithm to the given base (10 by default).", log),
        f!("LOG10", 1, 1, MathTrig, S, "LOG10(number)", "Base-10 logarithm.", log10),
        f!("PI", 0, 0, MathTrig, S, "PI()", "The constant pi to 15 digits.", pi),
        f!(volatile; "RAND", 0, 0, MathTrig, S, "RAND()", "A random number between 0 and 1, recalculated every time.", rand),
        f!(volatile; "RANDBETWEEN", 2, 2, MathTrig, S, "RANDBETWEEN(bottom, top)", "A random integer between two bounds, inclusive.", randbetween),
        f!("FACT", 1, 1, MathTrig, S, "FACT(number)", "Factorial of a number.", fact),
        f!("FACTDOUBLE", 1, 1, MathTrig, S, "FACTDOUBLE(number)", "Double factorial of a number.", factdouble),
        f!("COMBIN", 2, 2, MathTrig, S, "COMBIN(number, number_chosen)", "Number of combinations without repetition.", combin),
        f!("COMBINA", 2, 2, MathTrig, S, "COMBINA(number, number_chosen)", "Number of combinations with repetition.", combina),
        f!("PERMUT", 2, 2, Statistical, S, "PERMUT(number, number_chosen)", "Number of ordered selections without repetition.", permut),
        f!(
            "PERMUTATIONA",
            2,
            2,
            Statistical,
            S,
            "PERMUTATIONA(number, number_chosen)",
            "Number of ordered selections with repetition.",
            permutationa
        ),
        f!("GCD", 1, VAR, MathTrig, A, "GCD(number1, [number2], ...)", "Greatest common divisor of integers.", gcd),
        f!("LCM", 1, VAR, MathTrig, A, "LCM(number1, [number2], ...)", "Least common multiple of integers.", lcm),
        f!("EVEN", 1, 1, MathTrig, S, "EVEN(number)", "Rounds away from zero to the nearest even integer.", even),
        f!("ODD", 1, 1, MathTrig, S, "ODD(number)", "Rounds away from zero to the nearest odd integer.", odd),
        f!("SIN", 1, 1, MathTrig, S, "SIN(number)", "Sine of an angle in radians.", sin),
        f!("COS", 1, 1, MathTrig, S, "COS(number)", "Cosine of an angle in radians.", cos),
        f!("TAN", 1, 1, MathTrig, S, "TAN(number)", "Tangent of an angle in radians.", tan),
        f!("ASIN", 1, 1, MathTrig, S, "ASIN(number)", "Arcsine in radians.", asin),
        f!("ACOS", 1, 1, MathTrig, S, "ACOS(number)", "Arccosine in radians.", acos),
        f!("ATAN", 1, 1, MathTrig, S, "ATAN(number)", "Arctangent in radians.", atan),
        f!("ATAN2", 2, 2, MathTrig, S, "ATAN2(x_num, y_num)", "Angle of the point (x, y) from the x-axis in radians.", atan2),
        f!("SINH", 1, 1, MathTrig, S, "SINH(number)", "Hyperbolic sine.", sinh),
        f!("COSH", 1, 1, MathTrig, S, "COSH(number)", "Hyperbolic cosine.", cosh),
        f!("TANH", 1, 1, MathTrig, S, "TANH(number)", "Hyperbolic tangent.", tanh),
        f!("ASINH", 1, 1, MathTrig, S, "ASINH(number)", "Inverse hyperbolic sine.", asinh),
        f!("ACOSH", 1, 1, MathTrig, S, "ACOSH(number)", "Inverse hyperbolic cosine.", acosh),
        f!("ATANH", 1, 1, MathTrig, S, "ATANH(number)", "Inverse hyperbolic tangent.", atanh),
        f!("COT", 1, 1, MathTrig, S, "COT(number)", "Cotangent of an angle in radians.", cot),
        f!("COTH", 1, 1, MathTrig, S, "COTH(number)", "Hyperbolic cotangent.", coth),
        f!("CSC", 1, 1, MathTrig, S, "CSC(number)", "Cosecant of an angle in radians.", csc),
        f!("CSCH", 1, 1, MathTrig, S, "CSCH(number)", "Hyperbolic cosecant.", csch),
        f!("SEC", 1, 1, MathTrig, S, "SEC(number)", "Secant of an angle in radians.", sec),
        f!("SECH", 1, 1, MathTrig, S, "SECH(number)", "Hyperbolic secant.", sech),
        f!("ACOT", 1, 1, MathTrig, S, "ACOT(number)", "Arccotangent in radians (0 to pi).", acot),
        f!("ACOTH", 1, 1, MathTrig, S, "ACOTH(number)", "Inverse hyperbolic cotangent.", acoth),
        f!("DEGREES", 1, 1, MathTrig, S, "DEGREES(angle)", "Converts radians to degrees.", degrees),
        f!("RADIANS", 1, 1, MathTrig, S, "RADIANS(angle)", "Converts degrees to radians.", radians),
        f!("ROMAN", 1, 2, MathTrig, S, "ROMAN(number, [form])", "Converts a number to Roman numerals in one of five styles.", roman),
        f!("ARABIC", 1, 1, MathTrig, S, "ARABIC(text)", "Converts Roman numerals to a number.", arabic),
        f!("BASE", 2, 3, MathTrig, S, "BASE(number, radix, [min_length])", "Writes a number in another base, padded with zeros.", base),
        f!("DECIMAL", 2, 2, MathTrig, S, "DECIMAL(text, radix)", "Reads text in a given base as a number.", decimal),
        f!("MMULT", 2, 2, MathTrig, A, "MMULT(array1, array2)", "Matrix product of two arrays.", mmult),
        f!("MDETERM", 1, 1, MathTrig, A, "MDETERM(array)", "Determinant of a square matrix.", mdeterm),
        f!("MINVERSE", 1, 1, MathTrig, A, "MINVERSE(array)", "Inverse of a square matrix.", minverse),
        f!("MUNIT", 1, 1, MathTrig, A, "MUNIT(dimension)", "Identity matrix of the given size.", munit),
        f!("SERIESSUM", 4, 4, MathTrig, &[true, true, true, false], "SERIESSUM(x, n, m, coefficients)", "Sum of a power series.", seriessum),
        f!(
            "MULTINOMIAL",
            1,
            VAR,
            MathTrig,
            A,
            "MULTINOMIAL(number1, [number2], ...)",
            "Ratio of the factorial of a sum to the product of factorials.",
            multinomial
        ),
        f!("SUMIF", 2, 3, MathTrig, IF2, "SUMIF(range, criteria, [sum_range])", "Adds the cells that meet a condition.", sumif),
        f!(
            "SUMIFS",
            3,
            VAR,
            MathTrig,
            &SUMIFS_SCAL,
            "SUMIFS(sum_range, criteria_range1, criteria1, ...)",
            "Adds the cells that meet every condition.",
            sumifs
        ),
        f!("COUNTIF", 2, 2, Statistical, NUM_RANGE_REV, "COUNTIF(range, criteria)", "Counts the cells that meet a condition.", countif),
        f!(
            "COUNTIFS",
            2,
            VAR,
            Statistical,
            &COUNTIFS_SCAL,
            "COUNTIFS(criteria_range1, criteria1, ...)",
            "Counts the cells that meet every condition.",
            countifs
        ),
        f!(
            "AVERAGEIF",
            2,
            3,
            Statistical,
            IF2,
            "AVERAGEIF(range, criteria, [average_range])",
            "Average of the cells that meet a condition.",
            averageif
        ),
        f!(
            "AVERAGEIFS",
            3,
            VAR,
            Statistical,
            &SUMIFS_SCAL,
            "AVERAGEIFS(average_range, criteria_range1, criteria1, ...)",
            "Average of the cells that meet every condition.",
            averageifs
        ),
        f!(
            "MAXIFS",
            3,
            VAR,
            Statistical,
            &SUMIFS_SCAL,
            "MAXIFS(max_range, criteria_range1, criteria1, ...)",
            "Largest value among cells that meet every condition.",
            maxifs
        ),
        f!(
            "MINIFS",
            3,
            VAR,
            Statistical,
            &SUMIFS_SCAL,
            "MINIFS(min_range, criteria_range1, criteria1, ...)",
            "Smallest value among cells that meet every condition.",
            minifs
        ),
    ]
}

const NUM_RANGE_REV: &[bool] = &[false, true];

#[cfg(test)]
mod tests;
