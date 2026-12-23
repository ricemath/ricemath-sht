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
fn unscale(v: f64, e: i32) -> f64 {
    if e == 0 {
        return v;
    }
    if e < -8 {
        return 0.0;
    }
    let mut r = v;
    for _ in 0..e.unsigned_abs() {
        r *= SMALL;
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

/// Run the recurrence for the degrees `m` to `m + count - 1` and give each value to `sink`.
fn walk(m: usize, count: usize, x: f64, mut sink: impl FnMut(usize, f64)) {
    let s = libm::sqrt((1.0 - x * x).max(0.0));
    let mut v = INV_SQRT_4PI;
    let mut e: i32 = 0;
    let mut k = 1.0_f64;
    for _ in 0..m {
        v *= -libm::sqrt((2.0 * k + 1.0) / (2.0 * k)) * s;
        k += 1.0;
        if v == 0.0 {
            break;
        }
        if v.abs() < TINY {
            v *= BIG;
            e -= 1;
        }
    }
    // m is at most 16384 here, so the conversion is exact.
    let mf = f64::from(u32::try_from(m).unwrap_or(u32::MAX));
    let mut l = mf;
    let (mut prev, mut cur) = (0.0_f64, v);
    for i in 0..count {
        sink(i, unscale(cur, e));
        if i + 1 < count {
            let n = l + 1.0;
            l = n;
            let l = n - 1.0;
            let a = libm::sqrt((4.0 * n * n - 1.0) / (n * n - mf * mf));
            let b = libm::sqrt((l * l - mf * mf) / (4.0 * l * l - 1.0).max(1.0));
            let next = a * (x * cur - b * prev);
            prev = cur;
            cur = next;
            if e < 0 && cur.abs() > LIMIT {
                cur *= SMALL;
                prev *= SMALL;
                e += 1;
            }
        }
    }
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
