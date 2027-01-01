//! Regression evidence for the open independent verification statements.
use ricemath_sht::{
    Complex, ComplexVariance, Float, Grid, RefineBuffers, Rings, VectorBuffers, Wind, analysis,
    analysis_u, coefficient_index, divergence, equal_area_rings, laplacian, laplacian_u,
    legendre_value, power_spectrum, power_spectrum_u, rotate, rotate_u, spin_analysis,
    spin_analysis_refined, spin_analysis_u, spin_coefficient_index, spin_scratch_len,
    spin_synthesis, spin_synthesis_u, spin_value, synthesis, synthesis_u, vector_synthesis,
    vector_work_len, vertical_curl,
};

#[cfg(test)]
fn number(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

#[cfg(test)]
fn coefficients(count: usize) -> Vec<Complex<f64>> {
    (0..count)
        .map(|i| Complex::new(number(i + 1) / 17.0, 0.0))
        .collect()
}

#[cfg(test)]
fn error(a: &[Complex<f64>], b: &[Complex<f64>]) -> f64 {
    a.iter()
        .zip(b)
        .map(|(x, y)| (x.re - y.re).powi(2) + (x.im - y.im).powi(2))
        .sum::<f64>()
        .sqrt()
}

/// Given band-limited spin maps, refinement reduces the coefficient error.
#[test]
fn d4_18_spin_refinement_reduces_measured_error() {
    let (top, side) = (3, 4);
    for spin in -2_i32..=2 {
        let mut input = coefficients(16);
        for degree in 0..usize::try_from(spin.abs()).unwrap() {
            for m in -i32::try_from(degree).unwrap()..=i32::try_from(degree).unwrap() {
                input[spin_coefficient_index(top, degree, m).unwrap()] = Complex::ZERO;
            }
        }
        let mut scratch = vec![0.0; spin_scratch_len(top)];
        let mut map = vec![Complex::ZERO; 12 * side * side];
        spin_synthesis(spin, &input, top, side, &mut map, &mut scratch).unwrap();
        let mut out = vec![Complex::ZERO; input.len()];
        spin_analysis(spin, &map, side, top, &mut out, &mut scratch).unwrap();
        let mut last = error(&input, &out);
        assert!(last > 1e-8, "the quadrature error must be observable");
        let mut residual = map.clone();
        let mut delta = out.clone();
        for iterations in 0..=4 {
            spin_analysis_refined(
                spin,
                &map,
                side,
                top,
                iterations,
                &mut out,
                RefineBuffers {
                    residual: &mut residual,
                    delta: &mut delta,
                    scratch: &mut scratch,
                },
            )
            .unwrap();
            let next = error(&input, &out);
            // Roundoff allowance only; this is not an accuracy claim for arbitrary grids.
            assert!(
                next <= last + 128.0 * f64::EPSILON,
                "spin={spin}, iterations={iterations}: {next} > {last}"
            );
            last = next;
        }
        assert!(last < 1e-6, "spin={spin}: {last}");
    }
}

/// Given neighbouring spins, conjugation and the lowering derivative agree.
#[test]
fn d4_19_spin_conjugation_and_lowering() {
    for degree in [2, 4, 7] {
        for m in [-2_i32, 0, 1] {
            for spin in -1_i32..=2 {
                for theta in [0.7_f64, 1.4, 2.3] {
                    let value = spin_value(spin, m, degree, theta).unwrap();
                    let sign = if (spin + m) % 2 == 0 { 1.0 } else { -1.0 };
                    let conjugate = spin_value(-spin, -m, degree, theta).unwrap();
                    assert!((value - sign * conjugate).abs() < 128.0 * f64::EPSILON);
                    // Central differences have O(h^2) truncation and O(eps/h) rounding.
                    let h = 1e-5;
                    let derivative = (spin_value(spin, m, degree, theta + h).unwrap()
                        - spin_value(spin, m, degree, theta - h).unwrap())
                        / (2.0 * h);
                    let left = derivative
                        + (f64::from(m) + f64::from(spin) * theta.cos()) / theta.sin() * value;
                    let l = number(degree);
                    let s = f64::from(spin);
                    let right = ((l + s) * (l - s + 1.0)).sqrt()
                        * spin_value(spin - 1, m, degree, theta).unwrap();
                    assert!(
                        (left - right).abs() < 2e-8,
                        "{degree} {m} {spin}: {left} {right}"
                    );
                }
            }
        }
    }
}

/// Given a pure potential or solid rotation, the unwanted vector part is zero.
#[test]
fn d4_20_vector_gradient_curl_and_solid_rotation() {
    let (top, side, radius) = (3, 4, 1.5);
    let mut potential = coefficients(10);
    potential[0] = Complex::ZERO;
    let zero = vec![Complex::ZERO; 10];
    let mut work = vec![Complex::ZERO; vector_work_len(top, side)];
    let mut scratch = vec![0.0; spin_scratch_len(top)];
    let mut north = vec![0.0; 12 * side * side];
    let mut east = north.clone();
    let mut out = zero.clone();
    for curl_only in [false, true] {
        let (g, c) = if curl_only {
            (&zero, &potential)
        } else {
            (&potential, &zero)
        };
        vector_synthesis(
            g,
            c,
            top,
            radius,
            side,
            &mut north,
            &mut east,
            VectorBuffers::new(&mut work, &mut scratch),
        )
        .unwrap();
        let wind = Wind::new(&north, &east);
        if curl_only {
            divergence(
                wind,
                side,
                top,
                radius,
                4,
                &mut out,
                VectorBuffers::new(&mut work, &mut scratch),
            )
            .unwrap();
        } else {
            vertical_curl(
                wind,
                side,
                top,
                radius,
                4,
                &mut out,
                VectorBuffers::new(&mut work, &mut scratch),
            )
            .unwrap();
        }
        // Four residual corrections suppress equal-area quadrature leakage.
        assert!(error(&out, &zero) < 1e-6);
    }
    solid_rotation();
}

#[cfg(test)]
fn solid_rotation() {
    let (top, side, radius) = (3, 4, 1.5);
    let zero = vec![Complex::ZERO; 10];
    let mut work = vec![Complex::ZERO; vector_work_len(top, side)];
    let mut scratch = vec![0.0; spin_scratch_len(top)];
    let mut north = vec![0.0; 12 * side * side];
    let mut east = north.clone();
    let mut out = zero.clone();
    let omega = 0.7;
    let mut z = vec![0.0_f64; 3 * (4 * side - 1)];
    equal_area_rings(side, &mut z).unwrap();
    let mut pixel = 0;
    for (ring, entry) in z.chunks_exact(3).enumerate() {
        let cosine = entry[0];
        let near = (ring + 1).min(4 * side - ring - 1);
        let count = 4 * near.min(side);
        for _ in 0..count {
            north[pixel] = 0.0;
            east[pixel] = omega * radius * (1.0 - cosine * cosine).sqrt();
            pixel += 1;
        }
    }
    divergence(
        Wind::new(&north, &east),
        side,
        top,
        radius,
        4,
        &mut out,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    assert!(error(&out, &zero) < 1e-6);
    vertical_curl(
        Wind::new(&north, &east),
        side,
        top,
        radius,
        4,
        &mut out,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    let mut want = zero;
    want[coefficient_index(top, 1, 0).unwrap()].re =
        2.0 * omega * (4.0 * core::f64::consts::PI / 3.0).sqrt();
    assert!(error(&out, &want) < 1e-6, "{}", error(&out, &want));
}

/// Build the covariance by applying the plain linear map to each real basis vector.
#[cfg(test)]
fn direct_covariance(
    mut apply: impl FnMut(&[Complex<f64>]) -> Vec<Complex<f64>>,
    sigma: &[f64],
) -> Vec<ComplexVariance<f64>> {
    let mut basis = vec![Complex::ZERO; sigma.len() / 2];
    let mut out: Vec<ComplexVariance<f64>> = Vec::new();
    for (j, s) in sigma.iter().enumerate() {
        basis.fill(Complex::ZERO);
        if j % 2 == 0 {
            basis[j / 2].re = 1.0;
        } else {
            basis[j / 2].im = 1.0;
        }
        let response = apply(&basis);
        if out.is_empty() {
            out.resize(
                response.len(),
                ComplexVariance {
                    re: 0.0,
                    im: 0.0,
                    covariance: 0.0,
                },
            );
        }
        for (v, a) in out.iter_mut().zip(response) {
            v.re += (a.re * s).powi(2);
            v.im += (a.im * s).powi(2);
            v.covariance += a.re * a.im * s * s;
        }
    }
    out
}

#[cfg(test)]
fn covariance_close(got: &[ComplexVariance<f64>], want: &[ComplexVariance<f64>]) {
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        for (a, b) in [(g.re, w.re), (g.im, w.im), (g.covariance, w.covariance)] {
            // Small matrices accumulate at most 48 squared basis responses.
            assert!(
                (a - b).abs() <= 1024.0 * f64::EPSILON * (1.0 + b.abs()),
                "{a} != {b}"
            );
        }
    }
}

/// Given independent input errors, all six linear uncertainty maps match basis sums.
#[test]
fn d4_22_linear_uncertainty_matches_basis_sums() {
    scalar_uncertainties();
    coefficient_uncertainties();
    spin_uncertainties();
}

#[cfg(test)]
fn scalar_uncertainties() {
    let top = 1;
    let grid = Grid {
        rings: Rings::GaussLegendre(3),
        longitudes: 5,
    };
    let mut scratch = vec![0.0; grid.scratch_len(top).unwrap()];
    let input = coefficients(3);
    // Order-zero imaginary coefficients are constrained to zero.
    let sigma = [0.1, 0.0, 0.2, 0.0, 0.3, 0.4];
    let want = direct_covariance(
        |a| {
            let mut a = a.to_vec();
            a[0].im = 0.0;
            a[1].im = 0.0;
            let mut map = vec![0.0; 15];
            synthesis(&a, top, grid, &mut map, &mut scratch).unwrap();
            map.into_iter().map(|v| Complex::new(v, 0.0)).collect()
        },
        &sigma,
    );
    let (mut map, mut uncertainty) = (vec![0.0; 15], vec![0.0; 15]);
    synthesis_u(
        &input,
        &sigma,
        top,
        grid,
        &mut map,
        &mut uncertainty,
        &mut scratch,
    )
    .unwrap();
    let actual: Vec<_> = uncertainty
        .iter()
        .map(|s| ComplexVariance {
            re: s * s,
            im: 0.0,
            covariance: 0.0,
        })
        .collect();
    covariance_close(&actual, &want);
    let map_sigma: Vec<_> = (0..30)
        .map(|i| {
            if i % 2 == 0 {
                0.1 + number(i) / 100.0
            } else {
                0.0
            }
        })
        .collect();
    let want = direct_covariance(
        |a| {
            let values: Vec<_> = a.iter().map(|v| v.re).collect();
            let mut out = vec![Complex::ZERO; 3];
            analysis(&values, grid, top, &mut out, &mut scratch).unwrap();
            out
        },
        &map_sigma,
    );
    let mut out = input.clone();
    let mut variance = want.clone();
    let dev: Vec<_> = map_sigma.iter().step_by(2).copied().collect();
    analysis_u(&map, &dev, grid, top, &mut out, &mut variance, &mut scratch).unwrap();
    covariance_close(&variance, &want);
}

#[cfg(test)]
fn coefficient_uncertainties() {
    let top = 1;
    let input = coefficients(3);
    let sigma = [0.1, 0.0, 0.2, 0.0, 0.3, 0.4];
    let mut out = input.clone();
    let mut variance = vec![
        ComplexVariance {
            re: 0.0,
            im: 0.0,
            covariance: 0.0
        };
        3
    ];
    let mut rotation_work = vec![0.0; 13];
    let want = direct_covariance(
        |a| {
            let mut a = a.to_vec();
            a[0].im = 0.0;
            a[1].im = 0.0;
            rotate(&mut a, top, 0.3, 0.7, -0.2, &mut rotation_work).unwrap();
            a
        },
        &sigma,
    );
    out.clone_from(&input);
    rotate_u(
        &mut out,
        &sigma,
        top,
        0.3,
        0.7,
        -0.2,
        &mut variance,
        &mut rotation_work,
    )
    .unwrap();
    covariance_close(&variance, &want);
    let want = direct_covariance(
        |a| {
            let mut a = a.to_vec();
            a[0].im = 0.0;
            a[1].im = 0.0;
            laplacian(&mut a, top, 1.5).unwrap();
            a
        },
        &sigma,
    );
    out.clone_from(&input);
    laplacian_u(&mut out, &sigma, top, 1.5, &mut variance).unwrap();
    covariance_close(&variance, &want);
}

#[cfg(test)]
fn spin_uncertainties() {
    let (top, side) = (1, 1);
    let spin_input = coefficients(4);
    let spin_sigma: Vec<_> = (0..8).map(|i| 0.1 + number(i) / 20.0).collect();
    let mut work = vec![0.0; spin_scratch_len(top)];
    for spin in [-1, 0, 1] {
        let want = direct_covariance(
            |a| {
                let mut map = vec![Complex::ZERO; 12];
                spin_synthesis(spin, a, top, side, &mut map, &mut work).unwrap();
                map
            },
            &spin_sigma,
        );
        let mut map = vec![Complex::ZERO; 12];
        let mut variance = want.clone();
        spin_synthesis_u(
            spin,
            &spin_input,
            &spin_sigma,
            top,
            side,
            &mut map,
            &mut variance,
            &mut work,
        )
        .unwrap();
        covariance_close(&variance, &want);
        let dev: Vec<_> = (0..24).map(|i| 0.1 + number(i) / 100.0).collect();
        let want = direct_covariance(
            |a| {
                let mut out = vec![Complex::ZERO; 4];
                spin_analysis(spin, a, side, top, &mut out, &mut work).unwrap();
                out
            },
            &dev,
        );
        let mut out = spin_input.clone();
        let mut variance = want.clone();
        spin_analysis_u(
            spin,
            &map,
            &dev,
            side,
            top,
            &mut out,
            &mut variance,
            &mut work,
        )
        .unwrap();
        covariance_close(&variance, &want);
    }
}

/// Given doubled standard deviations, variances quadruple and remain positive semidefinite.
#[test]
fn d4_23_uncertainty_scaling_and_positive_semidefinite() {
    let input = coefficients(9);
    let mut work = vec![0.0; spin_scratch_len(2)];
    let mut map = vec![Complex::ZERO; 48];
    let mut base = vec![
        ComplexVariance {
            re: 0.0,
            im: 0.0,
            covariance: 0.0
        };
        48
    ];
    let mut scaled = base.clone();
    spin_synthesis_u(1, &input, &[0.125], 2, 2, &mut map, &mut base, &mut work).unwrap();
    spin_synthesis_u(1, &input, &[0.25], 2, 2, &mut map, &mut scaled, &mut work).unwrap();
    for (a, b) in base.iter().zip(scaled) {
        assert_eq!(b.re, 4.0 * a.re);
        assert_eq!(b.im, 4.0 * a.im);
        assert_eq!(b.covariance, 4.0 * a.covariance);
        assert!(a.re >= 0.0 && a.im >= 0.0);
        assert!(a.covariance * a.covariance <= a.re * a.im + 64.0 * f64::EPSILON);
    }
}

/// Given Gaussian errors, the measured power spread and bias match their sampling bounds.
#[test]
fn d4_24_power_uncertainty_fixed_seed_sampling_error() {
    let top = 2;
    let input = coefficients(6);
    let (mut power, mut uncertainty, mut bias) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    let sigma = 0.02;
    power_spectrum_u(
        &input,
        &[sigma],
        top,
        &mut power,
        &mut uncertainty,
        &mut bias,
    )
    .unwrap();
    let mut seed = 17_u32;
    let mut uniform = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (f64::from(seed) + 0.5) / (f64::from(u32::MAX) + 1.0)
    };
    let (mut sum, mut squares, mut paired) = ([0.0; 3], [0.0; 3], [0.0; 3]);
    let trials = 20_000;
    for _ in 0..trials {
        let mut plus = input.clone();
        let mut minus = input.clone();
        for (i, (a, b)) in plus.iter_mut().zip(&mut minus).enumerate() {
            let radius = (-2.0 * uniform().ln()).sqrt() * sigma;
            let (s, c) = (core::f64::consts::TAU * uniform()).sin_cos();
            a.re += radius * c;
            b.re -= radius * c;
            if i > top {
                a.im += radius * s;
                b.im -= radius * s;
            }
        }
        let (mut p, mut m) = ([0.0; 3], [0.0; 3]);
        power_spectrum(&plus, top, &mut p).unwrap();
        power_spectrum(&minus, top, &mut m).unwrap();
        for l in 0..=top {
            let d = p[l] - power[l];
            sum[l] += d;
            squares[l] += d * d;
            paired[l] += p[l].midpoint(m[l]) - power[l];
        }
    }
    for l in 0..=top {
        let mean = sum[l] / number(trials);
        let sd = (squares[l] / number(trials) - mean * mean).sqrt();
        // Six standard errors for the sample mean and the Gaussian sample deviation.
        assert!((mean - bias[l]).abs() < 6.0 * uncertainty[l] / number(trials).sqrt());
        assert!((sd - uncertainty[l]).abs() < 6.0 * uncertainty[l] / (2.0 * number(trials)).sqrt());
        // The paired estimate cancels linear noise. For weighted Gaussian squares,
        // Var(bias estimate) = 2 sigma^4 sum(weight^2) / trials.
        let weights_squared = (1.0 + 8.0 * number(l)) / number(2 * l + 1).powi(2);
        let bound = 6.0 * sigma * sigma * (2.0 * weights_squared / number(trials)).sqrt();
        assert!((paired[l] / number(trials) - bias[l]).abs() < bound);
        let want = sigma * sigma * (1.0 + 4.0 * number(l)) / number(2 * l + 1);
        assert!((bias[l] - want).abs() < 16.0 * f64::EPSILON * want);
    }
}

/// Given repeated calls, sampled scalar and spin functions keep their result bits.
#[test]
fn d4_25_repeatability_and_documented_f32_rounding() {
    for degree in [0, 1, 9, 64] {
        for x in [-0.75_f32, 0.0, 0.25, 1.0] {
            let a = legendre_value(0, degree, x).unwrap();
            let b = legendre_value(0, degree, x).unwrap();
            assert_eq!(a.to_bits(), b.to_bits());
            let wide = legendre_value(0, degree, f64::from(x)).unwrap();
            assert_eq!(a.to_bits(), f32::from_f64(wide).to_bits());
        }
    }
    for spin in -2..=2 {
        let a: f64 = spin_value(spin, 1, 5, 0.7).unwrap();
        let b: f64 = spin_value(spin, 1, 5, 0.7).unwrap();
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

#[cfg(test)]
fn replay_errors<T: Float>() {
    let mut count = 0;
    for line in include_str!("fixtures/errors.tsv").lines().skip(2) {
        let fields: Vec<_> = line.split('\t').collect();
        let args: Vec<_> = fields[1].split(';').collect();
        let outcome = match fields[0] {
            "legendre_value" => legendre_value(
                args[0].parse().unwrap(),
                args[1].parse().unwrap(),
                T::from_f64(args[2].parse().unwrap()),
            ),
            "spin_value" => spin_value(
                args[0].parse().unwrap(),
                args[1].parse().unwrap(),
                args[2].parse().unwrap(),
                T::from_f64(args[3].parse().unwrap()),
            ),
            name => panic!("missing error replay: {name}"),
        };
        let expected = fields[2].strip_prefix("InvalidInput:").unwrap();
        assert!(
            matches!(outcome, Err(ricemath_sht::Error::InvalidInput { name, .. }) if name == expected),
            "{line}: {outcome:?}"
        );
        count += 1;
    }
    assert_eq!(count, 6);
}

/// Given generated error rows, both precisions check the error kind and argument.
#[test]
fn d7_4_generated_error_rows_are_replayed_in_both_precisions() {
    replay_errors::<f64>();
    replay_errors::<f32>();
}
