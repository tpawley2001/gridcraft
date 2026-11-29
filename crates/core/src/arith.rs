//! Excel's snap to zero. An addition of two numbers of opposite sign that cancels to less than
//! 2^-49 of the left operand's binade gives exactly 0 rather than the rounding residue
//! (`=0.1+0.2-0.3` is 0). Excel does this only for the last step of a formula, of `SUM`, and of a
//! defined name's or a LAMBDA's body; the callers decide where it applies.

/// `x` with its mantissa bits cleared: the power of two at the bottom of `x`'s binade, with `x`'s
/// sign. 0 for zero, subnormal and non-finite `x`.
fn binade(x: f64) -> f64 {
    if x.is_normal() { f64::from_bits(x.to_bits() & 0xFFF0_0000_0000_0000) } else { 0.0 }
}

/// 2^-49.
const SNAP_SCALE: f64 = 1.0 / 562_949_953_421_312.0;

/// `x + y`, or exactly 0 when `x` and `y` are non-zero, of opposite sign, and the sum is smaller
/// than `x`'s binade times 2^-49. `x - y` is `snap_add(x, -y)`.
pub fn snap_add(x: f64, y: f64) -> f64 {
    let s = x + y;
    let opposite = (x > 0.0 && y < 0.0) || (x < 0.0 && y > 0.0);
    if opposite && s.abs() < binade(x).abs() * SNAP_SCALE { 0.0 } else { s }
}

/// A sum added left to right from `0.0` that remembers its last addition, so the result can snap
/// as `SUM`'s does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RunningSum {
    /// The plain IEEE total so far.
    pub sum: f64,
    /// The total before the last addition.
    pub before: f64,
    /// The number the last addition added.
    pub last: f64,
}

impl RunningSum {
    pub fn add(&mut self, n: f64) {
        self.before = self.sum;
        self.last = n;
        self.sum += n;
    }

    /// The total with its last addition snapped.
    pub fn snapped(&self) -> f64 {
        snap_add(self.before, self.last)
    }
}

/// `values` added left to right from `0.0`, the last addition snapped, as `SUM` adds its numbers.
pub fn sum_snapped(values: &[f64]) -> f64 {
    let mut s = RunningSum::default();
    for &v in values {
        s.add(v);
    }
    s.snapped()
}

/// `x`, or plain 0 when it is smaller in size than the smallest normal double
/// (2.2250738585072014E-308). Excel holds such results as 0: the product, quotient and power
/// operators, PRODUCT, CSCH and SECH flush what they give, and so does a finished cell value.
/// Addition, subtraction, SUM and EXP keep their subnormal intermediates.
pub fn flush_subnormal(x: f64) -> f64 {
    if x.abs() < f64::MIN_POSITIVE { 0.0 } else { x }
}

#[cfg(test)]
mod tests {
    use super::{flush_subnormal, snap_add, sum_snapped};

    const EPS: f64 = f64::EPSILON;

    #[test]
    fn cancellation_below_the_left_binade_threshold_snaps() {
        for k in 1..=7 {
            let y = 1.0 + f64::from(k) * EPS;
            assert_eq!(snap_add(1.0, -y).to_bits(), 0.0f64.to_bits(), "k={k}");
            assert_eq!(snap_add(y, -1.0).to_bits(), 0.0f64.to_bits(), "k={k}");
        }
        let y = 1.0 + 8.0 * EPS;
        assert!(snap_add(1.0, -y) < 0.0);
        assert!(snap_add(y, -1.0) > 0.0);
    }

    #[test]
    fn the_left_operand_sets_the_threshold() {
        let (hi, lo) = (0.5 + EPS, 0.5 - EPS);
        assert_eq!(snap_add(hi, -lo), 0.0);
        assert!(snap_add(lo, -hi) < 0.0);
    }

    #[test]
    fn same_signs_zero_subnormal_and_infinite_operands_never_snap() {
        assert!(snap_add(1.0, 2.0 * EPS) > 1.0);
        let tiny = f64::MIN_POSITIVE / 4.0;
        assert!(snap_add(tiny, -tiny / 2.0) > 0.0);
        assert_eq!(snap_add(0.0, -1e-300), -1e-300);
        assert_eq!(snap_add(1e-300, 0.0), 1e-300);
        assert!(snap_add(f64::INFINITY, -1.0).is_infinite());
        assert!(snap_add(-1.0, f64::INFINITY).is_infinite());
        assert!(snap_add(f64::NAN, -1.0).is_nan());
    }

    #[test]
    fn only_the_last_addition_of_a_sum_snaps() {
        assert_eq!(sum_snapped(&[0.1, 0.2, -0.3]), 0.0);
        assert!(sum_snapped(&[0.1, 0.2, -0.3, 0.0]) > 0.0);
        assert_eq!(sum_snapped(&[1.0, -(1.0 + EPS)]), 0.0);
        assert!(sum_snapped(&[1.0, -(1.0 + EPS), 0.0]) < 0.0);
        assert_eq!(sum_snapped(&[]), 0.0);
        assert_eq!(sum_snapped(&[2.5]), 2.5);
    }
}
