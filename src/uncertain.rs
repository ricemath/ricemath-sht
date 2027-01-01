//! Forms with a standard deviation for the functions that return one real number.
//!
//! The inputs that can be measured are `Measured<f64>`; the whole-number inputs (orders, degrees, spin) are exact.
//! The value is the plain result, bit for bit. The standard deviation is the first-order rule for independent
//! inputs, with the slopes of `numeric_slope`.

use num_core::measured::{Measured, Uncertain, UncertainError};

use crate::numeric_slope::std_devs;
use crate::{Complex, Error, apodised_cap, legendre_value, spin_value, synthesis_at};

/// The library error of a failed propagation.
fn propagation(e: UncertainError) -> Error {
    match e {
        UncertainError::BadStdDev { .. } => Error::InvalidInput {
            name: "std_dev",
            reason: "must be finite and not negative",
        },
        _ => Error::InvalidInput {
            name: "input",
            reason: "no single finite slope at this input",
        },
    }
}

/// The plain value, and the standard deviation from the slopes of `f` for the inputs `x` with `u`.
fn make<const N: usize>(
    value: f64,
    f: impl Fn(&[f64; N]) -> Option<f64>,
    names: &[&'static str; N],
    x: &[f64; N],
    u: &[f64; N],
) -> Result<Uncertain<f64>, Error> {
    let (s, warning) =
        std_devs(|v: &[f64; N]| f(v).map(|r| [r]), names, x, u).map_err(propagation)?;
    Ok(Uncertain {
        value,
        std_dev: s.first().copied().unwrap_or(0.0),
        warning,
    })
}

/// [`legendre_value`] with a standard deviation of `x`.
///
/// The value is the plain result. The standard deviation is `|dP/dx| * s` (first order).
///
/// # Errors
/// The errors of [`legendre_value`]; or no single finite slope at `x` (for example at `x = 1` for odd `m`).
///
/// # Examples
/// ```
/// use num_core::measured::Measured;
/// use ricemath_sht::{legendre_value, legendre_value_u};
/// let x = Measured::new(0.5_f64, 0.01).unwrap();
/// let r = legendre_value_u(0, 1, x).unwrap();
/// assert_eq!(r.value, legendre_value(0, 1, 0.5_f64).unwrap());
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # References
///
/// - Method in `docs/methods/uncertain.md#legendre_value_u`.
/// - Complete.
pub fn legendre_value_u(
    m: usize,
    degree: usize,
    x: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let value = legendre_value(m, degree, x.value())?;
    make(
        value,
        |v: &[f64; 1]| legendre_value(m, degree, v[0]).ok(),
        &["x"],
        &[x.value()],
        &[x.std_dev()],
    )
}

/// [`apodised_cap`] with standard deviations of `theta`, `radius` and `width`.
///
/// # Errors
/// The errors of [`apodised_cap`]; or no single finite slope at the inputs.
///
/// # Examples
/// ```
/// use num_core::measured::Measured;
/// use ricemath_sht::{apodised_cap, apodised_cap_u};
/// let m = |v: f64| Measured::new(v, 0.001).unwrap();
/// let r = apodised_cap_u(m(0.75), m(1.0), m(0.5)).unwrap();
/// assert_eq!(r.value, apodised_cap(0.75_f64, 1.0, 0.5).unwrap());
/// ```
///
/// # References
///
/// - Method in `docs/methods/uncertain.md#apodised_cap_u`.
/// - Complete.
pub fn apodised_cap_u(
    theta: Measured<f64>,
    radius: Measured<f64>,
    width: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let value = apodised_cap(theta.value(), radius.value(), width.value())?;
    make(
        value,
        |v: &[f64; 3]| apodised_cap(v[0], v[1], v[2]).ok(),
        &["theta", "radius", "width"],
        &[theta.value(), radius.value(), width.value()],
        &[theta.std_dev(), radius.std_dev(), width.std_dev()],
    )
}

/// [`spin_value`] with a standard deviation of `theta`.
///
/// # Errors
/// The errors of [`spin_value`]; or no single finite slope at `theta`.
///
/// # Examples
/// ```
/// use num_core::measured::Measured;
/// use ricemath_sht::{spin_value, spin_value_u};
/// let t = Measured::new(1.0_f64, 0.01).unwrap();
/// let r = spin_value_u(0, 0, 1, t).unwrap();
/// assert_eq!(r.value, spin_value(0, 0, 1, 1.0_f64).unwrap());
/// ```
///
/// # References
///
/// - Method in `docs/methods/uncertain.md#spin_value_u`.
/// - Complete.
pub fn spin_value_u(
    spin: i32,
    m: i32,
    degree: usize,
    theta: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let value = spin_value(spin, m, degree, theta.value())?;
    make(
        value,
        |v: &[f64; 1]| spin_value(spin, m, degree, v[0]).ok(),
        &["theta"],
        &[theta.value()],
        &[theta.std_dev()],
    )
}

/// [`synthesis_at`] with standard deviations of `longitude` and `cosine`. The coefficients are exact.
///
/// # Errors
/// The errors of [`synthesis_at`]; or no single finite slope at the inputs.
///
/// # Examples
/// ```
/// use num_core::measured::Measured;
/// use ricemath_sht::{Complex, synthesis_at, synthesis_at_u};
/// let a = [Complex::new(0.0_f64, 0.0), Complex::new(1.0, 0.0), Complex::new(0.0, 0.0)];
/// let m = |v: f64| Measured::new(v, 0.01).unwrap();
/// let r = synthesis_at_u(&a, 1, m(0.3), m(0.5)).unwrap();
/// assert_eq!(r.value, synthesis_at(&a, 1, 0.3, 0.5).unwrap());
/// ```
///
/// # References
///
/// - Method in `docs/methods/uncertain.md#synthesis_at_u`.
/// - Complete.
pub fn synthesis_at_u(
    coefficients: &[Complex<f64>],
    top: usize,
    longitude: Measured<f64>,
    cosine: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let value = synthesis_at(coefficients, top, longitude.value(), cosine.value())?;
    make(
        value,
        |v: &[f64; 2]| synthesis_at(coefficients, top, v[0], v[1]).ok(),
        &["longitude", "cosine"],
        &[longitude.value(), cosine.value()],
        &[longitude.std_dev(), cosine.std_dev()],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(v: f64, s: f64) -> Measured<f64> {
        Measured::new(v, s).unwrap()
    }

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() <= 1e-6 * b.abs(), "{a} {b}");
    }

    #[test]
    fn legendre_matches_the_analytic_slope() {
        let r = legendre_value_u(0, 1, m(0.5, 0.01)).unwrap();
        near(r.std_dev, (r.value / 0.5).abs() * 0.01);
        assert_eq!(
            r.value.to_bits(),
            legendre_value(0, 1, 0.5_f64).unwrap().to_bits()
        );
    }

    #[test]
    fn spin_matches_the_analytic_slope() {
        let r = spin_value_u(0, 0, 1, m(1.0, 0.01)).unwrap();
        near(r.std_dev, r.value.abs() * libm::tan(1.0) * 0.01);
        assert_eq!(
            r.value.to_bits(),
            spin_value(0, 0, 1, 1.0_f64).unwrap().to_bits()
        );
    }

    #[test]
    fn synthesis_matches_the_analytic_slope() {
        let a = [
            Complex::new(0.0, 0.0),
            Complex::new(1.0, 0.0),
            Complex::new(0.0, 0.0),
        ];
        let r = synthesis_at_u(&a, 1, m(0.3, 0.01), m(0.5, 0.02)).unwrap();
        near(r.std_dev, (r.value / 0.5).abs() * 0.02);
        assert_eq!(
            r.value.to_bits(),
            synthesis_at(&a, 1, 0.3, 0.5).unwrap().to_bits()
        );
    }

    #[test]
    fn cap_matches_a_wide_difference() {
        let r = apodised_cap_u(m(0.75, 0.01), m(1.0, 0.0), m(0.5, 0.0)).unwrap();
        let h = 1e-6_f64;
        let d = (apodised_cap(0.75 + h, 1.0, 0.5).unwrap()
            - apodised_cap(0.75 - h, 1.0, 0.5).unwrap())
            / (2.0 * h);
        near(r.std_dev, d.abs() * 0.01);
        assert_eq!(
            r.value.to_bits(),
            apodised_cap(0.75_f64, 1.0, 0.5).unwrap().to_bits()
        );
    }

    #[test]
    fn zero_deviation_gives_zero() {
        let r = legendre_value_u(1, 2, Measured::exact(0.3)).unwrap();
        assert_eq!(r.std_dev, 0.0);
    }

    #[test]
    fn an_invalid_input_is_the_plain_error() {
        assert!(legendre_value_u(2, 1, m(0.3, 0.1)).is_err());
    }
}
