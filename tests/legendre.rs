//! `legendre_column` and `legendre_value` against the fixtures, the sum rule and the input rules.

#[cfg(test)]
mod common;

use ricemath_sht::{Error, Float, MAX_DEGREE, legendre_column, legendre_value};

#[test]
fn zonal_values_at_both_poles_have_the_exact_normalization() {
    for degree in [0, 1, 2, 4095, 4096, MAX_DEGREE] {
        let n = f64::from(u32::try_from(degree).unwrap());
        let want = ((2.0 * n + 1.0) / (4.0 * core::f64::consts::PI)).sqrt();
        for x in [-1.0_f64, 1.0] {
            let sign = if x < 0.0 && degree % 2 != 0 {
                -1.0
            } else {
                1.0
            };
            let got = legendre_value(0, degree, x).unwrap();
            assert!((got - sign * want).abs() <= 4.0 * f64::EPSILON * want);
        }
    }
}

#[test]
fn zonal_low_degrees_agree_across_the_recurrence_boundary() {
    let boundary = 1.0 - 1.0 / 1024.0;
    for x in [
        0.0_f64,
        boundary - f64::EPSILON,
        boundary,
        boundary + f64::EPSILON,
        1.0 - f64::EPSILON / 2.0,
        1.0,
    ] {
        for cosine in [-x, x] {
            let polynomials = [1.0, cosine, (3.0 * cosine * cosine - 1.0) / 2.0];
            for (degree, value) in polynomials.into_iter().enumerate() {
                let n = f64::from(u32::try_from(degree).unwrap());
                let scale = ((2.0 * n + 1.0) / (4.0 * core::f64::consts::PI)).sqrt();
                let got = legendre_value(0, degree, cosine).unwrap();
                assert!((got - value * scale).abs() <= 4.0 * f64::EPSILON * scale);
            }
        }
    }
}

/// The error limit of a fixture row: a multiple of epsilon times the scale.
#[cfg(test)]
fn limit<T: Float>(scale: &str) -> f64 {
    32768.0 * T::EPSILON.to_f64() * scale.parse::<f64>().unwrap()
}

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("legendre_column") {
        let m: usize = r.args[0].parse().unwrap();
        let top: usize = r.args[1].parse().unwrap();
        let x = T::from_f64(r.args[2].parse().unwrap());
        let expected: Vec<f64> = common::list(r.value);
        assert_eq!(expected.len(), top - m + 1);
        let mut out = vec![T::ZERO; expected.len()];
        legendre_column(m, x, &mut out).unwrap();
        for (g, e) in out.iter().zip(&expected) {
            assert!(
                (g.to_f64() - e).abs() <= limit::<T>(r.scale),
                "{m} {top} {g} {e}"
            );
        }
    }
    for r in common::rows("legendre_value") {
        let m: usize = r.args[0].parse().unwrap();
        let degree: usize = r.args[1].parse().unwrap();
        let x = T::from_f64(r.args[2].parse().unwrap());
        let expected: f64 = r.value.parse().unwrap();
        let g = legendre_value(m, degree, x).unwrap();
        // A value below the smallest normal f32 may be 0 in f32.
        let floor = if T::EPSILON.to_f64() > 1e-10 {
            f64::from(f32::MIN_POSITIVE)
        } else {
            0.0
        };
        assert!(
            (g.to_f64() - expected).abs() <= limit::<T>(r.scale).max(floor),
            "{m} {degree} {g}"
        );
    }
}

#[test]
fn legendre_replays_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn the_last_item_of_a_column_is_the_value() {
    for (m, degree, x) in [(3, 50, 0.3_f64), (0, 700, -0.9), (200, 900, 0.1)] {
        let mut out = vec![0.0; degree - m + 1];
        legendre_column(m, x, &mut out).unwrap();
        assert_eq!(
            out.last().copied(),
            Some(legendre_value(m, degree, x).unwrap())
        );
    }
}

#[test]
fn the_squares_sum_to_the_addition_theorem() {
    let four_pi = 4.0 * core::f64::consts::PI;
    for l in [0_usize, 1, 7, 64, 300, 1000, 2500] {
        for x in [0.0_f64, 0.3, -0.77, 0.999, -1.0, 1.0] {
            let mut sum = legendre_value(0, l, x).unwrap().powi(2);
            for m in 1..=l {
                sum += 2.0 * legendre_value(m, l, x).unwrap().powi(2);
            }
            let want = f64::from(u32::try_from(2 * l + 1).unwrap()) / four_pi;
            assert!((sum - want).abs() <= 1e-11 * want, "{l} {x} {sum} {want}");
        }
    }
}

#[test]
fn a_value_below_the_range_is_zero() {
    let v = legendre_value(4000, 4096, 0.0_f64).unwrap();
    assert!(v.is_finite());
    assert_eq!(legendre_value(4000, 4000, 0.99_f64).unwrap(), 0.0);
    assert_eq!(legendre_value(3, 3, 1.0_f64).unwrap(), 0.0);
}

#[test]
fn input_rules() {
    let name = |e: Result<(), Error>| match e {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => name,
        _ => "none",
    };
    let mut out = [0.0_f64; 4];
    assert_eq!(name(legendre_column(0, 1.5, &mut out)), "cosine");
    assert_eq!(name(legendre_column(0, f64::NAN, &mut out)), "cosine");
    assert_eq!(name(legendre_column(0, f64::INFINITY, &mut out)), "cosine");
    assert_eq!(name(legendre_column(0, 0.5, &mut [])), "out");
    assert_eq!(name(legendre_column(usize::MAX, 0.5, &mut out)), "m");
    assert_eq!(name(legendre_column(16383, 0.5, &mut out)), "out");
    assert_eq!(name(legendre_value(3, 2, 0.5_f64).map(|_| ())), "degree");
    assert_eq!(
        name(legendre_value(0, usize::MAX, 0.5_f64).map(|_| ())),
        "degree"
    );
    assert_eq!(name(legendre_value(0, 4, f64::NAN).map(|_| ())), "x");
    assert_eq!(name(legendre_value(0, 4, -1.0001_f64).map(|_| ())), "x");
    assert_eq!(out, [0.0; 4]);
}
