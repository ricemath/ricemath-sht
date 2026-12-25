//! Real maps on complete spherical ring grids.
//!
//! Coefficients use nonnegative orders, order first, then degree. The imaginary
//! part at order zero must be zero. Sample errors are independent. The exact
//! uncertainty paths square the Legendre kernels ring by ring, in O(top^3) work
//! on a grid with O(top) rings. Fourier kernel squares use doubled frequencies.
use self::fft::{get, number, set, transform};
use crate::{
    Complex, ComplexVariance, Error, Float, MAX_DEGREE,
    legendre::{
        STATE_LEN, column_from_state, fill_start, fill_table, start_len, state_advance, state_init,
        table_len,
    },
    legendre_column, legendre_value, ring_weights,
};

/// Ring family and number of rings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rings {
    /// Gauss-Legendre nodes, north first.
    GaussLegendre(usize),
    /// Clenshaw-Curtis nodes, including both poles.
    ClenshawCurtis(usize),
    /// Fejer midpoint nodes, with neither pole.
    Fejer(usize),
    /// Driscoll-Healy nodes, including only the north pole.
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
    if top > MAX_DEGREE {
        return Err(invalid("top", "must not exceed MAX_DEGREE"));
    }
    Ok((top + 1) * (top + 2) / 2)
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

impl Grid {
    fn dimensions(self, top: usize) -> Result<(usize, usize), Error> {
        count(top)?;
        let (r, minimum) = match self.rings {
            Rings::GaussLegendre(r) => (r, top + 1),
            Rings::ClenshawCurtis(r) | Rings::Fejer(r) | Rings::DriscollHealy(r) => {
                (r, 2 * (top + 1))
            }
        };
        if r < minimum || r > 65535 || self.longitudes <= 2 * top || self.longitudes > 65535 {
            return Err(invalid(
                "grid",
                "need top+1 Gauss or 2*(top+1) equiangular rings, 2*top+1 longitudes; counts <= 65535",
            ));
        }
        Ok((r, self.longitudes))
    }

    /// Tells how many work slots a transform needs for a grid and a top degree. Call it before
    /// you make the scratch buffer.
    ///
    /// Number of real scratch slots needed by either transform, including uncertainty.
    ///
    /// The rule is `2*rings + top+1 + 2*n + 4*next_power_of_two(2*n-1) + 9*(top+1) + 4*rings + 2*rings*(top+1)`.
    /// The last terms hold the tables of the start factors and of one order, the start values of all rings, and the sums of all rings.
    ///
    /// # How it fits
    ///
    /// Give a buffer of at least this length to [`synthesis`](crate::synthesis),
    /// [`analysis`](crate::analysis), [`synthesis_u`](crate::synthesis_u) or
    /// [`analysis_u`](crate::analysis_u). The spin functions use
    /// [`spin_scratch_len`](crate::spin_scratch_len).
    ///
    /// # Errors
    /// Names `top` or `grid` for an unsupported degree or grid.
    /// # Examples
    /// ```
    /// use ricemath_sht::{Grid, Rings};
    /// assert_eq!(Grid { rings: Rings::GaussLegendre(1), longitudes: 1 }.scratch_len(0)?, 26);
    /// # Ok::<(), ricemath_sht::Error>(())
    /// ```
    pub fn scratch_len(self, top: usize) -> Result<usize, Error> {
        let (r, n) = self.dimensions(top)?;
        Ok(2 * r
            + top
            + 1
            + 2 * n
            + 4 * (2 * n - 1).next_power_of_two()
            + start_len(top)
            + table_len(top)
            + STATE_LEN * r
            + 2 * r * (top + 1))
    }
}

/// Tells where the coefficient of one degree and one order sits in the coefficient array of a
/// real map. Use it to read or write one coefficient.
///
/// Index of degree `l`, order `m` in order-first triangular storage.
///
/// # How it fits
///
/// [`synthesis`](crate::synthesis), [`analysis`](crate::analysis), [`rotate`](crate::rotate)
/// and [`power_spectrum`](crate::power_spectrum) all use this layout. For complex spin fields
/// see [`spin_coefficient_index`](crate::spin_coefficient_index).
///
/// # Errors
/// Names `top`, `l`, or `m` if the degree limit or `m <= l <= top` fails.
/// # Examples
/// ```
/// assert_eq!(ricemath_sht::coefficient_index(2, 2, 1)?, 4);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
pub fn coefficient_index(top: usize, l: usize, m: usize) -> Result<usize, Error> {
    count(top)?;
    if l > top {
        return Err(invalid("l", "must not exceed top"));
    }
    if m > l {
        return Err(invalid("m", "must not exceed l"));
    }
    Ok(offset(top, m) + l - m)
}

fn offset(top: usize, m: usize) -> usize {
    m * (2 * top + 3 - m) / 2
}

fn coefficients_valid<T: Float>(a: &[Complex<T>], top: usize) -> Result<(), Error> {
    length("coefficients", a.len(), count(top)?)?;
    for (i, v) in a.iter().enumerate() {
        if !v.re.is_finite() || !v.im.is_finite() || (i <= top && v.im != T::ZERO) {
            return Err(invalid(
                "coefficients",
                "must be finite with real order-zero coefficients",
            ));
        }
    }
    Ok(())
}

/// Gives the value of a map at one point on the sphere, from its coefficients. Use it for a
/// single place. For a whole grid use [`synthesis`](crate::synthesis).
///
/// Evaluate the real sum `a_l0 Y_l0 + 2 Re(a_lm Y_lm)` for positive orders.
///
/// # How it fits
///
/// It gives the value that [`synthesis`](crate::synthesis) would write at that point.
/// [`legendre_value`](crate::legendre_value) is its building block.
///
/// # Errors
/// Names `top`, `coefficients`, `longitude`, or `cosine` for invalid input.
/// # Examples
/// ```
/// use ricemath_sht::{Complex, synthesis_at};
/// assert!((synthesis_at(&[Complex::new(1.0_f64, 0.0)], 0, 0.0, 0.0)? - 0.282_094_791_773_878_14).abs() < 1e-15);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
pub fn synthesis_at<T: Float>(
    coefficients: &[Complex<T>],
    top: usize,
    longitude: T,
    cosine: T,
) -> Result<T, Error> {
    coefficients_valid(coefficients, top)?;
    if !longitude.is_finite() {
        return Err(invalid("longitude", "must be finite"));
    }
    if !cosine.is_finite() || cosine < -T::ONE || cosine > T::ONE {
        return Err(invalid("cosine", "must be finite and in [-1, 1]"));
    }
    let mut value = T::ZERO;
    let (sine, cosine_longitude) = longitude.sin_cos();
    let step = Complex::new(cosine_longitude, sine);
    let mut phase = Complex::new(T::ONE, T::ZERO);
    for m in 0..=top {
        let (s, c) = (phase.im, phase.re);
        let factor = if m == 0 { T::ONE } else { number(2) };
        for l in m..=top {
            if let Some(a) = coefficients.get(offset(top, m) + l - m) {
                value = value + factor * legendre_value(m, l, cosine)? * (a.re * c - a.im * s);
            }
        }
        phase = phase * step;
    }
    Ok(value)
}

fn validate<T: Float>(
    grid: Grid,
    top: usize,
    map: &[T],
    scratch: &[T],
) -> Result<(usize, usize), Error> {
    let (r, n) = grid.dimensions(top)?;
    length("map", map.len(), r * n)?;
    let expected = grid.scratch_len(top)?;
    if scratch.len() < expected {
        return Err(Error::Length {
            name: "scratch",
            expected,
            found: scratch.len(),
        });
    }
    Ok((r, n))
}

/// Builds a real map on a ring grid from its coefficients. Use it to see the field that the
/// coefficients describe.
///
/// Write a real map, ring by ring from the north, with a private FFT per ring.
/// Work is O(rings^2 + rings*top^2 + rings*n log n). Scratch uses [`Grid::scratch_len`].
/// Equiangular grids need `2*(top+1)` rings; Gauss-Legendre needs `top+1`.
/// Each grid needs `2*top+1` longitudes or more.
///
/// # How it fits
///
/// This is the inverse of [`analysis`](crate::analysis). It needs the rings of
/// [`ring_weights`](crate::ring_weights) and the columns of
/// [`legendre_column`](crate::legendre_column). [`synthesis_u`](crate::synthesis_u) adds
/// uncertainties. The longitude direction uses a [fast Fourier
/// transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform).
///
/// # Errors
/// Names `coefficients`, `top`, `grid`, `map`, or `scratch`. Validation leaves the map unchanged.
/// # Examples
/// ```
/// use ricemath_sht::{Complex, Grid, Rings, synthesis};
/// let grid = Grid { rings: Rings::GaussLegendre(1), longitudes: 1 };
/// let mut map = [0.0_f64]; let mut work = [0.0; 26];
/// synthesis(&[Complex::new(1.0, 0.0)], 0, grid, &mut map, &mut work)?;
/// assert!(map[0] > 0.28);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
pub fn synthesis<T: Float>(
    coefficients: &[Complex<T>],
    top: usize,
    grid: Grid,
    map: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    coefficients_valid(coefficients, top)?;
    let (r, n) = validate(grid, top, map, scratch)?;
    let (z, rest) = scratch.split_at_mut(r);
    let (w, rest) = rest.split_at_mut(r);
    ring_weights(grid.rings, z, w)?;
    let (column, rest) = rest.split_at_mut(top + 1);
    let (fourier, rest) = rest.split_at_mut(2 * n);
    let (work, rest) = rest.split_at_mut(4 * (2 * n - 1).next_power_of_two());
    let (start, rest) = rest.split_at_mut(start_len(top));
    let (table, rest) = rest.split_at_mut(table_len(top));
    let (states, spectra) = rest.split_at_mut(STATE_LEN * r);
    fill_start(top, start);
    let per_ring = top + 1;
    for m in 0..=top {
        let p = column.get_mut(..top + 1 - m).unwrap_or(&mut []);
        fill_table(m, p.len(), table);
        #[cfg(feature = "simd")]
        let done = grouped_rings(z.len());
        #[cfg(not(feature = "simd"))]
        let done = 0;
        #[cfg(feature = "simd")]
        for first in (0..done).step_by(crate::simd::LANES) {
            let sum = group_sum(m, top, first, (&*z, p.len()), (start, table, states), coefficients)?;
            for (lane, v) in sum.iter().enumerate() {
                set(spectra, (first + lane) * per_ring + m, *v);
            }
        }
        for (ring, x) in z.iter().enumerate().skip(done) {
            let state = states
                .get_mut(STATE_LEN * ring..STATE_LEN * (ring + 1))
                .unwrap_or(&mut []);
            if m == 0 {
                state_init(state);
            } else {
                state_advance(m, *x, start, state);
            }
            column_from_state(m, *x, state, table, p)?;
            let mut v = Complex::ZERO;
            for (a, p) in coefficients.iter().skip(offset(top, m)).zip(p.iter()) {
                v = v + Complex::new(a.re * *p, a.im * *p);
            }
            set(spectra, ring * per_ring + m, v);
        }
    }
    for (ring, row) in map.chunks_exact_mut(n).enumerate() {
        fourier.fill(T::ZERO);
        for m in 0..=top {
            let v = get(spectra, ring * per_ring + m);
            set(fourier, m, v);
            if m > 0 {
                set(fourier, n - m, Complex::new(v.re, -v.im));
            }
        }
        transform(fourier, work, true);
        for (j, value) in row.iter_mut().enumerate() {
            *value = get(fourier, j).re;
        }
    }
    Ok(())
}

/// Number of rings that groups of the vector kernel cover.
#[cfg(feature = "simd")]
fn grouped_rings(rings: usize) -> usize {
    if crate::simd::available() {
        rings - rings % crate::simd::LANES
    } else {
        0
    }
}

/// Advance the states of the rings `first..first + LANES` to the order `m`, then give the columns
/// of those rings to `sink`.
#[cfg(feature = "simd")]
fn group_columns_with<T: Float>(
    m: usize,
    first: usize,
    (z, count): (&[T], usize),
    (start, table, states): (&[T], &[T], &mut [T]),
    sink: impl FnMut(usize, &[T]),
) -> Result<(), Error> {
    let lanes = crate::simd::LANES;
    let states = states
        .get_mut(STATE_LEN * first..STATE_LEN * (first + lanes))
        .unwrap_or(&mut []);
    let xs = z.get(first..first + lanes).unwrap_or(&[]);
    for (x, state) in xs.iter().zip(states.chunks_exact_mut(STATE_LEN)) {
        if m == 0 {
            state_init(state);
        } else {
            state_advance(m, *x, start, state);
        }
    }
    crate::legendre::group_columns(m, xs, states, table, count, sink)
}

/// The sums over degrees of the rings `first..first + LANES` for the order `m` of a synthesis.
#[cfg(feature = "simd")]
fn group_sum<T: Float>(
    m: usize,
    top: usize,
    first: usize,
    ctx: (&[T], usize),
    tables: (&[T], &[T], &mut [T]),
    coefficients: &[Complex<T>],
) -> Result<[Complex<T>; crate::simd::LANES], Error> {
    let mut acc = [Complex::ZERO; crate::simd::LANES];
    let base = offset(top, m);
    group_columns_with(m, first, ctx, tables, |i, ps| {
        if let Some(a) = coefficients.get(base + i) {
            for (v, p) in acc.iter_mut().zip(ps.iter()) {
                *v = *v + Complex::new(a.re * *p, a.im * *p);
            }
        }
    })?;
    Ok(acc)
}

/// Finds the coefficients of a real map that you measured on a ring grid. Use it to learn which
/// wave patterns the map holds.
///
/// Integrate a real map against conjugate harmonics with its ring weights.
/// The FFT and Legendre work and scratch sizes are the same as [`synthesis`].
/// Gauss-Legendre needs at least `top+1` rings. Each equiangular grid needs
/// at least `2*(top+1)` rings. All grids need at least `2*top+1` longitudes.
/// Ring weights add O(rings^2) work to both transforms.
///
/// # How it fits
///
/// This is the inverse of [`synthesis`](crate::synthesis). Pass the result to
/// [`power_spectrum`](crate::power_spectrum) or [`rotate`](crate::rotate).
/// [`analysis_u`](crate::analysis_u) carries measurement errors into the coefficients. The
/// longitude direction uses a [fast Fourier
/// transform](https://en.wikipedia.org/wiki/Fast_Fourier_transform).
///
/// # Errors
/// Names `map`, `top`, `grid`, `coefficients`, or `scratch`. Validation leaves coefficients unchanged.
/// # Examples
/// ```
/// use ricemath_sht::{Complex, Grid, Rings, analysis};
/// let grid = Grid { rings: Rings::GaussLegendre(1), longitudes: 1 };
/// let mut a = [Complex::ZERO]; let mut work = [0.0_f64; 26];
/// analysis(&[1.0], grid, 0, &mut a, &mut work)?;
/// assert!((a[0].re - (4.0 * core::f64::consts::PI).sqrt()).abs() < 1e-14);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
pub fn analysis<T: Float>(
    map: &[T],
    grid: Grid,
    top: usize,
    coefficients: &mut [Complex<T>],
    scratch: &mut [T],
) -> Result<(), Error> {
    let (r, n) = validate(grid, top, map, scratch)?;
    length("coefficients", coefficients.len(), count(top)?)?;
    if map.iter().any(|v| !v.is_finite()) {
        return Err(invalid("map", "must be finite"));
    }
    let (z, rest) = scratch.split_at_mut(r);
    let (w, rest) = rest.split_at_mut(r);
    ring_weights(grid.rings, z, w)?;
    let (column, rest) = rest.split_at_mut(top + 1);
    let (fourier, rest) = rest.split_at_mut(2 * n);
    let (work, rest) = rest.split_at_mut(4 * (2 * n - 1).next_power_of_two());
    let (start, rest) = rest.split_at_mut(start_len(top));
    let (table, rest) = rest.split_at_mut(table_len(top));
    let (states, spectra) = rest.split_at_mut(STATE_LEN * r);
    fill_start(top, start);
    let per_ring = top + 1;
    coefficients.fill(Complex::ZERO);
    for (ring, row) in map.chunks_exact(n).enumerate() {
        for (j, v) in row.iter().enumerate() {
            set(fourier, j, Complex::new(*v, T::ZERO));
        }
        transform(fourier, work, false);
        for m in 0..=top {
            set(spectra, ring * per_ring + m, get(fourier, m));
        }
    }
    for m in 0..=top {
        let p = column.get_mut(..top + 1 - m).unwrap_or(&mut []);
        fill_table(m, p.len(), table);
        #[cfg(feature = "simd")]
        let done = grouped_rings(z.len());
        #[cfg(not(feature = "simd"))]
        let done = 0;
        #[cfg(feature = "simd")]
        for first in (0..done).step_by(crate::simd::LANES) {
            let mut scaled = [T::ZERO; crate::simd::LANES];
            for (s, weight) in scaled.iter_mut().zip(w.iter().skip(first)) {
                *s = *weight * T::from_f64(core::f64::consts::TAU) / number(n);
            }
            let mut values = [Complex::ZERO; crate::simd::LANES];
            for (lane, v) in values.iter_mut().enumerate() {
                *v = get(spectra, (first + lane) * per_ring + m);
            }
            let offset_m = offset(top, m);
            let ctx = (&*z, p.len());
            group_columns_with(m, first, ctx, (start, table, states), |i, ps| {
                if let Some(a) = coefficients.get_mut(offset_m + i) {
                    for ((p, scale), v) in ps.iter().zip(scaled.iter()).zip(values.iter()) {
                        let scale = *p * *scale;
                        *a = *a
                            + Complex::new(v.re * scale, if m == 0 { T::ZERO } else { v.im * scale });
                    }
                }
            })?;
        }
        for (ring, (x, weight)) in z.iter().zip(w.iter()).enumerate().skip(done) {
            let weight = *weight * T::from_f64(core::f64::consts::TAU) / number(n);
            let state = states
                .get_mut(STATE_LEN * ring..STATE_LEN * (ring + 1))
                .unwrap_or(&mut []);
            if m == 0 {
                state_init(state);
            } else {
                state_advance(m, *x, start, state);
            }
            column_from_state(m, *x, state, table, p)?;
            let v = get(spectra, ring * per_ring + m);
            for (a, p) in coefficients.iter_mut().skip(offset(top, m)).zip(p.iter()) {
                let scale = *p * weight;
                *a = *a + Complex::new(v.re * scale, if m == 0 { T::ZERO } else { v.im * scale });
            }
        }
    }
    Ok(())
}

fn deviations<T: Float>(std_dev: &[T], expected: usize) -> Result<(), Error> {
    if std_dev.len() != 1 && std_dev.len() != expected {
        return Err(Error::Length {
            name: "std_dev",
            expected,
            found: std_dev.len(),
        });
    }
    if std_dev.iter().any(|x| !x.is_finite() || *x < T::ZERO) {
        return Err(invalid("std_dev", "must be finite and nonnegative"));
    }
    Ok(())
}

fn deviation<T: Float>(std_dev: &[T], i: usize) -> T {
    std_dev
        .get(if std_dev.len() == 1 { 0 } else { i })
        .copied()
        .unwrap_or(T::ZERO)
}

/// Builds a real map like [`synthesis`](crate::synthesis) and also gives the standard
/// uncertainty of each map value. Use it when your coefficients have known errors.
///
/// Synthesize values and exact standard uncertainties for independent coefficient errors.
/// `std_dev` has one entry for all parts, or interleaved real and imaginary entries
/// for each coefficient. The imaginary order-zero entries have no effect.
/// Values have the same bits as [`synthesis`]. Legendre squares cost O(rings*top^2).
/// Fourier squares use doubled frequencies. Negative variance from roundoff is clipped to zero.
/// Scratch uses [`Grid::scratch_len`].
///
/// # How it fits
///
/// It gives the values of [`synthesis`](crate::synthesis) plus the errors. For the other
/// direction see [`analysis_u`](crate::analysis_u). See [propagation of
/// uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The errors of [`synthesis`], plus `std_dev` for invalid deviations or length,
/// and `uncertainty` for a wrong output length. Validation leaves outputs unchanged.
/// # Examples
/// ```
/// use ricemath_sht::{Complex, Grid, Rings, synthesis_u};
/// let grid = Grid { rings: Rings::GaussLegendre(1), longitudes: 1 };
/// let (mut map, mut uncertainty, mut work) = ([0.0_f64], [0.0], [0.0; 26]);
/// synthesis_u(&[Complex::new(1.0, 0.0)], &[0.0], 0, grid, &mut map, &mut uncertainty, &mut work)?;
/// assert_eq!(uncertainty, [0.0]);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
pub fn synthesis_u<T: Float>(
    coefficients: &[Complex<T>],
    std_dev: &[T],
    top: usize,
    grid: Grid,
    map: &mut [T],
    uncertainty: &mut [T],
    scratch: &mut [T],
) -> Result<(), Error> {
    deviations(std_dev, 2 * count(top)?)?;
    length("uncertainty", uncertainty.len(), map.len())?;
    synthesis(coefficients, top, grid, map, scratch)?;
    let (r, n) = grid.dimensions(top)?;
    let (z, rest) = scratch.split_at_mut(r);
    let (_, rest) = rest.split_at_mut(r);
    let (column, rest) = rest.split_at_mut(top + 1);
    let (fourier, work) = rest.split_at_mut(2 * n);
    for (x, row) in z.iter().zip(uncertainty.chunks_exact_mut(n)) {
        fourier.fill(T::ZERO);
        let mut constant = T::ZERO;
        for m in 0..=top {
            let p = column.get_mut(..top + 1 - m).unwrap_or(&mut []);
            legendre_column(m, *x, p)?;
            let (mut real, mut imaginary) = (T::ZERO, T::ZERO);
            for (i, p) in p.iter().enumerate() {
                let k = offset(top, m) + i;
                let re = *p * deviation(std_dev, 2 * k);
                let im = *p * deviation(std_dev, 2 * k + 1);
                real = real + re * re;
                imaginary = imaginary + im * im;
            }
            if m == 0 {
                constant = constant + real;
            } else {
                constant = constant + number::<T>(2) * (real + imaginary);
                let v = Complex::new(real - imaginary, T::ZERO);
                let k = (2 * m) % n;
                set(fourier, k, get(fourier, k) + v);
                let k = (n - k) % n;
                set(fourier, k, get(fourier, k) + v);
            }
        }
        set(
            fourier,
            0,
            get(fourier, 0) + Complex::new(constant, T::ZERO),
        );
        transform(fourier, work, true);
        for (j, out) in row.iter_mut().enumerate() {
            let variance = get(fourier, j).re;
            *out = if variance > T::ZERO {
                variance.sqrt()
            } else {
                T::ZERO
            };
        }
    }
    Ok(())
}

/// Finds the coefficients of a real map like [`analysis`](crate::analysis) and also gives their
/// variances and covariances. Use it when your map values have known errors.
///
/// Analyze values and exact real/imaginary variances and covariance.
/// `std_dev` has one entry for all map samples, or one entry per sample.
/// Errors of different samples are independent. Values have the bits of [`analysis`].
/// Legendre squares cost O(rings*top^2); Fourier squares use doubled frequencies.
/// Negative variance from roundoff is clipped to zero. Covariance is bounded by
/// the product of the two standard uncertainties. Scratch uses [`Grid::scratch_len`].
///
/// # How it fits
///
/// It is the uncertainty form of [`analysis`](crate::analysis). Pass a coefficient and its
/// variance to [`polar`](crate::polar) to get an amplitude and a phase with uncertainties. See
/// [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # Errors
/// The errors of [`analysis`], plus `std_dev` for invalid deviations or length,
/// and `variance` for a wrong output length. Validation leaves outputs unchanged.
/// # Examples
/// ```
/// use ricemath_sht::{Complex, ComplexVariance, Grid, Rings, analysis_u};
/// let grid = Grid { rings: Rings::GaussLegendre(1), longitudes: 1 };
/// let mut a = [Complex::ZERO]; let mut v = [ComplexVariance::ZERO];
/// analysis_u(&[1.0_f64], &[0.0], grid, 0, &mut a, &mut v, &mut [0.0; 26])?;
/// assert_eq!(v[0].re, 0.0);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
pub fn analysis_u<T: Float>(
    map: &[T],
    std_dev: &[T],
    grid: Grid,
    top: usize,
    coefficients: &mut [Complex<T>],
    variance: &mut [ComplexVariance<T>],
    scratch: &mut [T],
) -> Result<(), Error> {
    deviations(std_dev, map.len())?;
    length("variance", variance.len(), count(top)?)?;
    analysis(map, grid, top, coefficients, scratch)?;
    let (r, n) = grid.dimensions(top)?;
    let (z, rest) = scratch.split_at_mut(r);
    let (w, rest) = rest.split_at_mut(r);
    let (column, rest) = rest.split_at_mut(top + 1);
    let (fourier, work) = rest.split_at_mut(2 * n);
    variance.fill(ComplexVariance::ZERO);
    for (ring, (x, weight)) in z.iter().zip(w).enumerate() {
        for j in 0..n {
            let s = deviation(std_dev, ring * n + j);
            set(fourier, j, Complex::new(s * s, T::ZERO));
        }
        transform(fourier, work, false);
        let sum = get(fourier, 0).re;
        let weight = *weight * T::from_f64(core::f64::consts::TAU) / number(n);
        for m in 0..=top {
            let p = column.get_mut(..top + 1 - m).unwrap_or(&mut []);
            legendre_column(m, *x, p)?;
            let doubled = get(fourier, (2 * m) % n);
            for (v, p) in variance.iter_mut().skip(offset(top, m)).zip(p) {
                let scale = *p * weight;
                let scale = scale * scale / number::<T>(2);
                v.re = v.re + scale * nonnegative(sum + doubled.re);
                if m > 0 {
                    v.im = v.im + scale * nonnegative(sum - doubled.re);
                    v.covariance = v.covariance + scale * doubled.im;
                }
            }
        }
    }
    for v in variance {
        let bound = v.re.sqrt() * v.im.sqrt();
        if v.covariance > bound {
            v.covariance = bound;
        }
        if v.covariance < -bound {
            v.covariance = -bound;
        }
    }
    Ok(())
}

fn nonnegative<T: Float>(value: T) -> T {
    if value < T::ZERO { T::ZERO } else { value }
}

mod fft {
    //! Private interleaved Fourier transform. Bluestein reduces arbitrary lengths to radix two.
    use crate::{Complex, Float};

    pub(crate) fn number<T: Float>(n: usize) -> T {
        T::from_f64(f64::from(u32::try_from(n).unwrap_or(u32::MAX)))
    }

    pub(crate) fn get<T: Float>(a: &[T], i: usize) -> Complex<T> {
        Complex::new(
            a.get(2 * i).copied().unwrap_or(T::ZERO),
            a.get(2 * i + 1).copied().unwrap_or(T::ZERO),
        )
    }

    pub(crate) fn set<T: Float>(a: &mut [T], i: usize, v: Complex<T>) {
        if let Some(x) = a.get_mut(2 * i) {
            *x = v.re;
        }
        if let Some(x) = a.get_mut(2 * i + 1) {
            *x = v.im;
        }
    }

    fn phase<T: Float>(angle: T) -> Complex<T> {
        let (s, c) = angle.sin_cos();
        Complex::new(c, s)
    }

    fn radix<T: Float>(a: &mut [T], inverse: bool) {
        let n = a.len() / 2;
        let mut j = 0;
        for i in 1..n {
            let mut bit = n / 2;
            while j & bit != 0 {
                j ^= bit;
                bit /= 2;
            }
            j ^= bit;
            if i < j {
                let x = get(a, i);
                let y = get(a, j);
                set(a, i, y);
                set(a, j, x);
            }
        }
        let sign = if inverse { 1.0 } else { -1.0 };
        let mut width = 2;
        while width <= n {
            let step = phase(T::from_f64(sign * core::f64::consts::TAU) / number(width));
            for start in (0..n).step_by(width) {
                let mut w = Complex::new(T::ONE, T::ZERO);
                for k in 0..width / 2 {
                    let x = get(a, start + k);
                    let y = get(a, start + k + width / 2) * w;
                    set(a, start + k, x + y);
                    set(a, start + k + width / 2, x - y);
                    w = w * step;
                }
            }
            width *= 2;
        }
        if inverse {
            let scale = number::<T>(n);
            for x in a {
                *x = *x / scale;
            }
        }
    }

    /// Unnormalised transform, with positive sign for inverse.
    pub(crate) fn transform<T: Float>(data: &mut [T], work: &mut [T], inverse: bool) {
        let n = data.len() / 2;
        if n.is_power_of_two() {
            radix(data, inverse);
            if inverse {
                for x in data {
                    *x = *x * number(n);
                }
            }
            return;
        }
        let p = (2 * n - 1).next_power_of_two();
        let (a, b) = work.split_at_mut(2 * p);
        let b = b.get_mut(..2 * p).unwrap_or(&mut []);
        a.fill(T::ZERO);
        b.fill(T::ZERO);
        let sign = if inverse { 1.0 } else { -1.0 };
        for j in 0..n {
            // Reduce the square before float conversion for accurate f32 chirps.
            let angle =
                T::from_f64(sign * core::f64::consts::PI) * number((j * j) % (2 * n)) / number(n);
            let w = phase(angle);
            set(a, j, get(data, j) * w);
            let conjugate = Complex::new(w.re, -w.im);
            set(b, j, conjugate);
            if j > 0 {
                set(b, p - j, conjugate);
            }
        }
        radix(a, false);
        radix(b, false);
        for j in 0..p {
            set(a, j, get(a, j) * get(b, j));
        }
        radix(a, true);
        for j in 0..n {
            let angle =
                T::from_f64(sign * core::f64::consts::PI) * number((j * j) % (2 * n)) / number(n);
            set(data, j, get(a, j) * phase(angle));
        }
    }
}

#[cfg(test)]
mod same_bits {
    extern crate std;
    use super::*;
    use std::{vec, vec::Vec};

    /// Copy of the transforms before the coefficients were computed once for each order.
    mod old {
        use super::super::*;
        pub(super) fn synthesis<T: Float>(
            coefficients: &[Complex<T>],
            top: usize,
            grid: Grid,
            map: &mut [T],
            scratch: &mut [T],
        ) -> Result<(), Error> {
            coefficients_valid(coefficients, top)?;
            let (r, n) = validate(grid, top, map, scratch)?;
            let (z, rest) = scratch.split_at_mut(r);
            let (w, rest) = rest.split_at_mut(r);
            ring_weights(grid.rings, z, w)?;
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
                    if m > 0 {
                        set(fourier, n - m, Complex::new(v.re, -v.im));
                    }
                }
                transform(fourier, work, true);
                for (j, value) in row.iter_mut().enumerate() {
                    *value = get(fourier, j).re;
                }
            }
            Ok(())
        }
        pub(super) fn analysis<T: Float>(
            map: &[T],
            grid: Grid,
            top: usize,
            coefficients: &mut [Complex<T>],
            scratch: &mut [T],
        ) -> Result<(), Error> {
            let (r, n) = validate(grid, top, map, scratch)?;
            length("coefficients", coefficients.len(), count(top)?)?;
            if map.iter().any(|v| !v.is_finite()) {
                return Err(invalid("map", "must be finite"));
            }
            let (z, rest) = scratch.split_at_mut(r);
            let (w, rest) = rest.split_at_mut(r);
            ring_weights(grid.rings, z, w)?;
            let (column, rest) = rest.split_at_mut(top + 1);
            let (fourier, work) = rest.split_at_mut(2 * n);
            coefficients.fill(Complex::ZERO);
            for ((x, weight), row) in z.iter().zip(w).zip(map.chunks_exact(n)) {
                for (j, v) in row.iter().enumerate() {
                    set(fourier, j, Complex::new(*v, T::ZERO));
                }
                transform(fourier, work, false);
                let weight = *weight * T::from_f64(core::f64::consts::TAU) / number(n);
                for m in 0..=top {
                    let p = column.get_mut(..top + 1 - m).unwrap_or(&mut []);
                    legendre_column(m, *x, p)?;
                    let v = get(fourier, m);
                    for (a, p) in coefficients.iter_mut().skip(offset(top, m)).zip(p) {
                        let scale = *p * weight;
                        *a = *a
                            + Complex::new(
                                v.re * scale,
                                if m == 0 { T::ZERO } else { v.im * scale },
                            );
                    }
                }
            }
            Ok(())
        }
    }

    fn lcg(seed: &mut u32) -> f64 {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(*seed) / f64::from(u32::MAX) - 0.5
    }

    fn check<T: Float>(top: usize, special: bool) {
        let grid = Grid {
            rings: Rings::GaussLegendre(top + 1),
            longitudes: 2 * top + 1,
        };
        let (r, n) = (top + 1, 2 * top + 1);
        let mut seed = 7_u32;
        let mut a: Vec<Complex<T>> = (0..(top + 1) * (top + 2) / 2)
            .map(|i| {
                let re = T::from_f64(lcg(&mut seed));
                Complex::new(
                    re,
                    if i <= top {
                        T::ZERO
                    } else {
                        T::from_f64(lcg(&mut seed))
                    },
                )
            })
            .collect();
        if special {
            let tiny = [0.0, -0.0, 1e-310, -1e-310, 1e30, -1e30];
            for (c, v) in a.iter_mut().zip(tiny.iter().cycle()) {
                c.re = T::from_f64(*v);
            }
        }
        let len = grid.scratch_len(top).unwrap();
        let (mut m1, mut m2) = (vec![T::ZERO; r * n], vec![T::ZERO; r * n]);
        let (mut s1, mut s2) = (vec![T::ZERO; len], vec![T::ZERO; len]);
        let r1 = synthesis(&a, top, grid, &mut m1, &mut s1);
        let r2 = old::synthesis(&a, top, grid, &mut m2, &mut s2);
        assert_eq!(r1, r2);
        for (x, y) in m1.iter().zip(&m2) {
            assert_eq!(x.to_f64().to_bits(), y.to_f64().to_bits());
        }
        let mut b1 = vec![Complex::ZERO; a.len()];
        let mut b2 = vec![Complex::ZERO; a.len()];
        let r1 = analysis(&m1, grid, top, &mut b1, &mut s1);
        let r2 = old::analysis(&m2, grid, top, &mut b2, &mut s2);
        assert_eq!(r1, r2);
        for (x, y) in b1.iter().zip(&b2) {
            assert_eq!(x.re.to_f64().to_bits(), y.re.to_f64().to_bits());
            assert_eq!(x.im.to_f64().to_bits(), y.im.to_f64().to_bits());
        }
    }

    #[test]
    fn synthesis_and_analysis_keep_every_bit() {
        for top in [0, 1, 5, 63] {
            check::<f64>(top, false);
            check::<f32>(top, false);
            check::<f64>(top, true);
            check::<f32>(top, true);
        }
    }

    #[test]
    fn degree_255_keeps_every_bit() {
        check::<f64>(255, false);
        check::<f32>(255, false);
    }

    #[test]
    fn non_finite_input_gives_the_same_result() {
        let top = 3;
        let grid = Grid {
            rings: Rings::GaussLegendre(4),
            longitudes: 7,
        };
        let mut a = vec![Complex::new(1.0_f64, 0.0); 10];
        a[2] = Complex::new(f64::NAN, f64::INFINITY);
        let len = grid.scratch_len(top).unwrap();
        let (mut m1, mut m2) = (vec![0.0; 28], vec![0.0; 28]);
        let (mut s1, mut s2) = (vec![0.0; len], vec![0.0; len]);
        let r1 = synthesis(&a, top, grid, &mut m1, &mut s1);
        let r2 = old::synthesis(&a, top, grid, &mut m2, &mut s2);
        assert_eq!(r1, r2);
        for (x, y) in m1.iter().zip(&m2) {
            assert_eq!(x.to_bits(), y.to_bits());
        }
    }
}
