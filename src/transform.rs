//! Real maps on complete Gauss-Legendre grids.
//!
//! Coefficients use nonnegative orders, order first, then degree. The imaginary
//! part at order zero must be zero. Sample errors are independent. The exact
//! uncertainty paths square the Legendre kernels ring by ring, in O(top^3) work
//! on a grid with O(top) rings. Fourier kernel squares use doubled frequencies.
use crate::{Complex, ComplexVariance, Error, Float, MAX_DEGREE, gauss_legendre_rings, legendre_column, legendre_value};
use crate::fft::{get, number, set, transform};

/// Ring family and number of rings. Only Gauss-Legendre is supported here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rings {
    /// Gauss-Legendre nodes, north first.
    GaussLegendre(usize),
    /// Reserved for Clenshaw-Curtis nodes.
    ClenshawCurtis(usize),
    /// Reserved for Fejer nodes.
    Fejer(usize),
    /// Reserved for Driscoll-Healy nodes.
    DriscollHealy(usize),
}

/// A complete grid. Ring samples have longitude `2 pi j / longitudes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grid {
    /// Ring family and count.
    pub rings: Rings,
    /// Samples on each ring.
    pub longitudes: usize,
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn count(top: usize) -> Result<usize, Error> {
    if top > MAX_DEGREE { return Err(invalid("top", "must not exceed MAX_DEGREE")); }
    Ok((top + 1) * (top + 2) / 2)
}

fn length(name: &'static str, found: usize, expected: usize) -> Result<(), Error> {
    if found != expected { return Err(Error::Length { name, found, expected }); }
    Ok(())
}

impl Grid {
    fn dimensions(self, top: usize) -> Result<(usize, usize), Error> {
        count(top)?;
        let Rings::GaussLegendre(r) = self.rings else { return Err(invalid("grid", "ring family is not supported")); };
        if r <= top || r > 65535 || self.longitudes <= 2 * top || self.longitudes > 65535 {
            return Err(invalid("grid", "need top+1 to 65535 rings and 2*top+1 to 65535 longitudes"));
        }
        Ok((r, self.longitudes))
    }

    /// Number of real scratch slots needed by either transform, including uncertainty.
    ///
    /// The rule is `2*rings + top+1 + 2*n + 4*next_power_of_two(2*n-1)`.
    /// # Errors
    /// Names `top` or `grid` for an unsupported degree or grid.
    /// # Examples
    /// ```
    /// use ricemath_sht::{Grid, Rings};
    /// assert_eq!(Grid { rings: Rings::GaussLegendre(1), longitudes: 1 }.scratch_len(0)?, 9);
    /// # Ok::<(), ricemath_sht::Error>(())
    /// ```
    pub fn scratch_len(self, top: usize) -> Result<usize, Error> {
        let (r, n) = self.dimensions(top)?;
        Ok(2 * r + top + 1 + 2 * n + 4 * (2 * n - 1).next_power_of_two())
    }
}

/// Index of degree `l`, order `m` in order-first triangular storage.
/// # Errors
/// Names `top`, `l`, or `m` if the degree limit or `m <= l <= top` fails.
/// # Examples
/// ```
/// assert_eq!(ricemath_sht::coefficient_index(2, 2, 1)?, 4);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
pub fn coefficient_index(top: usize, l: usize, m: usize) -> Result<usize, Error> {
    count(top)?;
    if l > top { return Err(invalid("l", "must not exceed top")); }
    if m > l { return Err(invalid("m", "must not exceed l")); }
    Ok(offset(top, m) + l - m)
}

fn offset(top: usize, m: usize) -> usize { m * (2 * top + 3 - m) / 2 }

fn coefficients_valid<T: Float>(a: &[Complex<T>], top: usize) -> Result<(), Error> {
    length("coefficients", a.len(), count(top)?)?;
    for (i, v) in a.iter().enumerate() {
        if !v.re.is_finite() || !v.im.is_finite() || (i <= top && v.im != T::ZERO) {
            return Err(invalid("coefficients", "must be finite with real order-zero coefficients"));
        }
    }
    Ok(())
}

/// Evaluate the real sum `a_l0 Y_l0 + 2 Re(a_lm Y_lm)` for positive orders.
/// # Errors
/// Names `top`, `coefficients`, `longitude`, or `cosine` for invalid input.
/// # Examples
/// ```
/// use ricemath_sht::{Complex, synthesis_at};
/// assert!((synthesis_at(&[Complex::new(1.0_f64, 0.0)], 0, 0.0, 0.0)? - 0.282_094_791_773_878_14).abs() < 1e-15);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
pub fn synthesis_at<T: Float>(coefficients: &[Complex<T>], top: usize, longitude: T, cosine: T) -> Result<T, Error> {
    coefficients_valid(coefficients, top)?;
    if !longitude.is_finite() { return Err(invalid("longitude", "must be finite")); }
    if !cosine.is_finite() || cosine < -T::ONE || cosine > T::ONE { return Err(invalid("cosine", "must be finite and in [-1, 1]")); }
    let mut value = T::ZERO;
    for m in 0..=top {
        let (s, c) = (number::<T>(m) * longitude).sin_cos();
        let factor = if m == 0 { T::ONE } else { number(2) };
        for l in m..=top {
            if let Some(a) = coefficients.get(offset(top, m) + l - m) {
                value = value + factor * legendre_value(m, l, cosine)? * (a.re * c - a.im * s);
            }
        }
    }
    Ok(value)
}

fn validate<T: Float>(grid: Grid, top: usize, map: &[T], scratch: &[T]) -> Result<(usize, usize), Error> {
    let (r, n) = grid.dimensions(top)?;
    length("map", map.len(), r * n)?;
    let expected = grid.scratch_len(top)?;
    if scratch.len() < expected { return Err(Error::Length { name: "scratch", expected, found: scratch.len() }); }
    Ok((r, n))
}

/// Write a real map, ring by ring from the north, with a private FFT per ring.
/// Work is O(rings*top^2 + rings*n log n). Scratch uses [`Grid::scratch_len`].
/// # Errors
/// Names `coefficients`, `top`, `grid`, `map`, or `scratch`. Validation leaves the map unchanged.
/// # Examples
/// ```
/// use ricemath_sht::{Complex, Grid, Rings, synthesis};
/// let grid = Grid { rings: Rings::GaussLegendre(1), longitudes: 1 };
/// let mut map = [0.0_f64]; let mut work = [0.0; 9];
/// synthesis(&[Complex::new(1.0, 0.0)], 0, grid, &mut map, &mut work)?;
/// assert!(map[0] > 0.28);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
pub fn synthesis<T: Float>(coefficients: &[Complex<T>], top: usize, grid: Grid, map: &mut [T], scratch: &mut [T]) -> Result<(), Error> {
    coefficients_valid(coefficients, top)?;
    let (r, n) = validate(grid, top, map, scratch)?;
    let (z, rest) = scratch.split_at_mut(r);
    let (w, rest) = rest.split_at_mut(r);
    gauss_legendre_rings(z, w)?;
    let (column, rest) = rest.split_at_mut(top + 1);
    let (fourier, work) = rest.split_at_mut(2 * n);
    for (x, row) in z.iter().zip(map.chunks_exact_mut(n)) {
        fourier.fill(T::ZERO);
        for m in 0..=top {
            let p = column.get_mut(..top + 1 - m).unwrap_or(&mut []);
            legendre_column(m, *x, p)?;
            let mut v = Complex::ZERO;
            for (a, p) in coefficients.iter().skip(offset(top, m)).zip(p) {
                v = v + Complex::new(a.re * *p, a.im * *p);
            }
            set(fourier, m, v);
            if m > 0 { set(fourier, n - m, Complex::new(v.re, -v.im)); }
        }
        transform(fourier, work, true);
        for (j, value) in row.iter_mut().enumerate() { *value = get(fourier, j).re; }
    }
    Ok(())
}

/// Integrate a real map against conjugate harmonics with Gauss-Legendre weights.
/// The FFT and Legendre work and scratch sizes are the same as [`synthesis`].
/// # Errors
/// Names `map`, `top`, `grid`, `coefficients`, or `scratch`. Validation leaves coefficients unchanged.
/// # Examples
/// ```
/// use ricemath_sht::{Complex, Grid, Rings, analysis};
/// let grid = Grid { rings: Rings::GaussLegendre(1), longitudes: 1 };
/// let mut a = [Complex::ZERO]; let mut work = [0.0_f64; 9];
/// analysis(&[1.0], grid, 0, &mut a, &mut work)?;
/// assert!((a[0].re - (4.0 * core::f64::consts::PI).sqrt()).abs() < 1e-14);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
pub fn analysis<T: Float>(map: &[T], grid: Grid, top: usize, coefficients: &mut [Complex<T>], scratch: &mut [T]) -> Result<(), Error> {
    let (r, n) = validate(grid, top, map, scratch)?;
    length("coefficients", coefficients.len(), count(top)?)?;
    if map.iter().any(|v| !v.is_finite()) { return Err(invalid("map", "must be finite")); }
    let (z, rest) = scratch.split_at_mut(r);
    let (w, rest) = rest.split_at_mut(r);
    gauss_legendre_rings(z, w)?;
    let (column, rest) = rest.split_at_mut(top + 1);
    let (fourier, work) = rest.split_at_mut(2 * n);
    coefficients.fill(Complex::ZERO);
    for ((x, weight), row) in z.iter().zip(w).zip(map.chunks_exact(n)) {
        for (j, v) in row.iter().enumerate() { set(fourier, j, Complex::new(*v, T::ZERO)); }
        transform(fourier, work, false);
        let weight = *weight * T::from_f64(core::f64::consts::TAU) / number(n);
        for m in 0..=top {
            let p = column.get_mut(..top + 1 - m).unwrap_or(&mut []);
            legendre_column(m, *x, p)?;
            let v = get(fourier, m);
            for (a, p) in coefficients.iter_mut().skip(offset(top, m)).zip(p) {
                let scale = *p * weight;
                *a = *a + Complex::new(v.re * scale, if m == 0 { T::ZERO } else { v.im * scale });
            }
        }
    }
    Ok(())
}
