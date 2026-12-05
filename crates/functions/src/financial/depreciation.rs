use super::day_count::{basis_strict, date, date_s, days360_us_written, num_s, year_frac, ymd};
use super::{Arg, CellError, Ctx, R, Value, num, num_val, opt_bool, opt_num};

// ---------------------------------------------------------------------------------------------
// Depreciation
// ---------------------------------------------------------------------------------------------

pub(super) fn sln(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (cost, salvage, life) = (num(a, 0)?, num(a, 1)?, num(a, 2)?);
    if life == 0.0 {
        return Err(CellError::Div0);
    }
    num_val((cost - salvage) / life)
}

pub(super) fn syd(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (cost, salvage, life, per) = (num(a, 0)?, num(a, 1)?, num(a, 2)?, num(a, 3)?);
    if life <= 0.0 || per <= 0.0 || per > life || salvage < 0.0 {
        return Err(CellError::Num);
    }
    num_val((cost - salvage) * (life - per + 1.0) * 2.0 / (life * (life + 1.0)))
}

pub(super) fn db(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (cost, salvage, life, period_in) = (num(a, 0)?, num(a, 1)?, num(a, 2)?, num(a, 3)?);
    let month = opt_num(a, 4, 12.0)?.trunc();
    if cost < 0.0 || salvage < 0.0 || life <= 0.0 || period_in <= 0.0 || !(1.0..=12.0).contains(&month) {
        return Err(CellError::Num);
    }
    // Excel answers a period between 0 and 1 as the first period.
    let period = period_in.trunc();
    let below_one = period == 0.0;
    let max_period = if month == 12.0 { life.trunc() } else { life.trunc() + 1.0 };
    if period > max_period || period > 1e7 {
        return Err(CellError::Num);
    }
    if cost == 0.0 {
        return num_val(0.0);
    }
    let rate = crate::util::round_half_away(1.0 - (salvage / cost).powf(1.0 / life), 3);
    let mut total = 0.0;
    let mut dep = 0.0;
    let mut p = 1.0;
    while p <= period.max(1.0) {
        dep = if p == 1.0 {
            let first = cost * rate * month / 12.0;
            // With a life under a year, period 1 is also the last one.
            if life < 1.0 && !below_one { (cost - first) * rate * (12.0 - month) / 12.0 } else { first }
        } else if p == life.trunc() + 1.0 {
            (cost - total) * rate * (12.0 - month) / 12.0
        } else {
            (cost - total) * rate
        };
        total += dep;
        p += 1.0;
    }
    num_val(dep)
}

pub(super) fn ddb(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (cost, salvage, life, period) = (num(a, 0)?, num(a, 1)?, num(a, 2)?, num(a, 3)?);
    let factor = opt_num(a, 4, 2.0)?;
    if cost < 0.0 || salvage < 0.0 || life <= 0.0 || period <= 0.0 || factor <= 0.0 || period > life {
        return Err(CellError::Num);
    }
    let mut rate = factor / life;
    let old;
    // A period up to 1 starts at the cost, like the first period.
    if rate >= 1.0 {
        rate = 1.0;
        old = if period <= 1.0 { cost } else { 0.0 };
    } else {
        old = cost * (1.0 - rate).powf((period - 1.0).max(0.0));
    }
    let new = old * (1.0 - rate);
    let dep = if new < salvage { old - salvage } else { old - new };
    num_val(dep.max(0.0))
}

/// Per-period declining-balance depreciation without the straight-line switch. Each amount is capped at
/// the book value above salvage, which is negative when the salvage is above the cost (Excel returns that
/// negative amount). `None` when an amount overflows.
fn vdb_no_switch(cost: f64, salvage: f64, life: f64, factor: f64, periods: usize) -> Option<Vec<f64>> {
    let mut out = Vec::with_capacity(periods);
    let mut book = cost;
    for _ in 0..periods {
        let rate = book * factor / life;
        if !rate.is_finite() {
            return None;
        }
        let dep = rate.min(book - salvage);
        out.push(dep);
        book -= dep;
    }
    Some(out)
}

/// VDB with switching allowed, over time slices. A whole `start` slices at `0, 1, 2, ...` with the last slice
/// ending at `life`; a fractional `start` slices at `0, f, f+1, ...` (`f` its fractional part), the slices after
/// the first a full period long. Before the switch a slice takes the declining-balance amount
/// `book * factor / life` for its length, capped at the book value above salvage (negative when salvage is
/// above cost). The switch happens once the straight-line amount `(book - salvage) / remaining` is larger, the
/// remaining life measured from the slice start (rounded up to one period after a fractional start); from then
/// on depreciation runs linearly in time at that amount, still capped. Measured: VDB(1000,100,5,0.5,1) is 160,
/// VDB(1000,100,5,4.5,5) is 1.84, VDB(10000,1000,10,9.5,10) is 169.98..., VDB(10000,1000,0.5,0,0.5) is 9000.
/// `None` when an amount overflows.
fn vdb_switch(cost: f64, salvage: f64, life: f64, factor: f64, start: f64, end: f64) -> Option<f64> {
    let frac = start - start.floor();
    // A whole start cuts the last period at `life`; a fractional start keeps whole slices after the first.
    let whole = frac == 0.0;
    let mut book = cost;
    let mut sl: Option<f64> = None;
    let mut total = 0.0;
    let (mut s0, mut s1) = (0.0, if whole { 1.0_f64.min(life) } else { frac });
    while s0 < end {
        let len = s1 - s0;
        let cap = book - salvage;
        if sl.is_none() {
            let ddb = book * factor / life;
            let remaining = if whole { life - s0 } else { (life - s0).max(1.0) };
            let slv = cap / remaining;
            if !ddb.is_finite() || !slv.is_finite() {
                return None;
            }
            if slv > ddb.min(cap) {
                sl = Some(slv);
            }
        }
        let overlap = (s1.min(end) - s0.max(start)).max(0.0);
        let dep = match sl {
            // Straight line is linear in time, capped at what is left above salvage.
            Some(rate) => {
                if overlap > 0.0 {
                    total += (rate * overlap).min(cap);
                }
                (rate * len).min(cap)
            }
            None => {
                let ddb = book * factor / life;
                let dep = if whole { (ddb * len).min(cap) } else { ddb.min(cap) * len };
                if overlap > 0.0 {
                    total += if overlap < len { dep * (overlap / len) } else { dep };
                }
                dep
            }
        };
        book -= dep;
        s0 = s1;
        s1 = if whole { (s1 + 1.0).min(life) } else { s1 + 1.0 };
    }
    total.is_finite().then_some(total)
}

pub(super) fn vdb(a: &[Arg], _c: &mut dyn Ctx) -> R<Value> {
    let (cost, salvage, life, start, end) = (num(a, 0)?, num(a, 1)?, num(a, 2)?, num(a, 3)?, num(a, 4)?);
    // An empty factor argument is 0 (allowed); only an omitted one is the default 2.
    let factor = opt_num(a, 5, 2.0)?;
    let no_switch = opt_bool(a, 6, false)?;
    if cost < 0.0 || salvage < 0.0 || life <= 0.0 || start < 0.0 || end < start || end > life || factor < 0.0 {
        return Err(CellError::Num);
    }
    let periods = end.ceil();
    if periods > 1e7 {
        return Err(CellError::Num);
    }
    let total = if no_switch {
        vdb_no_switch(cost, salvage, life, factor, periods as usize).map(|sched| {
            let mut total = 0.0;
            for (i, d) in sched.iter().enumerate() {
                let (p0, p1) = (i as f64, i as f64 + 1.0);
                let overlap = (p1.min(end) - p0.max(start)).max(0.0);
                total += d * overlap;
            }
            total
        })
    } else {
        vdb_switch(cost, salvage, life, factor, start, end)
    };
    match total {
        Some(t) if t.is_finite() => num_val(t),
        _ => Err(CellError::Num),
    }
}

/// Day-count basis for AMORLINC / AMORDEGRC: Excel rejects basis 2 (actual/360) with #NUM!,
/// like any basis outside 0..=4.
/// A logical basis is #VALUE! (AMORLINC and AMORDEGRC).
fn amor_basis_arg(a: &[Arg], i: usize) -> R<u32> {
    match basis_strict(a, i)? {
        2 => Err(CellError::Num),
        b => Ok(b),
    }
}

/// Fraction of a year in the first AMORLINC / AMORDEGRC period. In the actual-day bases (1 and 3) Excel counts a
/// purchase on 29 February as if it were made on 28 February, so the first period is one day longer than the
/// actual day count (measured: a purchase on 29 February gives the same first period as one on 28 February).
fn amor_first_frac(c: &dyn Ctx, purchased: f64, first: f64, basis: u32) -> R<f64> {
    let sys = c.date_system();
    if basis == 0 {
        return Ok(days360_us_written(sys, purchased, first)? / 360.0);
    }
    let mut start = purchased;
    if matches!(basis, 1 | 3) && first > purchased && purchased >= 1.0 {
        let (_, m, d) = ymd(sys, purchased)?;
        if m == 2 && d == 29 {
            start = purchased - 1.0;
        }
    }
    year_frac(sys, start, first, basis)
}

pub(super) fn amorlinc(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    // TRUE or FALSE in any argument is #VALUE!.
    let (cost, purchased, first, salvage) = (num_s(a, 0, true)?, date_s(a, 1, true)?, date_s(a, 2, true)?, num_s(a, 3, true)?);
    let (raw_period, rate, basis) = (num_s(a, 4, true)?, num_s(a, 5, true)?, amor_basis_arg(a, 6)?);
    // A negative period is rejected before truncation (measured: -0.5 is #NUM!), and a positive fraction
    // below one is a full period, not the purchase period (measured: 0.5 answers like period 1).
    let period = if raw_period > 0.0 && raw_period < 1.0 { 1.0 } else { raw_period.trunc() };
    if cost < 0.0 || salvage < 0.0 || salvage > cost || raw_period < 0.0 || rate <= 0.0 || first < purchased {
        return Err(CellError::Num);
    }
    let full = cost * rate;
    let limit = cost - salvage;
    let dep0 = (full * amor_first_frac(c, purchased, first, basis)?).min(limit);
    if period == 0.0 {
        return num_val(dep0);
    }
    let remaining = limit - dep0 - (period - 1.0) * full;
    num_val(full.min(remaining.max(0.0)))
}

pub(super) fn amordegrc(a: &[Arg], c: &mut dyn Ctx) -> R<Value> {
    let (cost, purchased, first, salvage) = (num(a, 0)?, date(a, 1)?, date(a, 2)?, num(a, 3)?);
    let (raw_period, rate, basis) = (num(a, 4)?, num(a, 5)?, amor_basis_arg(a, 6)?);
    let period = raw_period.trunc();
    // A negative period is rejected before truncation (measured: -0.5 is #NUM!).
    if cost < 0.0 || salvage < 0.0 || salvage > cost || raw_period < 0.0 || rate <= 0.0 || first < purchased || period > 1e6 {
        return Err(CellError::Num);
    }
    let life = 1.0 / rate;
    // Excel answers #NUM! for a life of two years or less (measured: rate 0.5 is #NUM!, 0.4999 computes) and
    // for a first period that ends on the purchase date.
    if life <= 2.0 || first == purchased {
        return Err(CellError::Num);
    }
    // Depreciation coefficient by life: 1.5 up to 4 years, 2 up to 6, 2.5 beyond (measured: rate 0.21, a life
    // of 4.76 years, takes 2).
    let coef = if life <= 4.0 {
        1.5
    } else if life <= 6.0 {
        2.0
    } else {
        2.5
    };
    let r = rate * coef;
    // The first-period charge is rounded before it leaves the book value and never goes below salvage. Later
    // charges are taken on the unrounded book value and only the returned charge is rounded.
    let dep0 = (amor_first_frac(c, purchased, first, basis)? * r * cost).round().min(cost - salvage);
    if raw_period == 0.0 {
        return num_val(dep0);
    }
    // A positive fraction below one is not the purchase period; it matches no period and charges nothing
    // (measured: 0.5 answers 0).
    if period == 0.0 {
        return num_val(0.0);
    }
    // The life ends with period `end - 1`; its last two periods share the book value left before them equally,
    // and every period after it charges nothing (measured: life 5 charges the same in periods 3 and 4, then 0).
    let end = (life - 1e-9).ceil();
    if period >= end {
        return num_val(0.0);
    }
    let mut book = cost - dep0;
    let mut n = 1.0;
    loop {
        // Once a charge has taken the book value below salvage, later periods charge nothing (measured: the
        // crossing period keeps its full charge).
        if book < salvage {
            return num_val(0.0);
        }
        let dep = if n >= end - 2.0 { book * 0.5 } else { r * book };
        if n >= period {
            return num_val(dep.round());
        }
        if n >= end - 2.0 {
            // Both final periods charge the same half.
            book -= dep;
            if book < salvage {
                return num_val(0.0);
            }
            return num_val(dep.round());
        }
        book -= dep;
        n += 1.0;
    }
}
