use super::{Arg, CellError, Ctx, R, Value, flatten, has, num, num_val, number_to_text, scalar, text, text_val};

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
    pub(super) fn div(self, o: Cx) -> R<Cx> {
        let d = o.re * o.re + o.im * o.im;
        if d == 0.0 {
            return Err(CellError::Num);
        }
        Ok(Cx::new((self.re * o.re + self.im * o.im) / d, (self.im * o.re - self.re * o.im) / d))
    }
    pub(super) fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }
    fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }
    pub(super) fn exp(self) -> Cx {
        let e = self.re.exp();
        Cx::new(e * self.im.cos(), e * self.im.sin())
    }
    pub(super) fn ln(self) -> R<Cx> {
        if self.re == 0.0 && self.im == 0.0 {
            return Err(CellError::Num);
        }
        Ok(Cx::new(self.abs().ln(), self.arg()))
    }
    pub(super) fn sin(self) -> Cx {
        Cx::new(self.re.sin() * self.im.cosh(), self.re.cos() * self.im.sinh())
    }
    pub(super) fn cos(self) -> Cx {
        Cx::new(self.re.cos() * self.im.cosh(), -self.re.sin() * self.im.sinh())
    }
    pub(super) fn sinh(self) -> Cx {
        Cx::new(self.re.sinh() * self.im.cos(), self.re.cosh() * self.im.sin())
    }
    pub(super) fn cosh(self) -> Cx {
        Cx::new(self.re.cosh() * self.im.cos(), self.re.sinh() * self.im.sin())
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

/// Parses a real number written in a complex string (no spaces, optional exponent).
fn parse_real(s: &str) -> Option<f64> {
    if s.is_empty() || s.contains(char::is_whitespace) {
        return None;
    }
    let ok = s.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'));
    if !ok {
        return None;
    }
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Parses "a+bi" forms. Returns the number and its suffix ('i', 'j' or none).
pub(super) fn parse_complex(s: &str) -> R<(Cx, Option<char>)> {
    if s.is_empty() {
        return Ok((Cx::new(0.0, 0.0), None));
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
    let re = if re_s.is_empty() { 0.0 } else { parse_real(re_s).ok_or(CellError::Num)? };
    let im = match im_s {
        "" | "+" => 1.0,
        "-" => -1.0,
        t => parse_real(t).ok_or(CellError::Num)?,
    };
    Ok((Cx::new(re, im), Some(sfx)))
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

fn merge_suffix(acc: Option<char>, s: Option<char>) -> R<Option<char>> {
    match (acc, s) {
        (Some(x), Some(y)) if x != y => Err(CellError::Value),
        (Some(x), _) => Ok(Some(x)),
        (None, y) => Ok(y),
    }
}

/// A real or imaginary part as text. Complex results write parts below 1E-9 in E notation
/// (`IMSQRT("-1E10")` is `6.1257422745431E-12+100000i`), unlike the `&` operator, which writes
/// fixed decimals down to 1E-15.
fn part_text(x: f64) -> String {
    if x != 0.0 && x.abs() < 1e-9 { gridcraft_core::number_to_short_text(x) } else { number_to_text(x) }
}

fn fmt_complex(z: Cx, suffix: char) -> R<Value> {
    if !z.re.is_finite() || !z.im.is_finite() {
        return Err(CellError::Num);
    }
    let re = clean(z.re);
    let im = clean(z.im);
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
    let re = num(a, 0)?;
    let im = num(a, 1)?;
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
    im_real_fn(a, |z| Ok(z.abs()))
}

pub(super) fn imreal(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    im_real_fn(a, |z| Ok(z.re))
}

pub(super) fn imaginary(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    im_real_fn(a, |z| Ok(z.im))
}

pub(super) fn imargument(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    im_real_fn(a, |z| if z.re == 0.0 && z.im == 0.0 { Err(CellError::Div0) } else { Ok(z.arg()) })
}

fn im_binary(a: &[Arg], f: fn(Cx, Cx) -> R<Cx>) -> R<Value> {
    let (x, s1) = cx_arg(a, 0)?;
    let (y, s2) = cx_arg(a, 1)?;
    let s = merge_suffix(s1, s2)?;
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
    let n = num(a, 1)?;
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
            sfx = merge_suffix(sfx, s)?;
            acc = f(acc, z);
        }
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
    fn polar_power_keeps_zero_base_rules() {
        let zero = Cx::new(0.0, 0.0);
        assert_eq!(zero.powf(2.0), Ok(zero));
        assert_eq!(zero.powf(0.5), Ok(zero));
        assert_eq!(zero.powf(0.0), Err(CellError::Num));
        assert_eq!(zero.powf(-2.0), Err(CellError::Num));
        assert_eq!(Cx::new(2.0, 3.0).powf(0.0), Ok(ONE));
    }
}
