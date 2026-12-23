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
