//! Quadrature weights for complete spherical ring grids.

use crate::{Error, Float, Rings, gauss_legendre_rings};

/// Gives the colatitude cosines and the weights of the rings of a sphere grid, for any of the
/// four ring families. Use it when you need to see or reuse the rings that a transform uses.
///
/// Write colatitude cosines and integration weights, from north to south.
///
/// The weights integrate polynomials in the cosine through degree `n - 1`.
/// Their sum is 2. Clenshaw-Curtis uses angles `pi*j/(n-1)` and both poles.
/// Fejer uses `pi*(j+1/2)/n`. Driscoll-Healy uses `pi*j/n` and the north pole.
/// Odd Driscoll-Healy counts use the interpolatory rule on these same nodes.
/// Gauss-Legendre uses [`gauss_legendre_rings`] and integrates through degree `2*n-1`.
/// Cosine sums take O(n^2) work with no allocation. Computation uses f64 for both types.
///
/// # How it fits
///
/// This is the ring step of [`synthesis`](crate::synthesis) and [`analysis`](crate::analysis).
/// It calls [`gauss_legendre_rings`](crate::gauss_legendre_rings) for the Gauss-Legendre
/// family. See also [Clenshaw-Curtis
/// quadrature](https://en.wikipedia.org/wiki/Clenshaw%E2%80%93Curtis_quadrature) and [Fejer
/// quadrature](https://en.wikipedia.org/wiki/Fej%C3%A9r_quadrature).
///
/// # Errors
/// Names `rings` if its count is outside 1 to 65535, or below 2 for Clenshaw-Curtis.
/// Names `cosines` or `weights` if its length differs from the ring count.
/// Errors leave both buffers unchanged.
///
/// # Examples
/// ```
/// use ricemath_sht::{Rings, ring_weights};
/// let (mut z, mut w) = ([0.0_f64; 3], [0.0; 3]);
/// ring_weights(Rings::ClenshawCurtis(3), &mut z, &mut w)?;
/// assert_eq!((z[0], z[2]), (1.0, -1.0));
/// assert!((w[1] - 4.0 / 3.0).abs() < 1e-15);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - method in docs/methods/rings.md#ring_weights.
/// - Driscoll 1994 (algorithm.
/// - not read.
/// - locator missing).
/// - incomplete: quadrature weights.
/// - Driscoll and Healy 1994 is named but not read.
pub fn ring_weights<T: Float>(
    rings: Rings,
    cosines: &mut [T],
    weights: &mut [T],
) -> Result<(), Error> {
    let count = match rings {
        Rings::GaussLegendre(n)
        | Rings::ClenshawCurtis(n)
        | Rings::Fejer(n)
        | Rings::DriscollHealy(n) => n,
    };
    let n = u16::try_from(count).ok().filter(|n| *n > 0);
    let Some(n) = n else {
        return Err(Error::InvalidInput {
            name: "rings",
            reason: "count must be 1 to 65535",
        });
    };
    if matches!(rings, Rings::ClenshawCurtis(1)) {
        return Err(Error::InvalidInput {
            name: "rings",
            reason: "Clenshaw-Curtis needs both poles",
        });
    }
    for (name, found) in [("cosines", cosines.len()), ("weights", weights.len())] {
        if found != count {
            return Err(Error::Length {
                name,
                expected: count,
                found,
            });
        }
    }
    if matches!(rings, Rings::GaussLegendre(_)) {
        return gauss_legendre_rings(cosines, weights);
    }
    for (j, (z, w)) in (0..n).zip(cosines.iter_mut().zip(weights)) {
        let (angle, weight) = match rings {
            Rings::ClenshawCurtis(_) => {
                let intervals = n - 1;
                let angle = core::f64::consts::PI * f64::from(j) / f64::from(intervals);
                (angle, clenshaw_curtis(intervals, j))
            }
            Rings::Fejer(_) => {
                let angle = core::f64::consts::PI * (f64::from(j) + 0.5) / f64::from(n);
                (angle, cosine_sum(n, angle, false))
            }
            _ => {
                let angle = core::f64::consts::PI * f64::from(j) / f64::from(n);
                // Remove the south endpoint of the (n+1)-node Clenshaw-Curtis rule.
                // Its alternating null vector has zero moments below degree n.
                let sign = if (u32::from(n) + u32::from(j)) % 2 == 0 {
                    1.0
                } else {
                    -1.0
                };
                let endpoint_factor = if j == 0 { 1.0 } else { 2.0 };
                (
                    angle,
                    clenshaw_curtis(n, j) - sign * endpoint_factor * endpoint(n),
                )
            }
        };
        *z = T::from_f64(libm::cos(angle));
        *w = T::from_f64(weight);
    }
    Ok(())
}

fn endpoint(n: u16) -> f64 {
    let square = f64::from(n) * f64::from(n);
    1.0 / if n % 2 == 0 { square - 1.0 } else { square }
}

fn clenshaw_curtis(n: u16, j: u16) -> f64 {
    if j == 0 || j == n {
        return endpoint(n);
    }
    let angle = core::f64::consts::PI * f64::from(j) / f64::from(n);
    cosine_sum(n, angle, true)
}

fn cosine_sum(n: u16, angle: f64, endpoints: bool) -> f64 {
    let mut sum = 1.0;
    for k in 1..=n / 2 {
        let frequency = 2.0 * f64::from(k);
        let factor = if endpoints && 2 * u32::from(k) == u32::from(n) {
            1.0
        } else {
            2.0
        };
        sum -= factor * libm::cos(frequency * angle) / (frequency * frequency - 1.0);
    }
    2.0 * sum / f64::from(n)
}
