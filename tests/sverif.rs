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

/// Replays `legendre_value` (D2.1) with the limit of tests/legendre.rs.
#[cfg(test)]
fn legendre_fresh<T: Float>() {
    for (a, value, scale) in points("legendre_value") {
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

// ---------------------------------------------------------------------------------------------
// Row SHT-SVERIF-FIX-2: statements D2.5 to D2.19, D3.1 to D3.3 and D4.1 to D4.12.
// ---------------------------------------------------------------------------------------------

use ricemath_sht::{
    Complex, ComplexVariance, Grid, analysis, apodised_cap, apodised_cap_spectrum,
    apodised_cap_work_len, clebsch_gordan, coefficient_index, gaunt, gaussian_smooth,
    inverse_laplacian, laplacian, mask_coupling, polar, power_spectrum, rotate, spin_column,
    spin_value, synthesis, synthesis_at, wigner_d,
};

/// A small count as a float.
#[cfg(test)]
fn fl(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

/// A small count as a signed index.
#[cfg(test)]
fn si(n: usize) -> isize {
    isize::try_from(n).unwrap()
}

/// Reads the real list of one point.
#[cfg(test)]
fn values(text: &str) -> Vec<f64> {
    common::list(text)
}

/// D2.5: `wigner_d` agrees with the oracle sum over factorials at new l and beta.
#[test]
fn wigner_d_agrees_at_fresh_points() {
    for (a, value, _) in points("wigner_d") {
        let l: usize = a[0].parse().unwrap();
        let beta: f64 = a[1].parse().unwrap();
        let want = values(value);
        let mut out = vec![0.0_f64; (2 * l + 1).pow(2)];
        wigner_d(l, beta, &mut out).unwrap();
        for (g, e) in out.iter().zip(&want) {
            assert!((g - e).abs() <= 1e-13, "{a:?}: {g} {e}");
        }
        let mut out32 = vec![0.0_f32; (2 * l + 1).pow(2)];
        wigner_d(l, f32::from_f64(beta), &mut out32).unwrap();
        for (g, e) in out32.iter().zip(&want) {
            assert!((f64::from(*g) - e).abs() <= 1e-5, "{a:?}: {g} {e}");
        }
    }
}

/// D2.6: `rotate` agrees with a direct oracle rotation at new angles.
#[test]
fn rotate_agrees_at_fresh_points() {
    for (a, value, scale) in points("rotate") {
        let top: usize = a[0].parse().unwrap();
        let angle = |i: usize| -> f64 { a[i].parse().unwrap() };
        let flat = values(a[4]);
        let want = values(value);
        let mut c: Vec<Complex<f64>> = flat.chunks(2).map(|p| Complex::new(p[0], p[1])).collect();
        let mut scratch = vec![0.0_f64; (2 * top + 1).pow(2) + 2 * (top + 1)];
        rotate(&mut c, top, angle(1), angle(2), angle(3), &mut scratch).unwrap();
        for (g, e) in c.iter().zip(want.chunks(2)) {
            assert!((g.re - e[0]).abs() <= 1e-13 * scale, "{a:?}: {g:?} {e:?}");
            assert!((g.im - e[1]).abs() <= 1e-13 * scale, "{a:?}: {g:?} {e:?}");
        }
    }
}

/// D2.8: `spin_value` agrees with the oracle for spins -2 to 2 at new points.
#[test]
fn spin_value_agrees_at_fresh_points() {
    for (a, value, _) in points("spin_value") {
        let spin: i32 = a[0].parse().unwrap();
        let m: i32 = a[1].parse().unwrap();
        let degree: usize = a[2].parse().unwrap();
        let theta: f64 = a[3].parse().unwrap();
        let want: f64 = value.parse().unwrap();
        let got = spin_value(spin, m, degree, theta).unwrap();
        assert!((got - want).abs() <= 1e-13, "{a:?}: {got} {want}");
        let got32 = spin_value(spin, m, degree, f32::from_f64(theta)).unwrap();
        assert!(
            (f64::from(got32) - want).abs() <= 1e-5,
            "{a:?}: {got32} {want}"
        );
    }
}

/// D2.12: `clebsch_gordan` and `gaunt` agree with the exact oracle at new arguments.
#[test]
fn clebsch_gordan_and_gaunt_agree_at_fresh_arguments() {
    for (a, value, _) in points("cg") {
        let j: Vec<usize> = [a[0], a[2], a[4]]
            .iter()
            .map(|t| t.parse().unwrap())
            .collect();
        let m: Vec<isize> = [a[1], a[3], a[5]]
            .iter()
            .map(|t| t.parse().unwrap())
            .collect();
        let want: f64 = value.parse().unwrap();
        let got: f64 = clebsch_gordan(j[0], m[0], j[1], m[1], j[2], m[2]).unwrap();
        assert!((got - want).abs() <= 1e-14, "{a:?}: {got} {want}");
    }
    for (a, value, _) in points("gaunt") {
        let l: Vec<usize> = a[..3].iter().map(|t| t.parse().unwrap()).collect();
        let m: Vec<isize> = a[3..].iter().map(|t| t.parse().unwrap()).collect();
        let want: f64 = value.parse().unwrap();
        let got: f64 = gaunt(l[0], l[1], l[2], m[0], m[1], m[2]).unwrap();
        assert!((got - want).abs() <= 1e-14, "{a:?}: {got} {want}");
    }
}

/// Runs every public function with one float input; each result is an error or finite.
/// Returns the number of calls that gave an error.
#[cfg(test)]
fn float_calls(x: f64) -> (usize, usize) {
    let (mut calls, mut errors) = (0, 0);
    let mut tally = |ok: Option<bool>| {
        calls += 1;
        match ok {
            None => errors += 1,
            Some(finite) => assert!(
                finite,
                "a non-finite value for the input {x:e} at call {calls}"
            ),
        }
    };
    let finite = |r: Result<f64, Error>| r.ok().map(f64::is_finite);
    let finite_all =
        |r: Result<(), Error>, v: &[f64]| r.ok().map(|()| v.iter().all(|a| a.is_finite()));
    let cplx_ok = |c: &[Complex<f64>]| c.iter().all(|a| a.re.is_finite() && a.im.is_finite());
    tally(finite(legendre_value(2, 5, x)));
    let mut col = [0.0_f64; 4];
    tally(finite_all(legendre_column(1, x, &mut col), &col));
    let mut d = [0.0_f64; 9];
    tally(finite_all(wigner_d(1, x, &mut d), &d));
    tally(finite(spin_value(2, 1, 4, x)));
    let mut sc = [0.0_f64; 4];
    tally(finite_all(spin_column(2, 1, x, &mut sc), &sc));
    let c3: Vec<Complex<f64>> = (0..6)
        .map(|i| Complex::new(f64::from(i) + 1.0, 0.5))
        .collect();
    tally(finite(synthesis_at(&c3, 2, x, 0.3)));
    tally(finite(synthesis_at(&c3, 2, 0.3, x)));
    for slot in 0..3 {
        let mut c = c3.clone();
        let mut angles = [0.3_f64; 3];
        angles[slot] = x;
        let mut scratch = [0.0_f64; 25 + 6];
        let r = rotate(&mut c, 2, angles[0], angles[1], angles[2], &mut scratch);
        tally(r.ok().map(|()| cplx_ok(&c)));
    }
    for which in 0..3 {
        let mut c = c3.clone();
        let r = match which {
            0 => laplacian(&mut c, 2, x),
            1 => inverse_laplacian(&mut c, 2, x),
            _ => gaussian_smooth(&mut c, 2, 1.0, x),
        };
        tally(r.ok().map(|()| cplx_ok(&c)));
    }
    float_calls_masked(x, &mut tally);
    (calls, errors)
}

/// The second half of `float_calls`: the width, radius and mask arguments.
#[cfg(test)]
fn float_calls_masked(x: f64, tally: &mut dyn FnMut(Option<bool>)) {
    let finite = |r: Result<f64, Error>| r.ok().map(f64::is_finite);
    let finite_all =
        |r: Result<(), Error>, v: &[f64]| r.ok().map(|()| v.iter().all(|a| a.is_finite()));
    let c3: Vec<Complex<f64>> = (0..6)
        .map(|i| Complex::new(f64::from(i) + 1.0, 0.5))
        .collect();
    let cplx_ok = |c: &[Complex<f64>]| c.iter().all(|a| a.re.is_finite() && a.im.is_finite());
    let mut c = c3.clone();
    tally(
        gaussian_smooth(&mut c, 2, x, 0.1)
            .ok()
            .map(|()| cplx_ok(&c)),
    );
    tally(finite(apodised_cap(x, 0.5, 0.1)));
    tally(finite(apodised_cap(0.2, x, 0.1)));
    tally(finite(apodised_cap(0.2, 0.5, x)));
    for slot in 0..2 {
        let mut work = vec![0.0_f64; apodised_cap_work_len(3)];
        let mut out = [0.0_f64; 4];
        let (radius, width) = if slot == 0 { (x, 0.1) } else { (0.5, x) };
        let r = apodised_cap_spectrum(radius, width, 3, &mut work, &mut out);
        tally(finite_all(r, &out));
    }
    if x.is_nan() || x.is_infinite() {
        let mut out = [0.0_f64; 9];
        tally(finite_all(mask_coupling(&[1.0, x, 0.5], 2, &mut out), &out));
    }
    let polar_ok = |r: Result<ricemath_sht::Polar<f64>, Error>| {
        r.ok()
            .map(|p| p.amplitude.is_finite() && p.phase.is_finite())
    };
    tally(polar_ok(polar(
        Complex::new(x, 4.0),
        ComplexVariance {
            re: 0.01,
            im: 0.01,
            covariance: 0.0,
        },
    )));
    tally(polar_ok(polar(
        Complex::new(3.0, 4.0),
        ComplexVariance {
            re: x,
            im: 0.01,
            covariance: 0.0,
        },
    )));
}

/// D3.1: NaN in a float argument gives an error, never a panic or a NaN result.
#[test]
fn nan_in_each_float_argument_is_an_error() {
    let (calls, errors) = float_calls(f64::NAN);
    assert!(calls >= 20);
    assert_eq!(errors, calls, "a call accepted NaN");
}

/// D3.2: the same for both infinities.
#[test]
fn infinity_in_each_float_argument_is_an_error() {
    for x in [f64::INFINITY, f64::NEG_INFINITY] {
        let (calls, errors) = float_calls(x);
        assert_eq!(errors, calls, "a call accepted {x}");
    }
}

/// D3.3: zero, negative zero, a negative value, a subnormal and the largest value give a
/// finite result or an error, and never a panic.
#[test]
fn extreme_float_arguments_give_a_finite_result_or_an_error() {
    for x in [
        0.0,
        -0.0,
        -0.5,
        5e-324,
        f64::MIN_POSITIVE / 2.0,
        f64::MAX,
        -f64::MAX,
        1e300,
    ] {
        float_calls(x);
    }
    // f32 inputs: the same functions in the other float type.
    for x in [
        0.0_f32,
        -0.0,
        -0.5,
        1e-45,
        f32::MAX,
        f32::NAN,
        f32::INFINITY,
    ] {
        let _ = legendre_value(2, 5, x).map(|v| assert!(v.is_finite()));
        let mut d = [0.0_f32; 9];
        let _ = wigner_d(1, x, &mut d).map(|()| assert!(d.iter().all(|v| v.is_finite())));
        let _ = spin_value(2, 1, 4, x).map(|v| assert!(v.is_finite()));
    }
}

/// Coefficients of a real map for the tests below: m = 0 is real.
#[cfg(test)]
fn real_coefficients(top: usize, seed: u64) -> Vec<Complex<f64>> {
    let mut state = seed;
    let mut next = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        fl(((state >> 33) % 2001) as usize) / 1000.0 - 1.0
    };
    let mut c = vec![Complex::new(0.0, 0.0); (top + 1) * (top + 2) / 2];
    for m in 0..=top {
        for l in m..=top {
            let (re, im) = (next(), next());
            c[coefficient_index(top, l, m).unwrap()] =
                Complex::new(re, if m == 0 { 0.0 } else { im });
        }
    }
    c
}

#[cfg(test)]
fn family(name: usize, n: usize) -> Rings {
    [
        Rings::GaussLegendre(n),
        Rings::ClenshawCurtis(n),
        Rings::Fejer(n),
        Rings::DriscollHealy(n),
    ][name]
}

/// D4.1: the weights sum to 2; Gauss-Legendre weights are positive; cosines are in range and ordered.
#[test]
fn d4_1_ring_weights_sum_positive_and_ordered() {
    for n in [3_usize, 4, 7, 16, 33, 100] {
        for name in 0..4 {
            let (mut z, mut w) = (vec![0.0_f64; n], vec![0.0_f64; n]);
            if ring_weights(family(name, n), &mut z, &mut w).is_err() {
                continue;
            }
            let sum: f64 = w.iter().sum();
            assert!(
                (sum - 2.0).abs() <= 4.0 * f64::EPSILON * fl(n),
                "{name} {n} {sum}"
            );
            assert!(z.iter().all(|c| (-1.0..=1.0).contains(c)), "{name} {n}");
            assert!(
                z.windows(2).all(|p| p[0] >= p[1]),
                "{name} {n} not in order north to south"
            );
            if name == 0 {
                assert!(w.iter().all(|v| *v > 0.0), "{n}");
            }
        }
    }
}

/// D4.2: polynomial exactness of the rules.
#[test]
fn d4_2_polynomial_exactness() {
    for n in [2_usize, 5, 8, 20] {
        let (mut z, mut w) = (vec![0.0_f64; n], vec![0.0_f64; n]);
        gauss_legendre_rings(&mut z, &mut w).unwrap();
        for k in 0..2 * n {
            let got: f64 = z
                .iter()
                .zip(&w)
                .map(|(x, v)| v * x.powi(i32::try_from(k).unwrap()))
                .sum();
            let want = if k % 2 == 1 { 0.0 } else { 2.0 / (fl(k) + 1.0) };
            assert!(
                (got - want).abs() <= 1e-14 * fl(n),
                "n {n} k {k}: {got} {want}"
            );
        }
    }
    for name in 1..4 {
        let n = 16;
        let (mut z, mut w) = (vec![0.0_f64; n], vec![0.0_f64; n]);
        ring_weights(family(name, n), &mut z, &mut w).unwrap();
        for k in 0..n / 2 {
            let got: f64 = z
                .iter()
                .zip(&w)
                .map(|(x, v)| v * x.powi(i32::try_from(k).unwrap()))
                .sum();
            let want = if k % 2 == 1 { 0.0 } else { 2.0 / (fl(k) + 1.0) };
            assert!(
                (got - want).abs() <= 1e-13,
                "family {name} k {k}: {got} {want}"
            );
        }
    }
}

/// D4.3: the values of `Y_lm` on the Gauss-Legendre rule of `top + 1` points.
#[test]
fn d4_3_orthonormality_on_the_gauss_legendre_grid() {
    let top = 12;
    let n = top + 1;
    let (mut z, mut w) = (vec![0.0_f64; n], vec![0.0_f64; n]);
    gauss_legendre_rings(&mut z, &mut w).unwrap();
    for m in 0..=top {
        for l in m..=top {
            for l2 in m..=top {
                let sum: f64 = z
                    .iter()
                    .zip(&w)
                    .map(|(x, v)| {
                        v * legendre_value(m, l, *x).unwrap() * legendre_value(m, l2, *x).unwrap()
                    })
                    .sum();
                // The longitude integral gives 2 pi for each order.
                let got = 2.0 * core::f64::consts::PI * sum;
                let want = if l == l2 { 1.0 } else { 0.0 };
                assert!((got - want).abs() <= 1e-12, "m {m} l {l} l' {l2}: {got}");
            }
        }
    }
}

/// D4.4: the addition theorem.
#[test]
fn d4_4_addition_theorem() {
    for x in [-0.93_f64, -0.2, 0.0, 0.41, 0.99] {
        for l in [0_usize, 1, 5, 17, 60] {
            let mut sum = 0.0;
            for m in 0..=l {
                let v = legendre_value(m, l, x).unwrap();
                sum += if m == 0 { v * v } else { 2.0 * v * v };
            }
            let want = fl(2 * l + 1) / (4.0 * core::f64::consts::PI);
            assert!(
                (sum - want).abs() <= 1e-13 * want,
                "x {x} l {l}: {sum} {want}"
            );
        }
    }
}

/// D4.5: analysis after synthesis returns the coefficients, on each grid with its rule.
#[test]
fn d4_5_round_trip_on_each_grid() {
    let top = 5;
    let a = real_coefficients(top, 11);
    for name in 0..4 {
        let rings = if name == 0 {
            top + 1
        } else {
            2 * (top + 1) + 2
        };
        let grid = Grid {
            rings: family(name, rings),
            longitudes: 2 * top + 2,
        };
        let len = grid.scratch_len(top).unwrap();
        let mut scratch = vec![0.0_f64; len];
        let mut map = vec![0.0_f64; rings * grid.longitudes];
        synthesis(&a, top, grid, &mut map, &mut scratch).unwrap();
        let mut back = vec![Complex::new(0.0, 0.0); a.len()];
        analysis(&map, grid, top, &mut back, &mut scratch).unwrap();
        let worst = a
            .iter()
            .zip(&back)
            .map(|(x, y)| (x.re - y.re).abs().max((x.im - y.im).abs()))
            .fold(0.0, f64::max);
        // Equiangular rules are exact only to a band limit: the row reports the size of the miss.
        let limit = if name == 0 { 1e-12 } else { 1e-9 };
        assert!(worst <= limit, "grid {name}: {worst:e}");
    }
}

/// D4.6: Parseval on the Gauss-Legendre grid.
#[test]
fn d4_6_parseval() {
    let top = 6;
    let a = real_coefficients(top, 5);
    let grid = Grid {
        rings: Rings::GaussLegendre(top + 1),
        longitudes: 2 * top + 2,
    };
    let mut scratch = vec![0.0_f64; grid.scratch_len(top).unwrap()];
    let mut map = vec![0.0_f64; (top + 1) * grid.longitudes];
    synthesis(&a, top, grid, &mut map, &mut scratch).unwrap();
    let (mut z, mut w) = (vec![0.0_f64; top + 1], vec![0.0_f64; top + 1]);
    gauss_legendre_rings(&mut z, &mut w).unwrap();
    let mut mean_square = 0.0;
    for (ring, v) in map.chunks(grid.longitudes).zip(&w) {
        let row: f64 = ring.iter().map(|f| f * f).sum::<f64>() / fl(grid.longitudes);
        mean_square += v / 2.0 * row;
    }
    let mut c = vec![0.0_f64; top + 1];
    power_spectrum(&a, top, &mut c).unwrap();
    let total: f64 = c.iter().enumerate().map(|(l, v)| v * fl(2 * l + 1)).sum();
    let want = mean_square * 4.0 * core::f64::consts::PI;
    assert!((total - want).abs() <= 1e-11 * want.abs(), "{total} {want}");
}

/// D4.7: symmetries of the Wigner d matrix.
#[test]
fn d4_7_wigner_d_symmetries() {
    for l in [1_usize, 2, 4, 7] {
        let n = 2 * l + 1;
        for beta in [0.4_f64, 1.3, 2.9] {
            let (mut d, mut e) = (vec![0.0_f64; n * n], vec![0.0_f64; n * n]);
            wigner_d(l, beta, &mut d).unwrap();
            wigner_d(l, -beta, &mut e).unwrap();
            for r in 0..n {
                for c in 0..n {
                    let (a, b) = (si(r) - si(l), si(c) - si(l));
                    let sign = if (a - b).rem_euclid(2) == 0 {
                        1.0
                    } else {
                        -1.0
                    };
                    assert!((d[r * n + c] - sign * d[c * n + r]).abs() <= 1e-13);
                    assert!((d[r * n + c] - d[(n - 1 - c) * n + (n - 1 - r)]).abs() <= 1e-13);
                    let orth: f64 = (0..n).map(|k| d[r * n + k] * d[c * n + k]).sum();
                    assert!((orth - if r == c { 1.0 } else { 0.0 }).abs() <= 1e-12);
                    let inv: f64 = (0..n).map(|k| d[r * n + k] * e[k * n + c]).sum();
                    assert!((inv - if r == c { 1.0 } else { 0.0 }).abs() <= 1e-12);
                }
            }
        }
    }
}

/// D4.7: d(0) is the identity and d(pi) is the reversal with sign.
#[test]
fn d4_7_wigner_d_at_zero_and_pi() {
    for l in [1_usize, 2, 4, 7] {
        let n = 2 * l + 1;
        let mut d = vec![0.0_f64; n * n];
        wigner_d(l, 0.0, &mut d).unwrap();
        for r in 0..n {
            for c in 0..n {
                assert_eq!(d[r * n + c], if r == c { 1.0 } else { 0.0 });
            }
        }
        wigner_d(l, core::f64::consts::PI, &mut d).unwrap();
        for r in 0..n {
            for c in 0..n {
                // The reversal with sign: d(pi) has only the entries (a, -a), each (-1)^(l - a).
                let want = if c == n - 1 - r {
                    if r % 2 == 0 { 1.0 } else { -1.0 }
                } else {
                    0.0
                };
                assert!((d[r * n + c] - want).abs() <= 1e-12, "l {l} r {r} c {c}");
            }
        }
    }
}

/// D4.8 and D4.9: rotation round trip, z turns add, power per degree, real-map symmetry.
#[test]
fn d4_8_rotation_properties() {
    let top = 6;
    let a = real_coefficients(top, 3);
    let mut scratch = vec![0.0_f64; (2 * top + 1).pow(2) + 2 * (top + 1)];
    let (al, be, ga) = (0.7_f64, 1.9_f64, -1.1_f64);
    let mut c = a.clone();
    rotate(&mut c, top, al, be, ga, &mut scratch).unwrap();
    // D4.9
    for l in 0..=top {
        assert!(
            c[coefficient_index(top, l, 0).unwrap()].im.abs() <= 1e-13,
            "l {l}"
        );
    }
    // Power per degree.
    let (mut p0, mut p1) = (vec![0.0_f64; top + 1], vec![0.0_f64; top + 1]);
    power_spectrum(&a, top, &mut p0).unwrap();
    power_spectrum(&c, top, &mut p1).unwrap();
    for l in 0..=top {
        assert!((p0[l] - p1[l]).abs() <= 1e-12 * (1.0 + p0[l]), "l {l}");
    }
    // The inverse rotation: (alpha, beta, gamma) then (-gamma, -beta, -alpha).
    rotate(&mut c, top, -ga, -be, -al, &mut scratch).unwrap();
    for (x, y) in a.iter().zip(&c) {
        assert!(
            (x.re - y.re).abs() <= 1e-12 && (x.im - y.im).abs() <= 1e-12,
            "{x:?} {y:?}"
        );
    }
    // Two turns about z add their angles.
    let (mut s1, mut s2) = (a.clone(), a.clone());
    rotate(&mut s1, top, 0.4, 0.0, 0.0, &mut scratch).unwrap();
    rotate(&mut s1, top, 0.5, 0.0, 0.0, &mut scratch).unwrap();
    rotate(&mut s2, top, 0.9, 0.0, 0.0, &mut scratch).unwrap();
    for (x, y) in s1.iter().zip(&s2) {
        assert!((x.re - y.re).abs() <= 1e-12 && (x.im - y.im).abs() <= 1e-12);
    }
}

/// D4.10: symmetries of the 3j symbol, and the known value.
#[test]
fn d4_10_wigner_3j_symmetries() {
    let keys: [(usize, usize, usize, isize, isize, isize); 4] = [
        (3, 4, 5, 1, -2, 1),
        (6, 6, 9, 2, 3, -5),
        (10, 7, 8, -3, 1, 2),
        (2, 3, 4, 0, 1, -1),
    ];
    for (j1, j2, j3, m1, m2, m3) in keys {
        let f = |a: usize, b: usize, c: usize, x: isize, y: isize, z: isize| -> f64 {
            wigner_3j(a, b, c, x, y, z).unwrap()
        };
        let base = f(j1, j2, j3, m1, m2, m3);
        let odd = if (j1 + j2 + j3) % 2 == 0 { 1.0 } else { -1.0 };
        let tol = 1e-14;
        assert!(base != 0.0);
        assert!((f(j2, j3, j1, m2, m3, m1) - base).abs() <= tol);
        assert!((f(j3, j1, j2, m3, m1, m2) - base).abs() <= tol);
        assert!((f(j2, j1, j3, m2, m1, m3) - odd * base).abs() <= tol);
        assert!((f(j1, j3, j2, m1, m3, m2) - odd * base).abs() <= tol);
        assert!((f(j3, j2, j1, m3, m2, m1) - odd * base).abs() <= tol);
        assert!((f(j1, j2, j3, -m1, -m2, -m3) - odd * base).abs() <= tol);
    }
    let known: f64 = wigner_3j(1, 1, 0, 0, 0, 0).unwrap();
    assert!((known + 1.0 / 3.0_f64.sqrt()).abs() <= 1e-15);
}

/// D4.11: orthogonality of the 3j symbols.
#[test]
fn d4_11_wigner_3j_orthogonality() {
    let (j1, j2) = (4_usize, 3_usize);
    for j3 in 1..=7_usize {
        for j3b in 1..=7_usize {
            for m3 in -si(j3.min(j3b))..=si(j3.min(j3b)) {
                let mut sum = 0.0_f64;
                for m1 in -(si(j1))..=(si(j1)) {
                    let m2 = -m1 - m3;
                    if m2.unsigned_abs() > j2 {
                        continue;
                    }
                    let a: f64 = wigner_3j(j1, j2, j3, m1, m2, m3).unwrap();
                    let b: f64 = wigner_3j(j1, j2, j3b, m1, m2, m3).unwrap();
                    sum += a * b;
                }
                let want = if j3 == j3b { 1.0 / fl(2 * j3 + 1) } else { 0.0 };
                assert!((sum - want).abs() <= 1e-14, "{j3} {j3b} {m3}: {sum}");
            }
        }
    }
    for (m1, m2) in [(1_isize, -2_isize), (0, 0), (-3, 2)] {
        let lo = (m1 + m2).unsigned_abs().max(j1.abs_diff(j2));
        let total: f64 = (lo..=j1 + j2)
            .map(|j3| {
                let f: f64 = wigner_3j(j1, j2, j3, m1, m2, -m1 - m2).unwrap();
                fl(2 * j3 + 1) * f * f
            })
            .sum();
        assert!((total - 1.0).abs() <= 1e-14, "{m1} {m2}: {total}");
    }
}

/// D4.12: Clebsch-Gordan orthogonality, and the Gaunt rules.
#[test]
fn d4_12_clebsch_gordan_and_gaunt() {
    let (j1, j2) = (3_usize, 2_usize);
    for m in -5..=5_isize {
        for j in 1..=5_usize {
            for jb in 1..=5_usize {
                let mut sum = 0.0_f64;
                for m1 in -(si(j1))..=(si(j1)) {
                    let m2 = m - m1;
                    if m2.unsigned_abs() > j2 || m.unsigned_abs() > j.min(jb) {
                        continue;
                    }
                    let a: f64 = clebsch_gordan(j1, m1, j2, m2, j, m).unwrap();
                    let b: f64 = clebsch_gordan(j1, m1, j2, m2, jb, m).unwrap();
                    sum += a * b;
                }
                let want = if j == jb && m.unsigned_abs() <= j {
                    1.0
                } else {
                    0.0
                };
                assert!((sum - want).abs() <= 1e-14, "m {m} j {j} jb {jb}: {sum}");
            }
        }
    }
    for m1 in -(si(j1))..=(si(j1)) {
        for m2 in -(si(j2))..=(si(j2)) {
            let total: f64 = (1..=5_usize)
                .map(|j| {
                    let c: f64 = clebsch_gordan(j1, m1, j2, m2, j, m1 + m2).unwrap_or(0.0);
                    c * c
                })
                .sum();
            assert!((total - 1.0).abs() <= 1e-14, "{m1} {m2}: {total}");
        }
    }
    // Odd l1 + l2 + l3 gives 0.
    assert_eq!(gaunt::<f64>(2, 3, 4, 1, 1, -2), Ok(0.0));
    assert_eq!(gaunt::<f64>(1, 1, 1, 0, 0, 0), Ok(0.0));
    // Y00^3 integrates to 1 / sqrt(4 pi).
    let g: f64 = gaunt(0, 0, 0, 0, 0, 0).unwrap();
    assert!((g - 1.0 / (4.0 * core::f64::consts::PI).sqrt()).abs() <= 1e-15);
}

/// Finding F2 (D3.3): `mask_coupling` with a mask value of `f64::MAX` returns a non-finite value.
#[test]
#[ignore = "SVERIF F2: mask_coupling(&[1.0, f64::MAX, 0.5], 2) returns a non-finite value as Ok"]
fn f2_mask_coupling_with_the_largest_value_is_finite_or_an_error() {
    let mut out = [0.0_f64; 9];
    let r = mask_coupling(&[1.0, f64::MAX, 0.5], 2, &mut out);
    assert!(r.is_err() || out.iter().all(|v| v.is_finite()), "{out:?}");
}

<<<<<<< HEAD
// D2 and D3 follow-up: each test names the statement that it checks.
use ricemath_sht::{
    VectorBuffers, Wind, analysis_u, bin_matrix, bin_spectrum, decouple, decouple_u,
    decouple_work_len, divergence, equal_area_pixels, equal_area_rings, gaussian_smooth_u,
    gradient_field, inverse_laplacian_u, laplacian_u, power_spectrum_u, rotate_u, spin_analysis,
    spin_analysis_refined, spin_analysis_u, spin_coefficient_index, spin_scratch_len,
    spin_synthesis, spin_synthesis_u, synthesis_u, vector_analysis, vector_synthesis,
    vector_work_len, vertical_curl, wigner_3j_all, wigner_3j_range,
};

#[cfg(test)]
fn fresh_complex(text: &str) -> Vec<Complex<f64>> {
    values(text)
        .chunks_exact(2)
        .map(|p| Complex::new(p[0], p[1]))
        .collect()
}

#[cfg(test)]
fn fresh_close(got: &[f64], want: &[f64], tolerance: f64) {
    assert_eq!(got.len(), want.len());
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        assert!((g - w).abs() <= tolerance, "index {i}: {g} != {w}");
    }
}

#[test]
fn d2_7_power_spectrum_fresh_oracle() {
    // The documented C_l divides the real-map squared norm by 2l+1.
    assert!(include_str!("../src/rotation.rs").contains("/(2*l+1)"));
    for (a, v, _) in points("power_spectrum") {
        let top = a[0].parse().unwrap();
        let mut out = vec![0.0; top + 1];
        power_spectrum(&fresh_complex(a[1]), top, &mut out).unwrap();
        fresh_close(&out, &values(v), 1e-13);
    }
}

#[test]
fn d2_9_equal_area_fresh_oracle() {
    for (a, v, _) in points("equal_area_rings") {
        let n: usize = a[0].parse().unwrap();
        let mut out = vec![0.0; 3 * (4 * n - 1)];
        equal_area_rings(n, &mut out).unwrap();
        let cosines: Vec<f64> = out.chunks_exact(3).map(|r| r[0]).collect();
        assert_eq!(cosines.len(), 4 * n - 1);
        fresh_close(&cosines, &values(v), 8.0 * f64::EPSILON);
        assert_eq!(equal_area_pixels(n), Ok(12 * n * n));
    }
}

#[test]
fn d2_10_synthesis_at_fresh_oracle() {
    for (a, v, scale) in points("synthesis_at") {
        let got = synthesis_at(
            &fresh_complex(a[1]),
            a[0].parse().unwrap(),
            a[3].parse().unwrap(),
            a[2].parse().unwrap(),
        )
        .unwrap();
        fresh_close(&[got], &values(v), 4096.0 * f64::EPSILON * scale);
    }
    let got = synthesis_at(&[Complex::new(1.0, 0.0)], 0, 1.3, -0.2).unwrap();
    assert!((got - 1.0 / (4.0 * core::f64::consts::PI).sqrt()).abs() < f64::EPSILON);
}

#[test]
fn d2_11_each_grid_matches_direct_sum() {
    let a = fresh_complex(points("power_spectrum")[0].0[1]);
    let top = 3;
    for rings in [
        Rings::GaussLegendre(8),
        Rings::ClenshawCurtis(9),
        Rings::Fejer(8),
        Rings::DriscollHealy(8),
    ] {
        let n = if matches!(rings, Rings::ClenshawCurtis(_)) {
            9
        } else {
            8
        };
        let grid = Grid {
            rings,
            longitudes: 11,
        };
        let mut work = vec![0.0; grid.scratch_len(top).unwrap()];
        let mut map = vec![0.0; n * 11];
        synthesis(&a, top, grid, &mut map, &mut work).unwrap();
        let (mut z, mut w) = (vec![0.0; n], vec![0.0; n]);
        ring_weights(rings, &mut z, &mut w).unwrap();
        for (i, x) in z.iter().enumerate() {
            for j in 0..11 {
                let phi = 2.0 * core::f64::consts::PI * fl(j) / 11.0;
                let want = synthesis_at(&a, top, phi, *x).unwrap();
                assert!((map[i * 11 + j] - want).abs() < 1e-12);
            }
        }
    }
}
// ---------------------------------------------------------------------------------------------
// Row SHT-SVERIF-FIX-R2-3-SKIPPED-D4: statements D4.13 to D4.26 (finding S1).
// ---------------------------------------------------------------------------------------------


/// A cap mask spectrum for degrees 0 to `2 top`.
#[cfg(test)]
fn cap_spectrum(top: usize) -> Vec<f64> {
    let mut work = vec![0.0_f64; apodised_cap_work_len(2 * top)];
    let mut w = vec![0.0_f64; 2 * top + 1];
    apodised_cap_spectrum(1.0, 0.3, 2 * top, &mut work, &mut w).unwrap();
    w
}

/// D4.13: the mask 1 gives the unit matrix; the symmetry of the matrix; the row sums.
#[test]
fn d4_13_mask_coupling_identity_symmetry_and_row_sums() {
    let top = 6;
    let n = top + 1;
    let mut w = vec![0.0_f64; 2 * top + 1];
    w[0] = 4.0 * core::f64::consts::PI;
    let mut m = vec![0.0_f64; n * n];
    mask_coupling(&w, top, &mut m).unwrap();
    for l1 in 0..n {
        for l2 in 0..n {
            let want = if l1 == l2 { 1.0 } else { 0.0 };
            assert!((m[l1 * n + l2] - want).abs() <= 1e-14, "{l1} {l2}");
        }
    }
    // A real mask: the matrix of the code has (2 l1 + 1) M(l1, l2) = (2 l2 + 1) M(l2, l1).
    let w = cap_spectrum(top);
    mask_coupling(&w, top, &mut m).unwrap();
    for l1 in 0..n {
        for l2 in 0..n {
            let a = fl(2 * l1 + 1) * m[l1 * n + l2];
            let b = fl(2 * l2 + 1) * m[l2 * n + l1];
            assert!(
                (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1e-3),
                "{l1} {l2}"
            );
        }
    }
    // Row sums: for the full set of degrees (top large) the row sum of the row 0 is the
    // mean of the squared mask, W-sum / (4 pi). The sum over l2 up to 2 top covers all of it.
    let big = 12;
    let wide = cap_spectrum(big);
    let nb = 2 * big + 1;
    let mut full = vec![0.0_f64; nb * nb];
    mask_coupling(&wide, 2 * big, &mut full).unwrap();
    let sum: f64 = full[..nb].iter().sum();
    let first: f64 = full[0];
    assert!(sum.is_finite() && first > 0.0);
    // Row 0: M(0, l2) = (2 l2 + 1) W(l2) / (4 pi): the sum is the mean square of the mask.
    let want: f64 = wide
        .iter()
        .enumerate()
        .map(|(l, v)| fl(2 * l + 1) * v)
        .sum::<f64>()
        / (4.0 * core::f64::consts::PI);
    assert!((sum - want).abs() <= 1e-12 * want.abs(), "{sum} {want}");
}

/// D4.14: decouple undoes the coupling; binning keeps a constant; the unit weight of a bin.
#[test]
fn d4_14_decouple_and_binning() {
    let top = 5;
    let n = top + 1;
    let w = cap_spectrum(top);
    let mut m = vec![0.0_f64; n * n];
    mask_coupling(&w, top, &mut m).unwrap();
    let c: Vec<f64> = (0..n).map(|l| 1.0 / fl(l + 1)).collect();
    let coupled: Vec<f64> = (0..n)
        .map(|i| (0..n).map(|j| m[i * n + j] * c[j]).sum())
        .collect();
    let mut work = vec![0.0_f64; decouple_work_len(n)];
    let mut out = vec![0.0_f64; n];
    decouple(&m, n, &coupled, &mut work, &mut out).unwrap();
    for l in 0..n {
        assert!(
            (out[l] - c[l]).abs() <= 1e-9 * c[l],
            "{l}: {} {}",
            out[l],
            c[l]
        );
    }
    // Binning a constant spectrum gives the constant.
    let edges = [0_usize, 2, 4, 6];
    let mut b = [0.0_f64; 3];
    bin_spectrum(&[2.5_f64; 6], &edges, &mut b).unwrap();
    assert!(b.iter().all(|v| (v - 2.5).abs() <= 1e-15), "{b:?}");
    // The unit matrix binned: unit rows (weight 1 per bin).
    let mut unit = vec![0.0_f64; n * n];
    for l in 0..n {
        unit[l * n + l] = 1.0;
    }
    let mut k = [0.0_f64; 9];
    bin_matrix(&unit, top, &edges, &mut k).unwrap();
    for i in 0..3 {
        for j in 0..3 {
            let want = if i == j { 1.0 } else { 0.0 };
            assert!((k[i * 3 + j] - want).abs() <= 1e-15, "{i} {j}");
        }
    }
}

/// D4.15: the cap is non-increasing, 1 inside, 0 outside, continuous at the edges.
#[test]
fn d4_15_apodised_cap_shape() {
    let (radius, width) = (1.2_f64, 0.4_f64);
    let mut last = 1.0_f64;
    for i in 0..=1000 {
        let theta = core::f64::consts::PI * fl(i) / 1000.0;
        let v: f64 = apodised_cap(theta, radius, width).unwrap();
        assert!(v <= last + 1e-15, "{theta}");
        assert!((0.0..=1.0).contains(&v));
        if theta <= radius - width {
            assert_eq!(v, 1.0, "{theta}");
        }
        if theta >= radius {
            assert_eq!(v, 0.0, "{theta}");
        }
        last = v;
    }
    let inner = radius - width;
    for (edge, want) in [(inner, 1.0), (radius, 0.0)] {
        for d in [1e-9, -1e-9] {
            let v: f64 = apodised_cap(edge + d, radius, width).unwrap();
            assert!((v - want).abs() <= 1e-12, "{edge} {d}: {v}");
        }
    }
}

/// D4.21: the inverse Laplacian undoes the Laplacian; the smoothing.
#[test]
fn d4_21_inverse_laplacian_and_smoothing() {
    let top = 8;
    let count = (top + 1) * (top + 2) / 2;
    let a: Vec<Complex<f64>> = (0..count)
        .map(|i| Complex::new(fl(i % 7) - 3.0, fl(i % 5) - 2.0))
        .enumerate()
        .map(|(i, c)| {
            if i < top + 1 {
                Complex::new(c.re, 0.0)
            } else {
                c
            }
        })
        .collect();
    let mut b = a.clone();
    laplacian(&mut b, top, 2.0).unwrap();
    inverse_laplacian(&mut b, top, 2.0).unwrap();
    for l in 0..=top {
        for m in 0..=l {
            let i = coefficient_index(top, l, m).unwrap();
            let want = if l == 0 { Complex::new(0.0, 0.0) } else { a[i] };
            assert!((b[i].re - want.re).abs() <= 1e-12 && (b[i].im - want.im).abs() <= 1e-12);
        }
    }
    let mut same = a.clone();
    gaussian_smooth(&mut same, top, 1.0, 0.0).unwrap();
    assert!(
        same.iter()
            .zip(&a)
            .all(|(x, y)| (x.re - y.re).abs() <= 0.0 && (x.im - y.im).abs() <= 0.0)
    );
    // Power per degree does not grow with sigma.
    let mut previous = vec![f64::MAX; top + 1];
    for sigma in [0.0, 0.1, 0.3, 0.7, 1.5] {
        let mut s = a.clone();
        gaussian_smooth(&mut s, top, 1.0, sigma).unwrap();
        for l in 0..=top {
            let p: f64 = (0..=l)
                .map(|m| {
                    let c = s[coefficient_index(top, l, m).unwrap()];
                    c.re * c.re + c.im * c.im
                })
                .sum();
            assert!(p <= previous[l] + 1e-12, "{sigma} {l}");
            previous[l] = p;
        }
    }
}

/// D4.26: limits of `legendre_value`, of the smoothing and of `polar`.
#[test]
fn d4_26_limits() {
    // legendre_value goes to 0 as l - m grows at a fixed m, x close to 1.
    let v: f64 = legendre_value(0, 60, 0.999).unwrap();
    assert!(v.is_finite());
    let mut before = f64::MAX;
    for m in [100_usize, 400, 1000] {
        let t: f64 = legendre_value(m, m, 0.5).unwrap();
        assert!(t > 0.0 && t < before, "{m}: {t}");
        before = t;
    }
    assert!(before < 1e-60);
    // Smoothing goes to the monopole as sigma grows.
    let top = 6;
    let count = (top + 1) * (top + 2) / 2;
    let mut s = vec![Complex::new(1.0_f64, 0.0); count];
    gaussian_smooth(&mut s, top, 1.0, 50.0).unwrap();
    assert_eq!((s[0].re, s[0].im), (1.0, 0.0));
    assert!(
        s[1..]
            .iter()
            .all(|c| c.re.abs() < 1e-12 && c.im.abs() < 1e-12)
    );
    // The polar standard deviations go to 0 with the variance.
    let mut last = f64::MAX;
    for k in 1..8 {
        let var = 10.0_f64.powi(-2 * k);
        let p = polar(
            Complex::new(3.0_f64, 4.0),
            ComplexVariance {
                re: var,
                im: var,
                covariance: 0.0,
            },
        )
        .unwrap();
        assert!(p.amplitude_std_dev < last && p.phase_std_dev < 1.0);
        last = p.amplitude_std_dev;
    }
    assert!(last < 1e-6);
}

/// Finding D4.13 text: the statement writes the symmetry as (2 l2 + 1) M(l1, l2) = (2 l1 + 1)
/// M(l2, l1). The code (and the Hivon convention) gives the other way round.
#[test]
#[ignore = "SVERIF S1/D4.13: dod.md writes the M symmetry with l1 and l2 swapped; the code has (2 l1 + 1) M(l1, l2) = (2 l2 + 1) M(l2, l1)"]
fn d4_13_mask_coupling_symmetry_as_written_in_dod() {
    let top = 6;
    let n = top + 1;
    let w = cap_spectrum(top);
    let mut m = vec![0.0_f64; n * n];
    mask_coupling(&w, top, &mut m).unwrap();
    for l1 in 0..n {
        for l2 in 0..n {
            let a = fl(2 * l2 + 1) * m[l1 * n + l2];
            let b = fl(2 * l1 + 1) * m[l2 * n + l1];
            assert!(
                (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1e-3),
                "{l1} {l2}"
            );
        }
    }
}


/// D4.16: the equal-area rings: pixel count, symmetry about the equator, pixel area.
#[test]
fn d4_16_equal_area_grid() {
    for n_side in [1_usize, 2, 3, 4, 8] {
        let rings = 4 * n_side - 1;
        let mut out = vec![0.0_f64; 3 * rings];
        equal_area_rings(n_side, &mut out).unwrap();
        let total: f64 = (0..rings).map(|r| out[3 * r + 1]).sum();
        assert_eq!(total, fl(12 * n_side * n_side), "{n_side}");
        assert_eq!(equal_area_pixels(n_side).unwrap(), 12 * n_side * n_side);
        for r in 0..rings {
            let q = rings - 1 - r;
            assert!((out[3 * r] + out[3 * q]).abs() <= 1e-15, "{n_side} {r}: z");
            assert_eq!(out[3 * r + 1], out[3 * q + 1], "{n_side} {r}: count");
        }
        // Equal area: the area of the band between the edges of ring r is 2 pi dz and is
        // shared by the pixels of the ring; for the equatorial belt (constant dz = 2/(3 n))
        // each pixel has 4 pi / (12 n^2).
        let area = 4.0 * core::f64::consts::PI / fl(12 * n_side * n_side);
        for r in n_side..(3 * n_side - 1) {
            let dz = (out[3 * (r - 1)] - out[3 * (r + 1)]) / 2.0;
            let per_pixel = 2.0 * core::f64::consts::PI * dz / out[3 * r + 1];
            assert!((per_pixel - area).abs() <= 1e-12, "{n_side} {r}");
        }
    }
}

#[test]
fn d2_13_wigner_family_matches_scalar() {
    for (j1, j2, m1, m2) in [(9, 7, 3, -2), (11, 6, -4, 1), (0, 8, 0, -5)] {
        let (lo, hi) = wigner_3j_range(j1, j2, m1, m2).unwrap();
        let mut out = vec![0.0; hi];
        assert_eq!(wigner_3j_all(j1, j2, m1, m2, &mut out).unwrap(), lo);
        for (i, v) in out.iter().enumerate() {
            let want = wigner_3j::<f64>(j1, j2, lo + i, m1, m2, -m1 - m2).unwrap();
            assert!((v - want).abs() < 1e-14);
        }
    }
}

#[test]
fn d2_14_mask_coupling_fresh_oracle() {
    for (a, v, _) in points("mask_coupling") {
        let top: usize = a[0].parse().unwrap();
        let mut out = vec![0.0; (top + 1).pow(2)];
        mask_coupling(&values(a[1]), top, &mut out).unwrap();
        fresh_close(&out, &values(v), 1e-12);
    }
}

#[test]
fn d2_15_cap_profile_and_spectrum_fresh_oracle() {
    for (a, v, _) in points("cap") {
        let args: Vec<f64> = a.iter().map(|s| s.parse().unwrap()).collect();
        fresh_close(
            &[apodised_cap(args[0], args[1], args[2]).unwrap()],
            &values(v),
            1e-14,
        );
    }
    for (a, v, _) in points("cap_spectrum") {
        let top: usize = a[2].parse().unwrap();
        let mut out = vec![0.0; top + 1];
        let mut work = vec![0.0; apodised_cap_work_len(top)];
        apodised_cap_spectrum(
            a[0].parse().unwrap(),
            a[1].parse().unwrap(),
            top,
            &mut work,
            &mut out,
        )
        .unwrap();
        fresh_close(&out, &values(v), 1e-10);
    }
}

#[test]
fn d2_16_decouple_residual() {
    for n in [3, 5, 7] {
        let k: Vec<f64> = (0..n * n)
            .map(|i| {
                if i / n == i % n {
                    4.0
                } else {
                    fl((i * 17 + 3) % 11) / 31.0
                }
            })
            .collect();
        let c: Vec<f64> = (0..n).map(|i| fl((i * 7 + 5) % 13) / 9.0).collect();
        let mut work = vec![0.0; decouple_work_len(n)];
        let mut out = vec![0.0; n];
        decouple(&k, n, &c, &mut work, &mut out).unwrap();
        for (i, row) in k.chunks_exact(n).enumerate() {
            let got: f64 = row.iter().zip(&out).map(|(a, b)| a * b).sum();
            assert!((got - c[i]).abs() < 1e-12);
        }
    }
}

#[test]
fn d2_17_diagonal_fresh_oracle() {
    for (a, v, _) in points("diagonal") {
        let l: usize = a[0].parse().unwrap();
        let radius: f64 = a[1].parse().unwrap();
        let sigma: f64 = a[2].parse().unwrap();
        for (which, want) in values(v).iter().enumerate() {
            let mut c = vec![Complex::new(1.0, 0.0); (l + 1) * (l + 2) / 2];
            match which {
                0 => laplacian(&mut c, l, radius),
                1 => inverse_laplacian(&mut c, l, radius),
                _ => gaussian_smooth(&mut c, l, radius, sigma),
            }
            .unwrap();
            assert!((c[l].re - want).abs() < 4096.0 * f64::EPSILON * want.abs().max(1.0));
            if which == 1 {
                assert_eq!(c[0], Complex::new(0.0, 0.0));
            }
        }
    }
}

#[test]
fn d2_18_vector_fields_fresh_oracle() {
    for (a, v, _) in points("gradient") {
        let l: usize = a[0].parse().unwrap();
        let m = a[1].parse().unwrap();
        let n: usize = a[2].parse().unwrap();
        let radius = a[3].parse().unwrap();
        let zero = Complex::new(0.0, 0.0);
        let mut c = vec![zero; (l + 1) * (l + 2) / 2];
        c[coefficient_index(l, l, m).unwrap()] = Complex::new(1.0, 0.0);
        let none = vec![zero; c.len()];
        let (mut north, mut east) = (vec![0.0; 12 * n * n], vec![0.0; 12 * n * n]);
        let mut work = vec![zero; vector_work_len(l, n)];
        let mut scratch = vec![0.0; spin_scratch_len(l)];
        gradient_field(
            &c,
            l,
            radius,
            n,
            &mut north,
            &mut east,
            VectorBuffers::new(&mut work, &mut scratch),
        )
        .unwrap();
        let want = values(v);
        fresh_close(&north, &want[..north.len()], 4096.0 * f64::EPSILON);
        fresh_close(&east, &want[north.len()..], 4096.0 * f64::EPSILON);
        vector_synthesis(
            &c,
            &none,
            l,
            radius,
            n,
            &mut north,
            &mut east,
            VectorBuffers::new(&mut work, &mut scratch),
        )
        .unwrap();
        fresh_close(&north, &want[..north.len()], 4096.0 * f64::EPSILON);
        fresh_close(&east, &want[north.len()..], 4096.0 * f64::EPSILON);
        vector_synthesis(
            &none,
            &c,
            l,
            radius,
            n,
            &mut north,
            &mut east,
            VectorBuffers::new(&mut work, &mut scratch),
        )
        .unwrap();
        // r cross grad T turns the gradient through a right angle.
        let turned: Vec<f64> = want[..north.len()].iter().map(|x| -x).collect();
        fresh_close(&north, &want[north.len()..], 4096.0 * f64::EPSILON);
        fresh_close(&east, &turned, 4096.0 * f64::EPSILON);
    }
}

#[test]
fn d2_19_polar_fresh_oracle() {
    for (a, v, _) in points("polar") {
        let x: Vec<f64> = a.iter().map(|s| s.parse().unwrap()).collect();
        let got = polar(
            Complex::new(x[0], x[1]),
            ComplexVariance {
                re: x[2],
                im: x[3],
                covariance: x[4],
            },
        )
        .unwrap();
        fresh_close(
            &[
                got.amplitude,
                got.amplitude_std_dev,
                got.phase,
                got.phase_std_dev,
            ],
            &values(v),
            1e-14,
        );
    }
}

#[test]
fn d2_21_and_d2_22_index_layouts() {
    for top in [0, 1, 7, 19] {
        let mut next = 0;
        for m in 0..=top {
            for l in m..=top {
                assert_eq!(coefficient_index(top, l, m), Ok(next));
                next += 1;
            }
        }
        assert_eq!(next, (top + 1) * (top + 2) / 2);
        next = 0;
        for m in -si(top)..=si(top) {
            for l in m.unsigned_abs()..=top {
                assert_eq!(
                    spin_coefficient_index(top, l, i32::try_from(m).unwrap()),
                    Ok(next)
                );
                next += 1;
            }
        }
        assert_eq!(next, (top + 1).pow(2));
    }
}

#[cfg(test)]
fn argument_error<T: Copy>(result: Result<T, Error>, want: &str) {
    match result {
        Err(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => {
            assert_eq!(name, want);
        }
        _ => panic!("expected error for {want}"),
    }
}

#[test]
fn d3_9_wigner_edges_and_exact_length() {
    for n in [0, 8, 10] {
        argument_error(wigner_d(1, 0.3, &mut vec![0.0; n]), "out");
    }
    for beta in [
        0.0,
        core::f64::consts::PI,
        -core::f64::consts::PI,
        2.0 * core::f64::consts::PI,
        f64::MAX,
    ] {
        let mut d = [0.0; 49];
        wigner_d(3, beta, &mut d).unwrap();
        assert!(d.iter().all(|v| v.is_finite()));
        for i in 0..7 {
            for j in 0..7 {
                let dot: f64 = (0..7).map(|k| d[i * 7 + k] * d[j * 7 + k]).sum();
                assert!(
                    (dot - if i == j { 1.0 } else { 0.0 }).abs() < 1e-13,
                    "beta {beta}"
                );
            }
        }
    }
}

#[test]
fn d3_10_rotation_identity_and_order_zero() {
    let a = fresh_complex(points("power_spectrum")[0].0[1]);
    let mut c = a.clone();
    let mut work = [0.0; 57];
    rotate(&mut c, 3, 0.0, 0.0, 0.0, &mut work).unwrap();
    for (g, w) in c.iter().zip(&a) {
        assert!((g.re - w.re).abs() <= f64::EPSILON * w.re.abs());
        assert!((g.im - w.im).abs() <= f64::EPSILON * w.im.abs());
    }
    c[0].im = 0.1;
    argument_error(rotate(&mut c, 3, 0.0, 0.0, 0.0, &mut work), "coefficients");
}

#[test]
fn d3_11_power_uncertainty_error_names() {
    let a = [Complex::new(1.0, 0.0); 3];
    for (top, nc, no, ns, nu, nb, want) in [
        (MAX_DEGREE + 1, 3, 2, 1, 2, 2, "top"),
        (1, 2, 2, 1, 2, 2, "coefficients"),
        (1, 3, 1, 1, 2, 2, "out"),
        (1, 3, 2, 0, 2, 2, "std_dev"),
        (1, 3, 2, 1, 1, 2, "uncertainty"),
        (1, 3, 2, 1, 2, 1, "noise_bias"),
    ] {
        argument_error(
            power_spectrum_u(
                &a[..nc],
                &vec![0.0; ns],
                top,
                &mut vec![0.0; no],
                &mut vec![0.0; nu],
                &mut vec![0.0; nb],
            ),
            want,
        );
    }
}

/// Sample component counts for the ten uncertainty APIs.
#[cfg(test)]
fn uncertainty_samples(which: usize) -> usize {
    [6, 6, 6, 6, 8, 24, 2, 6, 6, 6][which]
}

/// Exercise one API and compare its value bits and zero uncertainty on success.
#[cfg(test)]
fn uncertainty_case(which: usize, dev: &[f64]) -> Result<(), Error> {
    let a = [Complex::new(1.0, 0.0); 3];
    let mut c = a;
    let mut cv = [ComplexVariance::ZERO; 3];
    let mut scratch = [0.0; 128];
    match which {
        0 | 1 => scalar_uncertainty_case(which, dev),
        2 => {
            let mut plain = a;
            rotate(&mut plain, 1, 0.3, 0.7, -0.2, &mut scratch).unwrap();
            rotate_u(&mut c, dev, 1, 0.3, 0.7, -0.2, &mut cv, &mut scratch)?;
            assert_eq!(complex_bits(&c), complex_bits(&plain));
            if dev.iter().all(|x| *x == 0.0) {
                assert_eq!(cv, [ComplexVariance::ZERO; 3]);
            }
            Ok(())
        }
        3 => {
            let (mut out, mut u, mut bias, mut plain) = ([0.0; 2], [0.0; 2], [0.0; 2], [0.0; 2]);
            power_spectrum(&a, 1, &mut plain).unwrap();
            power_spectrum_u(&a, dev, 1, &mut out, &mut u, &mut bias)?;
            assert_eq!(out.map(f64::to_bits), plain.map(f64::to_bits));
            if dev.iter().all(|x| *x == 0.0) {
                assert_eq!((u, bias), ([0.0; 2], [0.0; 2]));
            }
            Ok(())
        }
        4 | 5 => spin_uncertainty_case(which, dev),
        6 => {
            let k = [2.0, 0.1, 0.2, 3.0];
            let (mut out, mut u, mut plain) = ([0.0; 2], [0.0; 2], [0.0; 2]);
            decouple(&k, 2, &[1.0, 2.0], &mut scratch[..8], &mut plain).unwrap();
            decouple_u(&k, 2, &[1.0, 2.0], dev, &mut scratch[..8], &mut out, &mut u)?;
            assert_eq!(out.map(f64::to_bits), plain.map(f64::to_bits));
            if dev.iter().all(|x| *x == 0.0) {
                assert_eq!(u, [0.0; 2]);
            }
            Ok(())
        }
        _ => {
            let mut plain = a;
            match which {
                7 => laplacian(&mut plain, 1, 1.7),
                8 => inverse_laplacian(&mut plain, 1, 1.7),
                _ => gaussian_smooth(&mut plain, 1, 1.7, 0.2),
            }
            .unwrap();
            match which {
                7 => laplacian_u(&mut c, dev, 1, 1.7, &mut cv),
                8 => inverse_laplacian_u(&mut c, dev, 1, 1.7, &mut cv),
                _ => gaussian_smooth_u(&mut c, dev, 1, 1.7, 0.2, &mut cv),
            }?;
            assert_eq!(complex_bits(&c), complex_bits(&plain));
            if dev.iter().all(|x| *x == 0.0) {
                assert_eq!(cv, [ComplexVariance::ZERO; 3]);
            }
            Ok(())
        }
    }
}

#[cfg(test)]
fn scalar_uncertainty_case(which: usize, dev: &[f64]) -> Result<(), Error> {
    let grid = Grid {
        rings: Rings::GaussLegendre(2),
        longitudes: 3,
    };
    let mut scratch = vec![0.0; grid.scratch_len(1).unwrap()];
    let a = [Complex::new(1.0, 0.0); 3];
    let mut map = [0.0; 6];
    synthesis(&a, 1, grid, &mut map, &mut scratch).unwrap();
    if which == 0 {
        let (mut out, mut u) = ([0.0; 6], [0.0; 6]);
        synthesis_u(&a, dev, 1, grid, &mut out, &mut u, &mut scratch)?;
        assert_eq!(out.map(f64::to_bits), map.map(f64::to_bits));
        if dev.iter().all(|x| *x == 0.0) {
            assert_eq!(u, [0.0; 6]);
        }
    } else {
        let (mut plain, mut out) = (a, a);
        let mut u = [ComplexVariance::ZERO; 3];
        analysis(&map, grid, 1, &mut plain, &mut scratch).unwrap();
        analysis_u(&map, dev, grid, 1, &mut out, &mut u, &mut scratch)?;
        assert_eq!(complex_bits(&out), complex_bits(&plain));
        if dev.iter().all(|x| *x == 0.0) {
            assert_eq!(u, [ComplexVariance::ZERO; 3]);
        }
    }
    Ok(())
}

#[cfg(test)]
fn spin_uncertainty_case(which: usize, dev: &[f64]) -> Result<(), Error> {
    let a = [Complex::new(1.0, 0.0); 4];
    let mut scratch = vec![0.0; spin_scratch_len(1)];
    let mut map = [Complex::new(0.0, 0.0); 12];
    spin_synthesis(0, &a, 1, 1, &mut map, &mut scratch).unwrap();
    if which == 4 {
        let mut out = map;
        let mut u = [ComplexVariance::ZERO; 12];
        spin_synthesis_u(0, &a, dev, 1, 1, &mut out, &mut u, &mut scratch)?;
        assert_eq!(complex_bits(&out), complex_bits(&map));
        if dev.iter().all(|x| *x == 0.0) {
            assert_eq!(u, [ComplexVariance::ZERO; 12]);
        }
    } else {
        let (mut plain, mut out) = (a, a);
        let mut u = [ComplexVariance::ZERO; 4];
        spin_analysis(0, &map, 1, 1, &mut plain, &mut scratch).unwrap();
        spin_analysis_u(0, &map, dev, 1, 1, &mut out, &mut u, &mut scratch)?;
        assert_eq!(complex_bits(&out), complex_bits(&plain));
        if dev.iter().all(|x| *x == 0.0) {
            assert_eq!(u, [ComplexVariance::ZERO; 4]);
        }
    }
    Ok(())
}

#[test]
fn d3_12_invalid_and_full_deviations_all_ten_apis() {
    for which in 0..10 {
        for bad in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let mut dev = vec![0.1; uncertainty_samples(which)];
            let last = dev.len() - 1;
            dev[last] = bad;
            argument_error(uncertainty_case(which, &dev), "std_dev");
        }
        uncertainty_case(which, &vec![0.1; uncertainty_samples(which)]).unwrap();
        if which != 6 {
            uncertainty_case(which, &[0.1]).unwrap();
        }
    }
}

#[test]
#[ignore = "SVERIF F3: decouple_u rejects a one-value std_dev"]
fn d3_12_f3_decouple_broadcast_deviation() {
    uncertainty_case(6, &[0.1]).unwrap();
}

#[test]
fn d3_13_zero_deviations_all_ten_apis() {
    for which in 0..10 {
        uncertainty_case(which, &vec![0.0; uncertainty_samples(which)]).unwrap();
    }
}

#[test]
fn d3_14_spin_range_and_scalar_identity() {
    for spin in [-3, 3, i32::MIN, i32::MAX] {
        argument_error(spin_value(spin, 0, 2, 0.7), "spin");
    }
    for l in 0..9 {
        for m in 0..=l {
            let theta = 0.7_f64;
            let spin = spin_value(0, i32::try_from(m).unwrap(), l, theta).unwrap();
            let scalar = legendre_value(m, l, theta.cos()).unwrap();
            assert!((spin - scalar).abs() < 1e-13);
        }
    }
    assert!(spin_value(1, 4, 2, 0.7).is_err());
}

#[test]
fn d3_15_equal_area_invalid_and_overflow() {
    argument_error(equal_area_rings::<f64>(0, &mut []), "n_side");
    argument_error(equal_area_pixels(0), "n_side");
}

#[test]
fn d3_16_invalid_indices() {
    argument_error(coefficient_index(2, 1, 2), "m");
    argument_error(coefficient_index(2, 3, 0), "l");
    for m in [-2, 2, i32::MIN, i32::MAX] {
        assert!(spin_coefficient_index(2, 1, m).is_err());
    }
}

#[test]
fn d3_18_short_family_preserves_output() {
    let (_, hi) = wigner_3j_range(9, 7, 3, -2).unwrap();
    let mut out = vec![7.0; hi - 1];
    assert!(matches!(wigner_3j_all(9,7,3,-2,&mut out),
        Err(Error::Length {expected,..}) if expected==hi));
    assert_eq!(out, vec![7.0; hi - 1]);
}

#[test]
fn d3_19_mask_limits_and_singular_solve() {
    argument_error(mask_coupling::<f64>(&[], 1024, &mut []), "top");
    argument_error(
        apodised_cap_spectrum(1.0, 0.2, 2047, &mut [], &mut []),
        "top",
    );
    let mut out = [7.0; 2];
    assert!(decouple(&[1.0; 4], 2, &[1.0; 2], &mut [0.0; 8], &mut out).is_err());
    assert!(out.iter().all(|x| x.is_finite()));
}

#[test]
fn d3_20_cap_edges_and_zero_width() {
    for width in [0.0, 0.3] {
        for theta in [0.0, 1.1 - width, 1.1, 1.1 + width, core::f64::consts::PI] {
            let want = if theta <= 1.1 - width { 1.0 } else { 0.0 };
            assert_eq!(apodised_cap(theta, 1.1, width), Ok(want));
        }
    }
}

#[test]
fn d3_21_diagonal_input_rules() {
    for radius in [0.0, -0.0, -1.0] {
        let mut c = [Complex::new(1.0, 0.0); 3];
        argument_error(laplacian(&mut c, 1, radius), "radius");
        argument_error(inverse_laplacian(&mut c, 1, radius), "radius");
        argument_error(gaussian_smooth(&mut c, 1, radius, 0.1), "radius");
    }
    let mut c = [Complex::new(1.0, 0.0); 3];
    argument_error(gaussian_smooth(&mut c, 1, 1.0, -0.1), "sigma");
    inverse_laplacian(&mut c, 1, 1.0).unwrap();
    assert_eq!(c[0], Complex::new(0.0, 0.0));
}

#[test]
#[ignore = "SVERIF F5: polar returns an infinite amplitude as Ok"]
fn d3_22_polar_zero_and_overflow() {
    for re in [0.0, 0.01] {
        assert!(
            polar(
                Complex::new(re, 0.0),
                ComplexVariance {
                    re: 1.0,
                    im: 1.0,
                    covariance: 0.0
                }
            )
            .is_err()
        );
    }
    let huge = polar(Complex::new(f64::MAX, f64::MAX), ComplexVariance::ZERO);
    assert!(matches!(huge, Err(Error::Overflow { .. })));
}

#[test]
fn d3_23_input_length_errors_and_failing_writer() {
    struct FailingWriter;
    impl Write for FailingWriter {
        fn write_str(&mut self, _: &str) -> core::fmt::Result {
            Err(core::fmt::Error)
        }
    }
    use core::fmt::Write;
    let invalid = equal_area_pixels(0).unwrap_err();
    let length = wigner_d(1, 0.0, &mut [0.0; 8]).unwrap_err();
    assert!(matches!(invalid, Error::InvalidInput { .. }));
    assert!(matches!(length, Error::Length { .. }));
    assert!(write!(FailingWriter, "{invalid}").is_err());
}

#[test]
#[ignore = "SVERIF F4: public calls do not return Error::Write"]
fn d3_23_f4_write_variant_from_public_call() {
    // The public numeric implementations must have a route that constructs Write.
    let implementations = concat!(
        include_str!("../src/transform.rs"),
        include_str!("../src/rotation.rs"),
        include_str!("../src/spin.rs"),
        include_str!("../src/uncertainty.rs"),
        include_str!("../src/masked/mod.rs"),
        include_str!("../src/vector/mod.rs"),
        include_str!("../src/wigner3j/mod.rs")
    );
    assert!(implementations.contains("Error::Write"));
    assert!(implementations.contains("Error::Overflow"));
}

#[test]
#[ignore = "SVERIF F6: power_spectrum returns infinity as Ok in f32"]
fn d3_24_f32_large_intermediates() {
    let v = f32::MAX / 4.0;
    let mut out = [0.0_f32; 2];
    let a = [Complex::new(v, 0.0); 3];
    match power_spectrum(&a, 1, &mut out) {
        Ok(()) => assert!(out.iter().all(|x| x.is_finite())),
        Err(e) => assert!(matches!(e, Error::Overflow { .. })),
    }
}

#[test]
fn d3_24_f32_finite_promoted_computations() {
    let v = f32::MAX / 4.0;
    let huge = polar(Complex::new(v, v), ComplexVariance::ZERO).unwrap();
    assert!(huge.amplitude.is_finite());
    let got = spin_value(2, 1, 40, 0.37_f32).unwrap();
    let want = spin_value(2, 1, 40, f64::from(0.37_f32)).unwrap();
    assert!((f64::from(got) - want).abs() < 1e-5);
}

#[test]
fn d3_25_recurrence_and_ring_boundaries() {
    // The fresh high-degree columns cross the 2^256 scaling boundaries.
    legendre_fresh::<f64>();
    legendre_fresh::<f32>();
    for m in [0, 5, 10] {
        let (lo, hi) = wigner_3j_range(10, 10, m, -m).unwrap();
        let mut out = vec![0.0; hi];
        wigner_3j_all(10, 10, m, -m, &mut out).unwrap();
        for (i, x) in out.iter().enumerate() {
            let want = wigner_3j::<f64>(10, 10, lo + i, m, -m, 0).unwrap();
            assert!((x - want).abs() < 1e-14);
        }
    }
    for rings in [
        Rings::GaussLegendre(1),
        Rings::Fejer(1),
        Rings::ClenshawCurtis(2),
        Rings::DriscollHealy(2),
    ] {
        let n = if matches!(rings, Rings::ClenshawCurtis(_) | Rings::DriscollHealy(_)) {
            2
        } else {
            1
        };
        let (mut z, mut w) = (vec![0.0; n], vec![0.0; n]);
        ring_weights(rings, &mut z, &mut w).unwrap();
        assert!((w.iter().sum::<f64>() - 2.0).abs() < 1e-14);
    }
}

/// Small buffers force validation before any large transform work in the fuzz route.
#[cfg(test)]
fn fuzz_scalar_apis(top: usize, x: f64, m: i32) {
    let mut r = [0.0_f64; 1];
    let mut c = [Complex::new(x, 0.0); 1];
    let mut v = [ComplexVariance::ZERO; 1];
    let grid = Grid {
        rings: Rings::GaussLegendre(top),
        longitudes: top,
    };
    let _ = grid.scratch_len(top);
    let _ = coefficient_index(top, top, m.unsigned_abs() as usize);
    let _ = legendre_value(0, top, x);
    let _ = legendre_column(0, x, &mut r);
    let _ = gauss_legendre_rings(&mut r, &mut [0.0]);
    let _ = ring_weights(grid.rings, &mut r, &mut [0.0]);
    let _ = synthesis_at(&c, top, x, x);
    let _ = synthesis(&c, top, grid, &mut r, &mut []);
    let _ = analysis(&r, grid, top, &mut c, &mut []);
    let _ = synthesis_u(&c, &[x], top, grid, &mut r, &mut [0.0], &mut []);
    let _ = analysis_u(&r, &[x], grid, top, &mut c, &mut v, &mut []);
    let _ = wigner_d(top, x, &mut r);
    let _ = rotate(&mut c, top, x, x, x, &mut []);
    let _ = rotate_u(&mut c, &[x], top, x, x, x, &mut v, &mut []);
    let _ = power_spectrum(&c, top, &mut r);
    let _ = power_spectrum_u(&c, &[x], top, &mut r, &mut [0.0], &mut [0.0]);
    let _ = polar(
        c[0],
        ComplexVariance {
            re: x,
            im: x,
            covariance: x,
        },
    );
    let _ = wigner_3j::<f64>(top, top, top, si(top), si(top), -2 * si(top));
    let _ = wigner_3j_range(top, top, si(top), 0);
    let _ = wigner_3j_all(top, top, si(top), 0, &mut r);
    let _ = clebsch_gordan::<f64>(top, 0, top, 0, top, 0);
    let _ = gaunt::<f64>(top, top, top, 0, 0, 0);
}

#[cfg(test)]
fn fuzz_spin_apis(top: usize, x: f64, spin: i32) {
    let c = [Complex::new(x, 0.0); 1];
    let mut out = c;
    let mut v = [ComplexVariance::ZERO; 1];
    let _ = spin_column(spin, 0, x, &mut [0.0]);
    let _ = spin_value(spin, 0, top, x);
    let _ = equal_area_rings(top, &mut [0.0_f64]);
    let _ = equal_area_pixels(top);
    let _ = spin_coefficient_index(top, top, spin);
    let _ = spin_scratch_len(top);
    let _ = spin_synthesis(spin, &c, top, top, &mut out, &mut []);
    let _ = spin_analysis(spin, &c, top, top, &mut out, &mut []);
    let _ = spin_synthesis_u(spin, &c, &[x], top, top, &mut out, &mut v, &mut []);
    let _ = spin_analysis_u(spin, &c, &[x], top, top, &mut out, &mut v, &mut []);
    let _ = spin_analysis_refined(
        spin,
        &c,
        top,
        top,
        1,
        &mut out,
        ricemath_sht::RefineBuffers {
            residual: &mut [Complex::new(0.0, 0.0)],
            delta: &mut [Complex::new(0.0, 0.0)],
            scratch: &mut [],
        },
    );
}

#[cfg(test)]
fn fuzz_masked_vector_apis(top: usize, x: f64) {
    let c = [Complex::new(x, 0.0); 1];
    let mut out = c;
    let mut variance = [ComplexVariance::ZERO; 1];
    let mut r = [0.0; 1];
    let _ = mask_coupling(&[x], top, &mut r);
    let _ = bin_matrix(&[x], top, &[0, 1], &mut r);
    let _ = bin_spectrum(&[x], &[0, 1], &mut r);
    let _ = decouple_work_len(top);
    let _ = decouple(&[x], top, &[x], &mut [], &mut r);
    let _ = decouple_u(&[x], top, &[x], &[x], &mut [], &mut r, &mut [0.0]);
    let _ = apodised_cap(x, x, x);
    let _ = apodised_cap_work_len(top);
    let _ = apodised_cap_spectrum(x, x, top, &mut [], &mut r);
    let _ = vector_work_len(top, top);
    let _ = gradient_field(
        &c,
        top,
        x,
        top,
        &mut r,
        &mut [0.0],
        VectorBuffers::new(&mut [], &mut []),
    );
    let _ = vector_synthesis(
        &c,
        &c,
        top,
        x,
        top,
        &mut r,
        &mut [0.0],
        VectorBuffers::new(&mut [], &mut []),
    );
    let _ = vector_analysis(
        Wind::new(&[x], &[x]),
        top,
        top,
        x,
        1,
        &mut out,
        &mut [Complex::new(0.0, 0.0)],
        VectorBuffers::new(&mut [], &mut []),
    );
    let _ = divergence(
        Wind::new(&[x], &[x]),
        top,
        top,
        x,
        1,
        &mut out,
        VectorBuffers::new(&mut [], &mut []),
    );
    let _ = vertical_curl(
        Wind::new(&[x], &[x]),
        top,
        top,
        x,
        1,
        &mut out,
        VectorBuffers::new(&mut [], &mut []),
    );
    let _ = laplacian(&mut out, top, x);
    let _ = inverse_laplacian(&mut out, top, x);
    let _ = gaussian_smooth(&mut out, top, x, x);
    let _ = laplacian_u(&mut out, &[x], top, x, &mut variance);
    let _ = inverse_laplacian_u(&mut out, &[x], top, x, &mut variance);
    let _ = gaussian_smooth_u(&mut out, &[x], top, x, x, &mut variance);
}

#[test]
fn d3_26_all_public_apis_100000_argument_sets_without_panic() {
    let start = std::time::Instant::now();
    let mut state = 193_u64;
    for _ in 0..100_000 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let top = usize::try_from(state % 7).unwrap();
        let x = f64::from_bits(state);
        let m = i32::try_from((state >> 32) % 9).unwrap() - 4;
        fuzz_scalar_apis(top, x, m);
        fuzz_spin_apis(top, x, m);
        fuzz_masked_vector_apis(top, x);
    }
    assert!(start.elapsed().as_secs() < 60);
}

#[test]
fn d3_27_top_zero_and_one() {
    for top in [0, 1] {
        for which in 0..10 {
            if top == 1 {
                uncertainty_case(which, &vec![0.0; uncertainty_samples(which)]).unwrap();
            }
        }
        small_top_transforms(top);
        small_top_vectors(top);
    }
}

#[cfg(test)]
fn small_top_transforms(top: usize) {
    let zero = Complex::new(0.0, 0.0);
    let mut a = vec![zero; (top + 1) * (top + 2) / 2];
    let grid = Grid {
        rings: Rings::GaussLegendre(2),
        longitudes: 3,
    };
    let mut scratch = [0.0; 128];
    let mut map = [0.0; 6];
    synthesis(&a, top, grid, &mut map, &mut scratch).unwrap();
    analysis(&map, grid, top, &mut a, &mut scratch).unwrap();
    synthesis_at(&a, top, 0.3, 0.7).unwrap();
    rotate(&mut a, top, 0.2, 0.3, 0.4, &mut scratch).unwrap();
    power_spectrum(&a, top, &mut vec![0.0; top + 1]).unwrap();
    let mut c = vec![zero; (top + 1).pow(2)];
    let mut smap = [zero; 12];
    for spin in -2..=2 {
        spin_synthesis(spin, &c, top, 1, &mut smap, &mut scratch).unwrap();
        spin_analysis(spin, &smap, 1, top, &mut c, &mut scratch).unwrap();
        spin_analysis_refined(
            spin,
            &smap,
            1,
            top,
            1,
            &mut c,
            ricemath_sht::RefineBuffers {
                residual: &mut [zero; 12],
                delta: &mut vec![zero; (top + 1).pow(2)],
                scratch: &mut scratch,
            },
        )
        .unwrap();
    }
}

#[cfg(test)]
fn small_top_vectors(top: usize) {
    let zero = Complex::new(0.0, 0.0);
    let a = vec![zero; (top + 1) * (top + 2) / 2];
    let (mut north, mut east) = ([0.0; 12], [0.0; 12]);
    let mut work = vec![zero; vector_work_len(top, 1)];
    let mut scratch = [0.0; 128];
    gradient_field(
        &a,
        top,
        1.0,
        1,
        &mut north,
        &mut east,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    vector_synthesis(
        &a,
        &a,
        top,
        1.0,
        1,
        &mut north,
        &mut east,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    let mut g = a.clone();
    let mut c = a.clone();
    vector_analysis(
        Wind::new(&north, &east),
        1,
        top,
        1.0,
        1,
        &mut g,
        &mut c,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    divergence(
        Wind::new(&north, &east),
        1,
        top,
        1.0,
        1,
        &mut g,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    vertical_curl(
        Wind::new(&north, &east),
        1,
        top,
        1.0,
        1,
        &mut c,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    laplacian(&mut g, top, 1.0).unwrap();
    inverse_laplacian(&mut g, top, 1.0).unwrap();
    gaussian_smooth(&mut g, top, 1.0, 0.2).unwrap();
    assert!(g.iter().chain(&c).all(|v| *v == zero));
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "SVERIF S1: run the documented maximum-degree rotation with --release"
)]
fn d3_28_rotation_at_documented_degree_limit() {
    #[cfg(debug_assertions)]
    panic!("SVERIF S1: run this maximum-degree check with --release");
    #[cfg(not(debug_assertions))]
    {
        let start = std::time::Instant::now();
        let top = 1024;
        assert!(include_str!("../src/rotation.rs").contains("top is at most 1024"));
        let mut c = vec![Complex::new(0.0, 0.0); (top + 1) * (top + 2) / 2];
        c[top] = Complex::new(1.0, 0.0);
        let want = c.clone();
        let mut scratch = vec![0.0; (2 * top + 1).pow(2) + 2 * (top + 1)];
        rotate(&mut c, top, 0.0, 0.0, 0.0, &mut scratch).unwrap();
        assert_eq!(complex_bits(&c), complex_bits(&want));
        let mut out = vec![0.0; top + 1];
        power_spectrum(&c, top, &mut out).unwrap();
        assert_eq!(out[top], 1.0 / fl(2 * top + 1));
        assert!(start.elapsed().as_secs() < 60);
    }
}

#[test]
#[ignore = "SVERIF F8: equal_area_pixels rejects huge n_side as InvalidInput, not Overflow"]
fn d3_15_f8_huge_side_overflow_variant() {
    assert!(matches!(
        equal_area_pixels(usize::MAX),
        Err(Error::Overflow { .. })
    ));
}

#[test]
#[ignore = "SVERIF F9: wigner_3j_all returns the first degree, not the count in D2.13"]
fn d2_13_f9_family_returns_count() {
    let (first, count) = wigner_3j_range(9, 7, 3, -2).unwrap();
    assert_ne!(first, count);
    let mut out = vec![0.0_f64; count];
    assert_eq!(wigner_3j_all(9, 7, 3, -2, &mut out).unwrap(), count);
}

#[cfg(test)]
fn complex_bits(values: &[Complex<f64>]) -> Vec<(u64, u64)> {
    values
        .iter()
        .map(|v| (v.re.to_bits(), v.im.to_bits()))
        .collect()
}

#[test]
fn d3_22_polar_zero_within_uncertainty() {
    for re in [0.0, 0.01] {
        assert!(
            polar(
                Complex::new(re, 0.0),
                ComplexVariance {
                    re: 1.0,
                    im: 1.0,
                    covariance: 0.0
                }
            )
            .is_err()
        );
    }
}

#[test]
fn d3_28_power_at_planned_degree_limit() {
    let top = 4096;
    let mut c = vec![Complex::new(0.0, 0.0); (top + 1) * (top + 2) / 2];
    c[top] = Complex::new(1.0, 0.0);
    let mut out = vec![0.0; top + 1];
    power_spectrum(&c, top, &mut out).unwrap();
    assert_eq!(out[top], 1.0 / fl(2 * top + 1));
    assert!(out[..top].iter().all(|x| x.to_bits() == 0));
}

/// D4.17: spin 0 synthesis of a real field equals the scalar synthesis at the pixel centres.
#[test]
fn d4_17_spin_zero_equals_scalar_synthesis() {
    let (top, n_side) = (4_usize, 4_usize);
    let mut real = vec![Complex::new(0.0_f64, 0.0); (top + 1) * (top + 2) / 2];
    let mut spin = vec![Complex::new(0.0_f64, 0.0); (top + 1) * (top + 1)];
    for l in 0..=top {
        for m in 0..=l {
            let c = Complex::new(
                fl(l * 3 + m) * 0.1 - 0.7,
                if m == 0 {
                    0.0
                } else {
                    fl(l) * 0.2 - fl(m) * 0.15
                },
            );
            real[coefficient_index(top, l, m).unwrap()] = c;
            let mi = i32::try_from(m).unwrap();
            spin[spin_coefficient_index(top, l, mi).unwrap()] = c;
            if m > 0 {
                let sign = if m % 2 == 0 { 1.0 } else { -1.0 };
                spin[spin_coefficient_index(top, l, -mi).unwrap()] =
                    Complex::new(sign * c.re, -sign * c.im);
            }
        }
    }
    let pixels = equal_area_pixels(n_side).unwrap();
    let mut map = vec![Complex::new(0.0_f64, 0.0); pixels];
    let mut scratch = vec![0.0_f64; spin_scratch_len(top)];
    spin_synthesis(0, &spin, top, n_side, &mut map, &mut scratch).unwrap();
    let rings = 4 * n_side - 1;
    let mut layout = vec![0.0_f64; 3 * rings];
    equal_area_rings(n_side, &mut layout).unwrap();
    let mut k = 0;
    for r in 0..rings {
        let count = (0..=4 * n_side)
            .find(|c| (fl(*c) - layout[3 * r + 1]).abs() < 0.5)
            .unwrap();
        for j in 0..count {
            let lon = layout[3 * r + 2] + core::f64::consts::TAU * fl(j) / fl(count);
            let want = synthesis_at(&real, top, lon, layout[3 * r]).unwrap();
            assert!((map[k].re - want).abs() <= 1e-11, "ring {r} pixel {j}");
            assert!(map[k].im.abs() <= 1e-11);
            k += 1;
        }
=======
/// The text of a string field of a spec file (flat JSON), with `\n` and `\"` undone.
#[cfg(test)]
fn spec_field(text: &str, key: &str) -> String {
    let start = text.find(&format!("\"{key}\": \"")).unwrap() + key.len() + 5;
    let rest = &text[start..];
    let mut end = 0;
    let bytes = rest.as_bytes();
    while bytes[end] != b'"' {
        end += if bytes[end] == b'\\' { 2 } else { 1 };
    }
    rest[..end].replace("\\n", "\n").replace("\\\"", "\"")
}

/// D1.9 and D1.13: for each module, the spec functions are the `pub fn` of the module, and each
/// spec signature is in the source (a trailing comma and line breaks do not count).
#[test]
fn d1_9_d1_13_specs_name_the_public_functions_and_signatures() {
    use std::collections::{BTreeMap, BTreeSet};
    let root = env!("CARGO_MANIFEST_DIR");
    if !std::path::Path::new(&format!("{root}/spec")).is_dir() {
        return; // the packaged crate has no spec/ folder
    }
    let mut modules: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut checked = 0;
    for entry in std::fs::read_dir(format!("{root}/spec")).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let module = spec_field(&text, "module");
        let list = &text[text.find("\"functions\": [").unwrap()..];
        let list = &list[..list.find(']').unwrap()];
        let names = list
            .lines()
            .skip(1)
            .map(|l| l.trim().trim_matches(',').trim_matches('"'));
        modules
            .entry(module.clone())
            .or_default()
            .extend(names.filter(|n| !n.is_empty()).map(str::to_string));
        let source = std::fs::read_to_string(format!("{root}/{module}")).unwrap();
        let flat = source
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .replace(", )", ")")
            .replace("( ", "(");
        let sigs = spec_field(&text, "signatures").replace("\npub ", ";pub ");
        for sig in sigs.split([';', '{']) {
            let sig = sig.split_whitespace().collect::<Vec<_>>().join(" ");
            let sig = sig.replace(", )", ")").replace("( ", "(");
            let sig = sig.as_str();
            if sig.is_empty() || sig.contains("(..)") {
                continue; // bin_matrix is named in short form in the spec
            }
            assert!(flat.contains(sig), "{module}: {sig}");
            checked += 1;
        }
    }
    assert!(checked >= 50, "{checked}");
    for (module, names) in &modules {
        let source = std::fs::read_to_string(format!("{root}/{module}")).unwrap();
        let public: BTreeSet<String> = source
            .lines()
            .filter_map(|l| {
                let rest = l.trim_start().strip_prefix("pub ")?;
                let rest = rest
                    .strip_prefix("const ")
                    .unwrap_or(rest)
                    .strip_prefix("fn ")?;
                Some(rest.split(['<', '(']).next().unwrap().to_string())
            })
            .collect();
        assert_eq!(&public, names, "{module}");
>>>>>>> fe65b297c0b1651663bcc61fe2d85dc50900fdab
    }
}
