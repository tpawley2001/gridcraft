use super::{Arg, CellError, Ctx, R, Value, flatten, has, num, num_val, scalar, text, text_val};

// ---------------------------------------------------------------------------------------------
// Complex numbers

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cx {
    pub(super) re: f64,
    pub(super) im: f64,
}

impl Cx {
    pub(super) fn new(re: f64, im: f64) -> Cx {
        Cx { re, im }
    }
    fn add(self, o: Cx) -> Cx {
        Cx::new(self.re + o.re, self.im + o.im)
    }
    fn sub(self, o: Cx) -> Cx {
        Cx::new(self.re - o.re, self.im - o.im)
    }
    fn mul(self, o: Cx) -> Cx {
        Cx::new(self.re * o.re - self.im * o.im, self.re * o.im + self.im * o.re)
    }
    /// Quotient by scaling with the ratio of the divisor's parts (Smith's method), so a tiny or huge
    /// divisor does not underflow or overflow through its squared magnitude. A result part that
    /// truly overflows is left infinite for the caller to report.
    pub(super) fn div(self, o: Cx) -> R<Cx> {
        if o.re == 0.0 && o.im == 0.0 {
            return Err(CellError::Num);
        }
        if o.re.abs() >= o.im.abs() {
            let r = o.im / o.re;
            let den = o.re + o.im * r;
            Ok(Cx::new((self.re + self.im * r) / den, (self.im - self.re * r) / den))
        } else {
            let r = o.re / o.im;
            let den = o.re * r + o.im;
            Ok(Cx::new((self.re * r + self.im) / den, (self.im * r - self.re) / den))
        }
    }
    pub(super) fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    /// |z| the way Excel's logarithm and square root form it: #NUM! when re^2 + im^2 overflows,
    /// |re| for a real number, otherwise sqrt(re^2 + im^2) in plain double precision (0 when the
    /// sum underflows).
    pub(super) fn plain_abs(self) -> R<f64> {
        let sum = self.re * self.re + self.im * self.im;
        if !sum.is_finite() {
            Err(CellError::Num)
        } else if self.im == 0.0 {
            Ok(self.re.abs())
        } else {
            Ok(sum.sqrt())
        }
    }
    fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }
    pub(super) fn exp(self) -> R<Cx> {
        let (sin, cos) = trig(self.im)?;
        let e = self.re.exp();
        Ok(Cx::new(e * cos, e * sin))
    }
    /// ln z. A purely real or purely imaginary number takes the absolute value of its non-zero
    /// part as the modulus, so |1e-300i| = 1e-300 even though the square underflows and
    /// |1e300| = 1e300 even though it overflows; when both parts are non-zero the modulus comes
    /// from re^2 + im^2, and a sum that overflows (1e200+1e200i) or falls below the smallest
    /// normal double (1e-160+1e-160i) is #NUM!. A modulus below the smallest normal double
    /// (0 or subnormal) is #NUM!. Inferred from measured Excel rows rather than documented.
    pub(super) fn ln(self) -> R<Cx> {
        let sum = self.re * self.re + self.im * self.im;
        let r = if self.im == 0.0 {
            self.re.abs()
        } else if self.re == 0.0 {
            self.im.abs()
        } else if sum.is_finite() && sum >= f64::MIN_POSITIVE {
            sum.sqrt()
        } else {
            return Err(CellError::Num);
        };
        if r < f64::MIN_POSITIVE {
            return Err(CellError::Num);
        }
        Ok(Cx::new(r.ln(), self.arg()))
    }
    pub(super) fn sin(self) -> R<Cx> {
        let (sin, cos) = trig(self.re)?;
        let (sinh, cosh) = hyp(self.im)?;
        Ok(Cx::new(sin * cosh, cos * sinh))
    }
    pub(super) fn cos(self) -> R<Cx> {
        let (sin, cos) = trig(self.re)?;
        let (sinh, cosh) = hyp(self.im)?;
        Ok(Cx::new(cos * cosh, -sin * sinh))
    }
    pub(super) fn sinh(self) -> R<Cx> {
        let (sinh, cosh) = hyp(self.re)?;
        let (sin, cos) = trig(self.im)?;
        Ok(Cx::new(sinh * cos, cosh * sin))
    }
    pub(super) fn cosh(self) -> R<Cx> {
        let (sinh, cosh) = hyp(self.re)?;
        let (sin, cos) = trig(self.im)?;
        Ok(Cx::new(cosh * cos, sinh * sin))
    }
    /// 1 / cos z, written with t = e^-|y| so a large imaginary part decays to 0 instead of
    /// overflowing: sec z = 2t(cos x (1 + t^2) + i sgn(y) sin x (1 - t^2)) / (4t^2 cos^2 x + (1 - t^2)^2).
    pub(super) fn sec(self) -> R<Cx> {
        let (t, m, sign) = decay(self.im);
        if t < f64::MIN_POSITIVE {
            // |sec z| is at most about 2e^-|y|, below the smallest normal double whatever x is.
            return Ok(Cx::new(0.0, 0.0));
        }
        let (sin, cos) = trig(self.re)?;
        let d = 4.0 * t * t * cos * cos + m * m;
        if d == 0.0 {
            return Err(CellError::Num);
        }
        Ok(Cx::new(2.0 * t * cos * (1.0 + t * t) / d, 2.0 * t * sign * sin * m / d))
    }
    /// 1 / sin z in the same decaying form as [`Cx::sec`].
    pub(super) fn csc(self) -> R<Cx> {
        let (t, m, sign) = decay(self.im);
        if t < f64::MIN_POSITIVE {
            return Ok(Cx::new(0.0, 0.0));
        }
        let (sin, cos) = trig(self.re)?;
        let d = 4.0 * t * t * sin * sin + m * m;
        if d == 0.0 {
            return Err(CellError::Num);
        }
        Ok(Cx::new(2.0 * t * sin * (1.0 + t * t) / d, -2.0 * t * sign * cos * m / d))
    }
    /// cos z / sin z = (sin x cos x - i sinh y cosh y) / (sin^2 x + sinh^2 y), scaled by 4t^2 so a
    /// large imaginary part tends to -i sgn(y). Excel gives 0 (not #NUM!) for a real part past the
    /// trig limit; that matches the double-angle form with both sin 2x and cos 2x read as 0.
    pub(super) fn cot(self) -> R<Cx> {
        if self.re.abs() >= TRIG_LIMIT {
            return Ok(Cx::new(0.0, -(2.0 * self.im).tanh()));
        }
        let (sin, cos) = trig(self.re)?;
        let (t, m, sign) = decay(self.im);
        let d = 4.0 * t * t * sin * sin + m * m;
        if d == 0.0 {
            return Err(CellError::Num);
        }
        Ok(Cx::new(4.0 * t * t * sin * cos / d, -sign * m * (1.0 + t * t) / d))
    }
    /// sin z / cos z. When cosh 2y overflows (large imaginary part) it switches to
    /// tan z = (sin 2x + i sinh 2y) / (cos 2x + cosh 2y) divided through by cosh 2y, which tends to
    /// i sgn(y); the plain quotient keeps full precision near the poles. With the real part past
    /// the trig limit as well, the bounded sin 2x and cos 2x vanish against cosh 2y and the
    /// result is i sgn(y) (measured: IMTAN("1E+200+1E+200i") = i).
    pub(super) fn tan(self) -> R<Cx> {
        if (2.0 * self.im).cosh().is_finite() {
            return self.sin()?.div(self.cos()?);
        }
        if self.re.abs() >= TRIG_LIMIT {
            return Ok(Cx::new(0.0, (2.0 * self.im).tanh()));
        }
        let (sin2, cos2) = power_sin_cos(2.0 * self.re, 0.0);
        let c = 1.0 / (2.0 * self.im).cosh();
        let d = 1.0 + cos2 * c;
        if d == 0.0 {
            return Err(CellError::Num);
        }
        Ok(Cx::new(sin2 * c / d, (2.0 * self.im).tanh() / d))
    }
    /// sech z = sec(iz), so the hyperbolic part decays and the trig limit applies to y.
    pub(super) fn sech(self) -> R<Cx> {
        Cx::new(-self.im, self.re).sec()
    }
    /// csch z = i csc(iz).
    pub(super) fn csch(self) -> R<Cx> {
        let w = Cx::new(-self.im, self.re).csc()?;
        Ok(Cx::new(-w.im, w.re))
    }
    fn powf(self, n: f64) -> R<Cx> {
        if self.re == 0.0 && self.im == 0.0 {
            return if n > 0.0 { Ok(Cx::new(0.0, 0.0)) } else { Err(CellError::Num) };
        }
        let r = self.abs().powf(n);
        let arg = self.arg();
        let t = arg * n;
        // Carry the product rounding into reduction before evaluating the kernels.
        let t_tail = arg.mul_add(n, -t);
        let (sin, cos) = power_sin_cos(t, t_tail);
        Ok(Cx::new(r * cos, r * sin))
    }
}

/// Reduce power angles using pi/2 rounded to a 64-bit significand, matching the
/// polar residual convention used by IMSQRT. Its exact split is FRAC_PI_2 + 565*2^-63
/// (the rounded significand is 0xc90fdaa22168c235). Keep the tail separate so it
/// survives cancellation near an axis. Quadrant reconstruction follows the addition
/// identities https://dlmf.nist.gov/4.21.E2 and https://dlmf.nist.gov/4.21.E3.
fn power_sin_cos(angle: f64, angle_tail: f64) -> (f64, f64) {
    let quarter_turns = (angle / std::f64::consts::FRAC_PI_2).round();
    // Beyond consecutive binary64 integers, leave full argument reduction to libm.
    if !quarter_turns.is_finite() || quarter_turns.abs() >= 4_503_599_627_370_496.0 {
        return angle.sin_cos();
    }
    let tail = 565.0 * 2.0_f64.powi(-63);
    let reduced = ((-quarter_turns).mul_add(std::f64::consts::FRAC_PI_2, angle) + angle_tail) - quarter_turns * tail;
    let (sin, cos) = reduced.sin_cos();
    match (quarter_turns as i64).rem_euclid(4) {
        0 => (sin, cos),
        1 => (cos, -sin),
        2 => (-sin, -cos),
        _ => (-cos, sin),
    }
}

pub(super) const ONE: Cx = Cx { re: 1.0, im: 0.0 };

/// Excel's SIN and COS refuse |x| >= 2^27; the complex functions take the same limit for the sine
/// and cosine of a real quantity.
const TRIG_LIMIT: f64 = 134_217_728.0;

/// (sin x, cos x), or #NUM! past the trig limit.
fn trig(x: f64) -> R<(f64, f64)> {
    if x.abs() < TRIG_LIMIT { Ok(power_sin_cos(x, 0.0)) } else { Err(CellError::Num) }
}

/// (sinh y, cosh y), or #NUM! when e^|y| overflows (|y| above about 709.78), even where sinh
/// itself would still fit a double: Excel forms both from e^|y|.
fn hyp(y: f64) -> R<(f64, f64)> {
    if y.abs().exp().is_finite() { Ok((y.sinh(), y.cosh())) } else { Err(CellError::Num) }
}

/// (e^-|y|, 1 - e^-2|y|, sign of y) for the decaying reciprocal forms.
fn decay(y: f64) -> (f64, f64, f64) {
    let a = y.abs();
    ((-a).exp(), -(-2.0 * a).exp_m1(), if y < 0.0 { -1.0 } else { 1.0 })
}

/// Parses a real number written in a complex string (no spaces, optional exponent). A nonzero
/// value below 1E-308 in magnitude (deep in the subnormal range) is refused, as Excel does
/// (measured: "1E-310" refused, "1E-308" accepted), and so is one above Excel's largest number,
/// 9.99999999999999E+307 (measured: "1E+308" refused).
fn parse_real(s: &str) -> Option<f64> {
    if s.is_empty() || s.contains(char::is_whitespace) {
        return None;
    }
    let ok = s.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'));
    if !ok {
        return None;
    }
    truncate_digits(s).parse::<f64>().ok().filter(|v| v.abs() <= MAX_PART && (*v == 0.0 || v.abs() >= 1e-308))
}

/// Excel's largest number.
const MAX_PART: f64 = 9.999_999_999_999_99e307;

/// Like Excel's number entry, keeps only the first 15 significant digits of the mantissa and
/// writes the rest as zeros: "1.23456789012345678" reads as 1.23456789012345.
fn truncate_digits(s: &str) -> String {
    let mut seen = 0;
    let mut in_exponent = false;
    s.chars()
        .map(|c| {
            if matches!(c, 'e' | 'E') {
                in_exponent = true;
            }
            if in_exponent || !c.is_ascii_digit() || (seen == 0 && c == '0') {
                return c;
            }
            seen += 1;
            if seen > 15 { '0' } else { c }
        })
        .collect()
}

/// Parses "a+bi" forms. Returns the number and its suffix ('i', 'j' or none).
/// Spaces around the number are ignored; spaces inside it are an error.
pub(super) fn parse_complex(s: &str) -> R<(Cx, Option<char>)> {
    let s = s.trim_matches(' ');
    if s.is_empty() {
        return Err(CellError::Num);
    }
    let suffix = match s.chars().last() {
        Some(c @ ('i' | 'j')) => Some(c),
        _ => None,
    };
    let Some(sfx) = suffix else {
        return parse_real(s).map(|r| (Cx::new(r, 0.0), None)).ok_or(CellError::Num);
    };
    let body = &s[..s.len() - 1];
    // Split at the last sign that is not at the start and not part of an exponent.
    let bytes = body.as_bytes();
    let mut split = None;
    for i in (1..bytes.len()).rev() {
        let c = bytes.get(i).copied().unwrap_or(0);
        let prev = bytes.get(i - 1).copied().unwrap_or(0);
        if (c == b'+' || c == b'-') && prev != b'e' && prev != b'E' {
            split = Some(i);
            break;
        }
    }
    let (re_s, im_s) = match split {
        Some(i) => (&body[..i], &body[i..]),
        None => ("", body),
    };
    if let Some(i) = split.filter(|&i| i >= 2 && matches!(bytes.get(i - 1), Some(b'+' | b'-'))) {
        return double_sign(body, i).map(|z| (z, Some(sfx))).ok_or(CellError::Num);
    }
    let re = if re_s.is_empty() { 0.0 } else { parse_real(re_s).ok_or(CellError::Num)? };
    let im = match im_s {
        "" | "+" => 1.0,
        "-" => -1.0,
        t => parse_real(t).ok_or(CellError::Num)?,
    };
    Ok((Cx::new(re, im), Some(sfx)))
}

/// "a+-bi": a real part, then two signs (at `i - 1` and `i`) whose product signs the imaginary
/// digits that follow, as Excel reads it ("1+-1i" = 1-i, "1--1i" = 1+i). The digits must be
/// written ("1+-i" is refused) and the real part must be there ("+-1i" is refused). A space
/// between the real part and the first sign, or after the second sign, is accepted
/// (measured: "1 +-1i" and "1+- 1i").
fn double_sign(body: &str, i: usize) -> Option<Cx> {
    let sign = |c: Option<&str>| match c {
        Some("-") => -1.0,
        _ => 1.0,
    };
    let re_s = body.get(..i - 1)?.trim_end_matches(' ');
    let digits = body.get(i + 1..)?.trim_start_matches(' ');
    if re_s.is_empty() || !digits.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return None;
    }
    let re = parse_real(re_s)?;
    let im = parse_real(digits)? * sign(body.get(i - 1..i)) * sign(body.get(i..i + 1));
    Some(Cx::new(re, im + 0.0))
}

fn cx_of(v: &Value) -> R<(Cx, Option<char>)> {
    match v {
        Value::Number(n) => Ok((Cx::new(*n, 0.0), None)),
        Value::Empty => Ok((Cx::new(0.0, 0.0), None)),
        Value::Bool(_) => Err(CellError::Value),
        Value::Error(e) => Err(*e),
        Value::Text(t) => parse_complex(t),
        Value::Array(a) => cx_of(a.data.first().unwrap_or(&Value::Empty)),
    }
}

fn cx_arg(a: &[Arg], i: usize) -> R<(Cx, Option<char>)> {
    cx_of(&a.get(i).map(scalar).unwrap_or(Value::Empty))
}

/// Combines argument suffixes; mixing "i" and "j" is `mixed`: #NUM! for the two-argument
/// functions (measured for IMSUB), #VALUE! for the IMSUM/IMPRODUCT lists.
fn merge_suffix(acc: Option<char>, s: Option<char>, mixed: CellError) -> R<Option<char>> {
    match (acc, s) {
        (Some(x), Some(y)) if x != y => Err(mixed),
        (Some(x), _) => Ok(Some(x)),
        (None, y) => Ok(y),
    }
}

/// A real or imaginary part as text, at 15 significant digits. A part whose positional decimal
/// needs at most 21 characters (sign not counted) is written that way: `100000000000000000000`,
/// `0.000000000000001`, `0.0000602887066915739`. Longer ones use E notation:
/// `IMSQRT("-1E10")` is `6.1257422745431E-12+100000i`.
fn part_text(x: f64) -> String {
    if x == 0.0 || !x.is_finite() {
        return "0".into();
    }
    let sci = format!("{:.14e}", x.abs());
    let (mant, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let mag: i32 = exp.parse().unwrap_or(0);
    let digits: String = mant.chars().filter(char::is_ascii_digit).collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let n = digits.len() as i32;
    let sign = if x < 0.0 { "-" } else { "" };
    let positional_len = if mag >= 0 { (mag + 1).max(n) + i32::from(n > mag + 1) } else { 1 - mag + n };
    if positional_len <= 21 {
        let body = if mag >= 0 {
            let int_len = (mag + 1) as usize;
            match digits.split_at_checked(int_len) {
                Some((int, frac)) if !frac.is_empty() => format!("{int}.{frac}"),
                _ => format!("{digits}{}", "0".repeat(int_len.saturating_sub(digits.len()))),
            }
        } else {
            format!("0.{}{digits}", "0".repeat((-mag - 1) as usize))
        };
        return format!("{sign}{body}");
    }
    let (lead, rest) = digits.split_at_checked(1).unwrap_or((digits, ""));
    let frac = if rest.is_empty() { String::new() } else { format!(".{rest}") };
    let esign = if mag < 0 { '-' } else { '+' };
    format!("{sign}{lead}{frac}E{esign}{:02}", mag.abs())
}

fn fmt_complex(z: Cx, suffix: char) -> R<Value> {
    if !z.re.is_finite() || !z.im.is_finite() {
        return Err(CellError::Num);
    }
    // Excel holds no subnormal results: they read as 0.
    let flush = |x: f64| if x.abs() < f64::MIN_POSITIVE { 0.0 } else { x };
    let re = clean(flush(z.re));
    let im = clean(flush(z.im));
    let mut s = String::new();
    if im == 0.0 {
        s.push_str(&part_text(re));
        return text_val(s);
    }
    if re != 0.0 {
        s.push_str(&part_text(re));
        if im > 0.0 {
            s.push('+');
        }
    }
    if im == -1.0 {
        s.push('-');
    } else if im != 1.0 {
        s.push_str(&part_text(im));
    }
    s.push(suffix);
    text_val(s)
}

/// Rounds to 15 significant digits so values like 0.999999999999999999 print as 1.
fn clean(x: f64) -> f64 {
    let s = format!("{:.14e}", x);
    s.parse().unwrap_or(x)
}

pub(super) fn complex(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // A logical coefficient is refused; numeric text still converts.
    let re = super::num_no_logical(a, 0)?;
    let im = super::num_no_logical(a, 1)?;
    let sfx = if has(a, 2) { text(a, 2)? } else { "i".into() };
    let sfx = match sfx.as_str() {
        "i" | "" => 'i',
        "j" => 'j',
        _ => return Err(CellError::Value),
    };
    fmt_complex(Cx::new(re, im), sfx)
}

pub(super) fn im_unary(a: &[Arg], f: fn(Cx) -> R<Cx>) -> R<Value> {
    let (z, s) = cx_arg(a, 0)?;
    fmt_complex(f(z)?, s.unwrap_or('i'))
}

fn im_real_fn(a: &[Arg], f: fn(Cx) -> R<f64>) -> R<Value> {
    let (z, _) = cx_arg(a, 0)?;
    num_val(f(z)?)
}

pub(super) fn imabs(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    // Scaled, so a modulus up to the largest double is a value (measured: IMABS("1E+300+1E+300i")).
    im_real_fn(a, |z| Ok(z.abs()))
}

pub(super) fn imreal(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    im_real_fn(a, |z| Ok(z.re))
}

pub(super) fn imaginary(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    im_real_fn(a, |z| Ok(z.im))
}

pub(super) fn imargument(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    im_real_fn(a, |z| if z.re == 0.0 && z.im == 0.0 { Err(CellError::Div0) } else { Ok(Cx { im: z.im + 0.0, ..z }.arg()) })
}

fn im_binary(a: &[Arg], f: fn(Cx, Cx) -> R<Cx>) -> R<Value> {
    let (x, s1) = cx_arg(a, 0)?;
    let (y, s2) = cx_arg(a, 1)?;
    let s = merge_suffix(s1, s2, CellError::Num)?;
    fmt_complex(f(x, y)?, s.unwrap_or('i'))
}

pub(super) fn imdiv(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    im_binary(a, Cx::div)
}

pub(super) fn imsub(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    im_binary(a, |x, y| Ok(x.sub(y)))
}

pub(super) fn impower(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (z, s) = cx_arg(a, 0)?;
    // A logical power is #VALUE! (measured: IMPOWER("1+i",TRUE)); numeric text is accepted.
    if matches!(a.get(1).map(|x| &x.value), Some(Value::Bool(_))) {
        return Err(CellError::Value);
    }
    let n = num(a, 1)?;
    // Excel squares the modulus unless the number lies on the positive real or the imaginary
    // axis: IMPOWER("-1E+300",1) and IMPOWER("1E+200+1E+200i",1) are #NUM!, while "1E+155" and
    // "1E+300i" are values (measured).
    let on_axis = z.re == 0.0 || (z.im == 0.0 && z.re > 0.0);
    if !on_axis && !(z.re * z.re + z.im * z.im).is_finite() {
        return Err(CellError::Num);
    }
    let r = z.powf(n)?;
    fmt_complex(r, s.unwrap_or('i'))
}

fn im_fold(a: &[Arg], init: Cx, f: fn(Cx, Cx) -> Cx) -> R<Value> {
    let mut acc = init;
    let mut sfx = None;
    for arg in a {
        let direct = !matches!(arg.value, Value::Array(_));
        for v in flatten(std::slice::from_ref(arg)) {
            if matches!(v, Value::Empty) && !direct {
                continue;
            }
            let (z, s) = cx_of(&v)?;
            sfx = merge_suffix(sfx, s, CellError::Value)?;
            acc = f(acc, z);
        }
    }
    // A sum or product part beyond the double range is #VALUE! here (IMDIV and the others give #NUM!).
    if !acc.re.is_finite() || !acc.im.is_finite() {
        return Err(CellError::Value);
    }
    fmt_complex(acc, sfx.unwrap_or('i'))
}

pub(super) fn imsum(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    im_fold(a, Cx::new(0.0, 0.0), Cx::add)
}

pub(super) fn improduct(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    im_fold(a, ONE, Cx::mul)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polar_power_residual_scales_and_conjugates() {
        let unit = Cx::new(0.0, 1.0).powf(2.0).unwrap();
        let scaled = Cx::new(0.0, 3.0).powf(2.0).unwrap();
        let conjugate = Cx::new(0.0, -1.0).powf(2.0).unwrap();
        assert!(unit.im > 0.0);
        assert_eq!(scaled.im, 9.0 * unit.im);
        assert_eq!(conjugate.re, unit.re);
        assert_eq!(conjugate.im, -unit.im);
        let reciprocal = Cx::new(0.0, 1.0).powf(-2.0).unwrap();
        assert_eq!(reciprocal, conjugate);
        // A fractional exponent reaches the same polar angle by a different route.
        let fractional = Cx::new(-1.0, 0.0).powf(0.5).unwrap();
        assert!(fractional.re > 0.0);
        assert_eq!(fractional.re * 2.0, unit.im);
    }

    #[test]
    fn second_sign_multiplies_into_imaginary_part() {
        let im = |t: &str| parse_complex(t).map(|(z, _)| z.im);
        assert_eq!(im("1+-1i"), Ok(-1.0));
        assert_eq!(im("1--2j"), Ok(2.0));
        assert_eq!(im("1 +-1i"), Ok(-1.0));
        for bad in ["1+-i", "1+--1i", "+-1i", "-+1i", "1+-1", "1+- i", "1+-.i", "1E+308", "1+1E+308i"] {
            assert_eq!(parse_complex(bad), Err(CellError::Num), "{bad}");
        }
    }

    #[test]
    fn polar_power_keeps_zero_base_rules() {
        let zero = Cx::new(0.0, 0.0);
        assert_eq!(zero.powf(2.0), Ok(zero));
        assert_eq!(zero.powf(0.5), Ok(zero));
        assert_eq!(zero.powf(0.0), Err(CellError::Num));
        assert_eq!(zero.powf(-2.0), Err(CellError::Num));
        assert_eq!(Cx::new(2.0, 3.0).powf(0.0), Ok(ONE));
    }
}
