//! Vector fields on the sphere, gradient, divergence, vertical curl, Laplacian and smoothing.
//!
//! The method is the calculus of the sphere of radius `R` (Laplace-Beltrami operator). A tangent
//! vector field `v` has a north component `v_n` and an east component `v_e`. It is the sum
//! `v = grad S + r x grad T`, where `r` is the outward unit vector. The two potentials `S`
//! (gradient part) and `T` (curl part) are real scalar fields. Their coefficients are in the
//! layout of [`coefficient_index`](crate::coefficient_index): orders from 0, and a real map has
//! `f = sum over l of a_l0 Y_l0 + 2 Re sum over m > 0 of a_lm Y_lm`.
//! The spin-1 field `v_n - i v_e` has the coefficients `sqrt(l (l+1)) (S_lm + i T_lm) / R`, which
//! follows from the raising operator of spin applied to `S` and `T`. This module builds on
//! [`spin_synthesis`](crate::spin_synthesis) and
//! [`spin_analysis_refined`](crate::spin_analysis_refined). Maps use the equal-area grid of
//! [`equal_area_rings`](crate::equal_area_rings), from the north.
//! Units: `radius` is a length. A field `v` has any unit `U`; the potentials have the unit `U`
//! times the unit of `radius`. Degree 0 has no vector part: it is ignored and written as zero.
//! The identities used: `div grad S = laplacian S`, `div (r x grad T) = 0`,
//! `r . curl grad S = 0`, `r . curl (r x grad T) = laplacian T`, and `laplacian Y_lm = -l (l+1) / R^2 Y_lm`.
use crate::{
    Complex, ComplexVariance, Error, Float, RefineBuffers, coefficient_index,
    spin_analysis_refined, spin_coefficient_index, spin_scratch_len, spin_synthesis,
};

/// The largest degree and the largest `n_side`, as in the spin transforms.
const LIMIT: usize = 4096;

/// The sign that links the spin-1 function of the crate to the raising operator of spin.
const SIGN: f64 = 1.0;

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn num(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap_or(0))
}

fn order(m: usize) -> i32 {
    i32::try_from(m).unwrap_or(0)
}

fn exact(name: &'static str, found: usize, expected: usize) -> Result<(), Error> {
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

fn at_least(name: &'static str, found: usize, expected: usize) -> Result<(), Error> {
    if found >= expected {
        Ok(())
    } else {
        Err(Error::Length {
            name,
            expected,
            found,
        })
    }
}

/// The number of coefficients of a real scalar field of top degree `top`.
const fn scalar_len(top: usize) -> usize {
    (top + 1) * (top + 2) / 2
}

fn check_top(top: usize) -> Result<(), Error> {
    if top > LIMIT {
        return Err(invalid("top", "exceeds supported degree"));
    }
    Ok(())
}

fn check_radius<T: Float>(radius: T) -> Result<(), Error> {
    if !radius.is_finite() || radius <= T::ZERO {
        return Err(invalid("radius", "must be finite and positive"));
    }
    Ok(())
}

fn check_side(n_side: usize) -> Result<(), Error> {
    if n_side == 0 || n_side > LIMIT {
        return Err(invalid("n_side", "must be from 1 to 4096"));
    }
    Ok(())
}

fn check_scalar<T: Float>(c: &[Complex<T>], top: usize, name: &'static str) -> Result<(), Error> {
    exact(name, c.len(), scalar_len(top))?;
    if c.iter().any(|v| !v.re.is_finite() || !v.im.is_finite()) {
        return Err(invalid(name, "must be finite"));
    }
    for l in 0..=top {
        let zero = c.get(coefficient_index(top, l, 0)?);
        if zero.is_some_and(|v| v.im != T::ZERO) {
            return Err(invalid(name, "order 0 must have no imaginary part"));
        }
    }
    Ok(())
}

/// The number of complex work items that the vector functions need.
///
/// Make the `work` buffer of [`vector_synthesis`] and [`vector_analysis`] with this length. The
/// real `scratch` buffer has [`spin_scratch_len`](crate::spin_scratch_len)`(top)` items.
///
/// # Examples
///
/// ```
/// assert_eq!(ricemath_sht::vector_work_len(1, 1), 2 * (12 + 4));
/// ```
///
/// # References
///
/// - Method in `docs/methods/vector.md#vector_work_len`.
/// - Complete.
#[must_use]
pub const fn vector_work_len(top: usize, n_side: usize) -> usize {
    let pixels = n_side.saturating_mul(n_side).saturating_mul(12);
    let count = top.saturating_add(1).saturating_mul(top.saturating_add(1));
    pixels.saturating_add(count).saturating_mul(2)
}

/// The work memory of the vector functions, given by the caller.
#[derive(Debug)]
pub struct VectorBuffers<'a, T> {
    /// [`vector_work_len`] complex items.
    pub work: &'a mut [Complex<T>],
    /// [`spin_scratch_len`](crate::spin_scratch_len) items.
    pub scratch: &'a mut [T],
}

impl<'a, T> VectorBuffers<'a, T> {
    /// Groups the two buffers.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sht::{Complex, VectorBuffers};
    /// let mut work = [Complex::new(0.0_f64, 0.0); 2];
    /// let mut scratch = [0.0_f64; 3];
    /// let b = VectorBuffers::new(&mut work, &mut scratch);
    /// assert_eq!((b.work.len(), b.scratch.len()), (2, 3));
    /// ```
    ///
    /// # References
    ///
    /// - Method in `docs/methods/vector.md#vectorbuffersnew`.
    /// - Complete.
    #[must_use]
    pub const fn new(work: &'a mut [Complex<T>], scratch: &'a mut [T]) -> Self {
        Self { work, scratch }
    }
}

/// A tangent wind field on the equal-area grid: the north and the east component of each pixel.
#[derive(Debug, Clone, Copy)]
pub struct Wind<'a, T> {
    /// North components, `12 n_side^2` items, from the north pole ring by ring.
    pub north: &'a [T],
    /// East components, with the same layout.
    pub east: &'a [T],
}

impl<'a, T> Wind<'a, T> {
    /// Groups the two components.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_sht::Wind;
    /// let n = [1.0_f64, 2.0];
    /// let e = [3.0_f64, 4.0];
    /// let w = Wind::new(&n, &e);
    /// assert_eq!((w.north[1], w.east[0]), (2.0, 3.0));
    /// ```
    ///
    /// # References
    ///
    /// - Method in `docs/methods/vector.md#windnew`.
    /// - Complete.
    #[must_use]
    pub const fn new(north: &'a [T], east: &'a [T]) -> Self {
        Self { north, east }
    }
}

fn kappa(l: usize) -> f64 {
    libm::sqrt(num(l) * (num(l) + 1.0))
}

fn sign(m: usize) -> f64 {
    if m % 2 == 0 { 1.0 } else { -1.0 }
}

fn put<T: Float>(a: &mut [Complex<T>], i: usize, re: f64, im: f64) {
    if let Some(x) = a.get_mut(i) {
        *x = Complex::new(T::from_f64(re), T::from_f64(im));
    }
}

fn get<T: Float>(a: &[Complex<T>], i: usize) -> (f64, f64) {
    a.get(i)
        .map_or((0.0, 0.0), |v| (v.re.to_f64(), v.im.to_f64()))
}

fn synthesize<T: Float>(
    gradient: &[Complex<T>],
    curl: Option<&[Complex<T>]>,
    top: usize,
    radius: T,
    n_side: usize,
    out: (&mut [T], &mut [T]),
    buffers: VectorBuffers<'_, T>,
) -> Result<(), Error> {
    let (north, east) = out;
    let VectorBuffers { work, scratch } = buffers;
    check_top(top)?;
    check_side(n_side)?;
    check_radius(radius)?;
    check_scalar(gradient, top, "gradient")?;
    if let Some(c) = curl {
        check_scalar(c, top, "curl")?;
    }
    let pixels = 12 * n_side * n_side;
    exact("north", north.len(), pixels)?;
    exact("east", east.len(), pixels)?;
    at_least("work", work.len(), vector_work_len(top, n_side))?;
    at_least("scratch", scratch.len(), spin_scratch_len(top))?;
    let r = radius.to_f64();
    let count = (top + 1) * (top + 1);
    let (spin, rest) = work.split_at_mut(count);
    let (field, _) = rest.split_at_mut(pixels);
    spin.fill(Complex::new(T::ZERO, T::ZERO));
    for l in 1..=top {
        let k = SIGN * kappa(l) / r;
        for m in 0..=l {
            let (g, c) = (
                get(gradient, coefficient_index(top, l, m)?),
                curl.map_or((0.0, 0.0), |c| {
                    get(c, coefficient_index(top, l, m).unwrap_or(0))
                }),
            );
            // S + i T and conj(S) + i conj(T), times (-1)^m for the negative order.
            put(
                spin,
                spin_coefficient_index(top, l, order(m))?,
                k * (g.0 - c.1),
                k * (g.1 + c.0),
            );
            let s = sign(m) * k;
            put(
                spin,
                spin_coefficient_index(top, l, -order(m))?,
                s * (g.0 + c.1),
                s * (c.0 - g.1),
            );
        }
    }
    spin_synthesis(1, spin, top, n_side, field, scratch)?;
    for ((n, e), f) in north.iter_mut().zip(east.iter_mut()).zip(field.iter()) {
        *n = f.re;
        *e = T::ZERO - f.im;
    }
    Ok(())
}

/// Builds the north and east components of a tangent vector field from its gradient and curl
/// coefficients. Use it to see the wind that the coefficients describe.
///
/// The field is `v = grad S + r x grad T` on a sphere of radius `radius` (a length). `gradient`
/// holds the coefficients of `S` and `curl` those of `T`, each in the layout of
/// [`coefficient_index`](crate::coefficient_index) with `(top+1)(top+2)/2` items; the unit is the
/// unit of the field times the unit of `radius`. `north` and `east` have `12 n_side^2` items on
/// the equal-area grid, in the unit of the field. A positive `north` points to the north pole
/// and a positive `east` points to larger longitude. Degree 0 is ignored. `work` has
/// [`vector_work_len`] items and `scratch` has
/// [`spin_scratch_len`](crate::spin_scratch_len)`(top)` items. The cost is O(pixels * top).
///
/// # How it fits
///
/// It is the inverse of [`vector_analysis`]. [`gradient_field`] is the case of a zero curl.
///
/// # Errors
/// `InvalidInput` names `top`, `n_side`, `radius` (not finite or not positive), `gradient` or
/// `curl` (not finite, or an imaginary part at order 0). `Length` names `gradient`, `curl`,
/// `north`, `east`, `work` or `scratch`. `north` and `east` are unchanged on an error.
///
/// # Examples
///
/// ```
/// use ricemath_sht::Complex;
/// let zero = Complex::new(0.0_f64, 0.0);
/// let mut curl = [zero; 3];
/// curl[1] = Complex::new(1.0, 0.0); // T = Y_10: a rotation about the polar axis
/// let (mut north, mut east) = ([0.0; 12], [0.0; 12]);
/// let mut work = [zero; 32];
/// let mut scratch = [0.0; 8];
/// ricemath_sht::vector_synthesis(&[zero; 3], &curl, 1, 1.0, 1, &mut north, &mut east, ricemath_sht::VectorBuffers::new(&mut work, &mut scratch))?;
/// assert!(north[0].abs() < 1e-12 && east[0] != 0.0);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/vector.md#vector_synthesis`.
/// - Incomplete: calculus of the sphere stated in the module doc; no source was read and the identities are not derived.
pub fn vector_synthesis<T: Float>(
    gradient: &[Complex<T>],
    curl: &[Complex<T>],
    top: usize,
    radius: T,
    n_side: usize,
    north: &mut [T],
    east: &mut [T],
    buffers: VectorBuffers<'_, T>,
) -> Result<(), Error> {
    synthesize(
        gradient,
        Some(curl),
        top,
        radius,
        n_side,
        (north, east),
        buffers,
    )
}

/// Builds the gradient of a scalar field on the equal-area grid from its coefficients. Use it
/// for the slope of a field, in the north and east directions.
///
/// The gradient of `S` is `(1/R)(d S / d theta, (1/sin theta) d S / d phi)` on the sphere of
/// radius `radius`. The components have the unit of `S` per unit of `radius`. The arguments and
/// the errors are those of [`vector_synthesis`] without `curl`.
///
/// # How it fits
///
/// Plain call first: `gradient_field(&s, top, radius, n_side, &mut north, &mut east, &mut work,
/// &mut scratch)`. For a field with a curl part use [`vector_synthesis`].
///
/// # Errors
/// The errors of [`vector_synthesis`].
///
/// # Examples
///
/// ```
/// use ricemath_sht::Complex;
/// let zero = Complex::new(0.0_f64, 0.0);
/// let mut s = [zero; 3];
/// s[1] = Complex::new(1.0, 0.0); // S = Y_10, which falls toward the south
/// let (mut north, mut east) = ([0.0; 12], [0.0; 12]);
/// ricemath_sht::gradient_field(&s, 1, 1.0, 1, &mut north, &mut east, ricemath_sht::VectorBuffers::new(&mut [zero; 32], &mut [0.0; 8]))?;
/// assert!(east[0].abs() < 1e-12);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Same method as `vector_synthesis`.
/// - Incomplete: same method as `vector_synthesis`, which is open.
pub fn gradient_field<T: Float>(
    coefficients: &[Complex<T>],
    top: usize,
    radius: T,
    n_side: usize,
    north: &mut [T],
    east: &mut [T],
    buffers: VectorBuffers<'_, T>,
) -> Result<(), Error> {
    synthesize(
        coefficients,
        None,
        top,
        radius,
        n_side,
        (north, east),
        buffers,
    )
}

/// Which parts [`decompose`] writes.
struct Parts<'a, T> {
    gradient: Option<&'a mut [Complex<T>]>,
    curl: Option<&'a mut [Complex<T>]>,
    /// The factor of each degree (for example `-l (l+1) / R^2`), or none for 1.
    laplace: bool,
}

fn decompose<T: Float>(
    wind: Wind<'_, T>,
    n_side: usize,
    top: usize,
    radius: T,
    iterations: usize,
    parts: Parts<'_, T>,
    buffers: VectorBuffers<'_, T>,
) -> Result<(), Error> {
    let VectorBuffers { work, scratch } = buffers;
    let Wind { north, east } = wind;
    check_top(top)?;
    check_side(n_side)?;
    check_radius(radius)?;
    let pixels = 12 * n_side * n_side;
    exact("north", north.len(), pixels)?;
    exact("east", east.len(), pixels)?;
    for (name, part) in [("gradient", &parts.gradient), ("curl", &parts.curl)] {
        if let Some(p) = part {
            exact(name, p.len(), scalar_len(top))?;
        }
    }
    at_least("work", work.len(), vector_work_len(top, n_side))?;
    at_least("scratch", scratch.len(), spin_scratch_len(top))?;
    if north.iter().chain(east).any(|v| !v.is_finite()) {
        return Err(invalid("north", "north and east must be finite"));
    }
    let r = radius.to_f64();
    let count = (top + 1) * (top + 1);
    let (field, rest) = work.split_at_mut(pixels);
    let (residual, rest) = rest.split_at_mut(pixels);
    let (spin, rest) = rest.split_at_mut(count);
    let (delta, _) = rest.split_at_mut(count);
    for ((f, n), e) in field.iter_mut().zip(north).zip(east) {
        *f = Complex::new(*n, T::ZERO - *e);
    }
    let buffers = RefineBuffers {
        residual,
        delta,
        scratch,
    };
    spin_analysis_refined(1, field, n_side, top, iterations, spin, buffers)?;
    let Parts {
        mut gradient,
        mut curl,
        laplace,
    } = parts;
    // Pass 0 checks that each result is finite and writes nothing; pass 1 writes.
    for pass in 0..2 {
        for l in 0..=top {
            let k = if l == 0 { 0.0 } else { SIGN * r / kappa(l) };
            let factor = if laplace {
                -num(l) * (num(l) + 1.0) / (r * r)
            } else {
                1.0
            };
            for m in 0..=l {
                let a = get(spin, spin_coefficient_index(top, l, order(m))?);
                let b = get(spin, spin_coefficient_index(top, l, -order(m))?);
                let s = sign(m);
                // (a + (-1)^m conj b) / 2 is S + 0, (a - (-1)^m conj b) / 2 is i T.
                let (gr, gi) = (f64::midpoint(a.0, s * b.0), f64::midpoint(a.1, -s * b.1));
                let (dr, di) = (f64::midpoint(a.0, -s * b.0), f64::midpoint(a.1, s * b.1));
                let at = coefficient_index(top, l, m)?;
                let im = |x: f64| if m == 0 { 0.0 } else { x };
                let g = (factor * k * gr, factor * k * im(gi));
                let c = (factor * k * di, -factor * k * im(dr));
                if pass == 0 {
                    if ![g.0, g.1, c.0, c.1].iter().all(|v| v.is_finite()) {
                        return Err(Error::Overflow {
                            function: "vector_analysis",
                        });
                    }
                    continue;
                }
                if let Some(out) = gradient.as_deref_mut() {
                    put(out, at, g.0, g.1);
                }
                if let Some(out) = curl.as_deref_mut() {
                    put(out, at, c.0, c.1);
                }
            }
        }
    }
    Ok(())
}

/// Finds the gradient and curl coefficients of a tangent vector field measured on the equal-area
/// grid. Use it to split a wind into its divergent and its rotational part.
///
/// It is the inverse of [`vector_synthesis`]: the field `north`, `east` (each `12 n_side^2`
/// items, the unit of the field) becomes the potentials `S` (`gradient`) and `T` (`curl`) on a
/// sphere of radius `radius`. The equal-weight analysis of the spin transforms is not exact, so
/// `iterations` repeats refine it (see [`spin_analysis_refined`](crate::spin_analysis_refined)); 3 is a
/// good value. Degree 0 is written as zero. `work` has [`vector_work_len`] items.
///
/// # How it fits
///
/// [`divergence`] and [`vertical_curl`] are this analysis followed by a multiplication by
/// `-l (l+1) / R^2`.
///
/// # Errors
/// The errors of [`vector_synthesis`], with `north` for a value that is not finite and `Length`
/// for `gradient` and `curl` that do not have `(top+1)(top+2)/2` items. The coefficients are
/// unchanged on an error.
///
/// # Examples
///
/// ```
/// use ricemath_sht::Complex;
/// let zero = Complex::new(0.0_f64, 0.0);
/// let east = [1.0; 12]; // a constant east wind is not smooth at the poles; only a check of the call
/// let north = [0.0; 12];
/// let (mut g, mut c) = ([zero; 3], [zero; 3]);
/// ricemath_sht::vector_analysis(ricemath_sht::Wind::new(&north, &east), 1, 1, 1.0, 1, &mut g, &mut c, ricemath_sht::VectorBuffers::new(&mut [zero; 32], &mut [0.0; 8]))?;
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/vector.md#vector_analysis`.
/// - Incomplete: calculus of the sphere stated in the module doc; no source was read and the identities are not derived.
pub fn vector_analysis<T: Float>(
    wind: Wind<'_, T>,
    n_side: usize,
    top: usize,
    radius: T,
    iterations: usize,
    gradient: &mut [Complex<T>],
    curl: &mut [Complex<T>],
    buffers: VectorBuffers<'_, T>,
) -> Result<(), Error> {
    let parts = Parts {
        gradient: Some(gradient),
        curl: Some(curl),
        laplace: false,
    };
    decompose(wind, n_side, top, radius, iterations, parts, buffers)
}

/// Finds the coefficients of the divergence of a wind field on the equal-area grid. Use it to
/// see where the wind spreads out or comes together.
///
/// The divergence of `v = grad S + r x grad T` is `laplacian S`, so the coefficient of degree
/// `l` is `-l (l+1) / R^2` times the coefficient of `S`. The unit is the unit of the field per
/// unit of `radius`. Arguments are those of [`vector_analysis`]; `out` has `(top+1)(top+2)/2`
/// items.
///
/// # How it fits
///
/// [`vertical_curl`] gives the other part. Use [`synthesis`](crate::synthesis) for a map.
///
/// # Errors
/// The errors of [`vector_analysis`], with `Length` for `out`. `out` is unchanged on an error.
///
/// # Examples
///
/// ```
/// use ricemath_sht::Complex;
/// let zero = Complex::new(0.0_f64, 0.0);
/// let mut out = [zero; 3];
/// ricemath_sht::divergence(ricemath_sht::Wind::new(&[0.0; 12], &[0.0; 12]), 1, 1, 1.0, 1, &mut out, ricemath_sht::VectorBuffers::new(&mut [zero; 32], &mut [0.0; 8]))?;
/// assert_eq!(out[1].re, 0.0);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/vector.md#divergence`.
/// - Incomplete: identities stated in the module doc; no source was read and they are not derived.
pub fn divergence<T: Float>(
    wind: Wind<'_, T>,
    n_side: usize,
    top: usize,
    radius: T,
    iterations: usize,
    out: &mut [Complex<T>],
    buffers: VectorBuffers<'_, T>,
) -> Result<(), Error> {
    let parts = Parts {
        gradient: Some(out),
        curl: None,
        laplace: true,
    };
    decompose(wind, n_side, top, radius, iterations, parts, buffers)
}

/// Finds the coefficients of the vertical curl (the component along the outward normal) of a
/// wind field on the equal-area grid. Use it for the spin of a wind, the vorticity.
///
/// The vertical curl of `v = grad S + r x grad T` is `laplacian T`; the coefficient of degree
/// `l` is `-l (l+1) / R^2` times the coefficient of `T`. The unit is the unit of the field per
/// unit of `radius`. A solid-body rotation with angular rate `w` has the east wind
/// `w R sin(theta)` and the vertical curl `2 w cos(theta)`. Arguments are those of
/// [`divergence`].
///
/// # How it fits
///
/// [`divergence`] gives the other part.
///
/// # Errors
/// The errors of [`divergence`]. `out` is unchanged on an error.
///
/// # Examples
///
/// ```
/// use ricemath_sht::Complex;
/// let zero = Complex::new(0.0_f64, 0.0);
/// let mut out = [zero; 3];
/// ricemath_sht::vertical_curl(ricemath_sht::Wind::new(&[0.0; 12], &[0.0; 12]), 1, 1, 1.0, 1, &mut out, ricemath_sht::VectorBuffers::new(&mut [zero; 32], &mut [0.0; 8]))?;
/// assert_eq!(out[1].re, 0.0);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/vector.md#vertical_curl`.
/// - Incomplete: identities stated in the module doc; no source was read and they are not derived.
pub fn vertical_curl<T: Float>(
    wind: Wind<'_, T>,
    n_side: usize,
    top: usize,
    radius: T,
    iterations: usize,
    out: &mut [Complex<T>],
    buffers: VectorBuffers<'_, T>,
) -> Result<(), Error> {
    let parts = Parts {
        gradient: None,
        curl: Some(out),
        laplace: true,
    };
    decompose(wind, n_side, top, radius, iterations, parts, buffers)
}

/// The factor of degree `l` for [`diagonal`].
#[derive(Clone, Copy)]
enum Kind {
    Laplacian,
    Inverse,
    Smooth(f64),
}

fn factor(kind: Kind, l: usize, r: f64) -> f64 {
    let eigen = num(l) * (num(l) + 1.0);
    match kind {
        Kind::Laplacian => -eigen / (r * r),
        Kind::Inverse => {
            if l == 0 {
                0.0
            } else {
                -(r * r) / eigen
            }
        }
        Kind::Smooth(sigma) => libm::exp(-eigen * sigma * sigma / (2.0 * r * r)),
    }
}

fn diagonal<T: Float>(
    coefficients: &mut [Complex<T>],
    std_dev: Option<(&[T], &mut [ComplexVariance<T>])>,
    top: usize,
    radius: T,
    kind: Kind,
) -> Result<(), Error> {
    check_top(top)?;
    check_radius(radius)?;
    if let Kind::Smooth(s) = kind {
        if !s.is_finite() || s < 0.0 {
            return Err(invalid("sigma", "must be finite and not negative"));
        }
    }
    check_scalar(coefficients, top, "coefficients")?;
    let n = coefficients.len();
    if let Some((dev, var)) = &std_dev {
        if dev.len() != 1 {
            exact("std_dev", dev.len(), 2 * n)?;
        }
        if dev.iter().any(|x| !x.is_finite() || *x < T::ZERO) {
            return Err(invalid("std_dev", "must be finite and nonnegative"));
        }
        exact("uncertainty", var.len(), n)?;
    }
    let r = radius.to_f64();
    let mut var = std_dev;
    // Pass 0 checks that each result is finite and writes nothing; pass 1 writes.
    for pass in 0..2 {
        for l in 0..=top {
            let f = factor(kind, l, r);
            for m in 0..=l {
                let i = coefficient_index(top, l, m)?;
                let (re, im) = get(coefficients, i);
                let (new_re, new_im) = (f * re, f * im);
                let (mut a, mut b) = (0.0, 0.0);
                if let Some((dev, _)) = var.as_ref() {
                    let (x, y) = if dev.len() == 1 {
                        (dev.first(), dev.first())
                    } else {
                        (dev.get(2 * i), dev.get(2 * i + 1))
                    };
                    a = x.map_or(0.0, |x| x.to_f64() * f);
                    b = y.map_or(0.0, |x| x.to_f64() * f);
                }
                if pass == 0 {
                    let fits = [new_re, new_im, a * a, b * b].iter().all(|v| v.is_finite());
                    if !fits {
                        return Err(Error::Overflow {
                            function: "laplacian",
                        });
                    }
                    continue;
                }
                put(coefficients, i, new_re, new_im);
                if let Some((_, out)) = var.as_mut() {
                    if let Some(o) = out.get_mut(i) {
                        *o = ComplexVariance {
                            re: T::from_f64(a * a),
                            im: T::from_f64(if m == 0 { 0.0 } else { b * b }),
                            covariance: T::ZERO,
                        };
                    }
                }
            }
        }
    }
    Ok(())
}

/// Applies the Laplacian of the sphere to scalar coefficients, in place. Use it for the second
/// derivative of a field over the surface.
///
/// The coefficient of degree `l` is multiplied by `-l (l+1) / R^2`, where `R` is `radius`. The
/// unit is the unit of the field per square unit of `radius`. `coefficients` has
/// `(top+1)(top+2)/2` items in the layout of [`coefficient_index`](crate::coefficient_index).
///
/// # How it fits
///
/// [`inverse_laplacian`] undoes it for degrees from 1. [`laplacian_u`] adds uncertainty.
///
/// # Errors
/// `InvalidInput` names `top`, `radius` (not finite or not positive) or `coefficients` (not
/// finite, or an imaginary part at order 0); `Length` names `coefficients`. The coefficients
/// are unchanged on an error.
///
/// # Examples
///
/// ```
/// use ricemath_sht::Complex;
/// let mut a = [Complex::new(1.0_f64, 0.0); 6];
/// ricemath_sht::laplacian(&mut a, 2, 2.0)?;
/// assert_eq!(a[1].re, -0.5); // degree 1: -2 / 4
/// assert!(ricemath_sht::laplacian(&mut a, 2, 0.0).is_err());
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/vector.md#laplacian`.
/// - Complete.
pub fn laplacian<T: Float>(
    coefficients: &mut [Complex<T>],
    top: usize,
    radius: T,
) -> Result<(), Error> {
    diagonal(coefficients, None, top, radius, Kind::Laplacian)
}

/// Solves `laplacian f = g` for `f` on the sphere, in place. Use it to find a potential from its
/// source.
///
/// The coefficient of degree `l` is multiplied by `-R^2 / (l (l+1))`. The Laplacian maps a
/// constant to zero, so degree 0 has no inverse: the function sets degree 0 to zero, the
/// solution with zero mean, and it does not report an error. Arguments and errors are those of
/// [`laplacian`].
///
/// # How it fits
///
/// It is the inverse of [`laplacian`] on degrees from 1. [`inverse_laplacian_u`] adds
/// uncertainty.
///
/// # Errors
/// The errors of [`laplacian`].
///
/// # Examples
///
/// ```
/// use ricemath_sht::Complex;
/// let mut a = [Complex::new(1.0_f64, 0.0); 6];
/// ricemath_sht::inverse_laplacian(&mut a, 2, 1.0)?;
/// assert_eq!(a[0].re, 0.0);
/// assert_eq!(a[1].re, -0.5);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/vector.md#inverse_laplacian`.
/// - Complete.
pub fn inverse_laplacian<T: Float>(
    coefficients: &mut [Complex<T>],
    top: usize,
    radius: T,
) -> Result<(), Error> {
    diagonal(coefficients, None, top, radius, Kind::Inverse)
}

/// Smooths scalar coefficients with a Gaussian of width `sigma`, in place. Use it to remove
/// small scales from a field.
///
/// The smoothing is the diffusion (heat) kernel of the sphere: the coefficient of degree `l` is
/// multiplied by `exp(-l (l+1) sigma^2 / (2 R^2))`. For `sigma` much smaller than `radius` it is
/// a Gaussian of standard deviation `sigma` (a length, in the unit of `radius`) over the
/// surface. A `sigma` of 0 changes nothing. The factor is derived from `exp(t * laplacian)` with
/// `t = sigma^2 / 2`.
///
/// # How it fits
///
/// [`gaussian_smooth_u`] adds uncertainty.
///
/// # Errors
/// The errors of [`laplacian`], and `InvalidInput` names `sigma` (not finite or negative).
///
/// # Examples
///
/// ```
/// use ricemath_sht::Complex;
/// let mut a = [Complex::new(1.0_f64, 0.0); 3];
/// ricemath_sht::gaussian_smooth(&mut a, 1, 1.0, 0.0)?;
/// assert_eq!(a[1].re, 1.0);
/// ricemath_sht::gaussian_smooth(&mut a, 1, 1.0, 1.0)?;
/// assert!((a[1].re - (-1.0_f64).exp()).abs() < 1e-15); // l (l+1) / 2 = 1
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Method in `docs/methods/vector.md#gaussian_smooth`.
/// - Complete.
pub fn gaussian_smooth<T: Float>(
    coefficients: &mut [Complex<T>],
    top: usize,
    radius: T,
    sigma: T,
) -> Result<(), Error> {
    diagonal(
        coefficients,
        None,
        top,
        radius,
        Kind::Smooth(sigma.to_f64()),
    )
}

/// Applies [`laplacian`] and gives the variances of the result. Use it when the coefficients have
/// errors.
///
/// The rule is exact: the operator is linear and diagonal, so the standard deviation of a part
/// is multiplied by the absolute factor of its degree. `std_dev` is one value for all parts, or
/// the interleaved real and imaginary values of each coefficient (`2 n` items). The parts are
/// independent, so the covariance is zero. `uncertainty` has `n` items. The values have the same
/// bits as [`laplacian`].
///
/// # How it fits
///
/// The other functions of this form are [`inverse_laplacian_u`] and [`gaussian_smooth_u`]. The
/// vector functions have no `_u` form: see the note of the vector module in the documents.
///
/// # Errors
/// The errors of [`laplacian`], `std_dev` (a value that is negative or not finite, or a wrong
/// length) and `uncertainty` (a wrong length).
///
/// # Examples
///
/// ```
/// use ricemath_sht::{Complex, ComplexVariance};
/// let mut a = [Complex::new(1.0_f64, 0.0); 3];
/// let mut u = [ComplexVariance::ZERO; 3];
/// ricemath_sht::laplacian_u(&mut a, &[0.5], 1, 1.0, &mut u)?;
/// assert_eq!(u[1].re, 1.0); // (2 * 0.5)^2
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Same method as `laplacian`.
/// - Complete.
pub fn laplacian_u<T: Float>(
    coefficients: &mut [Complex<T>],
    std_dev: &[T],
    top: usize,
    radius: T,
    uncertainty: &mut [ComplexVariance<T>],
) -> Result<(), Error> {
    diagonal(
        coefficients,
        Some((std_dev, uncertainty)),
        top,
        radius,
        Kind::Laplacian,
    )
}

/// Applies [`inverse_laplacian`] and gives the variances of the result.
///
/// The rule and the arguments are those of [`laplacian_u`]. Degree 0 has the factor 0, so its
/// variance is 0.
///
/// # How it fits
///
/// It is the uncertainty form of [`inverse_laplacian`].
///
/// # Errors
/// The errors of [`laplacian_u`].
///
/// # Examples
///
/// ```
/// use ricemath_sht::{Complex, ComplexVariance};
/// let mut a = [Complex::new(1.0_f64, 0.0); 3];
/// let mut u = [ComplexVariance::ZERO; 3];
/// ricemath_sht::inverse_laplacian_u(&mut a, &[1.0], 1, 1.0, &mut u)?;
/// assert_eq!(u[0].re, 0.0);
/// assert_eq!(u[1].re, 0.25);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Same method as `inverse_laplacian`.
/// - Complete.
pub fn inverse_laplacian_u<T: Float>(
    coefficients: &mut [Complex<T>],
    std_dev: &[T],
    top: usize,
    radius: T,
    uncertainty: &mut [ComplexVariance<T>],
) -> Result<(), Error> {
    diagonal(
        coefficients,
        Some((std_dev, uncertainty)),
        top,
        radius,
        Kind::Inverse,
    )
}

/// Applies [`gaussian_smooth`] and gives the variances of the result.
///
/// The rule and the arguments are those of [`laplacian_u`], with `sigma` as in
/// [`gaussian_smooth`].
///
/// # How it fits
///
/// It is the uncertainty form of [`gaussian_smooth`].
///
/// # Errors
/// The errors of [`laplacian_u`] and of [`gaussian_smooth`].
///
/// # Examples
///
/// ```
/// use ricemath_sht::{Complex, ComplexVariance};
/// let mut a = [Complex::new(1.0_f64, 0.0); 3];
/// let mut u = [ComplexVariance::ZERO; 3];
/// ricemath_sht::gaussian_smooth_u(&mut a, &[1.0], 1, 1.0, 0.0, &mut u)?;
/// assert_eq!(u[1].re, 1.0);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - Same method as `gaussian_smooth`.
/// - Complete.
pub fn gaussian_smooth_u<T: Float>(
    coefficients: &mut [Complex<T>],
    std_dev: &[T],
    top: usize,
    radius: T,
    sigma: T,
    uncertainty: &mut [ComplexVariance<T>],
) -> Result<(), Error> {
    let kind = Kind::Smooth(sigma.to_f64());
    diagonal(
        coefficients,
        Some((std_dev, uncertainty)),
        top,
        radius,
        kind,
    )
}

#[rustfmt::skip]
#[path = "generated/mod.rs"]
mod forms;
pub use forms::*;
