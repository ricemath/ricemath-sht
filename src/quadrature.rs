//! The rings of a Gauss-Legendre grid.

use crate::{Error, Float};

/// Gives the rings of a grid on a sphere that is best for adding up a function: the cosine of
/// the colatitude and the weight of each ring. Use it when you need the rings of a Gauss-
/// Legendre transform.
///
/// Writes the cosines of the colatitudes and the weights of the Gauss-Legendre grid with
/// `cosines.len()` rings, from the north pole to the south pole.
///
/// The sum of `weights[i] * p(cosines[i])` is the integral of `p` from -1 to 1 for each polynomial
/// `p` of degree below `2 n`; the weights have the sum 2. The computation is in `f64` for both
/// types: Newton's method on the Legendre polynomial. The two halves have the same bits. The work
/// is of order `n * n`.
///
/// # How it fits
///
/// [`ring_weights`](crate::ring_weights) calls this function for the Gauss-Legendre family.
/// [`synthesis`](crate::synthesis) and [`analysis`](crate::analysis) use the rings that it
/// gives. The method is [Gauss-Legendre
/// quadrature](https://en.wikipedia.org/wiki/Gauss%E2%80%93Legendre_quadrature).
///
/// # Errors
/// [`Error::Length`] when `cosines` is empty or has more than 65535 items, or when `weights` has
/// another length.
///
/// # Examples
/// ```
/// use ricemath_sht::gauss_legendre_rings;
/// let (mut z, mut w) = ([0.0_f64; 2], [0.0; 2]);
/// gauss_legendre_rings(&mut z, &mut w)?;
/// assert!((z[0] - (1.0_f64 / 3.0).sqrt()).abs() < 1e-15);
/// assert!((w[0] - 1.0).abs() < 1e-15);
/// # Ok::<(), ricemath_sht::Error>(())
/// ```
///
/// # References
///
/// - method in docs/methods/quadrature.md#gauss_legendre_rings.
/// - incomplete: Newton iteration on the Legendre polynomial.
/// - no source is named in the code.
pub fn gauss_legendre_rings<T: Float>(cosines: &mut [T], weights: &mut [T]) -> Result<(), Error> {
    let found = cosines.len();
    let n = match u16::try_from(found) {
        Ok(n) if n > 0 => n,
        _ => {
            return Err(Error::Length {
                name: "cosines",
                expected: 1,
                found,
            });
        }
    };
    if weights.len() != found {
        return Err(Error::Length {
            name: "weights",
            expected: found,
            found: weights.len(),
        });
    }
    let half = n / 2;
    for (i, (z, w)) in (0..n).zip(cosines.iter_mut().zip(weights)) {
        // The middle ring of an odd grid is the equator; the second half mirrors the first.
        let (ring, sign) = if i < half {
            (i, 1.0)
        } else {
            (n - 1 - i, -1.0)
        };
        let (x, weight) = if 2 * u32::from(i) + 1 == u32::from(n) {
            (0.0, 2.0 / square(legendre(n, 0.0).1))
        } else {
            let (x, weight) = node(n, ring);
            (sign * x, weight)
        };
        *z = T::from_f64(x);
        *w = T::from_f64(weight);
    }
    Ok(())
}

fn square(v: f64) -> f64 {
    v * v
}

/// The Legendre polynomial of degree `n` at `x` and its derivative, for `|x| < 1`.
fn legendre(n: u16, x: f64) -> (f64, f64) {
    let (mut before, mut p) = (1.0, x);
    for l in 2..=n {
        let l = f64::from(l);
        // The difference form keeps the error small near x = 1.
        let next = x * p + (l - 1.0) / l * (x * p - before);
        before = p;
        p = next;
    }
    let n = f64::from(n);
    (p, n * (before - x * p) / ((1.0 - x) * (1.0 + x)))
}

/// One positive node and its weight.
fn node(n: u16, ring: u16) -> (f64, f64) {
    let angle = (f64::from(ring) + 0.75) / (f64::from(n) + 0.5);
    let mut x = libm::cos(core::f64::consts::PI * angle);
    for _ in 0..8 {
        let (p, slope) = legendre(n, x);
        let step = p / slope;
        x -= step;
        if step.abs() < 1e-15 {
            break;
        }
    }
    let slope = legendre(n, x).1;
    (x, 2.0 / ((1.0 - x) * (1.0 + x) * square(slope)))
}
