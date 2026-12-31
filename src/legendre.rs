//! Orthonormal associated Legendre functions with the Condon-Shortley sign.
//!
//! The function of degree `l` and order `m` is
//! `sqrt((2 l + 1) / (4 pi) (l - m)! / (l + m)!) P_l^m(x)`, where `P_l^m` has the Condon-Shortley
//! sign. The start value `(1 - x^2)^(m/2)` times a constant is far below the smallest
//! `f64` for a large `m`. The code keeps a separate exponent (a count of powers of 2^256) and
//! rescales while the upward recurrence in `l` grows. A value that is below the range gives 0.

use crate::{Error, Float};

/// The largest degree that the functions accept. It bounds the run time of one call.
pub const MAX_DEGREE: usize = 16384;

/// 2^256.
const BIG: f64 = f64::from_bits((1023 + 256) << 52);
/// 2^-256.
const SMALL: f64 = f64::from_bits((1023 - 256) << 52);
/// 2^-128: below this the start value is scaled up.
const TINY: f64 = f64::from_bits((1023 - 128) << 52);
/// 2^128: above this the running values are scaled down.
const LIMIT: f64 = f64::from_bits((1023 + 128) << 52);
/// 1 / sqrt(4 pi).
const INV_SQRT_4PI: f64 = 0.282_094_791_773_878_14;

/// The value `v * 2^(256 e)` for `e <= 0`, or 0 when it is below the range.
fn unscale(v: f64, e: f64) -> f64 {
    if e == 0.0 {
        return v;
    }
    if e < -8.0 {
        return 0.0;
    }
    let mut r = v;
    let mut k = e;
    while k < 0.0 {
        r *= SMALL;
        k += 1.0;
    }
    r
}

/// Check the common arguments.
fn check(m: usize, count: usize, x: f64) -> Result<(), Error> {
    if !x.is_finite() || x.abs() > 1.0 {
        return Err(Error::InvalidInput {
            name: "cosine",
            reason: "must be finite and in [-1, 1]",
        });
    }
    if m > MAX_DEGREE {
        return Err(Error::InvalidInput {
            name: "m",
            reason: "is larger than the largest degree 16384",
        });
    }
    if count > MAX_DEGREE + 1 - m.min(MAX_DEGREE) {
        return Err(Error::InvalidInput {
            name: "out",
            reason: "reaches a degree above 16384",
        });
    }
    Ok(())
}

/// The factor `sqrt((2 k + 1) / (2 k))` of the start value, for the step `k - 1`.
fn start_factor(index: usize) -> f64 {
    // index is at most 16384 here, so the conversion is exact.
    let k = f64::from(u32::try_from(index).unwrap_or(u32::MAX)) + 1.0;
    libm::sqrt((2.0 * k + 1.0) / (2.0 * k))
}

/// Number of slots of the table of the start factors for the degrees `0..=top`.
#[must_use]
pub(crate) const fn start_len(top: usize) -> usize {
    3 * (top + 1)
}

/// Compute the start factors once for all orders.
pub(crate) fn fill_start<T: Float>(top: usize, start: &mut [T]) {
    for (i, slot) in start.chunks_exact_mut(3).take(top + 1).enumerate() {
        for (dst, src) in slot.iter_mut().zip(split::<T>(start_factor(i))) {
            *dst = src;
        }
    }
}

/// The two recurrence coefficients that give the step with index `i` for the order `mf`.
fn coefficients(mf: f64, i: usize) -> (f64, f64) {
    // i is at most 16384 here, so the conversion is exact.
    let n = mf + f64::from(u32::try_from(i).unwrap_or(u32::MAX)) + 1.0;
    let l = n - 1.0;
    let a = libm::sqrt((4.0 * n * n - 1.0) / (n * n - mf * mf));
    let b = libm::sqrt((l * l - mf * mf) / (4.0 * l * l - 1.0).max(1.0));
    (a, b)
}

/// Number of slots of the table of one order: three slots for each of the two coefficients of
/// each of the degrees `0..=top`.
#[must_use]
pub(crate) const fn table_len(top: usize) -> usize {
    6 * (top + 1)
}

/// Split an `f64` into three parts of type `T` whose exact sum is the value.
fn split<T: Float>(v: f64) -> [T; 3] {
    let hi = T::from_f64(v);
    let r1 = v - hi.to_f64();
    let mid = T::from_f64(r1);
    let lo = T::from_f64(r1 - mid.to_f64());
    [hi, mid, lo]
}

/// The value that `split` stored.
fn join<T: Float>(parts: &[T]) -> f64 {
    if T::EPSILON.to_f64() <= f64::EPSILON {
        // The first part of an `f64` holds the whole value.
        return parts.first().map_or(0.0, |p| p.to_f64());
    }
    let mut sum = 0.0;
    for p in parts.iter().take(3) {
        sum += p.to_f64();
    }
    sum
}

/// Compute the recurrence coefficients of the order `m` once, for `count` degrees.
pub(crate) fn fill_table<T: Float>(m: usize, count: usize, table: &mut [T]) {
    // m is at most 16384 here, so the conversion is exact.
    let mf = f64::from(u32::try_from(m).unwrap_or(u32::MAX));
    for (i, slot) in table
        .chunks_exact_mut(6)
        .take(count.saturating_sub(1))
        .enumerate()
    {
        let (a, b) = coefficients(mf, i);
        let (pa, pb) = (split::<T>(a), split::<T>(b));
        for (dst, src) in slot.iter_mut().zip(pa.iter().chain(pb.iter())) {
            *dst = *src;
        }
    }
}

/// Run the recurrence for the degrees `m` to `m + count - 1` and give each value to `sink`.
/// `coef` gives the two coefficients of step `i`.
fn walk_with(
    m: usize,
    count: usize,
    x: f64,
    coef: impl Fn(usize, f64) -> (f64, f64),
    start: impl Fn(usize) -> f64,
    sink: impl FnMut(usize, f64),
) {
    let mut v = INV_SQRT_4PI;
    let mut e = 0.0_f64;
    for k in 0..m {
        if !advance(&mut v, &mut e, start(k), x) {
            break;
        }
    }
    run(m, count, (v, e), x, coef, sink);
}

/// One step of the start value: from order `k` to order `k + 1`. It gives `false` when the value
/// is 0, and then later steps change nothing.
fn advance(v: &mut f64, e: &mut f64, factor: f64, x: f64) -> bool {
    let s = libm::sqrt((1.0 - x * x).max(0.0));
    *v *= -factor * s;
    if *v == 0.0 {
        return false;
    }
    if v.abs() < TINY {
        *v *= BIG;
        *e -= 1.0;
    }
    true
}

/// Order zero near a pole, with the difference of successive unnormalized values.
fn run_zonal(count: usize, x: f64, mut sink: impl FnMut(usize, f64)) {
    let offset = x.abs() - 1.0;
    let (mut value, mut difference) = (1.0, 0.0);
    for i in 0..count {
        // i is at most 16384 here, so the conversion is exact.
        let degree = f64::from(u32::try_from(i).unwrap_or(u32::MAX));
        let sign = if x < 0.0 && i % 2 != 0 { -1.0 } else { 1.0 };
        sink(
            i,
            sign * value * libm::sqrt(2.0 * degree + 1.0) * INV_SQRT_4PI,
        );
        let next_degree = degree + 1.0;
        difference = (degree * difference + (2.0 * degree + 1.0) * offset * value) / next_degree;
        value += difference;
    }
}

/// The upward recurrence from the start value `(v, e)` of the order `m`.
fn run(
    m: usize,
    count: usize,
    start: (f64, f64),
    x: f64,
    coef: impl Fn(usize, f64) -> (f64, f64),
    mut sink: impl FnMut(usize, f64),
) {
    if m == 0 && x.abs() > 1.0 - 1.0 / 1024.0 {
        run_zonal(count, x, sink);
        return;
    }
    let (v, mut e) = start;
    // m is at most 16384 here, so the conversion is exact.
    let mf = f64::from(u32::try_from(m).unwrap_or(u32::MAX));
    let (mut prev, mut cur) = (0.0_f64, v);
    for i in 0..count {
        sink(i, unscale(cur, e));
        if i + 1 < count {
            let (a, b) = coef(i, mf);
            let next = a * (x * cur - b * prev);
            prev = cur;
            cur = next;
            if e < 0.0 && cur.abs() > LIMIT {
                cur *= SMALL;
                prev *= SMALL;
                e += 1.0;
            }
        }
    }
}

/// Number of slots for the start value of one ring: three for the fraction, one for its power
/// of 2 as two factors, and one for the exponent of the scaling.
pub(crate) const STATE_LEN: usize = 6;

/// Write the start state `(v, e)` of a ring. The value `v` is stored as a fraction in [0.5, 1)
/// and a power of 2, so that the parts stay in the range of `f32`.
fn state_store<T: Float>(state: &mut [T], v: f64, e: f64) {
    if v == 0.0 {
        // Keep the sign of the zero.
        for (dst, src) in state.iter_mut().zip([v, 0.0, 0.0, 1.0, 1.0, e]) {
            *dst = T::from_f64(src);
        }
        return;
    }
    let bits = v.to_bits();
    let field = i32::try_from((bits >> 52) & 0x7ff).unwrap_or(0);
    let fraction = f64::from_bits((bits & !(0x7ff_u64 << 52)) | (1022_u64 << 52));
    let power = field - 1022;
    let first = power / 2;
    let pow2 = |k: i32| f64::from_bits(u64::try_from(1023 + k).unwrap_or(0) << 52);
    let (parts, rest) = state.split_at_mut(3.min(state.len()));
    for (dst, src) in parts.iter_mut().zip(split::<T>(fraction)) {
        *dst = src;
    }
    for (dst, src) in rest.iter_mut().zip([pow2(first), pow2(power - first), e]) {
        *dst = T::from_f64(src);
    }
}

/// Read the start state `(v, e)` of a ring.
fn state_load<T: Float>(state: &[T]) -> (f64, f64) {
    let fraction = state.get(..3).map_or(0.0, join);
    let e = state.get(5).map_or(0.0, |t| t.to_f64());
    if fraction == 0.0 {
        return (state.first().map_or(0.0, |t| t.to_f64()), e);
    }
    let first = state.get(3).map_or(1.0, |t| t.to_f64());
    let second = state.get(4).map_or(1.0, |t| t.to_f64());
    let scale = first * second;
    (fraction * scale, e)
}

/// Set the start state of a ring to the order 0.
pub(crate) fn state_init<T: Float>(state: &mut [T]) {
    state_store(state, INV_SQRT_4PI, 0.0);
}

/// Move the start state of a ring from the order `m - 1` to the order `m`, with the factor table
/// from `fill_start`. Do it for each order in turn, from 1.
pub(crate) fn state_advance<T: Float>(m: usize, cosine: T, start: &[T], state: &mut [T]) {
    let factor = match start.get(3 * (m - 1)..3 * m) {
        Some(parts) => join(parts),
        None => 0.0,
    };
    let (mut v, mut e) = state_load(state);
    if v == 0.0 {
        return;
    }
    advance(&mut v, &mut e, factor, cosine.to_f64());
    state_store(state, v, e);
}

/// Like [`column_from_table`], with the start value of the ring from `state_advance`.
pub(crate) fn column_from_state<T: Float>(
    m: usize,
    cosine: T,
    state: &[T],
    table: &[T],
    out: &mut [T],
) -> Result<(), Error> {
    let x = cosine.to_f64();
    check(m, out.len(), x)?;
    let count = out.len();
    let (v, e) = state_load(state);
    let coef = |i: usize, _mf: f64| table_coef(table, i);
    run(m, count, (v, e), x, coef, |i, value| {
        if let Some(slot) = out.get_mut(i) {
            *slot = T::from_f64(value);
        }
    });
    Ok(())
}

/// The coefficients of step `i` from the table of an order.
fn table_coef<T: Float>(table: &[T], i: usize) -> (f64, f64) {
    let start = 6 * i;
    match (table.get(start..start + 3), table.get(start + 3..start + 6)) {
        (Some(a), Some(b)) => (join(a), join(b)),
        _ => (0.0, 0.0),
    }
}

/// Run the recurrence and compute the coefficients on the way.
fn walk(m: usize, count: usize, x: f64, sink: impl FnMut(usize, f64)) {
    walk_with(m, count, x, |i, mf| coefficients(mf, i), start_factor, sink);
}

/// Gives the latitude part of the wave patterns on a sphere for one order and many degrees at
/// once. Use it to build a transform of your own or to check a pattern.
///
/// Write the orthonormal associated Legendre functions of order `m` for the degrees
/// `m, m + 1, ...` at `cosine`: `out[i]` is the function of degree `m + i`.
///
/// The function is `(-1)^m sqrt((2 l + 1) / (4 pi) (l - m)! / (l + m)!) P_l^m(cosine)`, with the
/// Condon-Shortley sign in the factor `(-1)^m`. The recurrence runs in `f64` with a separate
/// exponent, so it is stable to degree 4096 and beyond; a value below the range of `f64` gives 0.
///
/// # How it fits
///
/// [`synthesis`](crate::synthesis) and [`analysis`](crate::analysis) read one such column for
/// each ring. [`legendre_value`](crate::legendre_value) gives one item without a buffer. The
/// functions are [associated Legendre
/// polynomials](https://en.wikipedia.org/wiki/Associated_Legendre_polynomials) with a unit
/// norm.
///
/// # Errors
///
/// `Error::InvalidInput` names `cosine` when it is not finite or not in [-1, 1], names `m` when it
/// is above 16384, and names `out` when it reaches a degree above 16384. `Error::Length` names
/// `out` when it is empty. On an error `out` is unchanged.
///
/// # Examples
///
/// ```
/// let mut out = [0.0_f64; 3];
/// ricemath_sht::legendre_column(0, 1.0, &mut out).unwrap();
/// assert!((out[0] - 0.282_094_791_773_878_14).abs() < 1e-15);
/// assert!((out[1] - 0.488_602_511_902_919_9).abs() < 1e-15);
/// assert!(ricemath_sht::legendre_column(0, 2.0, &mut out).is_err());
/// ```
///
/// # References
///
/// - Method in `docs/methods/legendre.md#legendre_column`.
/// - Schaeffer 2013 (algorithm; not read; locator missing).
/// - Incomplete: recurrence and exponent scaling described, but no source was read; the named paper (Schaeffer 2013) was not read.
pub fn legendre_column<T: Float>(m: usize, cosine: T, out: &mut [T]) -> Result<(), Error> {
    if out.is_empty() {
        return Err(Error::Length {
            name: "out",
            expected: 1,
            found: 0,
        });
    }
    let x = cosine.to_f64();
    check(m, out.len(), x)?;
    let count = out.len();
    walk(m, count, x, |i, v| {
        if let Some(slot) = out.get_mut(i) {
            *slot = T::from_f64(v);
        }
    });
    Ok(())
}

/// Gives one value of the latitude part of a wave pattern on a sphere, for one order and one
/// degree. Use it when you need one degree and not a whole column.
///
/// The orthonormal associated Legendre function of order `m` and degree `degree` at `x`.
///
/// It is the last item of `legendre_column(m, x, out)` with `out.len() == degree - m + 1`, and it
/// needs no buffer.
///
/// # How it fits
///
/// [`synthesis_at`](crate::synthesis_at) calls it for each coefficient. For many degrees of one
/// order, [`legendre_column`](crate::legendre_column) is cheaper. See [associated Legendre
/// polynomials](https://en.wikipedia.org/wiki/Associated_Legendre_polynomials).
///
/// # Errors
///
/// `Error::InvalidInput` names `degree` when it is below `m` or above 16384, names `x` when it is
/// not finite or not in [-1, 1], and names `m` when it is above 16384.
///
/// # Examples
///
/// ```
/// let v: f64 = ricemath_sht::legendre_value(1, 1, 0.0).unwrap();
/// assert!((v + 0.345_494_149_471_335_5).abs() < 1e-15);
/// assert!(ricemath_sht::legendre_value(2, 1, 0.0_f64).is_err());
/// ```
///
/// # References
///
/// - Same method as `legendre_column`.
/// - Incomplete: same method as `legendre_column`, which is open.
pub fn legendre_value<T: Float>(m: usize, degree: usize, x: T) -> Result<T, Error> {
    if degree < m {
        return Err(Error::InvalidInput {
            name: "degree",
            reason: "must not be below m",
        });
    }
    if degree > MAX_DEGREE {
        return Err(Error::InvalidInput {
            name: "degree",
            reason: "is larger than the largest degree 16384",
        });
    }
    let xf = x.to_f64();
    if !xf.is_finite() || xf.abs() > 1.0 {
        return Err(Error::InvalidInput {
            name: "x",
            reason: "must be finite and in [-1, 1]",
        });
    }
    check(m, degree - m + 1, xf)?;
    let mut last = 0.0;
    walk(m, degree - m + 1, xf, |_, v| last = v);
    Ok(T::from_f64(last))
}

#[rustfmt::skip]
#[path = "generated/legendre.rs"]
mod forms;
pub use forms::*;
