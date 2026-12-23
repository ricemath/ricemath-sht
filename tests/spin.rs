//! Spin-weighted transform and equal-area ring checks.
#[cfg(test)]
mod common;
use ricemath_sht::{
    Complex, ComplexVariance, Error, Float, equal_area_pixels, equal_area_rings, legendre_column,
    spin_analysis, spin_analysis_refined, spin_analysis_u, spin_coefficient_index, spin_column,
    spin_scratch_len, spin_synthesis, spin_synthesis_u, spin_value, synthesis_at,
};

#[cfg(test)]
fn fixtures<T: Float>() {
    for row in common::rows("spin_value") {
        let spin: i32 = row.args[0].parse().unwrap();
        let m: i32 = row.args[1].parse().unwrap();
        let degree: usize = row.args[2].parse().unwrap();
        let theta = T::from_f64(row.args[3].parse().unwrap());
        let v = spin_value(spin, m, degree, theta).unwrap();
        let expected: f64 = row.value.parse().unwrap();
        let limit = 128.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
        assert!((v.to_f64() - expected).abs() < limit, "{:?}", row.args);
    }
    for row in common::rows("equal_area_rings") {
        let n: usize = row.args[0].parse().unwrap();
        let mut out = vec![T::ZERO; 3 * (4 * n - 1)];
        equal_area_rings(n, &mut out).unwrap();
        for (v, expected) in out.iter().zip(common::list::<f64>(row.value)) {
            let limit = 128.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap();
            assert!(
                (v.to_f64() - expected).abs() < limit,
                "{n}: {v} vs {expected}"
            );
        }
    }
}

#[test]
fn fixture_rows_f64_and_f32() {
    fixtures::<f64>();
    fixtures::<f32>();
}

/// A fixed pseudo-random sequence in (-1, 1).
#[cfg(test)]
fn random(seed: &mut u64) -> f64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    f64::from(u32::try_from(*seed >> 40).unwrap()) / 8_388_608.0 - 1.0
}

#[cfg(test)]
fn coefficients(top: usize, seed: &mut u64) -> Vec<Complex<f64>> {
    (0..(top + 1) * (top + 1))
        .map(|_| Complex::new(random(seed), random(seed)))
        .collect()
}

#[cfg(test)]
fn pixels(n: usize) -> Vec<(f64, f64)> {
    let mut rings = vec![0.0; 3 * (4 * n - 1)];
    equal_area_rings(n, &mut rings).unwrap();
    let mut out = vec![];
    for (k, r) in rings.chunks(3).enumerate() {
        let near = (k + 1).min(4 * n - k - 1);
        let count = if near < n { 4 * near } else { 4 * n };
        for j in 0..count {
            let turn = f64::from(u32::try_from(j).unwrap()) / r[1];
            out.push((r[0], r[2] + core::f64::consts::TAU * turn));
        }
    }
    out
}

#[cfg(test)]
fn order(m: usize) -> i32 {
    i32::try_from(m).unwrap()
}

#[test]
fn rings_have_equal_area_pixels() {
    for n in [1, 2, 3, 5, 8, 16] {
        let mut rings = vec![0.0_f64; 3 * (4 * n - 1)];
        equal_area_rings(n, &mut rings).unwrap();
        let total: f64 = rings.chunks(3).map(|r| r[1]).sum();
        assert_eq!(
            total,
            f64::from(u32::try_from(equal_area_pixels(n).unwrap()).unwrap())
        );
        // The band of ring i has the area 4 pi count / pixels, so its z extent is
        // 2 count / pixels. In the north the centre is the middle of the band.
        let mut cumulative = 0.0;
        let mut upper = 1.0;
        for r in rings.chunks(3).take(2 * n - 1) {
            cumulative += r[1];
            let lower = 1.0 - 2.0 * cumulative / total;
            assert!((r[0] - f64::midpoint(upper, lower)).abs() < 1e-13, "n {n}");
            upper = lower;
        }
        let mean: f64 = rings.chunks(3).map(|r| r[0] * r[1]).sum::<f64>() / total;
        assert!(mean.abs() < 1e-13);
    }
}

#[test]
fn spin_zero_matches_scalar_transform() {
    let (n, top) = (3, 5);
    let mut seed = 7;
    let mut full = coefficients(top, &mut seed);
    // A real map: order zero is real and order -m is the conjugate with the sign (-1)^m.
    let mut half = vec![];
    for m in 0..=top {
        for l in m..=top {
            let c = full[spin_coefficient_index(top, l, order(m)).unwrap()];
            let c = Complex::new(c.re, if m == 0 { 0.0 } else { c.im });
            half.push(c);
            let sign = if m % 2 == 1 { -1.0 } else { 1.0 };
            full[spin_coefficient_index(top, l, order(m)).unwrap()] = c;
            full[spin_coefficient_index(top, l, -order(m)).unwrap()] =
                Complex::new(sign * c.re, -sign * c.im);
        }
    }
    let mut map = vec![Complex::new(0.0, 0.0); 12 * n * n];
    let mut work = vec![0.0; spin_scratch_len(top)];
    spin_synthesis(0, &full, top, n, &mut map, &mut work).unwrap();
    for (p, (z, phi)) in map.iter().zip(pixels(n)) {
        let expected = synthesis_at(&half, top, phi, z).unwrap();
        assert!((p.re - expected).abs() < 1e-11, "{} vs {expected}", p.re);
        assert!(p.im.abs() < 1e-11);
    }
    let mut column = [0.0; 3];
    let mut scalar = [0.0; 3];
    spin_column(0, 2, 0.8, &mut column).unwrap();
    legendre_column(2, 0.8_f64.cos(), &mut scalar).unwrap();
    for (a, b) in column.iter().zip(scalar) {
        assert!((a - b).abs() < 1e-13);
    }
}

#[test]
fn column_agrees_with_value_and_large_order_is_finite() {
    for spin in -2..=2_i32 {
        for m in [-9, 0, 4, 300] {
            let mut col = [0.0_f64; 5];
            spin_column(spin, m, 1.3, &mut col).unwrap();
            let l0 = usize::try_from(m.abs().max(spin.abs())).unwrap();
            for (i, c) in col.iter().enumerate() {
                assert!(c.is_finite());
                assert_eq!(spin_value(spin, m, l0 + i, 1.3).unwrap(), *c);
            }
        }
    }
    let mut col = [0.0_f64; 3];
    spin_column(2, 3000, core::f64::consts::FRAC_PI_2, &mut col).unwrap();
    assert!(col.iter().all(|v| v.is_finite() && v.abs() < 30.0));
}

#[cfg(test)]
fn name(e: Result<(), Error>) -> &'static str {
    match e.unwrap_err() {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => name,
        _ => "other",
    }
}

#[test]
fn input_errors_name_the_argument() {
    let mut out = [0.0_f64; 2];
    assert_eq!(name(spin_column(3, 0, 1.0, &mut out)), "spin");
    assert_eq!(name(spin_column(0, 0, f64::NAN, &mut out)), "theta");
    assert_eq!(name(spin_column(0, 0, 1.0, &mut [])), "out");
    assert_eq!(name(spin_column(0, 4096, 1.0, &mut out)), "out");
    assert_eq!(name(spin_column(0, 5000, 1.0, &mut out)), "m");
    assert_eq!(name(spin_value(2, 0, 1, 1.0_f64).map(|_| ())), "degree");
    assert_eq!(name(equal_area_rings(0, &mut out)), "n_side");
    assert_eq!(name(equal_area_rings(1, &mut out)), "out");
    let (n, top) = (1, 1);
    let a = vec![Complex::new(1.0, 0.0); 4];
    let mut map = vec![Complex::new(0.0, 0.0); 12];
    let mut work = vec![0.0; spin_scratch_len(top)];
    assert_eq!(
        name(spin_synthesis(0, &a[..3], top, n, &mut map, &mut work)),
        "coefficients"
    );
    assert_eq!(
        name(spin_synthesis(0, &a, top, n, &mut map[..5], &mut work)),
        "map"
    );
    assert_eq!(
        name(spin_synthesis(0, &a, top, n, &mut map, &mut work[..2])),
        "scratch"
    );
    assert_eq!(
        name(spin_synthesis(-3, &a, top, n, &mut map, &mut work)),
        "spin"
    );
    assert_eq!(
        name(spin_synthesis(0, &a, top, 0, &mut map, &mut work)),
        "n_side"
    );
    let mut bad = a.clone();
    bad[0] = Complex::new(f64::INFINITY, 0.0);
    assert_eq!(
        name(spin_synthesis(0, &bad, top, n, &mut map, &mut work)),
        "coefficients"
    );
    let mut c = a.clone();
    assert_eq!(
        name(spin_analysis(0, &map[..4], n, top, &mut c, &mut work)),
        "map"
    );
    let mut var = vec![ComplexVariance::ZERO; 12];
    for s in [&[-1.0][..], &[f64::NAN], &[f64::INFINITY], &[1.0; 3]] {
        let r = spin_synthesis_u(0, &a, s, top, n, &mut map, &mut var, &mut work);
        assert_eq!(name(r), "std_dev");
        let mut vc = vec![ComplexVariance::ZERO; 4];
        let r = spin_analysis_u(0, &map, s, n, top, &mut c, &mut vc, &mut work);
        assert_eq!(name(r), "std_dev");
    }
}

#[test]
fn synthesis_u_matches_direct_sum_and_bits() {
    let (n, top) = (2, 3);
    let mut seed = 11;
    for spin in [-2_i32, 0, 1, 2] {
        let a = coefficients(top, &mut seed);
        let sd: Vec<f64> = (0..2 * a.len()).map(|_| random(&mut seed).abs()).collect();
        let mut map = vec![Complex::new(0.0, 0.0); 48];
        let mut plain = map.clone();
        let mut var = vec![ComplexVariance::ZERO; 48];
        let mut work = vec![0.0; spin_scratch_len(top)];
        spin_synthesis(spin, &a, top, n, &mut plain, &mut work).unwrap();
        spin_synthesis_u(spin, &a, &sd, top, n, &mut map, &mut var, &mut work).unwrap();
        assert_eq!(map, plain);
        for (p, (z, phi)) in pixels(n).into_iter().enumerate() {
            let mut sum = (0.0, 0.0, 0.0);
            for l in spin.unsigned_abs() as usize..=top {
                for m in -order(l)..=order(l) {
                    let y = spin_value(spin, m, l, z.acos()).unwrap();
                    let (c, s) = (
                        (f64::from(m) * phi).cos() * y,
                        (f64::from(m) * phi).sin() * y,
                    );
                    let k = spin_coefficient_index(top, l, m).unwrap();
                    let (vr, vi) = (sd[2 * k].powi(2), sd[2 * k + 1].powi(2));
                    sum.0 += c * c * vr + s * s * vi;
                    sum.1 += s * s * vr + c * c * vi;
                    sum.2 += c * s * (vr - vi);
                }
            }
            let v = var[p];
            assert!((v.re - sum.0).abs() < 1e-11 && (v.im - sum.1).abs() < 1e-11);
            assert!((v.covariance - sum.2).abs() < 1e-11);
        }
        let mut zero = vec![ComplexVariance::ZERO; 48];
        spin_synthesis_u(spin, &a, &[0.0], top, n, &mut map, &mut zero, &mut work).unwrap();
        assert!(zero.iter().all(|v| *v == ComplexVariance::ZERO));
    }
}

#[test]
fn analysis_u_matches_direct_sum_and_bits() {
    let (n, top) = (2, 3);
    let mut seed = 5;
    let w = core::f64::consts::PI / (3.0 * 4.0);
    for spin in [-1_i32, 0, 2] {
        let map: Vec<Complex<f64>> = (0..48)
            .map(|_| Complex::new(random(&mut seed), random(&mut seed)))
            .collect();
        let sd: Vec<f64> = (0..96).map(|_| random(&mut seed).abs()).collect();
        let mut a = vec![Complex::new(0.0, 0.0); (top + 1) * (top + 1)];
        let mut plain = a.clone();
        let mut var = vec![ComplexVariance::ZERO; a.len()];
        let mut work = vec![0.0; spin_scratch_len(top)];
        spin_analysis(spin, &map, n, top, &mut plain, &mut work).unwrap();
        spin_analysis_u(spin, &map, &sd, n, top, &mut a, &mut var, &mut work).unwrap();
        assert_eq!(a, plain);
        let grid = pixels(n);
        for l in spin.unsigned_abs() as usize..=top {
            for m in -order(l)..=order(l) {
                let mut sum = (0.0, 0.0, 0.0);
                for (p, (z, phi)) in grid.iter().enumerate() {
                    let y = w * spin_value(spin, m, l, z.acos()).unwrap();
                    let (c, s) = ((f64::from(m) * phi).cos(), (f64::from(m) * phi).sin());
                    let (vr, vi) = (sd[2 * p].powi(2), sd[2 * p + 1].powi(2));
                    sum.0 += y * y * (c * c * vr + s * s * vi);
                    sum.1 += y * y * (c * c * vi + s * s * vr);
                    sum.2 += y * y * s * c * (vi - vr);
                }
                let v = var[spin_coefficient_index(top, l, m).unwrap()];
                assert!((v.re - sum.0).abs() < 1e-12, "{} {}", v.re, sum.0);
                assert!((v.im - sum.1).abs() < 1e-12 && (v.covariance - sum.2).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn monte_carlo_agrees_with_variance() {
    // The transforms are linear, so the variance is exact: a fixed-seed run must agree
    // within the sampling error.
    let (n, top, runs) = (1, 1, 4000);
    let mut seed = 99;
    let map: Vec<Complex<f64>> = (0..12).map(|i| Complex::new(f64::from(i), 1.0)).collect();
    let sd: Vec<f64> = (0..24).map(|i| 0.1 + 0.05 * f64::from(i % 3)).collect();
    let mut work = vec![0.0; spin_scratch_len(top)];
    let mut a = vec![Complex::new(0.0, 0.0); 4];
    let mut var = vec![ComplexVariance::ZERO; 4];
    spin_analysis_u(2, &map, &sd, n, top, &mut a, &mut var, &mut work).unwrap();
    let mut sums = [(0.0, 0.0); 4];
    for _ in 0..runs {
        // The sum of 12 uniforms minus 6 is close to a unit normal.
        let mut g = || (0..12).map(|_| 0.5 * random(&mut seed) + 0.5).sum::<f64>() - 6.0;
        let noisy: Vec<Complex<f64>> = map
            .iter()
            .enumerate()
            .map(|(i, v)| Complex::new(v.re + sd[2 * i] * g(), v.im + sd[2 * i + 1] * g()))
            .collect();
        let mut b = vec![Complex::new(0.0, 0.0); 4];
        spin_analysis(2, &noisy, n, top, &mut b, &mut work).unwrap();
        for (s, (x, y)) in sums.iter_mut().zip(b.iter().zip(&a)) {
            s.0 += (x.re - y.re).powi(2) / f64::from(runs);
            s.1 += (x.im - y.im).powi(2) / f64::from(runs);
        }
    }
    for (s, v) in sums.iter().zip(&var) {
        // The relative sampling error of a variance is about 0.022; allow more than 5 sigma.
        if v.re > 0.0 {
            assert!((s.0 / v.re - 1.0).abs() < 0.12, "{} {}", s.0, v.re);
            assert!((s.1 / v.im - 1.0).abs() < 0.12, "{} {}", s.1, v.im);
        }
    }
}

#[test]
fn analysis_error_is_measured_and_refinement_reduces_it() {
    let (n, top) = (8, 15);
    for spin in [0_i32, 2] {
        let mut seed = 3;
        let mut a = coefficients(top, &mut seed);
        for l in 0..spin.unsigned_abs() as usize {
            for m in -order(l)..=order(l) {
                a[spin_coefficient_index(top, l, m).unwrap()] = Complex::new(0.0, 0.0);
            }
        }
        let mut map = vec![Complex::new(0.0, 0.0); 12 * n * n];
        let mut work = vec![0.0; spin_scratch_len(top)];
        spin_synthesis(spin, &a, top, n, &mut map, &mut work).unwrap();
        let error = |b: &[Complex<f64>]| {
            let size = a.iter().map(|y| y.re.hypot(y.im)).fold(0.0, f64::max);
            b.iter()
                .zip(&a)
                .map(|(x, y)| (x.re - y.re).hypot(x.im - y.im))
                .fold(0.0, f64::max)
                / size
        };
        let mut b = vec![Complex::new(0.0, 0.0); a.len()];
        spin_analysis(spin, &map, n, top, &mut b, &mut work).unwrap();
        let plain = error(&b);
        let (mut r, mut d) = (map.clone(), b.clone());
        let buffers = ricemath_sht::RefineBuffers {
            residual: &mut r,
            delta: &mut d,
            scratch: &mut work,
        };
        spin_analysis_refined(spin, &map, n, top, 3, &mut b, buffers).unwrap();
        let refined = error(&b);
        println!("spin {spin}: plain {plain:e}, refined {refined:e}");
        assert!(refined < plain);
    }
}
