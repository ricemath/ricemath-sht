//! Wigner rotations and power of real-map coefficients.
//! Errors of stored real and imaginary parts are independent. Negative orders
//! follow real-map conjugate symmetry; they are not independent samples.
use crate::{Complex, ComplexVariance, Error, Float, MAX_DEGREE};

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}
fn length(name: &'static str, found: usize, expected: usize) -> Result<(), Error> {
    if found != expected {
        return Err(Error::Length {
            name,
            found,
            expected,
        });
    }
    Ok(())
}
fn degree(l: usize, name: &'static str, limit: usize) -> Result<(), Error> {
    if l > limit {
        return Err(invalid(name, "exceeds supported degree"));
    }
    Ok(())
}
fn num(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(0))
}
fn at<T: Float>(a: &[T], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(T::ZERO).to_f64()
}
fn put<T: Float>(a: &mut [T], i: usize, v: f64) {
    if let Some(x) = a.get_mut(i) {
        *x = T::from_f64(v);
    }
}
fn index(top: usize, l: usize, m: usize) -> usize {
    m * (2 * top + 3 - m) / 2 + l - m
}
fn coefficients_valid<T: Float>(a: &[Complex<T>], top: usize) -> Result<(), Error> {
    degree(top, "top", MAX_DEGREE)?;
    length("coefficients", a.len(), (top + 1) * (top + 2) / 2)?;
    if a.iter()
        .enumerate()
        .any(|(i, v)| !v.re.is_finite() || !v.im.is_finite() || (i <= top && v.im != T::ZERO))
    {
        return Err(invalid(
            "coefficients",
            "must be finite with real order-zero entries",
        ));
    }
    Ok(())
}
fn deviations<T: Float>(std_dev: &[T], count: usize) -> Result<(), Error> {
    if std_dev.len() != 1 {
        length("std_dev", std_dev.len(), 2 * count)?;
    }
    if std_dev.iter().any(|v| !v.is_finite() || *v < T::ZERO) {
        return Err(invalid("std_dev", "must be finite and nonnegative"));
    }
    Ok(())
}
fn deviation<T: Float>(s: &[T], i: usize) -> f64 {
    at(s, if s.len() == 1 { 0 } else { i })
}

/// Gives the table of numbers that says how the wave patterns of one degree mix when you tilt
/// the sphere. Use it to build a rotation of your own.
///
/// Write `d^l_ab(beta)` in row order, with both orders from `-l` to `l`.
/// Angles are radians. A scaled three-term recurrence runs inward from both
/// endpoints and joins near `b = a cos(beta)`. Each row has unit norm.
/// Work and output size are O(l^2). The degree limit is 1024 for both floats.
///
/// # How it fits
///
/// [`rotate`](crate::rotate) calls it once for each degree. This is the middle factor of the
/// [Wigner D-matrix](https://en.wikipedia.org/wiki/Wigner_D-matrix).
///
/// # Errors
/// Names `l`, `beta`, or `out`. Validation leaves `out` unchanged.
/// `out` must have exactly `(2*l+1)^2` entries; beta must be finite.
/// # Examples
/// ```
/// let mut d = [0.0_f64];
/// ricemath_sht::wigner_d(0, 0.5, &mut d)?;
/// assert_eq!(d, [1.0]);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/rotation.md#wigner_d`.
/// - Goldberg 1967 (formula; not read; locator missing).
/// - Incomplete: Goldberg 1967 is named but not read; the recurrence is not derived.
pub fn wigner_d<T: Float>(l: usize, beta: T, out: &mut [T]) -> Result<(), Error> {
    degree(l, "l", 1024)?;
    if !beta.is_finite() {
        return Err(invalid("beta", "must be finite"));
    }
    let n = 2 * l + 1;
    length("out", out.len(), n * n)?;
    let (s, c) = libm::sincos(beta.to_f64());
    if l == 0 || s.abs() < 1e-150 {
        out.fill(T::ZERO);
        for (r, row) in out.chunks_exact_mut(n).enumerate() {
            let col = if c >= 0.0 { r } else { n - 1 - r };
            put(
                row,
                col,
                if c < 0.0 && (l + r) % 2 == 1 {
                    -1.0
                } else {
                    1.0
                },
            );
        }
        return Ok(());
    }
    for (r, row) in out.chunks_exact_mut(n).enumerate() {
        wigner_row(l, r, s, c, row);
    }
    Ok(())
}

fn diagonal(a: f64, b: f64, s: f64, c: f64) -> f64 {
    // Half-angle identities avoid cancellation at beta close to zero or pi.
    if c >= 0.0 {
        (a - b) + b * s * s / (1.0 + c)
    } else {
        (a + b) - b * s * s / (1.0 - c)
    }
}

fn wigner_row<T: Float>(l: usize, r: usize, s: f64, c: f64, row: &mut [T]) {
    let n = 2 * l + 1;
    let a = num(r) - num(l);
    // Select the join by comparison, without a float-to-integer conversion.
    let target = a * c + num(l);
    let split = (0..n - 1)
        .take_while(|b| num(*b) + 0.5 < target)
        .count()
        .min(n - 2);
    put(row, 0, if s > 0.0 && r % 2 == 1 { -1.0 } else { 1.0 });
    let mut active_start = 0;
    for b in 0..=split {
        let prev = if b == 0 { 0.0 } else { at(row, b - 1) };
        let next = (-2.0 * diagonal(a, num(b) - num(l), s, c) / s * at(row, b)
            - libm::sqrt(num(b) * num(n - b)) * prev)
            / libm::sqrt(num(b + 1) * num(n - 1 - b));
        if next.abs() > 1e10 {
            for x in row.iter_mut().take(b + 2).skip(active_start) {
                *x = T::from_f64(x.to_f64() / next.abs());
            }
            put(row, b + 1, next / next.abs());
        } else {
            put(row, b + 1, next);
        }
        while active_start < b && at(row, active_start).abs() < 1e-30 {
            put(row, active_start, 0.0);
            active_start += 1;
        }
    }
    let left = (at(row, split), at(row, split + 1));
    put(row, n - 1, 1.0);
    let mut active_end = n;
    for b in (split + 1..n).rev() {
        let next = if b + 1 == n { 0.0 } else { at(row, b + 1) };
        let prev = (-2.0 * diagonal(a, num(b) - num(l), s, c) / s * at(row, b)
            - libm::sqrt(num(b + 1) * num(n - 1 - b)) * next)
            / libm::sqrt(num(b) * num(n - b));
        if prev.abs() > 1e10 {
            for x in row.iter_mut().take(active_end).skip(b - 1) {
                *x = T::from_f64(x.to_f64() / prev.abs());
            }
            put(row, b - 1, prev / prev.abs());
        } else {
            put(row, b - 1, prev);
        }
        while active_end > b + 1 && at(row, active_end - 1).abs() < 1e-30 {
            active_end -= 1;
            put(row, active_end, 0.0);
        }
    }
    let right = (at(row, split), at(row, split + 1));
    let ratio = (left.0 * right.0 + left.1 * right.1) / (right.0 * right.0 + right.1 * right.1);
    for x in row.iter_mut().skip(split) {
        *x = T::from_f64(x.to_f64() * ratio);
    }
    let norm = libm::sqrt(row.iter().map(|x| x.to_f64() * x.to_f64()).sum::<f64>());
    for x in row {
        *x = T::from_f64(x.to_f64() / norm);
    }
}

fn phase(angle: f64) -> Complex<f64> {
    let (s, c) = libm::sincos(angle);
    Complex::new(c, -s)
}
// Kernels for the independent real and imaginary part of a stored coefficient.
fn kernels<T: Float>(
    d: &[T],
    l: usize,
    m: usize,
    k: usize,
    alpha: T,
    gamma: T,
) -> (Complex<f64>, Complex<f64>) {
    let n = 2 * l + 1;
    let p = phase(
        num(m) * (alpha.to_f64() % core::f64::consts::TAU)
            + num(k) * (gamma.to_f64() % core::f64::consts::TAU),
    );
    let positive = at(d, (l + m) * n + l + k);
    let mut re = Complex::new(p.re * positive, p.im * positive);
    if k == 0 {
        return (re, Complex::ZERO);
    }
    let q = phase(
        num(m) * (alpha.to_f64() % core::f64::consts::TAU)
            - num(k) * (gamma.to_f64() % core::f64::consts::TAU),
    );
    let negative = at(d, (l + m) * n + l - k) * if k % 2 == 0 { 1.0 } else { -1.0 };
    let neg = Complex::new(q.re * negative, q.im * negative);
    let diff = re - neg;
    re = re + neg;
    (re, Complex::new(-diff.im, diff.re))
}
fn rotation_valid<T: Float>(
    a: &[Complex<T>],
    top: usize,
    angles: [T; 3],
    scratch: &[T],
) -> Result<(), Error> {
    coefficients_valid(a, top)?;
    degree(top, "top", 1024)?;
    for (angle, name) in angles.iter().zip(["alpha", "beta", "gamma"]) {
        if !angle.is_finite() {
            return Err(invalid(name, "must be finite"));
        }
    }
    let expected = (2 * top + 1).pow(2) + 2 * (top + 1);
    if scratch.len() < expected {
        return Err(Error::Length {
            name: "scratch",
            expected,
            found: scratch.len(),
        });
    }
    Ok(())
}

/// Turns a whole map to a new orientation by changing its coefficients in place. Use it to move
/// from one coordinate frame to another.
///
/// Rotate real-map coefficients in place with `D_ab = exp(-i a alpha) d_ab exp(-i b gamma)`.
/// Each degree uses only its own input coefficients. Scratch needs at least
/// `(2*top+1)^2 + 2*(top+1)` real entries. Work is O(top^3); top is at most 1024.
///
/// # How it fits
///
/// Get the coefficients from [`analysis`](crate::analysis), rotate them, and call
/// [`synthesis`](crate::synthesis) to see the turned map. [`wigner_d`](crate::wigner_d) gives
/// the matrix for each degree. [`rotate_u`](crate::rotate_u) adds uncertainty. The angles are
/// [Euler angles](https://en.wikipedia.org/wiki/Euler_angles).
///
/// # Errors
/// Names `coefficients`, `top`, an angle, or `scratch`. Validation leaves coefficients unchanged.
/// # Examples
/// ```
/// use ricemath_sht::{Complex, rotate};
/// let mut a = [Complex::new(2.0_f64, 0.0)];
/// rotate(&mut a, 0, 0.1, 0.2, 0.3, &mut [0.0; 3])?;
/// assert_eq!(a[0].re, 2.0);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/rotation.md#rotate`.
/// - Goldberg 1967 (formula; not read; locator missing).
/// - Incomplete: Goldberg 1967 is named but not read; the rotation law is not derived.
pub fn rotate<T: Float>(
    coefficients: &mut [Complex<T>],
    top: usize,
    alpha: T,
    beta: T,
    gamma: T,
    scratch: &mut [T],
) -> Result<(), Error> {
    rotation_valid(coefficients, top, [alpha, beta, gamma], scratch)?;
    for l in 0..=top {
        let (d, values) = scratch.split_at_mut((2 * l + 1).pow(2));
        wigner_d(l, beta, d)?;
        for k in 0..=l {
            if let Some(v) = coefficients.get(index(top, l, k)) {
                put(values, 2 * k, v.re.to_f64());
                put(values, 2 * k + 1, v.im.to_f64());
            }
        }
        for m in 0..=l {
            let mut sum = Complex::ZERO;
            for k in 0..=l {
                let (re, im) = kernels(d, l, m, k, alpha, gamma);
                sum = sum
                    + Complex::new(
                        re.re * at(values, 2 * k) + im.re * at(values, 2 * k + 1),
                        re.im * at(values, 2 * k) + im.im * at(values, 2 * k + 1),
                    );
            }
            if let Some(v) = coefficients.get_mut(index(top, l, m)) {
                *v = Complex::new(
                    T::from_f64(sum.re),
                    if m == 0 { T::ZERO } else { T::from_f64(sum.im) },
                );
            }
        }
    }
    Ok(())
}

/// Rotates coefficients like [`rotate`](crate::rotate) and also gives the variance and
/// covariance of each rotated coefficient. Use it when your coefficients have errors.
///
/// Rotate values and write exact variances for independent stored input parts.
/// `std_dev` has one value or interleaved real/imaginary values for all coefficients.
/// Imaginary order-zero deviations have no effect. Variance uses the full real-map
/// kernel, including dependent negative orders. Values have the same bits as [`rotate`].
/// Scratch and work bounds are those of [`rotate`].
///
/// # How it fits
///
/// It is the uncertainty form of [`rotate`](crate::rotate). See [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The errors of [`rotate`], plus `std_dev` or `uncertainty` for invalid inputs.
/// Validation leaves coefficients and uncertainty unchanged.
/// # Examples
/// ```
/// use ricemath_sht::{Complex, ComplexVariance, rotate_u};
/// let mut a = [Complex::new(2.0_f64, 0.0)];
/// let mut u = [ComplexVariance::ZERO];
/// rotate_u(&mut a, &[0.5], 0, 0.0, 0.0, 0.0, &mut u, &mut [0.0; 3])?;
/// assert_eq!(u[0].re, 0.25);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Same method as `rotate`.
/// - Incomplete: same method as `rotate`, which is open.
pub fn rotate_u<T: Float>(
    coefficients: &mut [Complex<T>],
    std_dev: &[T],
    top: usize,
    alpha: T,
    beta: T,
    gamma: T,
    uncertainty: &mut [ComplexVariance<T>],
    scratch: &mut [T],
) -> Result<(), Error> {
    rotation_valid(coefficients, top, [alpha, beta, gamma], scratch)?;
    deviations(std_dev, coefficients.len())?;
    length("uncertainty", uncertainty.len(), coefficients.len())?;
    rotate(coefficients, top, alpha, beta, gamma, scratch)?;
    for l in 0..=top {
        let d = scratch.get_mut(..(2 * l + 1).pow(2)).unwrap_or(&mut []);
        wigner_d(l, beta, d)?;
        for m in 0..=l {
            let (mut vr, mut vi, mut cov) = (0.0, 0.0, 0.0);
            for k in 0..=l {
                let (re, im) = kernels(d, l, m, k, alpha, gamma);
                let i = 2 * index(top, l, k);
                for (kernel, sigma) in
                    [(re, deviation(std_dev, i)), (im, deviation(std_dev, i + 1))]
                {
                    let (x, y) = (kernel.re * sigma, kernel.im * sigma);
                    vr += x * x;
                    vi += y * y;
                    cov += x * y;
                }
            }
            if let Some(u) = uncertainty.get_mut(index(top, l, m)) {
                *u = ComplexVariance {
                    re: T::from_f64(vr),
                    im: if m == 0 { T::ZERO } else { T::from_f64(vi) },
                    covariance: if m == 0 { T::ZERO } else { T::from_f64(cov) },
                };
            }
        }
    }
    let finite =
        |v: &ComplexVariance<T>| v.re.is_finite() && v.im.is_finite() && v.covariance.is_finite();
    if !uncertainty.iter().all(finite) {
        return Err(Error::Overflow {
            function: "rotate_u",
        });
    }
    Ok(())
}

/// Finds how strong a map is at each size of pattern: the mean squared coefficient of each
/// degree. Use it to summarize a map in one curve.
///
/// Write `C_l = (|a_l0|^2 + 2 sum_(m>0) |a_lm|^2)/(2*l+1)`.
///
/// # How it fits
///
/// Get the coefficients from [`analysis`](crate::analysis). A turn by [`rotate`](crate::rotate)
/// does not change the result. [`power_spectrum_u`](crate::power_spectrum_u) adds the
/// uncertainty and the noise bias. See [spectral
/// density](https://en.wikipedia.org/wiki/Spectral_density).
///
/// # Errors
/// Names `top`, `coefficients`, or `out`. Validation leaves `out` unchanged.
/// # Examples
/// ```
/// use ricemath_sht::{Complex, power_spectrum};
/// let mut out = [0.0_f64];
/// power_spectrum(&[Complex::new(2.0, 0.0)], 0, &mut out)?;
/// assert_eq!(out, [4.0]);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/rotation.md#power_spectrum`.
/// - Complete.
pub fn power_spectrum<T: Float>(
    coefficients: &[Complex<T>],
    top: usize,
    out: &mut [T],
) -> Result<(), Error> {
    coefficients_valid(coefficients, top)?;
    length("out", out.len(), top + 1)?;
    for (l, v) in out.iter_mut().enumerate() {
        let mut sum = 0.0;
        for m in 0..=l {
            if let Some(a) = coefficients.get(index(top, l, m)) {
                let weight = if m == 0 { 1.0 } else { 2.0 };
                sum += weight * (a.re.to_f64() * a.re.to_f64() + a.im.to_f64() * a.im.to_f64());
            }
        }
        *v = T::from_f64(sum / num(2 * l + 1));
        if sum.is_finite() && !v.to_f64().is_finite() {
            return Err(Error::Overflow {
                function: "power_spectrum",
            });
        }
    }
    Ok(())
}

/// Finds the power spectrum like [`power_spectrum`](crate::power_spectrum) and also gives its
/// uncertainty and the bias that noise adds. Use it when you measure a map with noise.
///
/// Write power, its first-derivative standard uncertainty, and additive noise bias.
/// Independent input parts use one deviation or interleaved real/imaginary deviations.
/// Imaginary order-zero deviations have no effect. The bias is exact for zero-mean
/// noise. Cosmic variance is separate and is not included. Values match [`power_spectrum`].
///
/// # How it fits
///
/// It gives the values of [`power_spectrum`](crate::power_spectrum) plus the errors. Use
/// [`analysis_u`](crate::analysis_u) or [`rotate_u`](crate::rotate_u) for the coefficients and
/// their errors. See [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The errors of [`power_spectrum`], plus `std_dev`, `uncertainty`, or `noise_bias`.
/// Validation leaves all outputs unchanged.
/// # Examples
/// ```
/// use ricemath_sht::{Complex, power_spectrum_u};
/// let (mut p, mut u, mut bias) = ([0.0_f64], [0.0], [0.0]);
/// power_spectrum_u(&[Complex::new(2.0, 0.0)], &[0.5], 0, &mut p, &mut u, &mut bias)?;
/// assert_eq!((p[0], u[0], bias[0]), (4.0, 2.0, 0.25));
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Same method as `power_spectrum`.
/// - Complete.
pub fn power_spectrum_u<T: Float>(
    coefficients: &[Complex<T>],
    std_dev: &[T],
    top: usize,
    out: &mut [T],
    uncertainty: &mut [T],
    noise_bias: &mut [T],
) -> Result<(), Error> {
    coefficients_valid(coefficients, top)?;
    deviations(std_dev, coefficients.len())?;
    length("uncertainty", uncertainty.len(), top + 1)?;
    length("noise_bias", noise_bias.len(), top + 1)?;
    power_spectrum(coefficients, top, out)?;
    for (l, (u, bias)) in uncertainty.iter_mut().zip(noise_bias).enumerate() {
        let (mut variance, mut noise) = (0.0, 0.0);
        for m in 0..=l {
            let i = index(top, l, m);
            if let Some(a) = coefficients.get(i) {
                let weight = (if m == 0 { 1.0 } else { 2.0 }) / num(2 * l + 1);
                for (value, sigma) in [
                    (a.re.to_f64(), deviation(std_dev, 2 * i)),
                    (
                        a.im.to_f64(),
                        if m == 0 {
                            0.0
                        } else {
                            deviation(std_dev, 2 * i + 1)
                        },
                    ),
                ] {
                    let derivative = 2.0 * weight * (value * sigma);
                    variance += derivative * derivative;
                    noise += weight * sigma * sigma;
                }
            }
        }
        *u = T::from_f64(libm::sqrt(variance));
        *bias = T::from_f64(noise);
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/rotation.rs"]
mod forms;
pub use forms::*;
