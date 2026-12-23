//! Rotation and angular power checks.
#[cfg(test)]
mod common;
use ricemath_sht::{Complex, Float, power_spectrum, rotate, wigner_d};

#[cfg(test)]
fn fixtures<T: Float>() {
    for row in common::rows("wigner_d") {
        let l: usize = row.args[0].parse().unwrap();
        let beta = T::from_f64(row.args[1].parse().unwrap());
        let mut out = vec![T::ZERO; (2 * l + 1).pow(2)];
        wigner_d(l, beta, &mut out).unwrap();
        for (v, expected) in out.iter().zip(common::list::<f64>(row.value)) {
            assert!(
                (v.to_f64() - expected).abs()
                    < 128.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap()
            );
        }
    }
    for name in ["rotate", "power_spectrum"] {
        for row in common::rows(name) {
            let top: usize = row.args[0].parse().unwrap();
            let arg = if name == "rotate" { 4 } else { 1 };
            let flat = common::list::<f64>(row.args[arg]);
            let mut a: Vec<_> = flat
                .chunks_exact(2)
                .map(|v| Complex::new(T::from_f64(v[0]), T::from_f64(v[1])))
                .collect();
            let actual = if name == "rotate" {
                let mut scratch = vec![T::ZERO; (2 * top + 1).pow(2) + 2 * (top + 1)];
                rotate(
                    &mut a,
                    top,
                    T::from_f64(row.args[1].parse().unwrap()),
                    T::from_f64(row.args[2].parse().unwrap()),
                    T::from_f64(row.args[3].parse().unwrap()),
                    &mut scratch,
                )
                .unwrap();
                a.iter()
                    .flat_map(|v| [v.re.to_f64(), v.im.to_f64()])
                    .collect::<Vec<_>>()
            } else {
                let mut out = vec![T::ZERO; top + 1];
                power_spectrum(&a, top, &mut out).unwrap();
                out.iter().map(|v| v.to_f64()).collect()
            };
            for (v, expected) in actual.iter().zip(common::list::<f64>(row.value)) {
                assert!(
                    (v - expected).abs()
                        < 256.0 * T::EPSILON.to_f64() * row.scale.parse::<f64>().unwrap(),
                    "{name}: {v} vs {expected}"
                );
            }
        }
    }
}

#[test]
fn fixture_rows_f64_and_f32() {
    fixtures::<f64>();
    fixtures::<f32>();
}

#[cfg(test)]
fn number(i: usize) -> f64 {
    f64::from(u32::try_from(i).unwrap())
}
#[cfg(test)]
fn samples<T: Float>(top: usize) -> Vec<Complex<T>> {
    (0..(top + 1) * (top + 2) / 2)
        .map(|i| {
            Complex::new(
                T::from_f64((number(i) + 0.3).sin()),
                if i <= top {
                    T::ZERO
                } else {
                    T::from_f64((number(i) * 0.7).cos())
                },
            )
        })
        .collect()
}
#[cfg(test)]
fn properties<T: Float>() {
    for top in [0, 2, 7, 16, 32] {
        let input = samples::<T>(top);
        let mut a = input.clone();
        let mut work = vec![T::ZERO; (2 * top + 1).pow(2) + 2 * (top + 1)];
        let mut before = vec![T::ZERO; top + 1];
        let mut after = before.clone();
        power_spectrum(&a, top, &mut before).unwrap();
        let (alpha, beta, gamma) = (T::from_f64(0.37), T::from_f64(1.19), T::from_f64(-0.83));
        rotate(&mut a, top, alpha, beta, gamma, &mut work).unwrap();
        power_spectrum(&a, top, &mut after).unwrap();
        let limit = 512.0 * T::EPSILON.to_f64();
        for (x, y) in before.iter().zip(&after) {
            assert!((x.to_f64() - y.to_f64()).abs() < limit);
        }
        rotate(&mut a, top, -gamma, -beta, -alpha, &mut work).unwrap();
        for (x, y) in a.iter().zip(input) {
            assert!((x.re.to_f64() - y.re.to_f64()).abs() < limit);
            assert!((x.im.to_f64() - y.im.to_f64()).abs() < limit);
        }
        // A degree cannot receive power from another degree.
        a.fill(Complex::ZERO);
        a[top] = Complex::new(T::ONE, T::ZERO);
        rotate(&mut a, top, alpha, beta, gamma, &mut work).unwrap();
        power_spectrum(&a, top, &mut after).unwrap();
        assert!(after.iter().take(top).all(|x| x.to_f64() == 0.0));
    }
}
#[test]
fn inverse_power_and_degree_locality() {
    properties::<f64>();
    properties::<f32>();
}

#[cfg(test)]
fn high_degree<T: Float>() {
    let l = 1024;
    let n = 2 * l + 1;
    let mut d = vec![T::ZERO; n * n];
    for beta in [
        0.000_001,
        0.5,
        core::f64::consts::FRAC_PI_2,
        2.25,
        core::f64::consts::PI,
        -0.75,
    ] {
        let start = std::time::Instant::now();
        wigner_d(l, T::from_f64(beta), &mut d).unwrap();
        let mut error = 0.0_f64;
        for r in [0, 1, 255, 511, 1024, 1536, 2047, 2048] {
            for t in [r, (r + 1) % n, (r + 37) % n] {
                let dot: f64 = d[r * n..(r + 1) * n]
                    .iter()
                    .zip(&d[t * n..(t + 1) * n])
                    .map(|(a, b)| a.to_f64() * b.to_f64())
                    .sum();
                error = error.max((dot - if r == t { 1.0 } else { 0.0 }).abs());
            }
        }
        // Endpoint entries have a closed binomial form independent of the recurrence.
        let (s, c) = (beta / 2.0).sin_cos();
        let mut log_choose = 0.0;
        for (b, value) in d.iter().take(n).enumerate() {
            if b > 0 {
                log_choose += (number(n - b) / number(b)).ln();
            }
            let expected =
                (0.5 * log_choose + number(n - 1 - b) * c.abs().ln() + number(b) * s.abs().ln())
                    .exp()
                    * if s < 0.0 && b % 2 == 1 { -1.0 } else { 1.0 };
            error = error.max((value.to_f64() - expected).abs());
        }
        eprintln!(
            "degree=1024 eps={} beta={beta} max_error={error:e} elapsed={:?}",
            T::EPSILON.to_f64(),
            start.elapsed()
        );
        assert!(
            error < 8192.0 * T::EPSILON.to_f64(),
            "beta={beta} error={error}"
        );
        assert!(d.iter().all(|x| x.is_finite()));
    }
}
#[test]
fn degree_1024_stability() {
    high_degree::<f64>();
    high_degree::<f32>();
}

#[cfg(test)]
fn uncertainty_checks<T: Float>() {
    use ricemath_sht::{ComplexVariance, rotate_u};
    let top = 3;
    let input = samples::<T>(top);
    let sigma: Vec<_> = (0..2 * input.len())
        .map(|i| T::from_f64(0.01 * (number(i) + 1.0)))
        .collect();
    let mut a = input.clone();
    let mut expected = input.clone();
    let mut work = vec![T::ZERO; 57];
    let mut u = vec![ComplexVariance::ZERO; input.len()];
    let (alpha, beta, gamma) = (T::from_f64(0.7), T::from_f64(1.3), T::from_f64(-0.9));
    rotate(&mut expected, top, alpha, beta, gamma, &mut work).unwrap();
    rotate_u(&mut a, &sigma, top, alpha, beta, gamma, &mut u, &mut work).unwrap();
    for (x, y) in a.iter().zip(&expected) {
        assert_eq!(x.re.to_f64().to_bits(), y.re.to_f64().to_bits());
        assert_eq!(x.im.to_f64().to_bits(), y.im.to_f64().to_bits());
    }
    let mut direct = vec![ComplexVariance::<T>::ZERO; input.len()];
    for (j, s) in sigma.iter().enumerate() {
        if j % 2 == 1 && j / 2 <= top {
            continue;
        }
        let mut basis = vec![Complex::ZERO; input.len()];
        if j % 2 == 0 {
            basis[j / 2].re = *s;
        } else {
            basis[j / 2].im = *s;
        }
        rotate(&mut basis, top, alpha, beta, gamma, &mut work).unwrap();
        for (v, b) in direct.iter_mut().zip(basis) {
            v.re = v.re + b.re * b.re;
            v.im = v.im + b.im * b.im;
            v.covariance = v.covariance + b.re * b.im;
        }
    }
    let limit = 128.0 * T::EPSILON.to_f64();
    for (x, y) in u.iter().zip(direct) {
        assert!((x.re.to_f64() - y.re.to_f64()).abs() < limit);
        assert!((x.im.to_f64() - y.im.to_f64()).abs() < limit);
        assert!((x.covariance.to_f64() - y.covariance.to_f64()).abs() < limit);
    }
    rotate_u(
        &mut a,
        &[T::ZERO],
        top,
        alpha,
        beta,
        gamma,
        &mut u,
        &mut work,
    )
    .unwrap();
    assert!(
        u.iter()
            .all(|v| v.re == T::ZERO && v.im == T::ZERO && v.covariance == T::ZERO)
    );
}
#[cfg(test)]
fn power_uncertainty_checks<T: Float>() {
    use ricemath_sht::power_spectrum_u;
    let top = 3;
    let input = samples::<T>(top);
    let sigma: Vec<_> = (0..2 * input.len())
        .map(|i| T::from_f64(0.01 * (number(i) + 1.0)))
        .collect();
    let limit = 128.0 * T::EPSILON.to_f64();
    let (mut p, mut std, mut bias) = (
        vec![T::ZERO; top + 1],
        vec![T::ZERO; top + 1],
        vec![T::ZERO; top + 1],
    );
    let mut ordinary = p.clone();
    power_spectrum(&input, top, &mut ordinary).unwrap();
    power_spectrum_u(&input, &sigma, top, &mut p, &mut std, &mut bias).unwrap();
    for (l, ((p, ordinary), (std, bias))) in p
        .iter()
        .zip(&ordinary)
        .zip(std.iter().zip(&bias))
        .enumerate()
    {
        assert_eq!(p.to_f64().to_bits(), ordinary.to_f64().to_bits());
        let (mut variance, mut noise) = (0.0, 0.0);
        for m in 0..=l {
            let i = ricemath_sht::coefficient_index(top, l, m).unwrap();
            let weight = (if m == 0 { 1.0 } else { 2.0 }) / number(2 * l + 1);
            let sr = sigma[2 * i].to_f64();
            let si = if m == 0 {
                0.0
            } else {
                sigma[2 * i + 1].to_f64()
            };
            variance += (2.0 * weight * input[i].re.to_f64() * sr).powi(2)
                + (2.0 * weight * input[i].im.to_f64() * si).powi(2);
            noise += weight * (sr * sr + si * si);
        }
        assert!((std.to_f64() - variance.sqrt()).abs() < limit);
        assert!((bias.to_f64() - noise).abs() < limit);
    }
    power_spectrum_u(&input, &[T::ZERO], top, &mut p, &mut std, &mut bias).unwrap();
    assert!(std.iter().chain(&bias).all(|x| *x == T::ZERO));
}
#[test]
fn uncertainty_direct_sums_bits_and_zeros() {
    uncertainty_checks::<f64>();
    uncertainty_checks::<f32>();
    power_uncertainty_checks::<f64>();
    power_uncertainty_checks::<f32>();
}

#[cfg(test)]
fn named(result: Result<(), ricemath_sht::Error>, name: &str) {
    assert!(result.unwrap_err().to_string().starts_with(name));
}
#[test]
fn invalid_inputs_name_arguments_and_preserve_outputs() {
    use ricemath_sht::{ComplexVariance, power_spectrum_u, rotate_u};
    let mut a = [Complex::new(1.0_f64, 0.0)];
    let mut out = [17.0];
    let mut u = [ComplexVariance::ZERO];
    let mut bias = [17.0];
    let mut std = [17.0];
    let mut work = [0.0; 3];
    named(wigner_d(usize::MAX, 0.0, &mut out), "l");
    named(wigner_d(1, 0.0, &mut out), "out");
    named(wigner_d(0, f64::NAN, &mut out), "beta");
    named(rotate(&mut a, usize::MAX, 0.0, 0.0, 0.0, &mut work), "top");
    named(rotate(&mut a, 0, 0.0, 0.0, 0.0, &mut []), "scratch");
    named(
        rotate(&mut a, 0, f64::INFINITY, 0.0, 0.0, &mut work),
        "alpha",
    );
    named(rotate(&mut a, 0, 0.0, f64::NAN, 0.0, &mut work), "beta");
    named(
        rotate(&mut a, 0, 0.0, 0.0, f64::NEG_INFINITY, &mut work),
        "gamma",
    );
    named(rotate(&mut [], 0, 0.0, 0.0, 0.0, &mut work), "coefficients");
    for s in [
        vec![],
        vec![-1.0],
        vec![f64::NAN],
        vec![f64::INFINITY],
        vec![0.0; 3],
    ] {
        named(
            rotate_u(&mut a, &s, 0, 0.0, 0.0, 0.0, &mut u, &mut work),
            "std_dev",
        );
        named(
            power_spectrum_u(&a, &s, 0, &mut out, &mut std, &mut bias),
            "std_dev",
        );
    }
    named(
        rotate_u(&mut a, &[0.0], 0, 0.0, 0.0, 0.0, &mut [], &mut work),
        "uncertainty",
    );
    named(power_spectrum(&a, 0, &mut []), "out");
    named(
        power_spectrum_u(&a, &[0.0], 0, &mut out, &mut [], &mut bias),
        "uncertainty",
    );
    named(
        power_spectrum_u(&a, &[0.0], 0, &mut out, &mut std, &mut []),
        "noise_bias",
    );
    for bad in [
        Complex::new(f64::NAN, 0.0),
        Complex::new(0.0, 1.0),
        Complex::new(1.0, f64::INFINITY),
    ] {
        named(power_spectrum(&[bad], 0, &mut out), "coefficients");
    }
    assert_eq!(out, [17.0]);
    assert_eq!(a, [Complex::new(1.0, 0.0)]);
}

#[test]
fn fixed_seed_power_monte_carlo() {
    use ricemath_sht::power_spectrum_u;
    let top = 2;
    let a = samples::<f64>(top);
    let sigma = 0.02;
    let (mut p, mut u, mut bias) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    power_spectrum_u(&a, &[sigma], top, &mut p, &mut u, &mut bias).unwrap();
    let mut seed = 17_u32;
    let mut uniform = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (f64::from(seed) + 0.5) / (f64::from(u32::MAX) + 1.0)
    };
    let (mut sum, mut squares, mut centered) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    let trials = 50_000;
    for _ in 0..trials {
        let mut noisy = a.clone();
        let mut opposite = a.clone();
        for (i, (x, y)) in noisy.iter_mut().zip(&mut opposite).enumerate() {
            let radius = (-2.0 * uniform().ln()).sqrt() * sigma;
            let (s, c) = (core::f64::consts::TAU * uniform()).sin_cos();
            x.re += radius * c;
            y.re -= radius * c;
            if i > top {
                x.im += radius * s;
                y.im -= radius * s;
            }
        }
        let (mut q, mut r) = ([0.0; 3], [0.0; 3]);
        power_spectrum(&noisy, top, &mut q).unwrap();
        power_spectrum(&opposite, top, &mut r).unwrap();
        for l in 0..=top {
            let delta = q[l] - p[l];
            sum[l] += delta;
            squares[l] += delta * delta;
            centered[l] += q[l].midpoint(r[l]) - p[l];
        }
    }
    for l in 0..=top {
        let mean = sum[l] / number(trials);
        let variance = squares[l] / number(trials) - mean * mean;
        assert!((variance.sqrt() - u[l]).abs() < 6.0 * u[l] / (2.0 * number(trials)).sqrt());
        assert!((mean - bias[l]).abs() < 6.0 * u[l] / number(trials).sqrt());
        // Paired opposite noise cancels the first derivative and measures bias.
        assert!((centered[l] / number(trials) - bias[l]).abs() < 0.04 * bias[l]);
    }
}

#[test]
fn endpoint_angles_and_broadcast_deviations() {
    use ricemath_sht::{ComplexVariance, power_spectrum_u, rotate_u};
    let top = 2;
    let input = samples::<f64>(top);
    let mut work = [0.0; 31];
    for beta in [
        0.0,
        core::f64::consts::PI,
        -core::f64::consts::PI,
        1e-100,
        core::f64::consts::TAU,
    ] {
        let mut a = input.clone();
        rotate(&mut a, top, 0.0, beta, 0.0, &mut work).unwrap();
        rotate(&mut a, top, 0.0, -beta, 0.0, &mut work).unwrap();
        for (x, y) in a.iter().zip(&input) {
            assert!((x.re - y.re).abs() < 1e-13);
            assert!((x.im - y.im).abs() < 1e-13);
        }
    }
    let mut broadcast = input.clone();
    let mut repeated = input.clone();
    let mut u = vec![ComplexVariance::ZERO; input.len()];
    let mut v = u.clone();
    rotate_u(
        &mut broadcast,
        &[0.2],
        top,
        0.3,
        0.7,
        0.9,
        &mut u,
        &mut work,
    )
    .unwrap();
    rotate_u(
        &mut repeated,
        &[0.2; 12],
        top,
        0.3,
        0.7,
        0.9,
        &mut v,
        &mut work,
    )
    .unwrap();
    assert_eq!(broadcast, repeated);
    assert_eq!(u, v);
    let (mut p, mut s, mut b) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    let (mut q, mut t, mut c) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    power_spectrum_u(&input, &[0.2], top, &mut p, &mut s, &mut b).unwrap();
    power_spectrum_u(&input, &[0.2; 12], top, &mut q, &mut t, &mut c).unwrap();
    assert_eq!((p, s, b), (q, t, c));
}

#[test]
fn zero_deviation_at_large_finite_coefficient() {
    let (mut p, mut u, mut bias) = ([0.0_f64], [0.0], [0.0]);
    ricemath_sht::power_spectrum_u(
        &[Complex::new(f64::MAX, 0.0)],
        &[0.0],
        0,
        &mut p,
        &mut u,
        &mut bias,
    )
    .unwrap();
    assert_eq!(u, [0.0]);
    assert_eq!(bias, [0.0]);
}
