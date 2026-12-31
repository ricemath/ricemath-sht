//! Spin-weighted spherical harmonics, transforms on the equal-area grid and the rings of that grid.
//!
//! The spin-weighted function is `(-1)^s sqrt((2l+1)/(4 pi)) d^l_(m,-s)(theta) e^(i m phi)`.
//! The grid has `4 n_side - 1` rings and `12 n_side^2` pixels of equal area (Gorski et al. 2005).
//! A map holds the pixels ring by ring, from the north, and each ring from its first longitude
//! eastward. Coefficients of a complex field have order `m` from `-top` to `top` and degree `l`
//! from `|m|` to `top`: see [`spin_coefficient_index`]. Coefficients of a degree below `|spin|`
//! are not used by synthesis, and analysis sets them to zero.
//! The errors of two samples are independent. Real and imaginary parts have their own
//! `std_dev`: one value for all parts, or the interleaved pairs for each sample.
use crate::{Complex, ComplexVariance, Error, Float};

/// The largest degree and the largest `n_side`.
const LIMIT: usize = 4096;
const STEP: f64 = 1e100;
const STEP_LN: f64 = 230.258_509_299_404_6;
const FOUR_PI: f64 = 4.0 * core::f64::consts::PI;

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}
fn num(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(0))
}
fn small(i: usize) -> i32 {
    i32::try_from(i).unwrap_or(0)
}
fn at<T: Float>(a: &[T], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(T::ZERO).to_f64()
}
fn put<T: Float>(a: &mut [T], i: usize, v: f64) {
    if let Some(x) = a.get_mut(i) {
        *x = T::from_f64(v);
    }
}
fn cat<T: Float>(a: &[Complex<T>], i: usize) -> (f64, f64) {
    a.get(i)
        .map_or((0.0, 0.0), |v| (v.re.to_f64(), v.im.to_f64()))
}
fn cput<T: Float>(a: &mut [Complex<T>], i: usize, v: (f64, f64)) {
    if let Some(x) = a.get_mut(i) {
        *x = Complex::new(T::from_f64(v.0), T::from_f64(v.1));
    }
}
fn check_spin(spin: i32) -> Result<(), Error> {
    if (-2..=2).contains(&spin) {
        Ok(())
    } else {
        Err(invalid("spin", "must be from -2 to 2"))
    }
}
fn length(name: &'static str, found: usize, expected: usize) -> Result<(), Error> {
    if found < expected {
        return Err(Error::Length {
            name,
            expected,
            found,
        });
    }
    Ok(())
}
fn exact(name: &'static str, found: usize, expected: usize) -> Result<(), Error> {
    if found != expected {
        return Err(Error::Length {
            name,
            expected,
            found,
        });
    }
    Ok(())
}

/// Walk `count` degrees of the spin function from degree `max(|m|, |spin|)`, without the phase.
/// The recurrence in degree runs on a scaled value, so a start below the range of `f64` is exact.
fn walk(spin: i32, m: i32, theta: f64, count: usize, mut f: impl FnMut(usize, f64)) {
    let (a, b) = (m, -spin);
    let l0 = m.abs().max(spin.abs());
    let (s, c) = libm::sincos(0.5 * theta);
    let cosb = libm::cos(theta);
    let s0 = (b - a).max(0);
    let p = 2 * l0 + b - a - 2 * s0;
    let q = a - b + 2 * s0;
    let lf = |n: i32| libm::lgamma(f64::from(n) + 1.0);
    let mut scale = 0.5 * (lf(l0 + a) + lf(l0 - a) + lf(l0 + b) + lf(l0 - b))
        - lf(l0 + b - s0)
        - lf(s0)
        - lf(a - b + s0)
        - lf(l0 - a - s0);
    let mut cur = if (a - b + s0).rem_euclid(2) == 1 {
        -1.0
    } else {
        1.0
    };
    for (e, x) in [(p, c), (q, s)] {
        if e > 0 {
            if x == 0.0 {
                cur = 0.0;
            } else {
                scale += f64::from(e) * libm::log(x.abs());
                if x < 0.0 && e % 2 == 1 {
                    cur = -cur;
                }
            }
        }
    }
    let sign = if spin.rem_euclid(2) == 1 { -1.0 } else { 1.0 };
    let (fa, fb) = (f64::from(a), f64::from(b));
    let mut prev = 0.0_f64;
    for i in 0..count {
        let l = l0 + small(i);
        let fl = f64::from(l);
        f(
            i,
            sign * libm::sqrt((2.0 * fl + 1.0) / FOUR_PI) * cur * libm::exp(scale),
        );
        let next = if l == 0 {
            cosb * cur
        } else {
            let f1 = fl + 1.0;
            let up = fl
                * libm::sqrt((f1 * f1 - fa * fa).max(0.0))
                * libm::sqrt((f1 * f1 - fb * fb).max(0.0));
            let down = f1
                * libm::sqrt((fl * fl - fa * fa).max(0.0))
                * libm::sqrt((fl * fl - fb * fb).max(0.0));
            ((2.0 * fl + 1.0) * (fl * (fl + 1.0) * cosb - fa * fb) * cur - down * prev) / up
        };
        prev = cur;
        cur = next;
        if cur.abs() > STEP {
            cur /= STEP;
            prev /= STEP;
            scale += STEP_LN;
        }
    }
}

fn check_point(spin: i32, m: i32, theta: f64) -> Result<(), Error> {
    check_spin(spin)?;
    if usize::try_from(m.unsigned_abs()).unwrap_or(usize::MAX) > LIMIT {
        return Err(invalid("m", "exceeds supported degree"));
    }
    if !theta.is_finite() {
        return Err(invalid("theta", "must be finite"));
    }
    Ok(())
}

fn first_degree(spin: i32, m: i32) -> usize {
    usize::try_from(m.abs().max(spin.abs())).unwrap_or(0)
}

/// Gives the spin-weighted wave patterns of one order for many degrees at once. Use it to build
/// a transform of your own for fields that have spin.
///
/// The spin-weighted function of order `m` for the degrees from `max(|m|, |spin|)`, without the
/// factor `e^(i m phi)`. `out[i]` is the value for degree `max(|m|, |spin|) + i`; the number of
/// degrees is `out.len()`. The three-term recurrence in degree is scaled, so large orders do
/// not underflow. Angles are in radians, `spin` is from -2 to 2 and the degree limit is 4096.
///
/// # How it fits
///
/// [`spin_value`](crate::spin_value) gives one item. [`spin_synthesis`](crate::spin_synthesis)
/// and [`spin_analysis`](crate::spin_analysis) use these columns. See [spin-weighted spherical
/// harmonics](https://en.wikipedia.org/wiki/Spin-weighted_spherical_harmonics).
///
/// # Errors
/// `InvalidInput` names `spin`, `m` or `theta`. `Length` names `out` when it is empty, and
/// `InvalidInput` names `out` when it reaches a degree above 4096. `out` is unchanged on an error.
///
/// # Examples
///
/// ```
/// let mut out = [0.0_f64; 2];
/// ricemath_sht::spin_column(0, 0, 0.0, &mut out)?;
/// assert!((out[0] - 0.282_094_791_773_878_14).abs() < 1e-15);
/// assert!(ricemath_sht::spin_column(3, 0, 0.0, &mut out).is_err());
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Same method as `spin_value`.
/// - Incomplete: same method as `spin_value`, which is open.
pub fn spin_column<T: Float>(spin: i32, m: i32, theta: T, out: &mut [T]) -> Result<(), Error> {
    check_point(spin, m, theta.to_f64())?;
    length("out", out.len(), 1)?;
    if first_degree(spin, m) + out.len() > LIMIT + 1 {
        return Err(invalid("out", "reaches a degree above 4096"));
    }
    walk(spin, m, theta.to_f64(), out.len(), |i, v| put(out, i, v));
    Ok(())
}

/// Gives one value of the spin-weighted wave pattern of one degree and one order. Use it to
/// check a single pattern of a field that has spin.
///
/// The value of the spin-weighted function of order `m` and degree `degree` at `theta`, without
/// the factor `e^(i m phi)`. It needs no buffer. It is the last item of [`spin_column`] for the
/// same arguments.
///
/// # How it fits
///
/// [`spin_column`](crate::spin_column) gives many degrees at once.
/// [`spin_synthesis`](crate::spin_synthesis) and [`spin_analysis`](crate::spin_analysis) use
/// these patterns. See [spin-weighted spherical
/// harmonics](https://en.wikipedia.org/wiki/Spin-weighted_spherical_harmonics).
///
/// # Errors
/// `InvalidInput` names `spin`, `m`, `theta`, or `degree` when it is below `max(|m|, |spin|)`
/// or above 4096.
///
/// # Examples
///
/// ```
/// let v: f64 = ricemath_sht::spin_value(0, 0, 0, 1.0)?;
/// assert!((v - 0.282_094_791_773_878_14).abs() < 1e-15);
/// assert!(ricemath_sht::spin_value::<f64>(2, 0, 1, 1.0).is_err());
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/spin.md#spin_value`.
/// - Goldberg 1967 (formula; not read; locator missing).
/// - Incomplete: Goldberg 1967 is named but not read; the function is not derived.
pub fn spin_value<T: Float>(spin: i32, m: i32, degree: usize, theta: T) -> Result<T, Error> {
    check_point(spin, m, theta.to_f64())?;
    let l0 = first_degree(spin, m);
    if degree < l0 || degree > LIMIT {
        return Err(invalid("degree", "must be from max(|m|, |spin|) to 4096"));
    }
    let mut last = 0.0;
    walk(spin, m, theta.to_f64(), degree - l0 + 1, |_, v| last = v);
    Ok(T::from_f64(last))
}

/// The cosine, the number of pixels and the first longitude of ring `i` (from 1).
fn ring(n: usize, i: usize) -> (f64, usize, f64) {
    let near = i.min(4 * n - i);
    let (z, count, shift) = if near < n {
        (num(3 * n * n - near * near) / num(3 * n * n), 4 * near, 0.5)
    } else {
        (
            num(4 * n - 2 * near) / num(3 * n),
            4 * n,
            if (near + 1 - n) % 2 == 1 { 0.5 } else { 0.0 },
        )
    };
    let z = if near == i { z } else { -z };
    (z, count, core::f64::consts::TAU * shift / num(count))
}

/// Lists the rings of the equal-area pixel grid: for each ring the cosine of the colatitude,
/// the number of pixels and the first longitude. Use it to place the pixels.
///
/// The rings of the equal-area grid with `12 n_side^2` pixels (Gorski et al. 2005).
/// There are `4 n_side - 1` rings from the north. For each ring `out` holds three values: the
/// cosine of the colatitude of its pixel centres, the number of pixels, and the first longitude
/// in radians. All pixels have the same area.
///
/// # How it fits
///
/// [`equal_area_pixels`](crate::equal_area_pixels) gives the total number of pixels. The map of
/// [`spin_synthesis`](crate::spin_synthesis) holds the pixels ring by ring in this order. The
/// layout is that of [HEALPix](https://en.wikipedia.org/wiki/HEALPix).
///
/// # Errors
/// `InvalidInput` names `n_side` when it is 0 or above 4096. `Length` names `out` when its length
/// is not `3 * (4 * n_side - 1)`. `out` is unchanged on an error.
///
/// # Examples
///
/// ```
/// let mut out = [0.0_f64; 9];
/// ricemath_sht::equal_area_rings(1, &mut out)?;
/// assert_eq!(out[1], 4.0);
/// assert!((out[0] - 2.0 / 3.0).abs() < 1e-15);
/// assert!(ricemath_sht::equal_area_rings(0, &mut out).is_err());
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/spin.md#equal_area_rings`.
/// - Gorski 2005 (constants; not read; locator missing).
/// - Incomplete: Gorski et al. 2005 is named but not read.
pub fn equal_area_rings<T: Float>(n_side: usize, out: &mut [T]) -> Result<(), Error> {
    check_side(n_side)?;
    exact("out", out.len(), 3 * (4 * n_side - 1))?;
    for (k, row) in out.chunks_exact_mut(3).enumerate() {
        let (z, count, phi) = ring(n_side, k + 1);
        put(row, 0, z);
        put(row, 1, num(count));
        put(row, 2, phi);
    }
    Ok(())
}

fn check_side(n_side: usize) -> Result<(), Error> {
    if n_side == 0 || n_side > LIMIT {
        return Err(invalid("n_side", "must be from 1 to 4096"));
    }
    Ok(())
}

/// Tells how many work slots the spin transforms need for a top degree. Call it before you make
/// the scratch buffer.
///
/// The scratch length that the transforms need for degree `top`: `5 * top + 3`.
///
/// # How it fits
///
/// It is the spin counterpart of [`Grid::scratch_len`](crate::Grid::scratch_len). Use it with
/// [`spin_synthesis`](crate::spin_synthesis) and [`spin_analysis`](crate::spin_analysis).
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_sht::spin_scratch_len(4), 23);
/// ```
///
/// # References
///
/// - Method in `docs/methods/spin.md#spin_scratch_len`.
/// - Complete.
#[must_use]
pub const fn spin_scratch_len(top: usize) -> usize {
    top.saturating_mul(5).saturating_add(3)
}

/// Gives the number of pixels of the equal-area grid. Use it to make a map buffer of the right
/// size.
///
/// The number of pixels of the grid: `12 n_side^2`.
///
/// # How it fits
///
/// The map that [`spin_synthesis`](crate::spin_synthesis) writes and
/// [`spin_analysis`](crate::spin_analysis) reads has this length.
/// [`equal_area_rings`](crate::equal_area_rings) gives the layout.
///
/// # Errors
/// `InvalidInput` names `n_side` when it is 0 or above 4096.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_sht::equal_area_pixels(2)?, 48);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/spin.md#equal_area_pixels`.
/// - Gorski 2005 (see-also; not read; locator missing).
/// - Complete.
pub fn equal_area_pixels(n_side: usize) -> Result<usize, Error> {
    if n_side
        .checked_mul(n_side)
        .and_then(|v| v.checked_mul(12))
        .is_none()
    {
        return Err(Error::Overflow {
            function: "equal_area_pixels",
        });
    }
    check_side(n_side)?;
    Ok(12 * n_side * n_side)
}

/// Tells where the coefficient of one degree and one order sits in the coefficient array of a
/// spin field. Use it to read or write one coefficient.
///
/// The index of degree `l` and order `m` (from `-l` to `l`) in the coefficients of a complex field
/// of top degree `top`: the orders go from `-top` to `top` and the degrees rise inside an order.
/// The length of the coefficients is `(top + 1)^2`.
///
/// # How it fits
///
/// [`spin_synthesis`](crate::spin_synthesis) and [`spin_analysis`](crate::spin_analysis) use
/// this layout. The layout for real maps is [`coefficient_index`](crate::coefficient_index).
///
/// # Errors
/// `InvalidInput` names `top`, `l` or `m`.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_sht::spin_coefficient_index(1, 0, 0)?, 1);
/// assert!(ricemath_sht::spin_coefficient_index(1, 0, 1).is_err());
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/spin.md#spin_coefficient_index`.
/// - Complete.
pub fn spin_coefficient_index(top: usize, l: usize, m: i32) -> Result<usize, Error> {
    if top > LIMIT {
        return Err(invalid("top", "exceeds supported degree"));
    }
    let j = usize::try_from(m.unsigned_abs()).unwrap_or(usize::MAX);
    if l > top {
        return Err(invalid("l", "must not exceed top"));
    }
    if j > l {
        return Err(invalid("m", "must not exceed l in absolute value"));
    }
    Ok(block(top, m) + l - j)
}

fn block(top: usize, m: i32) -> usize {
    let j = usize::try_from(m.unsigned_abs()).unwrap_or(0);
    if m < 0 {
        let t = top - j;
        t * (t + 1) / 2
    } else {
        top * (top + 1) / 2 + j * (top + 1) - j * j.saturating_sub(1) / 2
    }
}

fn orders(top: usize) -> impl Iterator<Item = i32> {
    -small(top)..=small(top)
}

/// The number of degrees of order `m` that a transform of top degree `top` uses.
fn used(spin: i32, m: i32, top: usize) -> usize {
    let l0 = first_degree(spin, m);
    if l0 > top { 0 } else { top - l0 + 1 }
}

fn column<T: Float>(spin: i32, m: i32, theta: f64, top: usize, col: &mut [T]) -> usize {
    let n = used(spin, m, top);
    walk(spin, m, theta, n, |i, v| put(col, i, v));
    n
}

/// The coefficient index of the first used degree of order `m`.
fn start(spin: i32, m: i32, top: usize) -> usize {
    block(top, m) + first_degree(spin, m) - usize::try_from(m.unsigned_abs()).unwrap_or(0)
}

/// The phase `m * (phi0 + 2 pi j / count)` with the multiple of the full turn removed.
fn angle(m: i32, j: usize, count: usize, phi0: f64) -> f64 {
    let k = (i64::from(m) * i64::try_from(j).unwrap_or(0))
        .rem_euclid(i64::try_from(count).unwrap_or(1));
    f64::from(m) * phi0
        + core::f64::consts::TAU * f64::from(i32::try_from(k).unwrap_or(0)) / num(count)
}

fn check_shape(
    spin: i32,
    n_side: usize,
    top: usize,
    coefficients: usize,
    map: usize,
    scratch: usize,
) -> Result<(), Error> {
    check_spin(spin)?;
    check_side(n_side)?;
    if top > LIMIT {
        return Err(invalid("top", "exceeds supported degree"));
    }
    exact("coefficients", coefficients, (top + 1) * (top + 1))?;
    exact("map", map, 12 * n_side * n_side)?;
    length("scratch", scratch, spin_scratch_len(top))
}

fn all_finite<T: Float>(v: &[Complex<T>], name: &'static str) -> Result<(), Error> {
    if v.iter().any(|x| !x.re.is_finite() || !x.im.is_finite()) {
        return Err(invalid(name, "must be finite"));
    }
    Ok(())
}

fn check_dev<T: Float>(std_dev: &[T], samples: usize) -> Result<(), Error> {
    if std_dev.len() != 1 {
        exact("std_dev", std_dev.len(), 2 * samples)?;
    }
    if std_dev.iter().any(|x| !x.is_finite() || *x < T::ZERO) {
        return Err(invalid("std_dev", "must be finite and nonnegative"));
    }
    Ok(())
}

/// The variances of the real and the imaginary part of sample `i`.
fn dev<T: Float>(std_dev: &[T], i: usize) -> (f64, f64) {
    let (r, m) = if std_dev.len() == 1 {
        (0, 0)
    } else {
        (2 * i, 2 * i + 1)
    };
    let (a, b) = (at(std_dev, r), at(std_dev, m));
    (a * a, b * b)
}

/// Builds a map of a field that has spin on the equal-area grid from its coefficients. Use it
/// to see the field that the coefficients describe.
///
/// Synthesize a spin-`spin` map on the equal-area grid from the coefficients.
/// Each pixel is `sum over l, m of a_lm * sY_lm`. The cost is O(pixels * top).
/// `scratch` has at least [`spin_scratch_len`]`(top)` items.
///
/// # How it fits
///
/// This is the inverse of [`spin_analysis`](crate::spin_analysis).
/// [`spin_synthesis_u`](crate::spin_synthesis_u) adds uncertainty.
/// [`equal_area_pixels`](crate::equal_area_pixels) gives the map length. See [spin-weighted
/// spherical harmonics](https://en.wikipedia.org/wiki/Spin-weighted_spherical_harmonics).
///
/// # Errors
/// `InvalidInput` names `spin`, `n_side`, `top` or `coefficients` (not finite); `Length` names
/// `coefficients` (not `(top+1)^2`), `map` (not `12 n_side^2`) or `scratch`.
/// `map` is unchanged on an error.
///
/// # Examples
///
/// ```
/// use ricemath_sht::Complex;
/// let mut a = [Complex::new(0.0_f64, 0.0); 4];
/// a[1] = Complex::new(2.0 * core::f64::consts::PI.sqrt(), 0.0);
/// let mut map = [Complex::new(0.0, 0.0); 12];
/// let mut work = [0.0; 8];
/// ricemath_sht::spin_synthesis(0, &a, 1, 1, &mut map, &mut work)?;
/// assert!((map[0].re - 1.0).abs() < 1e-12 && map[0].im.abs() < 1e-12);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/spin.md#spin_synthesis`.
/// - Incomplete: sum over the harmonics; no source is named; the grid is from a paper that was not read.
pub fn spin_synthesis<T: Float>(
    spin: i32,
    coefficients: &[Complex<T>],
    top: usize,
    n_side: usize,
    map: &mut [Complex<T>],
    scratch: &mut [T],
) -> Result<(), Error> {
    check_shape(
        spin,
        n_side,
        top,
        coefficients.len(),
        map.len(),
        scratch.len(),
    )?;
    all_finite(coefficients, "coefficients")?;
    let (col, rest) = scratch.split_at_mut(top + 1);
    let mut offset = 0;
    for i in 1..4 * n_side {
        let (z, count, phi0) = ring(n_side, i);
        let theta = libm::acos(z);
        for (k, m) in orders(top).enumerate() {
            let n = column(spin, m, theta, top, col);
            let first = start(spin, m, top);
            let mut sum = (0.0, 0.0);
            for t in 0..n {
                let (re, im) = cat(coefficients, first + t);
                let y = at(col, t);
                sum = (sum.0 + re * y, sum.1 + im * y);
            }
            put(rest, 2 * k, sum.0);
            put(rest, 2 * k + 1, sum.1);
        }
        for j in 0..count {
            let mut value = (0.0, 0.0);
            for (k, m) in orders(top).enumerate() {
                let (s, c) = libm::sincos(angle(m, j, count, phi0));
                let (re, im) = (at(rest, 2 * k), at(rest, 2 * k + 1));
                value = (value.0 + re * c - im * s, value.1 + re * s + im * c);
            }
            cput(map, offset + j, value);
        }
        offset += count;
    }
    finite_complex(map, "spin_synthesis")?;
    Ok(())
}

/// Finds the coefficients of a field that has spin, measured on the equal-area grid. Use it to
/// learn which patterns the field holds.
///
/// Analyze a spin-`spin` map on the equal-area grid: `a_lm = w * sum over pixels of f * conj(sY_lm)`
/// with the equal weight `w = 4 pi / (12 n_side^2)`.
/// The weights are equal, so the sum is not an exact quadrature: the result of a band-limited
/// map has an error. Measured with `n_side = 8`, top degree 15 and random coefficients, the largest error of a coefficient, relative to the largest coefficient, is 0.033 for spin 0 and 0.031 for spin 2. With three repeats, [`spin_analysis_refined`] gives 7e-5 and 5e-5. The function repeats the
/// analysis on the rest and makes it smaller. The cost is O(pixels * top).
///
/// # How it fits
///
/// This is the inverse of [`spin_synthesis`](crate::spin_synthesis), with the error that the
/// text above gives. For a lower error use
/// [`spin_analysis_refined`](crate::spin_analysis_refined).
/// [`spin_analysis_u`](crate::spin_analysis_u) adds uncertainty.
///
/// # Errors
/// The errors of [`spin_synthesis`], with `map` for a value that is not finite.
/// `coefficients` is unchanged on an error.
///
/// # Examples
///
/// ```
/// use ricemath_sht::Complex;
/// let map = [Complex::new(1.0_f64, 0.0); 12];
/// let mut a = [Complex::new(0.0, 0.0); 4];
/// let mut work = [0.0; 8];
/// ricemath_sht::spin_analysis(0, &map, 1, 1, &mut a, &mut work)?;
/// assert!((a[1].re - 2.0 * core::f64::consts::PI.sqrt()).abs() < 1e-12);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/spin.md#spin_analysis`.
/// - Incomplete: equal-weight sum; no source is named in the code.
pub fn spin_analysis<T: Float>(
    spin: i32,
    map: &[Complex<T>],
    n_side: usize,
    top: usize,
    coefficients: &mut [Complex<T>],
    scratch: &mut [T],
) -> Result<(), Error> {
    check_shape(
        spin,
        n_side,
        top,
        coefficients.len(),
        map.len(),
        scratch.len(),
    )?;
    all_finite(map, "map")?;
    let w = core::f64::consts::PI / (3.0 * num(n_side * n_side));
    coefficients.fill(Complex::new(T::ZERO, T::ZERO));
    let mut offset = 0;
    for i in 1..4 * n_side {
        let (z, count, phi0) = ring(n_side, i);
        let theta = libm::acos(z);
        for m in orders(top) {
            let n = column(spin, m, theta, top, scratch);
            let mut f = (0.0, 0.0);
            for j in 0..count {
                let (s, c) = libm::sincos(angle(m, j, count, phi0));
                let (re, im) = cat(map, offset + j);
                f = (f.0 + re * c + im * s, f.1 + im * c - re * s);
            }
            let first = start(spin, m, top);
            for t in 0..n {
                let y = w * at(scratch, t);
                let old = cat(coefficients, first + t);
                cput(coefficients, first + t, (old.0 + f.0 * y, old.1 + f.1 * y));
            }
        }
        offset += count;
    }
    finite_complex(coefficients, "spin_analysis")?;
    Ok(())
}

/// The work buffers of [`spin_analysis_refined`].
#[derive(Debug)]
pub struct RefineBuffers<'a, T> {
    /// Length of the map.
    pub residual: &'a mut [Complex<T>],
    /// Length of the coefficients.
    pub delta: &'a mut [Complex<T>],
    /// Scratch of [`spin_scratch_len`] values.
    pub scratch: &'a mut [T],
}

/// Finds the coefficients like [`spin_analysis`](crate::spin_analysis) and then repeats the
/// analysis on what is left over, to make the error smaller. Use it when the plain analysis is
/// not accurate enough.
///
/// Analysis that repeats on the rest: `a` starts as [`spin_analysis`] of the map; then `iterations`
/// times the map minus the synthesis of `a` is analyzed and added to `a`. It makes the error of
/// the equal-weight analysis smaller for a band-limited map. `residual` has the length of the
/// map and `delta` has the length of the coefficients.
///
/// # How it fits
///
/// It calls [`spin_analysis`](crate::spin_analysis) and
/// [`spin_synthesis`](crate::spin_synthesis). Use it in place of the plain analysis when you
/// can afford the repeats.
///
/// # Errors
/// The errors of [`spin_analysis`], and `Length` names `residual` or `delta`.
///
/// # Examples
///
/// ```
/// use ricemath_sht::Complex;
/// let map = [Complex::new(1.0_f64, 0.0); 12];
/// let (mut a, mut d) = ([Complex::new(0.0, 0.0); 4], [Complex::new(0.0, 0.0); 4]);
/// let (mut r, mut work) = ([Complex::new(0.0, 0.0); 12], [0.0; 8]);
/// let buffers = ricemath_sht::RefineBuffers { residual: &mut r, delta: &mut d, scratch: &mut work };
/// ricemath_sht::spin_analysis_refined(0, &map, 1, 1, 2, &mut a, buffers)?;
/// assert!((a[1].re - 2.0 * core::f64::consts::PI.sqrt()).abs() < 1e-3);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/spin.md#spin_analysis_refined`.
/// - Incomplete: iteration on `spin_analysis`; no source is named in the code.
pub fn spin_analysis_refined<T: Float>(
    spin: i32,
    map: &[Complex<T>],
    n_side: usize,
    top: usize,
    iterations: usize,
    coefficients: &mut [Complex<T>],
    buffers: RefineBuffers<'_, T>,
) -> Result<(), Error> {
    let RefineBuffers {
        residual,
        delta,
        scratch,
    } = buffers;
    exact("residual", residual.len(), map.len())?;
    exact("delta", delta.len(), coefficients.len())?;
    spin_analysis(spin, map, n_side, top, coefficients, scratch)?;
    for _ in 0..iterations {
        spin_synthesis(spin, coefficients, top, n_side, residual, scratch)?;
        for (r, f) in residual.iter_mut().zip(map) {
            *r = Complex::new(f.re - r.re, f.im - r.im);
        }
        spin_analysis(spin, residual, n_side, top, delta, scratch)?;
        for (a, d) in coefficients.iter_mut().zip(delta.iter()) {
            *a = Complex::new(a.re + d.re, a.im + d.im);
        }
    }
    Ok(())
}

fn put_variance<T: Float>(v: &mut [ComplexVariance<T>], i: usize, x: (f64, f64, f64)) {
    if let Some(e) = v.get_mut(i) {
        *e = ComplexVariance {
            re: T::from_f64(x.0),
            im: T::from_f64(x.1),
            covariance: T::from_f64(x.2),
        };
    }
}

/// Builds a spin map like [`spin_synthesis`](crate::spin_synthesis) and also gives the
/// variances of each pixel. Use it when your coefficients have errors.
///
/// [`spin_synthesis`] with the exact variances of the pixels.
/// `std_dev` is one value for all parts, or interleaved real and imaginary values for each
/// coefficient (`2 * (top+1)^2` items). The errors of the parts are independent. The map is
/// linear in the coefficients, so the variances are exact: for a pixel they are the sums of
/// the squares of the real and the imaginary part of each term. The sums run over the degrees
/// first, then over the orders with the squared phase. The values have the same bits as
/// [`spin_synthesis`]. `variance` has the length of the map.
///
/// # How it fits
///
/// It is the uncertainty form of [`spin_synthesis`](crate::spin_synthesis). For the other
/// direction see [`spin_analysis_u`](crate::spin_analysis_u). See [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The errors of [`spin_synthesis`], `std_dev` for a value that is negative or not finite or a
/// wrong length, and `variance` for a wrong length. Outputs are unchanged on an error.
///
/// # Examples
///
/// ```
/// use ricemath_sht::{Complex, ComplexVariance};
/// let a = [Complex::new(1.0_f64, 0.0); 4];
/// let mut map = [Complex::new(0.0, 0.0); 12];
/// let mut var = [ComplexVariance::ZERO; 12];
/// let mut work = [0.0; 8];
/// ricemath_sht::spin_synthesis_u(0, &a, &[0.0], 1, 1, &mut map, &mut var, &mut work)?;
/// assert_eq!(var[0].re, 0.0);
/// let bad = ricemath_sht::spin_synthesis_u(0, &a, &[-1.0], 1, 1, &mut map, &mut var, &mut work);
/// assert!(bad.is_err());
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Same method as `spin_synthesis`.
/// - Incomplete: same method as `spin_synthesis`, which is open.
pub fn spin_synthesis_u<T: Float>(
    spin: i32,
    coefficients: &[Complex<T>],
    std_dev: &[T],
    top: usize,
    n_side: usize,
    map: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [T],
) -> Result<(), Error> {
    check_shape(
        spin,
        n_side,
        top,
        coefficients.len(),
        map.len(),
        scratch.len(),
    )?;
    check_dev(std_dev, (top + 1) * (top + 1))?;
    exact("variance", variance.len(), map.len())?;
    spin_synthesis(spin, coefficients, top, n_side, map, scratch)?;
    let (col, rest) = scratch.split_at_mut(top + 1);
    let mut offset = 0;
    for i in 1..4 * n_side {
        let (z, count, phi0) = ring(n_side, i);
        let theta = libm::acos(z);
        for (k, m) in orders(top).enumerate() {
            let n = column(spin, m, theta, top, col);
            let first = start(spin, m, top);
            let mut g = (0.0, 0.0);
            for t in 0..n {
                let (vr, vi) = dev(std_dev, first + t);
                let y2 = at(col, t) * at(col, t);
                g = (g.0 + y2 * vr, g.1 + y2 * vi);
            }
            put(rest, 2 * k, g.0);
            put(rest, 2 * k + 1, g.1);
        }
        for j in 0..count {
            let mut v = (0.0, 0.0, 0.0);
            for (k, m) in orders(top).enumerate() {
                let (s, c) = libm::sincos(angle(m, j, count, phi0));
                let (gr, gi) = (at(rest, 2 * k), at(rest, 2 * k + 1));
                v = (
                    v.0 + c * c * gr + s * s * gi,
                    v.1 + s * s * gr + c * c * gi,
                    v.2 + s * c * (gr - gi),
                );
            }
            put_variance(variance, offset + j, v);
        }
        offset += count;
    }
    finite_variance(variance, "spin_synthesis_u")?;
    Ok(())
}

/// Finds spin coefficients like [`spin_analysis`](crate::spin_analysis) and also gives the
/// variances of each one. Use it when the pixels of your map have errors.
///
/// [`spin_analysis`] with the exact variances of the coefficients.
/// `std_dev` is one value for all parts, or interleaved real and imaginary values for each
/// pixel (`2 * 12 n_side^2` items). The errors of the parts are independent. The analysis is
/// linear in the map, so the variances are exact. For each ring and order the sums over the
/// pixels of the squared phase are done once, then they are weighted by the square of the
/// function at the ring. The coefficients have the same bits as [`spin_analysis`].
/// `variance` has the length of the coefficients.
///
/// # How it fits
///
/// It is the uncertainty form of [`spin_analysis`](crate::spin_analysis). For the other
/// direction see [`spin_synthesis_u`](crate::spin_synthesis_u). See [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The errors of [`spin_analysis`], `std_dev` for a value that is negative or not finite or a
/// wrong length, and `variance` for a wrong length. Outputs are unchanged on an error.
///
/// # Examples
///
/// ```
/// use ricemath_sht::{Complex, ComplexVariance};
/// let map = [Complex::new(1.0_f64, 0.0); 12];
/// let mut a = [Complex::new(0.0, 0.0); 4];
/// let mut var = [ComplexVariance::ZERO; 4];
/// let mut work = [0.0; 8];
/// ricemath_sht::spin_analysis_u(0, &map, &[0.0], 1, 1, &mut a, &mut var, &mut work)?;
/// assert_eq!(var[1].re, 0.0);
/// let bad = ricemath_sht::spin_analysis_u(0, &map, &[f64::NAN], 1, 1, &mut a, &mut var, &mut work);
/// assert!(bad.is_err());
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Same method as `spin_analysis`.
/// - Incomplete: same method as `spin_analysis`, which is open.
pub fn spin_analysis_u<T: Float>(
    spin: i32,
    map: &[Complex<T>],
    std_dev: &[T],
    n_side: usize,
    top: usize,
    coefficients: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [T],
) -> Result<(), Error> {
    check_shape(
        spin,
        n_side,
        top,
        coefficients.len(),
        map.len(),
        scratch.len(),
    )?;
    check_dev(std_dev, map.len())?;
    exact("variance", variance.len(), coefficients.len())?;
    spin_analysis(spin, map, n_side, top, coefficients, scratch)?;
    let w = core::f64::consts::PI / (3.0 * num(n_side * n_side));
    variance.fill(ComplexVariance::ZERO);
    let mut offset = 0;
    for i in 1..4 * n_side {
        let (z, count, phi0) = ring(n_side, i);
        let theta = libm::acos(z);
        for m in orders(top) {
            let n = column(spin, m, theta, top, scratch);
            let mut q = (0.0, 0.0, 0.0);
            for j in 0..count {
                let (s, c) = libm::sincos(angle(m, j, count, phi0));
                let (vr, vi) = dev(std_dev, offset + j);
                q = (
                    q.0 + vr * c * c + vi * s * s,
                    q.1 + vi * c * c + vr * s * s,
                    q.2 + (vi - vr) * s * c,
                );
            }
            let first = start(spin, m, top);
            for t in 0..n {
                let y2 = w * w * at(scratch, t) * at(scratch, t);
                if let Some(e) = variance.get_mut(first + t) {
                    *e = ComplexVariance {
                        re: T::from_f64(e.re.to_f64() + y2 * q.0),
                        im: T::from_f64(e.im.to_f64() + y2 * q.1),
                        covariance: T::from_f64(e.covariance.to_f64() + y2 * q.2),
                    };
                }
            }
        }
        offset += count;
    }
    finite_variance(variance, "spin_analysis_u")?;
    Ok(())
}

/// Gives `Overflow` when a result is not finite: an input of large size can overflow to infinity.
fn finite_complex<T: Float>(v: &[Complex<T>], function: &'static str) -> Result<(), Error> {
    if v.iter().all(|c| c.re.is_finite() && c.im.is_finite()) {
        return Ok(());
    }
    Err(Error::Overflow { function })
}

/// Gives `Overflow` when a variance is not finite.
fn finite_variance<T: Float>(
    v: &[ComplexVariance<T>],
    function: &'static str,
) -> Result<(), Error> {
    if v.iter()
        .all(|c| c.re.is_finite() && c.im.is_finite() && c.covariance.is_finite())
    {
        return Ok(());
    }
    Err(Error::Overflow { function })
}

#[rustfmt::skip]
#[path = "generated/spin.rs"]
mod forms;
pub use forms::*;
