//! The power spectrum of a scalar field on a cut sky: the coupling matrix of a mask, binning,
//! the solution for the corrected spectrum, and an apodised cap mask.
//!
//! Convention of the mask spectrum `W`: `W(l) = (|a_l0|^2 + 2 sum_(m>0) |a_lm|^2) / (2 l + 1)`
//! for the orthonormal coefficients `a_lm` of the mask, the same as [`power_spectrum`]. A mask
//! equal to 1 has `W(0) = 4 pi` and all other `W(l) = 0`. The expected spectrum of the field
//! times the mask is `<C~(l1)> = sum_(l2) M(l1, l2) C(l2)` with
//! `M(l1, l2) = (2 l2 + 1) / (4 pi) sum_(l3) (2 l3 + 1) W(l3) (l1 l2 l3; 0 0 0)^2`.
//! This follows from the product of two harmonics and the Gaunt coefficient of
//! [`gaunt`](crate::gaunt). Only scalar fields are covered.
//!
//! Method (`read: none`, `locator: missing`): derived from the definition above. The matrix is a
//! sum over the third degree of the 3j family of [`wigner_3j_all`]. The solve is Gauss-Jordan
//! elimination with partial pivoting. No paper and no code of another library was read.

use crate::{Error, Float, gauss_legendre_rings, legendre_column, wigner_3j_all};
use core::f64::consts::PI;
use num_core::measured::{Measured, Uncertain};

/// The largest degree `top` of a coupling matrix.
const TOP_MAX: usize = 1023;

fn bad(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn length(name: &'static str, found: usize, expected: usize) -> Result<(), Error> {
    if found == expected {
        Ok(())
    } else {
        Err(Error::Length {
            name,
            expected,
            found,
        })
    }
}

fn num(v: usize) -> f64 {
    f64::from(u32::try_from(v).unwrap_or(u32::MAX))
}

/// Writes the coupling matrix of a mask for the degrees `0 ..= top`.
///
/// `w[l]` is the power spectrum of the mask (see the module text for its convention; the unit is
/// the square of the unit of the mask). A degree beyond `w.len()` counts as 0, so give `w` up to
/// degree `2 * top`. `out` holds `(top + 1)^2` values, row by row: `out[l1 * (top + 1) + l2]`
/// is `M(l1, l2)`, without a unit. A mask equal to 1 gives the unit matrix.
///
/// # How it fits
///
/// Get `w` from [`power_spectrum`](crate::power_spectrum) of the mask coefficients, or from
/// [`apodised_cap_spectrum`]. Bin it with [`bin_matrix`], then solve with [`decouple`].
///
/// # Errors
/// [`Error::InvalidInput`] naming `top` when it is above 1023, and `w` when it is empty or has a
/// value that is not finite or is negative, or when a result is not finite. [`Error::Length`] naming `out`. `out` is unchanged on
/// an error.
///
/// # Examples
/// ```
/// use ricemath_sht::mask_coupling;
/// let w = [4.0 * core::f64::consts::PI, 0.0, 0.0]; // the mask 1
/// let mut m = [0.0_f64; 4];
/// mask_coupling(&w, 1, &mut m)?;
/// assert!((m[0] - 1.0).abs() < 1e-14 && (m[3] - 1.0).abs() < 1e-14 && m[1].abs() < 1e-14);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/masked.md#mask_coupling`.
/// - Incomplete: formula stated in the module doc; the full derivation and a read source are missing.
pub fn mask_coupling<T: Float>(w: &[T], top: usize, out: &mut [T]) -> Result<(), Error> {
    if top > TOP_MAX {
        return Err(bad("top", "must be at most 1023"));
    }
    if w.is_empty() || w.iter().any(|v| !v.is_finite() || *v < T::ZERO) {
        return Err(bad("w", "must be not empty, finite and not negative"));
    }
    let n = top + 1;
    length("out", out.len(), n * n)?;
    let mut buf = [0.0_f64; 2 * TOP_MAX + 1];
    // Pass 0 checks that each value is finite and writes nothing; pass 1 writes.
    for pass in 0..2 {
        for l1 in 0..n {
            for l2 in l1..n {
                let Some(family) = buf.get_mut(..2 * l1 + 1) else {
                    return Err(bad("top", "must be at most 1023"));
                };
                let first = wigner_3j_all(l1, l2, 0, 0, family)?;
                let mut sum = 0.0;
                for (i, f) in family.iter().enumerate() {
                    let l3 = first + i;
                    let wl = w.get(l3).map_or(0.0, |v| v.to_f64());
                    sum += (2.0 * num(l3) + 1.0) * wl * f * f;
                }
                let upper = (2.0 * num(l2) + 1.0) / (4.0 * PI) * sum;
                let lower = (2.0 * num(l1) + 1.0) / (4.0 * PI) * sum;
                if pass == 0 {
                    if !upper.is_finite() || !lower.is_finite() {
                        return Err(bad("w", "gives a coupling value that is not finite"));
                    }
                    continue;
                }
                if let Some(o) = out.get_mut(l1 * n + l2) {
                    *o = T::from_f64(upper);
                }
                if let Some(o) = out.get_mut(l2 * n + l1) {
                    *o = T::from_f64(lower);
                }
            }
        }
    }
    Ok(())
}

/// Checks the bin edges and gives the number of bins.
fn edges_valid(edges: &[usize], limit: usize) -> Result<usize, Error> {
    if edges.len() < 2 || edges.windows(2).any(|p| p.first() >= p.get(1)) {
        return Err(bad("edges", "need 2 or more edges that rise strictly"));
    }
    if edges.last().is_some_and(|e| *e > limit) {
        return Err(bad("edges", "the last edge is too large"));
    }
    Ok(edges.len() - 1)
}

fn pair(p: &[usize]) -> (usize, usize) {
    (
        p.first().copied().unwrap_or(0),
        p.get(1).copied().unwrap_or(0),
    )
}

/// Bins a coupling matrix: bin `b` holds the degrees `edges[b] .. edges[b + 1]`.
///
/// The binned estimate is the mean of `C~(l)` over a bin. The true spectrum is taken as constant
/// inside each bin. So `K(b, c) = (1 / n_b) sum over l1 in b and l2 in c of M(l1, l2)`, where
/// `n_b` is the number of degrees of bin `b`. `m` is the matrix of [`mask_coupling`] for `top`.
/// `out` holds `(edges.len() - 1)^2` values, row by row, without a unit.
///
/// # How it fits
/// Bin the measured spectrum with [`bin_spectrum`], then call [`decouple`].
///
/// # Errors
/// [`Error::InvalidInput`] naming `top` (above 1023) or `edges` (fewer than 2, not strictly
/// rising, or a last edge above `top + 1`). [`Error::Length`] naming `m` or `out`. `out` is unchanged on an error.
///
/// # Examples
/// ```
/// use ricemath_sht::bin_matrix;
/// let m = [1.0_f64, 0.0, 0.0, 1.0]; // unit matrix, top = 1
/// let mut k = [0.0_f64];
/// bin_matrix(&m, 1, &[0, 2], &mut k)?;
/// assert_eq!(k, [1.0]);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/masked.md#bin_matrix`.
/// - Complete.
pub fn bin_matrix<T: Float>(
    m: &[T],
    top: usize,
    edges: &[usize],
    out: &mut [T],
) -> Result<(), Error> {
    if top > TOP_MAX {
        return Err(bad("top", "must be at most 1023"));
    }
    let n = top + 1;
    length("m", m.len(), n * n)?;
    if m.iter().any(|v| !v.is_finite()) {
        return Err(bad("m", "must be finite"));
    }
    let nb = edges_valid(edges, n)?;
    length("out", out.len(), nb * nb)?;
    for (b, rows) in edges.windows(2).enumerate() {
        let (r0, r1) = pair(rows);
        for (c, cols) in edges.windows(2).enumerate() {
            let (c0, c1) = pair(cols);
            let mut sum = 0.0;
            for l1 in r0..r1 {
                for l2 in c0..c1 {
                    sum += m.get(l1 * n + l2).map_or(0.0, |v| v.to_f64());
                }
            }
            if let Some(o) = out.get_mut(b * nb + c) {
                *o = T::from_f64(sum / num(r1 - r0));
            }
        }
    }
    Ok(())
}

/// Bins a spectrum: `out[b]` is the mean of `c[l]` for `l` in `edges[b] .. edges[b + 1]`.
///
/// `c` has the unit of the spectrum, and `out` has the same unit.
///
/// # Errors
/// [`Error::InvalidInput`] naming `edges` (fewer than 2, not strictly rising, or a last edge
/// above `c.len()`). [`Error::Length`] naming `out`. `out` is unchanged on an error.
///
/// # Examples
/// ```
/// let mut out = [0.0_f64; 2];
/// ricemath_sht::bin_spectrum(&[1.0, 3.0, 5.0, 7.0], &[0, 2, 4], &mut out)?;
/// assert_eq!(out, [2.0, 6.0]);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/masked.md#bin_spectrum`.
/// - Complete.
pub fn bin_spectrum<T: Float>(c: &[T], edges: &[usize], out: &mut [T]) -> Result<(), Error> {
    let nb = edges_valid(edges, c.len())?;
    length("out", out.len(), nb)?;
    if c.iter().any(|v| !v.is_finite()) {
        return Err(bad("c", "must be finite"));
    }
    for (o, p) in out.iter_mut().zip(edges.windows(2)) {
        let (a, b) = pair(p);
        let sum: f64 = c.get(a..b).unwrap_or(&[]).iter().map(|v| v.to_f64()).sum();
        *o = T::from_f64(sum / num(b - a));
    }
    Ok(())
}

/// Bins independent measured spectrum values and their standard deviations.
///
/// For a bin of `n` values, the result is their mean and its standard deviation is
/// `sqrt(sum(s_i^2)) / n`. The derivative of the mean is `1 / n` for each input.
/// Values and standard deviations have the spectrum unit. Values match [`bin_spectrum`]
/// bit for bit. The bins do not overlap, so independent inputs give independent bins.
///
/// Precision: sums use `f64`, as in [`bin_spectrum`]. Deviations use a scaled `hypot`
/// norm to avoid intermediate overflow and underflow. The linear propagation is exact.
///
/// # Errors
/// The errors of [`bin_spectrum`] for `edges`, non-finite input values or the output length.
/// `out` is unchanged on an error. [`num_core::measured::Measured`] checks standard deviations.
///
/// # Examples
/// ```
/// use num_core::measured::{Measured, Uncertain};
/// let c = [Measured::new(1.0_f64, 3.0).unwrap(), Measured::new(3.0, 4.0).unwrap()];
/// let mut out = [Uncertain { value: 0.0, std_dev: 0.0, warning: None }];
/// ricemath_sht::bin_spectrum_u(&c, &[0, 2], &mut out)?;
/// assert_eq!((out[0].value, out[0].std_dev), (2.0, 2.5));
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/uncertain-rest-2.md#bin_spectrum_u`.
/// - Complete.
pub fn bin_spectrum_u(
    c: &[Measured<f64>],
    edges: &[usize],
    out: &mut [Uncertain<f64>],
) -> Result<(), Error> {
    let nb = edges_valid(edges, c.len())?;
    length("out", out.len(), nb)?;
    if c.iter().any(|v| !v.value().is_finite()) {
        return Err(bad("c", "must be finite"));
    }
    for (o, p) in out.iter_mut().zip(edges.windows(2)) {
        let (a, b) = pair(p);
        let bin = c.get(a..b).unwrap_or(&[]);
        let sum: f64 = bin.iter().map(Measured::value).sum();
        let scale = bin.iter().fold(0.0_f64, |s, v| s.max(v.std_dev()));
        let deviation = if scale == 0.0 {
            0.0
        } else {
            let norm = bin
                .iter()
                .fold(0.0, |s, v| libm::hypot(s, v.std_dev() / scale));
            scale * (norm / num(b - a))
        };
        *o = Uncertain {
            value: sum / num(b - a),
            std_dev: deviation,
            warning: None,
        };
    }
    Ok(())
}

/// The length of the `work` slice of [`decouple`] and [`decouple_u`] for `n` bins.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_sht::decouple_work_len(3), 18);
/// ```
///
/// # References
///
/// - Method in `docs/methods/masked.md#decouple_work_len`.
/// - Complete.
#[must_use]
pub const fn decouple_work_len(n: usize) -> usize {
    n.saturating_mul(n).saturating_mul(2)
}

/// Gauss-Jordan elimination with partial pivoting on the rows `[K | I]`; `tiny` is the smallest pivot.
fn eliminate(work: &mut [f64], n: usize, tiny: f64) -> Result<(), Error> {
    let w = 2 * n;
    for col in 0..n {
        let mut best = col;
        let mut best_abs = 0.0_f64;
        for r in col..n {
            let a = work.get(r * w + col).map_or(0.0, |x| x.abs());
            if a > best_abs {
                best_abs = a;
                best = r;
            }
        }
        if best_abs.partial_cmp(&tiny) != Some(core::cmp::Ordering::Greater) {
            return Err(bad(
                "k",
                "the coupling matrix cannot be solved: use wider bins",
            ));
        }
        if best != col {
            for j in 0..w {
                work.swap(best * w + j, col * w + j);
            }
        }
        let pivot = work.get(col * w + col).copied().unwrap_or(1.0);
        for j in 0..w {
            if let Some(x) = work.get_mut(col * w + j) {
                *x /= pivot;
            }
        }
        for r in (0..n).filter(|r| *r != col) {
            let f = work.get(r * w + col).copied().unwrap_or(0.0);
            for j in 0..w {
                let p = work.get(col * w + j).copied().unwrap_or(0.0);
                if let Some(x) = work.get_mut(r * w + j) {
                    *x -= f * p;
                }
            }
        }
    }
    Ok(())
}

/// Inverts the `n` by `n` matrix `k` in `work` (rows `[K | I]`); the inverse ends in the right half.
fn invert<T: Float>(k: &[T], n: usize, work: &mut [f64]) -> Result<(), Error> {
    if n == 0 {
        return Err(bad("n", "must be at least 1"));
    }
    length("k", k.len(), n * n)?;
    length("work", work.len(), decouple_work_len(n))?;
    if k.iter().any(|v| !v.is_finite()) {
        return Err(bad("k", "must be finite"));
    }
    let w = 2 * n;
    let (mut scale, mut norm_k) = (0.0_f64, 0.0_f64);
    for (i, row) in work.chunks_exact_mut(w).enumerate() {
        let mut row_sum = 0.0_f64;
        for (j, v) in row.iter_mut().enumerate() {
            *v = if j < n {
                let a = k.get(i * n + j).map_or(0.0, |x| x.to_f64());
                scale = scale.max(a.abs());
                row_sum += a.abs();
                a
            } else if j - n == i {
                1.0
            } else {
                0.0
            };
        }
        norm_k = norm_k.max(row_sum);
    }
    eliminate(work, n, num(n) * f64::EPSILON * scale)?;
    // A condition number (infinity norm) above 1 / sqrt(epsilon) loses more than half the digits.
    let norm_inv = work
        .chunks_exact(w)
        .map(|row| {
            row.get(n..)
                .unwrap_or(&[])
                .iter()
                .map(|x| x.abs())
                .sum::<f64>()
        })
        .fold(0.0_f64, f64::max);
    if norm_k * norm_inv * libm::sqrt(f64::EPSILON) > 1.0 {
        return Err(bad(
            "k",
            "the coupling matrix cannot be solved: use wider bins",
        ));
    }
    Ok(())
}

/// Solves `K x = c` for the corrected binned spectrum `x`.
///
/// `k` is the binned matrix of [`bin_matrix`] (`n` by `n`, row by row), `c` the binned spectrum
/// of the masked field, `out` the result, in the unit of `c`. `work` has
/// [`decouple_work_len`]`(n)` values and holds `f64` for any float type. The solve is done in
/// `f64`. A matrix with a condition number (infinity norm) above `1 / sqrt(epsilon)` of `f64`,
/// about 6.7e7, is refused: more than half the digits would be lost.
///
/// # How it fits
/// Last step after [`bin_spectrum`]. [`decouple_u`] adds the uncertainty.
///
/// # Errors
/// [`Error::InvalidInput`] naming `n` (0) or `k` (not finite, or a matrix that cannot be solved:
/// the message asks for wider bins). [`Error::Length`] naming `k`, `c`, `work` or `out`.
/// `out` is unchanged on an error.
///
/// # Examples
/// ```
/// use ricemath_sht::{decouple, decouple_work_len};
/// let (k, c) = ([2.0_f64, 0.0, 0.0, 4.0], [2.0, 2.0]);
/// let (mut work, mut x) = ([0.0; decouple_work_len(2)], [0.0; 2]);
/// decouple(&k, 2, &c, &mut work, &mut x)?;
/// assert_eq!(x, [1.0, 0.5]);
/// assert!(decouple(&[1.0, 1.0, 1.0, 1.0], 2, &c, &mut work, &mut x).is_err());
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/masked.md#decouple`.
/// - Incomplete: Gauss-Jordan solve; no source is named in the code.
pub fn decouple<T: Float>(
    k: &[T],
    n: usize,
    c: &[T],
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    length("c", c.len(), n)?;
    length("out", out.len(), n)?;
    if c.iter().any(|v| !v.is_finite()) {
        return Err(bad("c", "must be finite"));
    }
    invert(k, n, work)?;
    for (o, row) in out.iter_mut().zip(work.chunks_exact(2 * n)) {
        let sum: f64 = row
            .get(n..)
            .unwrap_or(&[])
            .iter()
            .zip(c)
            .map(|(a, b)| a * b.to_f64())
            .sum();
        *o = T::from_f64(sum);
    }
    Ok(())
}

/// Like [`decouple`] and also gives the standard uncertainty of each result.
///
/// `std_dev[j]` is the standard uncertainty of `c[j]` (finite, not negative, same unit); the
/// values are independent and `k` is exact. The rule is exact for this linear solve:
/// `u(x_i)^2 = sum_j (K^-1)_ij^2 u(c_j)^2`. The values `out` equal those of [`decouple`] bit
/// for bit. Cosmic variance is not included.
///
/// # Errors
/// The errors of [`decouple`], and [`Error::InvalidInput`] naming `std_dev` for a value that is
/// not finite or is negative, and [`Error::Length`] naming `std_dev` or `uncertainty`.
/// `out` and `uncertainty` are unchanged on an error.
///
/// # Examples
/// ```
/// use ricemath_sht::{decouple_u, decouple_work_len};
/// let (mut work, mut x, mut u) = ([0.0; decouple_work_len(1)], [0.0], [0.0]);
/// decouple_u(&[2.0_f64], 1, &[4.0], &[1.0], &mut work, &mut x, &mut u)?;
/// assert_eq!((x[0], u[0]), (2.0, 0.5));
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Same method as `decouple`.
/// - Incomplete: same method as `decouple`, which is open.
pub fn decouple_u<T: Float>(
    k: &[T],
    n: usize,
    c: &[T],
    std_dev: &[T],
    work: &mut [f64],
    out: &mut [T],
    uncertainty: &mut [T],
) -> Result<(), Error> {
    length("std_dev", std_dev.len(), n)?;
    length("uncertainty", uncertainty.len(), n)?;
    if std_dev.iter().any(|s| !s.is_finite() || *s < T::ZERO) {
        return Err(bad("std_dev", "must be finite and not negative"));
    }
    decouple(k, n, c, work, out)?;
    for (u, row) in uncertainty.iter_mut().zip(work.chunks_exact(2 * n)) {
        let var: f64 = row
            .get(n..)
            .unwrap_or(&[])
            .iter()
            .zip(std_dev)
            .map(|(a, s)| (a * s.to_f64()) * (a * s.to_f64()))
            .sum();
        *u = T::from_f64(var.sqrt());
    }
    Ok(())
}

fn cap_valid<T: Float>(radius: T, width: T) -> Result<(f64, f64), Error> {
    let (r, w) = (radius.to_f64(), width.to_f64());
    if !radius.is_finite() || r <= 0.0 || r > PI {
        return Err(bad("radius", "must be in (0, pi] radians"));
    }
    if !width.is_finite() || w < 0.0 || w > r {
        return Err(bad("width", "must be in [0, radius] radians"));
    }
    Ok((r, w))
}

fn cap_value(theta: f64, r: f64, w: f64) -> f64 {
    if theta <= r - w {
        1.0
    } else if theta >= r {
        0.0
    } else {
        f64::midpoint(1.0, libm::cos(PI * (theta - (r - w)) / w))
    }
}

/// The value of an apodised cap mask at the colatitude `theta`, all angles in radians.
///
/// The cap is centred on the pole `theta = 0`. The value is 1 for `theta <= radius - width`, 0
/// for `theta >= radius`, and `(1 + cos(pi (theta - radius + width) / width)) / 2` between them.
/// With `width = 0` the edge is sharp (1 up to `radius`). The value has no unit.
///
/// # Errors
/// [`Error::InvalidInput`] naming `theta` (not in `[0, pi]`), `radius` (not in `(0, pi]`) or
/// `width` (not in `[0, radius]`).
///
/// # Examples
/// ```
/// let v: f64 = ricemath_sht::apodised_cap(0.75, 1.0, 0.5)?;
/// assert!((v - 0.5).abs() < 1e-15);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/masked.md#apodised_cap`.
/// - Complete.
pub fn apodised_cap<T: Float>(theta: T, radius: T, width: T) -> Result<T, Error> {
    let t = theta.to_f64();
    if !theta.is_finite() || !(0.0..=PI).contains(&t) {
        return Err(bad("theta", "must be in [0, pi] radians"));
    }
    let (r, w) = cap_valid(radius, width)?;
    Ok(T::from_f64(cap_value(t, r, w)))
}

/// The length of the `work` slice of [`apodised_cap_spectrum`] for the top degree `top`.
///
/// # Examples
///
/// ```
/// // 2 * (2 * 4 + 32) + 2 * (4 + 1) = 90
/// assert_eq!(ricemath_sht::apodised_cap_work_len(4), 90);
/// ```
///
/// # References
///
/// - Method in `docs/methods/masked.md#apodised_cap_work_len`.
/// - Complete.
#[must_use]
pub const fn apodised_cap_work_len(top: usize) -> usize {
    top.saturating_mul(6).saturating_add(66)
}

/// Writes `W(l)` for `l` in `0 ..= top` for the apodised cap of [`apodised_cap`].
///
/// `out.len()` is `top + 1`; `top` is at most 2046. `work` has [`apodised_cap_work_len`]`(top)`
/// values (`f64`). The mask is symmetric about the pole, so only `m = 0` is not zero:
/// `a_l0 = 2 pi` times the integral of the mask times `Y_l0` over `sin(theta) d theta`, and
/// `W(l) = a_l0^2 / (2 l + 1)`. The integral is Gauss-Legendre quadrature in `theta` on the two
/// smooth pieces of the mask, with `2 top + 32` nodes each. `W` has the unit of the mask squared.
///
/// # Errors
/// [`Error::InvalidInput`] naming `top`, `radius` or `width`; [`Error::Length`] naming `out` or
/// `work`. `out` is unchanged on an error.
///
/// # Examples
/// ```
/// use ricemath_sht::{apodised_cap_spectrum, apodised_cap_work_len};
/// let mut work = [0.0; apodised_cap_work_len(2)];
/// let mut w = [0.0_f64; 3];
/// apodised_cap_spectrum(core::f64::consts::PI, 0.0, 2, &mut work, &mut w)?; // the whole sphere
/// assert!((w[0] - 4.0 * core::f64::consts::PI).abs() < 1e-12 && w[1].abs() < 1e-12);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/masked.md#apodised_cap_spectrum`.
/// - Incomplete: quadrature on the two pieces of the mask; no source is named in the code.
pub fn apodised_cap_spectrum<T: Float>(
    radius: T,
    width: T,
    top: usize,
    work: &mut [f64],
    out: &mut [T],
) -> Result<(), Error> {
    if top > 2 * TOP_MAX {
        return Err(bad("top", "must be at most 2046"));
    }
    let (r, wd) = cap_valid(radius, width)?;
    length("out", out.len(), top + 1)?;
    length("work", work.len(), apodised_cap_work_len(top))?;
    let nodes = 2 * top + 32;
    let (rule, rest) = work.split_at_mut(2 * nodes);
    let (xs, ws) = rule.split_at_mut(nodes);
    let (acc, column) = rest.split_at_mut(top + 1);
    gauss_legendre_rings(xs, ws)?;
    acc.fill(0.0);
    // The piece [0, r - wd] has the mask 1; the piece [r - wd, r] has the taper.
    for (lo, hi) in [(0.0, r - wd), (r - wd, r)] {
        if hi <= lo {
            continue;
        }
        let (mid, half) = (f64::midpoint(hi, lo), 0.5 * (hi - lo));
        for (x, wt) in xs.iter().zip(ws.iter()) {
            let theta = mid + half * x;
            let weight = half * wt * libm::sin(theta) * cap_value(theta, r, wd);
            legendre_column(0, libm::cos(theta), column)?;
            for (a, y) in acc.iter_mut().zip(column.iter()) {
                *a += weight * y;
            }
        }
    }
    for (l, (o, a)) in out.iter_mut().zip(acc.iter()).enumerate() {
        let a_l0 = 2.0 * PI * a;
        *o = T::from_f64(a_l0 * a_l0 / (2.0 * num(l) + 1.0));
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/mod.rs"]
mod forms;
pub use forms::*;
