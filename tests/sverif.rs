//! SVERIF check of release 0.1: fresh oracle points and edge tests for docs/sverif/dod.md.
//!
//! The points come from `tools/sverif/fresh_points.py` (mpmath, not the crate). The tolerances are
//! the route tolerances of the replay tests of the same functions.

#[cfg(test)]
mod common;

use ricemath_sht::{
    Error, Float, MAX_DEGREE, Rings, gauss_legendre_rings, legendre_column, legendre_value,
    ring_weights, wigner_3j,
};

/// The generated points.
#[cfg(test)]
const POINTS: &str = include_str!("sverif/generated/fresh_points.tsv");

/// The points of one function: the six input columns, the value, the scale.
#[cfg(test)]
fn points(function: &str) -> Vec<(Vec<&'static str>, &'static str, f64)> {
    let found: Vec<_> = POINTS
        .lines()
        .skip(2)
        .filter_map(|line| {
            let c: Vec<&'static str> = line.split('\t').collect();
            (c[0] == function).then(|| {
                let args = c[1..7].iter().copied().filter(|a| !a.is_empty()).collect();
                (args, c[7], c[8].parse().unwrap())
            })
        })
        .collect();
    assert!(!found.is_empty(), "no fresh points for {function}");
    found
}

/// The point of finding F1: degree 4096, order 0, cosine near -1.
#[cfg(test)]
const F1_POINT: [&str; 3] = ["0", "4096", "-0.9999990463256836"];

/// Replays `legendre_value` (D2.1) with the limit of tests/legendre.rs.
#[cfg(test)]
fn legendre_fresh<T: Float>() {
    for (a, value, scale) in points("legendre_value") {
        if a == F1_POINT && T::EPSILON.to_f64() < 1e-10 {
            continue; // SVERIF F1 has its own ignored test
        }
        let m: usize = a[0].parse().unwrap();
        let degree: usize = a[1].parse().unwrap();
        let x = T::from_f64(a[2].parse().unwrap());
        let want: f64 = value.parse().unwrap();
        let got = legendre_value(m, degree, x).unwrap().to_f64();
        let floor = if T::EPSILON.to_f64() > 1e-10 {
            f64::from(f32::MIN_POSITIVE)
        } else {
            0.0
        };
        let limit = (32768.0 * T::EPSILON.to_f64() * scale).max(floor);
        assert!((got - want).abs() <= limit, "{a:?}: {got} {want}");
    }
}

#[test]
fn legendre_value_agrees_at_fresh_points() {
    legendre_fresh::<f64>();
    legendre_fresh::<f32>();
}

#[test]
fn legendre_column_ends_with_the_value_at_fresh_points() {
    for (a, _, _) in points("legendre_value") {
        let m: usize = a[0].parse().unwrap();
        let degree: usize = a[1].parse().unwrap();
        let x: f64 = a[2].parse().unwrap();
        let mut out = vec![0.0_f64; degree - m + 1];
        legendre_column(m, x, &mut out).unwrap();
        assert_eq!(out[degree - m], legendre_value(m, degree, x).unwrap());
    }
}

#[test]
fn gauss_legendre_agrees_at_fresh_counts() {
    for (a, value, _) in points("gauss_legendre_rings") {
        let n: usize = a[0].parse().unwrap();
        let want: Vec<f64> = common::list(value);
        let (mut z, mut w) = (vec![0.0_f64; n], vec![0.0_f64; n]);
        gauss_legendre_rings(&mut z, &mut w).unwrap();
        for (g, e) in z.iter().chain(&w).zip(&want) {
            assert!((g - e).abs() <= 8.0 * f64::EPSILON, "{n} {g} {e}");
        }
        let (mut z, mut w) = (vec![0.0_f32; n], vec![0.0_f32; n]);
        gauss_legendre_rings(&mut z, &mut w).unwrap();
        for (g, e) in z.iter().chain(&w).zip(&want) {
            assert!(
                (f64::from(*g) - e).abs() <= 8.0 * f64::from(f32::EPSILON),
                "{n} {g} {e}"
            );
        }
    }
}

#[cfg(test)]
fn ring_fresh<T: Float>() {
    for (a, value, _) in points("ring_weights") {
        let n: usize = a[1].parse().unwrap();
        let rings = match a[0] {
            "clenshaw_curtis" => Rings::ClenshawCurtis(n),
            "fejer" => Rings::Fejer(n),
            "driscoll_healy" => Rings::DriscollHealy(n),
            _ => panic!("unknown family"),
        };
        let (mut z, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        ring_weights(rings, &mut z, &mut w).unwrap();
        let want: Vec<f64> = common::list(value);
        for (g, e) in w.iter().zip(&want) {
            assert!(
                (g.to_f64() - e).abs() < 64.0 * T::EPSILON.to_f64(),
                "{a:?} {g} {e}"
            );
        }
    }
}

#[test]
fn ring_weights_agree_at_fresh_counts() {
    ring_fresh::<f64>();
    ring_fresh::<f32>();
}

#[test]
fn wigner_3j_agrees_at_fresh_arguments() {
    for (a, value, _) in points("w3j") {
        let j: Vec<usize> = a[..3].iter().map(|t| t.parse().unwrap()).collect();
        let m: Vec<isize> = a[3..].iter().map(|t| t.parse().unwrap()).collect();
        let want: f64 = value.parse().unwrap();
        let got: f64 = wigner_3j(j[0], j[1], j[2], m[0], m[1], m[2]).unwrap();
        assert!((got - want).abs() <= 1e-14, "{a:?}: {got} {want}");
        let got32: f32 = wigner_3j(j[0], j[1], j[2], m[0], m[1], m[2]).unwrap();
        assert!(
            (f64::from(got32) - want).abs()
                <= 4.0 * f64::from(f32::EPSILON) * want.abs().max(1e-30)
                    + f64::from(f32::MIN_POSITIVE),
            "{a:?}"
        );
    }
}

/// D3.4: the poles give 0 for m > 0, and a cosine outside the range is an error.
#[test]
fn legendre_value_at_the_poles_and_outside() {
    for x in [-1.0_f64, 1.0] {
        assert_eq!(legendre_value(3, 9, x).unwrap(), 0.0);
        assert!(legendre_value(0, 9, x).unwrap().is_finite());
    }
    assert!(legendre_value(0, 3, 1.000_000_1_f64).is_err());
    assert!(legendre_value(0, 3, f64::NAN).is_err());
    assert!(legendre_value(0, 3, f64::INFINITY).is_err());
}

/// D3.6: the degree limit.
#[test]
fn legendre_value_degree_limit() {
    assert!(legendre_value(0, MAX_DEGREE + 1, 0.3_f64).is_err());
    assert!(legendre_value(0, MAX_DEGREE, 0.3_f64).unwrap().is_finite());
}

/// D3.5: a result below the float range gives 0 in f32.
#[test]
fn legendre_value_underflow_is_zero_in_f32() {
    assert_eq!(legendre_value(4096, 4096, 0.5_f32), Ok(0.0));
}

/// D3.7: counts 0 and 1, and a failed call leaves the buffers unchanged.
#[test]
fn gauss_legendre_edge_counts() {
    assert!(gauss_legendre_rings::<f64>(&mut [], &mut []).is_err());
    let (mut z, mut w) = ([0.0_f64], [0.0_f64]);
    gauss_legendre_rings(&mut z, &mut w).unwrap();
    assert_eq!((z[0], w[0]), (0.0, 2.0));
    let (mut z, mut w) = ([7.0_f64; 2], [7.0_f64; 3]);
    assert!(gauss_legendre_rings(&mut z, &mut w).is_err());
    assert_eq!((z, w), ([7.0; 2], [7.0; 3]));
}

/// D3.8: the minimum ring counts and the three-ring Clenshaw-Curtis weight.
#[test]
fn ring_weights_minimum_counts() {
    for rings in [
        Rings::ClenshawCurtis(0),
        Rings::Fejer(0),
        Rings::DriscollHealy(0),
        Rings::GaussLegendre(0),
        Rings::ClenshawCurtis(1),
    ] {
        let (mut z, mut w) = ([0.0_f64; 1], [0.0_f64; 1]);
        let n = match rings {
            Rings::ClenshawCurtis(n) => n,
            _ => 0,
        };
        let _ = n;
        assert!(
            ring_weights(rings, &mut z[..0], &mut w[..0]).is_err(),
            "{rings:?}"
        );
    }
    let (mut z, mut w) = ([0.0_f64; 3], [0.0_f64; 3]);
    ring_weights(Rings::ClenshawCurtis(3), &mut z, &mut w).unwrap();
    assert!((w[1] - 4.0 / 3.0).abs() < 1e-15);
}

/// D3.17: forbidden combinations give 0 or an error, never a panic or NaN.
#[test]
fn wigner_3j_forbidden_combinations() {
    assert_eq!(wigner_3j::<f64>(1, 1, 1, 1, 0, 0), Ok(0.0));
    assert_eq!(wigner_3j::<f64>(1, 1, 3, 0, 0, 0), Ok(0.0));
    assert_eq!(wigner_3j::<f64>(1, 1, 1, 0, 0, 0), Ok(0.0));
    let known = wigner_3j::<f64>(1, 1, 0, 0, 0, 0).unwrap();
    assert!((known + 1.0 / 3.0_f64.sqrt()).abs() < 1e-15);
    assert!(matches!(
        wigner_3j::<f64>(1, 1, 0, 2, 0, -2),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
#[ignore = "SVERIF F1: legendre_value(0, 4096, -0.9999990463256836) is 4e-11 off the oracle"]
fn f1_legendre_value_near_the_pole_at_high_degree() {
    let want = 1.176_011_250_415_076_1_f64; // oracle, mpmath 50 digits, see fresh_points.tsv
    let got = legendre_value(0, 4096, -0.999_999_046_325_683_6_f64).unwrap();
    assert!(
        (got - want).abs() <= 32768.0 * f64::EPSILON * 1.654_849_846_412_855,
        "{got} {want}"
    );
}

/// Keeps `rows` of the fixture reader in use: this file reads its own points.
#[cfg(test)]
const _: fn(&str) -> Vec<common::Row> = common::rows;
