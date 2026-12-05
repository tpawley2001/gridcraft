use super::day_count::{
    actual_year_len, basis_arg, basis_strict, coup_daybs, coup_days, coupons, date, date_s, day_count, days360_us_written, freq_arg, freq_s, num_s,
    shift_months, year_basis, year_frac, ymd,
};
use super::{Arg, CellError, Ctx, DateSystem, R, Value, days_in_month, has, num, num_val, opt_bool};

// ---------------------------------------------------------------------------------------------
// Securities
// ---------------------------------------------------------------------------------------------

pub(super) fn accrint(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let sys = c.date_system();
    // A logical in the first seven arguments is #VALUE!; calc_method takes TRUE/FALSE.
    let (issue, first, settle, rate) = (date_s(a, 0, true)?, date_s(a, 1, true)?, date_s(a, 2, true)?, num_s(a, 3, true)?);
    let par = if has(a, 4) { num_s(a, 4, true)? } else { 1000.0 };
    let freq = freq_s(a, 5, true)?;
    let basis = basis_strict(a, 6)?;
    let calc_method = opt_bool(a, 7, true)?;
    // A first_interest that truncates to serial 0 is not a coupon date.
    if issue >= settle || rate <= 0.0 || par <= 0.0 || first < 1.0 {
        return Err(CellError::Num);
    }
    let anchor = ymd(sys, first)?;
    let eom = anchor.2 == days_in_month(anchor.0, anchor.1);
    let step = (12.0 / freq) as i64;
    let cd = |j: i64| shift_months(sys, anchor, j * step, eom);
    // Coupon index of the period containing a date: cd(j) <= date < cd(j+1).
    let index_of = |d: f64| -> R<i64> {
        let mut j = (((d - first) / 365.25 * freq).floor() as i64).clamp(-200_000, 200_000);
        let mut guard = 0;
        while cd(j)? > d {
            j -= 1;
            guard += 1;
            if guard > 400_000 {
                return Err(CellError::Num);
            }
        }
        while cd(j + 1)? <= d {
            j += 1;
            guard += 1;
            if guard > 400_000 {
                return Err(CellError::Num);
            }
        }
        Ok(j)
    };
    // Normal length of a quasi-coupon period under the basis (COUPDAYS); `p0`..`p1` is the period.
    let period_len = |p0: f64, p1: f64| match basis {
        1 => p1 - p0,
        3 => 365.0 / freq,
        _ => 360.0 / freq,
    };
    // Settlement after first_interest: the accrual is a sum over the quasi-coupon periods built
    // back from first_interest, each period's days in the basis divided by a period length.
    // Periods after first_interest take the length of the period that ends at first_interest
    // under Actual/Actual (`len_after`); the other bases use their normal year / frequency.
    // TRUE counts every whole period as one coupon, the issue period as issue..its end and the
    // last period as its start..settlement. FALSE counts the part of the issue period after
    // issue only when that period lies before the one ending at first_interest, then every day
    // from the start of the period ending at first_interest (or issue, if later) through
    // settlement, period by period.
    // Measured examples (rate 10%, par 1000, issue 2023-01-01, first_interest 2023-07-01):
    // - frequency 2, basis 2, settlement 2023-10-01: TRUE 50 * (1 + 92/180) = 75.5556;
    //   FALSE 50 * (181/180 + 92/180) = 75.8333.
    // - frequency 2, basis 1, settlement 2024-02-01: TRUE 50 * (1 + 1 + 31/181) = 108.5635;
    //   FALSE 50 * (181 + 184 + 31)/181 = 109.3923.
    // - frequency 4, basis 0, settlement 2023-10-01: TRUE 25 * (1 + 1 + 1) = 75; FALSE skips the
    //   whole period 2023-01-01..2023-04-01 that holds issue: 25 * (90/90 + 90/90) = 50.
    if settle > first {
        let len_after = if basis == 1 { cd(0)? - cd(-1)? } else { 0.0 };
        let denom = |j: i64, p0: f64, p1: f64| -> f64 { if basis == 1 && j >= 0 { len_after } else { period_len(p0, p1) } };
        // The period holding issue; European 30/360 measures it by its own 30/360 length.
        let issue_len = |p0: f64, p1: f64| -> R<f64> {
            let len = if basis == 4 { day_count(sys, p0, p1, 4)? } else { period_len(p0, p1) };
            if len <= 0.0 { Err(CellError::Num) } else { Ok(len) }
        };
        // The last period ends on or after settlement, so a settlement on a coupon date closes
        // the period before it (frequency 4, basis 1, settlement 2023-10-01: 25 * (1 + 1 + 92/91)).
        let mut last = index_of(settle)?;
        if cd(last)? >= settle {
            last -= 1;
        }
        let first_j = index_of(issue)?;
        if last - first_j > 100_000 {
            return Err(CellError::Num);
        }
        let mut sum = 0.0;
        if calc_method && first_j >= last {
            // Issue after first_interest, in the same period as settlement.
            let (p0, p1) = (cd(last)?, cd(last + 1)?);
            sum += day_count(sys, issue.max(p0), settle, basis)? / denom(last, p0, p1);
        } else if calc_method {
            let (p0, p1) = (cd(last)?, cd(last + 1)?);
            sum += day_count(sys, p0, settle, basis)? / denom(last, p0, p1);
            let (i0, i1) = (cd(first_j)?, cd(first_j + 1)?);
            // Whole periods between the issue period and the last one count one coupon each.
            sum += (last - first_j - 1) as f64;
            sum += if issue <= i0 { 1.0 } else { day_count(sys, issue, i1, basis)? / issue_len(i0, i1)? };
        } else {
            if first_j < -1 {
                let (i0, i1) = (cd(first_j)?, cd(first_j + 1)?);
                if issue > i0 {
                    sum += day_count(sys, issue, i1, basis)? / issue_len(i0, i1)?;
                }
            }
            // cd(-1) is at or before issue unless issue lies in an earlier period.
            let start = if first_j < -1 { cd(-1)? } else { issue };
            for j in first_j.max(-1)..=last {
                let (p0, p1) = (cd(j)?, cd(j + 1)?);
                let (lo, hi) = (start.max(p0), settle.min(p1));
                if hi > lo {
                    let len = if j == first_j { issue_len(p0, p1)? } else { denom(j, p0, p1) };
                    sum += day_count(sys, lo, hi, basis)? / len;
                }
            }
        }
        return num_val(par * rate / freq * sum);
    }
    // Settlement on or before first_interest: the accrual is split at the quasi-coupon date `pcd`
    // one period before first_interest, and the span from `pcd` to settlement is negative when
    // settlement is earlier. The part after `pcd` is one ratio over that period's length; the
    // periods from issue up to `pcd` are each counted as their own ratio.
    let pcd_index = -1;
    let (pcd, ncd) = (cd(pcd_index)?, cd(pcd_index + 1)?);
    let mut sum = day_count(sys, issue.max(pcd), settle, basis)? / period_len(pcd, ncd);
    let mut j = index_of(issue)?;
    let mut guard = 0;
    while j < pcd_index {
        let (p0, p1) = (cd(j)?, cd(j + 1)?);
        if issue <= p0 {
            // A whole earlier period accrues one full coupon. calc_method FALSE counts only the
            // part of a period after the issue date, which is nothing when issue is a coupon date.
            if calc_method {
                sum += 1.0;
            }
        } else {
            // The period holding the issue date; European 30/360 measures it by its own 30/360 length.
            let len = if basis == 4 { day_count(sys, p0, p1, 4)? } else { period_len(p0, p1) };
            if len <= 0.0 {
                return Err(CellError::Num);
            }
            sum += day_count(sys, issue, p1, basis)? / len;
        }
        // calc_method FALSE keeps only the period that holds the issue date.
        if !calc_method {
            break;
        }
        j += 1;
        guard += 1;
        if guard > 100_000 {
            return Err(CellError::Num);
        }
    }
    num_val(par * rate / freq * sum)
}

pub(super) fn accrintm(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    if !has(a, 0) || !has(a, 1) {
        return Err(CellError::NA);
    }
    let (issue, settle, rate) = (date(a, 0)?, date(a, 1)?, num(a, 2)?);
    let par = num(a, 3)?;
    let basis = basis_arg(a, 4)?;
    // Excel accepts equal (whole-day) dates and accrues nothing; only issue after settlement is #NUM!.
    if issue > settle || rate <= 0.0 || par <= 0.0 {
        return Err(CellError::Num);
    }
    let sys = c.date_system();
    let yf = if basis == 0 { days360_us_written(sys, issue, settle)? / 360.0 } else { year_frac(sys, issue, settle, basis)? };
    // A large par times rate can overflow while the accrued interest itself is finite.
    let v = par * rate * yf;
    num_val(if v.is_finite() { v } else { par * (rate * yf) })
}

/// DISC, INTRATE, PRICEDISC and RECEIVED answer #N/A for an omitted required argument (`DISC(,m,97,100)`),
/// after validating a supplied basis. With `strict` (DISC), a logical basis is #VALUE!.
fn require_disc_args(a: &[Arg], strict: bool) -> R<()> {
    if has(a, 4) {
        if strict {
            basis_strict(a, 4)?
        } else {
            basis_arg(a, 4)?
        };
    }
    if (0..4).all(|i| has(a, i)) { Ok(()) } else { Err(CellError::NA) }
}

/// settlement, maturity, value, value, [basis] for discount securities; with `strict` (DISC) a logical is #VALUE!.
fn disc_args(a: &[Arg], strict: bool) -> R<(f64, f64, f64, f64, u32)> {
    let (s, m, x, y) = (date_s(a, 0, strict)?, date_s(a, 1, strict)?, num_s(a, 2, strict)?, num_s(a, 3, strict)?);
    let b = if strict { basis_strict(a, 4)? } else { basis_arg(a, 4)? };
    if s >= m || x <= 0.0 || y <= 0.0 {
        return Err(CellError::Num);
    }
    Ok((s, m, x, y, b))
}

/// Day count and year length from settlement to maturity for discount securities. Under
/// actual/actual (basis 1) the year length is the one YEARFRAC(settlement, maturity, 1) divides
/// by (see `actual_year_len`).
fn disc_days_year(sys: DateSystem, s: f64, m: f64, b: u32) -> R<(f64, f64)> {
    match b {
        0 => Ok((days360_us_written(sys, s, m)?, 360.0)),
        1 => Ok((m - s, actual_year_len(sys, s, m)?)),
        _ => Ok((day_count(sys, s, m, b)?, year_basis(sys, b, s)?)),
    }
}

/// Fraction of a year from settlement to maturity for discount securities.
fn disc_frac(sys: DateSystem, s: f64, m: f64, b: u32) -> R<f64> {
    let (days, year) = disc_days_year(sys, s, m, b)?;
    Ok(days / year)
}

pub(super) fn disc(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    require_disc_args(a, true)?;
    let (s, m, pr, red, b) = disc_args(a, true)?;
    num_val((1.0 - pr / red) / disc_frac(c.date_system(), s, m, b)?)
}

pub(super) fn pricedisc(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    require_disc_args(a, false)?;
    let (s, m, d, red, b) = disc_args(a, false)?;
    num_val(red - d * red * disc_frac(c.date_system(), s, m, b)?)
}

pub(super) fn yielddisc(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let (s, m, pr, red, b) = disc_args(a, false)?;
    num_val((red / pr - 1.0) / disc_frac(c.date_system(), s, m, b)?)
}

pub(super) fn intrate(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    require_disc_args(a, false)?;
    let (s, m, inv, red, b) = disc_args(a, false)?;
    num_val((red - inv) / inv / disc_frac(c.date_system(), s, m, b)?)
}

pub(super) fn received(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    require_disc_args(a, false)?;
    let (s, m, inv, d, b) = disc_args(a, false)?;
    let (days, year) = disc_days_year(c.date_system(), s, m, b)?;
    // Multiply, divide, then subtract, in that order: a discount that exactly offsets the term
    // gives a zero denominator (#NUM!) rather than a rounding residue.
    let denom = 1.0 - (d * days) / year;
    if denom <= 0.0 {
        return Err(CellError::Num);
    }
    num_val(inv / denom)
}

/// settlement, maturity, discount/price; with `strict` (TBILLPRICE) a logical is #VALUE!.
fn tbill_args(a: &[Arg], sys: DateSystem, strict: bool) -> R<(f64, f64)> {
    let (s, m, x) = (date_s(a, 0, strict)?, date_s(a, 1, strict)?, num_s(a, 2, strict)?);
    if s >= m || x <= 0.0 {
        return Err(CellError::Num);
    }
    // The two synthetic dates in the 1900 system have a 366-day maturity limit.
    // Keep this validation separate from the actual serial difference used below:
    // ymd clamps day zero, and shift_months clamps the fictitious leap day.
    let limit = if sys == DateSystem::D1900 && (s == 0.0 || s == 60.0) {
        s + 366.0
    } else {
        let (y, mo, d) = ymd(sys, s)?;
        shift_months(sys, (y, mo, d), 12, false)?
    };
    if m > limit {
        return Err(CellError::Num);
    }
    Ok((m - s, x))
}

pub(super) fn tbillprice(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let (dsm, d) = tbill_args(a, c.date_system(), true)?;
    let p = 100.0 * (1.0 - d * dsm / 360.0);
    // Excel returns the zero price at the exact boundary (discount * DSM = 360).
    if p < 0.0 {
        return Err(CellError::Num);
    }
    num_val(p)
}

pub(super) fn tbillyield(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let (dsm, pr) = tbill_args(a, c.date_system(), false)?;
    num_val((100.0 - pr) / pr * 360.0 / dsm)
}

pub(super) fn tbilleq(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let (dsm, d) = tbill_args(a, c.date_system(), false)?;
    // A discount that leaves a negative price has no equivalent yield, on either branch.
    let price = 100.0 * (1.0 - d * dsm / 360.0);
    if price < 0.0 {
        return Err(CellError::Num);
    }
    // At the exact zero-price boundary (discount * DSM = 360) Excel returns 0.
    if price == 0.0 {
        return num_val(0.0);
    }
    if dsm <= 182.0 {
        return num_val(365.0 * d / (360.0 - d * dsm));
    }
    // A permitted span longer than 365 days uses a leap-year denominator.
    let t = dsm / if dsm > 365.0 { 366.0 } else { 365.0 };
    let disc = t * t - (2.0 * t - 1.0) * (1.0 - 100.0 / price);
    if disc < 0.0 {
        return Err(CellError::Num);
    }
    num_val((-t + disc.sqrt()) / (t - 0.5))
}

/// settlement, maturity, issue, rate, value, [basis].
fn mat_terms(a: &[Arg], sys: DateSystem) -> R<(f64, f64, f64, f64, f64)> {
    let (s, m, issue, rate, x, b) = (date(a, 0)?, date(a, 1)?, date(a, 2)?, num(a, 3)?, num(a, 4)?, basis_arg(a, 5)?);
    if s >= m || issue >= s || rate < 0.0 || x < 0.0 {
        return Err(CellError::Num);
    }
    if b == 1 {
        // Actual/actual: one year length for all three fractions, the one
        // YEARFRAC(issue, settlement, 1) divides by.
        let ai = year_frac(sys, issue, s, 1)?;
        if ai <= 0.0 {
            return Err(CellError::Num);
        }
        let year = (s - issue) / ai;
        return Ok(((m - issue) / year, (m - s) / year, ai, rate, x));
    }
    if b == 0 {
        // US 30/360: issue to settlement and issue to maturity are each counted, the end-31 rule looking at the
        // start day as written, and settlement to maturity is the difference of the two.
        let dim = days360_us_written(sys, issue, m)?;
        let ai = days360_us_written(sys, issue, s)?;
        return Ok((dim / 360.0, (dim - ai) / 360.0, ai / 360.0, rate, x));
    }
    let dim = year_frac(sys, issue, m, b)?;
    let dsm = year_frac(sys, s, m, b)?;
    let ai = year_frac(sys, issue, s, b)?;
    Ok((dim, dsm, ai, rate, x))
}

/// Interest from issue to maturity per unit of face value, `DIM × rate`. When that product overflows, Excel leaves
/// it out and still answers from the remaining terms (measured: PRICEMAT and YIELDMAT with a rate of 1E+307).
fn maturity_interest(dim: f64, rate: f64, scale: f64) -> f64 {
    let t = dim * rate * scale;
    if t.is_finite() { t } else { 0.0 }
}

pub(super) fn pricemat(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let (dim, dsm, ai, rate, yld) = mat_terms(a, c.date_system())?;
    num_val((100.0 + maturity_interest(dim, rate, 100.0)) / (1.0 + dsm * yld) - ai * rate * 100.0)
}

pub(super) fn yieldmat(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let (dim, dsm, ai, rate, pr) = mat_terms(a, c.date_system())?;
    if pr <= 0.0 {
        return Err(CellError::Num);
    }
    // Distinct dates can be zero 30/360 days apart (Jan 30 to Jan 31); Excel gives 0 there.
    if dsm == 0.0 {
        return num_val(0.0);
    }
    let base = pr / 100.0 + ai * rate;
    num_val(((1.0 + maturity_interest(dim, rate, 1.0)) - base) / base / dsm)
}

struct Bond {
    n: f64,
    e: f64,
    a: f64,
    dsc: f64,
    freq: f64,
    /// `(A, E, DSR)` for YIELD when one coupon period is left (DSR: settlement to redemption).
    last: (f64, f64, f64),
}

fn bond(sys: DateSystem, settle: f64, mat: f64, freq: f64, basis: u32) -> R<Bond> {
    let c = coupons(sys, settle, mat, freq)?;
    // Under actual/actual, PRICE/YIELD/DURATION/MDURATION take E as COUPNCD - COUPPCD, which for a month-end
    // maturity can differ from what COUPDAYS reports (both measured in Excel, `bond_dsc_tests.rs`).
    let e = if basis == 1 { c.ncd - c.pcd } else { coup_days(&c, freq, basis) };
    let a = coup_daybs(sys, &c, settle, basis)?;
    // Inside PRICE/YIELD/DURATION/MDURATION, DSC is the actual day count under actual/actual and
    // E - A under every other basis (actual/360 and actual/365 included), as Excel computes it.
    let dsc = if basis == 1 { c.ncd - settle } else { e - a };
    // YIELD with one period left: the 30/360 bases count settlement to redemption directly;
    // actual/360 and actual/365 use actual days throughout (A, E and DSR), like actual/actual.
    let last = match basis {
        0 | 4 => (a, e, day_count(sys, settle, mat, basis)?),
        1 => (a, e, dsc),
        _ => (settle - c.pcd, c.ncd - c.pcd, mat - settle),
    };
    if e <= 0.0 || last.1 <= 0.0 {
        return Err(CellError::Num);
    }
    Ok(Bond { n: c.num, e, a, dsc, freq, last })
}

fn bond_price(b: &Bond, rate: f64, yld: f64, red: f64) -> f64 {
    let f = b.freq;
    let coupon = 100.0 * rate / f;
    let accrued = coupon * b.a / b.e;
    if b.n == 1.0 {
        return (red + coupon) / (1.0 + b.dsc / b.e * yld / f) - accrued;
    }
    let base = 1.0 + yld / f;
    let frac = b.dsc / b.e;
    let mut sum = red / base.powf(b.n - 1.0 + frac);
    let mut k = 1.0;
    while k <= b.n {
        sum += coupon / base.powf(k - 1.0 + frac);
        k += 1.0;
    }
    sum - accrued
}

pub(super) fn price(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    // TRUE or FALSE in any argument is #VALUE!.
    let (s, m, rate) = (date_s(a, 0, true)?, date_s(a, 1, true)?, num_s(a, 2, true)?);
    let (yld, red) = (num_s(a, 3, true)?, num_s(a, 4, true)?);
    let (f, basis) = (freq_s(a, 5, true)?, basis_strict(a, 6)?);
    if rate < 0.0 || yld < 0.0 || red <= 0.0 {
        return Err(CellError::Num);
    }
    let b = bond(c.date_system(), s, m, f, basis)?;
    num_val(bond_price(&b, rate, yld, red))
}

pub(super) fn yield_(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let (s, m, rate, pr, red) = (date(a, 0)?, date(a, 1)?, num(a, 2)?, num(a, 3)?, num(a, 4)?);
    let (f, basis) = (freq_arg(a, 5)?, basis_strict(a, 6)?);
    if rate < 0.0 || pr <= 0.0 || red <= 0.0 {
        return Err(CellError::Num);
    }
    let b = bond(c.date_system(), s, m, f, basis)?;
    if b.n == 1.0 {
        let (la, le, dsr) = b.last;
        let base = pr / 100.0 + la / le * rate / f;
        return num_val(((red / 100.0 + rate / f) - base) / base * f * le / dsr);
    }
    // Price is decreasing in yield: bisect on [0, hi].
    let g = |y: f64| bond_price(&b, rate, y, red) - pr;
    let (mut lo, mut hi) = (-0.999_999 * f, 1.0);
    let mut guard = 0;
    while g(hi) > 0.0 && guard < 60 {
        hi *= 2.0;
        guard += 1;
    }
    if !(g(lo) >= 0.0 && g(hi) <= 0.0) {
        return Err(CellError::Num);
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if g(mid) > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    num_val(0.5 * (lo + hi))
}

/// A logical basis is #VALUE!; with `strict` (MDURATION) so is a logical in any other argument.
fn duration_calc(a: &[Arg], sys: DateSystem, strict: bool) -> R<(f64, f64, f64)> {
    let (s, m, coupon, yld) = (date_s(a, 0, strict)?, date_s(a, 1, strict)?, num_s(a, 2, strict)?, num_s(a, 3, strict)?);
    let (f, basis) = (freq_s(a, 4, strict)?, basis_strict(a, 5)?);
    if coupon < 0.0 || yld < 0.0 {
        return Err(CellError::Num);
    }
    let b = bond(sys, s, m, f, basis)?;
    let c = coupon * 100.0 / f;
    let y = 1.0 + yld / f;
    let frac = b.dsc / b.e;
    let (mut wsum, mut psum) = (0.0, 0.0);
    let mut k = 1.0;
    while k <= b.n {
        let t = k - 1.0 + frac;
        let cf = if k == b.n { c + 100.0 } else { c };
        let pv = cf / y.powf(t);
        wsum += t * pv;
        psum += pv;
        k += 1.0;
    }
    if psum == 0.0 {
        return Err(CellError::Num);
    }
    Ok((wsum / psum / f, yld, f))
}

pub(super) fn duration(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    num_val(duration_calc(a, c.date_system(), false)?.0)
}

pub(super) fn mduration(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let (d, y, f) = duration_calc(a, c.date_system(), true)?;
    num_val(d / (1.0 + y / f))
}

// ---------------------------------------------------------------------------------------------
// Odd first and last coupon periods
// ---------------------------------------------------------------------------------------------
//
// An odd period is split into quasi-coupon periods: the regular coupon periods the security
// would have had, counted back from the first coupon (ODDF*) or forward from the last interest
// date (ODDL*). For quasi-period i, NL is its normal length, DC the days of it inside the odd
// period, A the accrued days of it before settlement and DSC the days of it from settlement on.

/// Most quasi-coupon periods an odd period may span (the date range allows ~32,400 quarters).
const MAX_QUASI: i64 = 40_000;

/// Odd-bond periods use their own endpoints for actual/actual and 30/360 lengths.
/// Date adjustments follow ECMA-376 18.17.7.241–244 and [MS-OI29500]
/// 2.1.1008–1011; the measured February schedules are covered by
/// `day_odd_coupon_schedules` (calcprobes1125b, 2026-11-25/26).
fn normal_length(sys: DateSystem, start: f64, end: f64, freq: f64, basis: u32) -> R<f64> {
    match basis {
        0 | 4 => odd_days(sys, start, end, basis),
        _ => Ok(match basis {
            1 => end - start,
            3 => 365.0 / freq,
            _ => 360.0 / freq,
        }),
    }
}

/// The US end-31 adjustment precedes the February-start adjustment for odd bonds.
fn odd_days(sys: DateSystem, from: f64, to: f64, basis: u32) -> R<f64> {
    if basis == 0 { days360_us_written(sys, from, to) } else { day_count(sys, from, to, basis) }
}

/// Days of `[from, to]` under a basis, or 0 when the span is empty.
fn span(sys: DateSystem, from: f64, to: f64, basis: u32) -> R<f64> {
    if to > from { odd_days(sys, from, to, basis) } else { Ok(0.0) }
}

/// The odd-first-period terms that ODDFPRICE and ODDFYIELD share.
struct OddFirst {
    /// Coupons after the first coupon up to maturity.
    n: f64,
    /// Whole quasi-coupon periods between settlement and the first coupon.
    nq: f64,
    /// Days from settlement to the next quasi-coupon date, divided by that period's length.
    frac: f64,
    /// Σ DCi / NLi over the odd period.
    dc: f64,
    /// Σ Ai / NLi over the odd period.
    acc: f64,
    freq: f64,
}

fn odd_first(sys: DateSystem, settle: f64, mat: f64, issue: f64, first: f64, freq: f64, basis: u32) -> R<OddFirst> {
    if !(mat > first && first > settle && settle > issue) {
        return Err(CellError::Num);
    }
    let anchor = ymd(sys, first)?;
    let maturity = ymd(sys, mat)?;
    let step = (12.0 / freq) as i64;
    // Validate the coupon months against maturity.
    let months = i64::from(maturity.0 - anchor.0) * 12 + i64::from(maturity.1) - i64::from(anchor.1);
    if months % step != 0 {
        return Err(CellError::Num);
    }
    // The first coupon must be one of the maturity's coupon dates (COUPPCD/COUPNCD stepping: a
    // month-end maturity gives month-end dates, otherwise the day is clamped); Excel returns #NUM!
    // for any other day, even in the right month.
    let maturity_eom = maturity.2 == days_in_month(maturity.0, maturity.1);
    if shift_months(sys, maturity, -months, maturity_eom)? != first {
        return Err(CellError::Num);
    }
    // Quasi-coupon dates step back from the first coupon one period at a time, each from the
    // date before it, keeping that date's day of month (clamped to shorter months, no month-end
    // roll): a 31 January first coupon gives 31 October, 31 July, 30 April, 30 January.
    let previous = shift_months(sys, anchor, -step, false)?;
    if issue == previous {
        return Err(CellError::Num);
    }
    let (mut dc, mut acc) = (0.0, 0.0);
    let (mut nq, mut frac) = (None, 0.0);
    // Walk back from the first coupon: period k runs from `start` to `end`, k periods before it.
    let mut k = 0;
    let mut end = first;
    loop {
        if k >= MAX_QUASI {
            return Err(CellError::Num);
        }
        let start = shift_months(sys, ymd(sys, end)?, -step, false)?;
        // A 30/360 quasi-period is always 360 / frequency days long.
        let nl = if matches!(basis, 0 | 4) { 360.0 / freq } else { normal_length(sys, start, end, freq, basis)? };
        if nl <= 0.0 {
            return Err(CellError::Num);
        }
        let from = start.max(issue);
        // On actual/360 and actual/365 a whole quasi-period after the issue counts as one full period.
        let days = if start > issue && matches!(basis, 2 | 3) { nl } else { span(sys, from, end, basis)? };
        dc += days / nl;
        acc += span(sys, from, settle.min(end), basis)? / nl;
        if start <= settle && settle < end {
            nq = Some(k as f64);
            frac = span(sys, settle, end, basis)? / nl;
        }
        if start <= issue {
            break;
        }
        end = start;
        k += 1;
    }
    let mut nq = nq.ok_or(CellError::Num)?;
    if issue < previous {
        // Long first period: settlement is discounted to the next quasi-coupon date and then over
        // the whole quasi periods left before the first coupon (lead = Nq + DSC / E). Those dates
        // follow the regular coupon schedule ending at the first coupon (COUPNCD rules, so a
        // month-end first coupon keeps month ends). DSC is E minus the accrued days on 30/360.
        // A month-end first coupon in a month shorter than 31 days counts one more whole period,
        // as if it fell on day 31 of its month (Excel, probe 1130r: 29 February and 30 April).
        let regular = coupons(sys, settle, first, freq)?;
        let e = if basis == 1 { regular.ncd - regular.pcd } else { coup_days(&regular, freq, basis) };
        let short_month_end = anchor.2 == days_in_month(anchor.0, anchor.1) && anchor.2 < 31;
        nq = regular.num - 1.0 + if short_month_end { 1.0 } else { 0.0 };
        frac = if matches!(basis, 0 | 4) { 1.0 - coup_daybs(sys, &regular, settle, basis)? / e } else { span(sys, settle, regular.ncd, basis)? / e };
    }
    let n = coupons(sys, first, mat, freq)?.num;
    Ok(OddFirst { n, nq, frac, dc, acc, freq })
}

fn odd_first_price(t: &OddFirst, rate: f64, yld: f64, red: f64) -> f64 {
    let coupon = 100.0 * rate / t.freq;
    let base = 1.0 + yld / t.freq;
    let lead = t.nq + t.frac;
    let mut p = red / base.powf(t.n + lead) + coupon * t.dc / base.powf(lead);
    let mut k = 1.0;
    while k <= t.n {
        p += coupon / base.powf(k + lead);
        k += 1.0;
    }
    p - coupon * t.acc
}

/// settlement, maturity, issue, first_coupon, rate, yld/pr, redemption, frequency, [basis].
fn odd_first_args(a: &[Arg], sys: DateSystem) -> R<(OddFirst, f64, f64, f64)> {
    let (s, m, issue, first) = (date(a, 0)?, date(a, 1)?, date(a, 2)?, date(a, 3)?);
    let (rate, x, red) = (num(a, 4)?, num(a, 5)?, num(a, 6)?);
    let (f, basis) = (freq_arg(a, 7)?, basis_strict(a, 8)?);
    if rate < 0.0 || red <= 0.0 {
        return Err(CellError::Num);
    }
    Ok((odd_first(sys, s, m, issue, first, f, basis)?, rate, x, red))
}

pub(super) fn oddfprice(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let (t, rate, yld, red) = odd_first_args(a, c.date_system())?;
    if yld < 0.0 {
        return Err(CellError::Num);
    }
    num_val(odd_first_price(&t, rate, yld, red))
}

pub(super) fn oddfyield(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let (t, rate, pr, red) = odd_first_args(a, c.date_system())?;
    if pr <= 0.0 {
        return Err(CellError::Num);
    }
    // The price falls as the yield rises: bracket the root, then bisect.
    let g = |y: f64| odd_first_price(&t, rate, y, red) - pr;
    let (mut lo, mut hi) = (-0.999_999 * t.freq, 1.0);
    let mut guard = 0;
    while g(hi) > 0.0 && guard < 60 {
        hi *= 2.0;
        guard += 1;
    }
    // NaN fails both comparisons.
    if !(g(lo) >= 0.0 && g(hi) <= 0.0) {
        return Err(CellError::Num);
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if g(mid) > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    num_val(0.5 * (lo + hi))
}

/// Σ DCi/NLi, Σ Ai/NLi and Σ DSCi/NLi over an odd last period.
fn odd_last(sys: DateSystem, settle: f64, mat: f64, last: f64, freq: f64, basis: u32) -> R<(f64, f64, f64)> {
    if !(mat > settle && settle > last) {
        return Err(CellError::Num);
    }
    let anchor = ymd(sys, last)?;
    let eom = anchor.2 == days_in_month(anchor.0, anchor.1);
    let step = (12.0 / freq) as i64;
    let (mut dc, mut acc, mut dsc) = (0.0, 0.0, 0.0);
    // Walk forward from the last interest date: period k runs from quasi(k - 1) to quasi(k).
    let mut start = last;
    let mut k = 1;
    loop {
        if k > MAX_QUASI {
            return Err(CellError::Num);
        }
        let end = shift_months(sys, anchor, k * step, eom)?;
        // On actual/360 and actual/365 each quasi-period's normal length is its actual length.
        let nl = if matches!(basis, 2 | 3) { end - start } else { normal_length(sys, start, end, freq, basis)? };
        if nl <= 0.0 {
            return Err(CellError::Num);
        }
        let stop = end.min(mat);
        dc += span(sys, start, stop, basis)? / nl;
        acc += span(sys, start, settle.min(stop), basis)? / nl;
        dsc += span(sys, settle.max(start), stop, basis)? / nl;
        if end >= mat {
            break;
        }
        start = end;
        k += 1;
    }
    Ok((dc, acc, dsc))
}

/// settlement, maturity, last_interest, rate, yld/pr, redemption, frequency, [basis].
/// `((dc, acc, dsc), rate, yield-or-price, redemption, frequency)` of an odd-last-period call.
type OddLastArgs = ((f64, f64, f64), f64, f64, f64, f64);

/// A logical basis is #VALUE!; with `strict` (ODDLPRICE) so is a logical in any other argument.
fn odd_last_args(a: &[Arg], sys: DateSystem, strict: bool) -> R<OddLastArgs> {
    let (s, m, last) = (date_s(a, 0, strict)?, date_s(a, 1, strict)?, date_s(a, 2, strict)?);
    let (rate, x, red) = (num_s(a, 3, strict)?, num_s(a, 4, strict)?, num_s(a, 5, strict)?);
    let (f, basis) = (freq_s(a, 6, strict)?, basis_strict(a, 7)?);
    if rate < 0.0 || red <= 0.0 {
        return Err(CellError::Num);
    }
    Ok((odd_last(sys, s, m, last, f, basis)?, rate, x, red, f))
}

pub(super) fn oddlprice(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let ((dc, acc, dsc), rate, yld, red, f) = odd_last_args(a, c.date_system(), true)?;
    if yld < 0.0 {
        return Err(CellError::Num);
    }
    let coupon = 100.0 * rate / f;
    num_val((red + dc * coupon) / (1.0 + dsc * yld / f) - acc * coupon)
}

pub(super) fn oddlyield(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let ((dc, acc, dsc), rate, pr, red, f) = odd_last_args(a, c.date_system(), false)?;
    if pr <= 0.0 {
        return Err(CellError::Num);
    }
    let coupon = 100.0 * rate / f;
    let paid = pr + acc * coupon;
    if paid <= 0.0 || dsc <= 0.0 {
        return Err(CellError::Num);
    }
    num_val((red + dc * coupon - paid) / paid * f / dsc)
}
