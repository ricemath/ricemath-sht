//! Gauss-Legendre transform tests.
#[cfg(test)]
mod common;

use ricemath_sht::{Complex, Grid, Rings, analysis, synthesis, synthesis_at};

#[test]
fn constant_round_trip() {
    let grid = Grid {
        rings: Rings::GaussLegendre(1),
        longitudes: 1,
    };
    let mut map = [0.0_f64; 1];
    let mut scratch = vec![0.0; 128];
    let input = [Complex::new(2.0, 0.0)];
    synthesis(&input, 0, grid, &mut map, &mut scratch).unwrap();
    assert_eq!(map[0], synthesis_at(&input, 0, 0.0, 0.0).unwrap());
    let mut output = [Complex::ZERO];
    analysis(&map, grid, 0, &mut output, &mut scratch).unwrap();
    assert!((output[0].re - 2.0).abs() < 1e-14);
}

#[cfg(test)]
fn replay<T: ricemath_sht::Float>() {
    for row in common::rows("synthesis_at") {
        assert_eq!(row.error, "");
        let top = row.args[0].parse().unwrap();
        let phi = T::from_f64(row.args[1].parse().unwrap());
        let x = T::from_f64(row.args[2].parse().unwrap());
        let parts: Vec<f64> = common::list(row.args[3]);
        let a: Vec<_> = parts
            .chunks_exact(2)
            .map(|v| Complex::new(T::from_f64(v[0]), T::from_f64(v[1])))
            .collect();
        let got = synthesis_at(&a, top, phi, x).unwrap().to_f64();
        let expected: f64 = row.value.parse().unwrap();
        let scale: f64 = row.scale.parse().unwrap();
        assert!((got - expected).abs() < 256.0 * T::EPSILON.to_f64() * scale);
    }
}

#[test]
fn synthesis_at_replays_every_fixture_in_both_types() {
    replay::<f64>();
    replay::<f32>();
}

#[cfg(test)]
fn coefficients<T: ricemath_sht::Float>(top: usize) -> Vec<Complex<T>> {
    let mut seed = 12345_u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        T::from_f64(f64::from(seed) / f64::from(u32::MAX) - 0.5)
    };
    (0..(top + 1) * (top + 2) / 2)
        .map(|i| Complex::new(next(), if i <= top { T::ZERO } else { next() }))
        .collect()
}

#[cfg(test)]
fn round_trips<T: ricemath_sht::Float>() {
    for top in [0_usize, 1, 7, 64, 255] {
        for n in [2 * top + 1, (2 * top + 1).next_power_of_two()] {
            let grid = Grid {
                rings: Rings::GaussLegendre(top + 1),
                longitudes: n,
            };
            let input = coefficients::<T>(top);
            let mut map = vec![T::ZERO; (top + 1) * n];
            let mut scratch = vec![T::ZERO; grid.scratch_len(top).unwrap()];
            let mut output = vec![Complex::ZERO; input.len()];
            synthesis(&input, top, grid, &mut map, &mut scratch).unwrap();
            analysis(&map, grid, top, &mut output, &mut scratch).unwrap();
            let limit = 8192.0 * T::EPSILON.to_f64();
            for (a, b) in input.iter().zip(&output) {
                assert!(
                    (a.re.to_f64() - b.re.to_f64()).abs() < limit,
                    "top={top}, n={n}: {a:?} {b:?}"
                );
                assert!((a.im.to_f64() - b.im.to_f64()).abs() < limit);
            }
            if top <= 7 {
                let mut z = vec![T::ZERO; top + 1];
                let mut w = z.clone();
                ricemath_sht::gauss_legendre_rings(&mut z, &mut w).unwrap();
                for (r, x) in z.iter().enumerate() {
                    for j in 0..n {
                        let phi = T::from_f64(
                            core::f64::consts::TAU * f64::from(u32::try_from(j).unwrap())
                                / f64::from(u32::try_from(n).unwrap()),
                        );
                        let direct = synthesis_at(&input, top, phi, *x).unwrap();
                        assert!((map[r * n + j].to_f64() - direct.to_f64()).abs() < limit);
                    }
                }
            }
        }
    }
}

#[test]
fn analysis_of_synthesis_returns_coefficients() {
    round_trips::<f64>();
    round_trips::<f32>();
}

#[cfg(test)]
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-11 * (1.0 + b.abs()), "{a} != {b}");
}

#[test]
fn synthesis_uncertainties_match_direct_squares_and_bits() {
    use ricemath_sht::synthesis_u;
    for n in [5, 6, 8, 9] {
        let top = 2;
        let grid = Grid {
            rings: Rings::GaussLegendre(4),
            longitudes: n,
        };
        let a = coefficients::<f64>(top);
        let mut work = vec![0.0; grid.scratch_len(top).unwrap()];
        let mut map = vec![0.0; 4 * n];
        let mut u = map.clone();
        let mut values = map.clone();
        synthesis(&a, top, grid, &mut values, &mut work).unwrap();
        for std_dev in [
            vec![0.0],
            vec![0.3],
            (0..2 * a.len())
                .map(|j| f64::from(u32::try_from(j).unwrap()) / 10.0)
                .collect(),
        ] {
            synthesis_u(&a, &std_dev, top, grid, &mut map, &mut u, &mut work).unwrap();
            assert!(
                map.iter()
                    .zip(&values)
                    .all(|(a, b)| a.to_bits() == b.to_bits())
            );
            let mut variance = vec![0.0; map.len()];
            for k in 0..2 * a.len() {
                if k < 2 * (top + 1) && k % 2 == 1 {
                    continue;
                }
                let mut basis = vec![Complex::ZERO; a.len()];
                if k % 2 == 0 {
                    basis[k / 2].re = 1.0;
                } else {
                    basis[k / 2].im = 1.0;
                }
                let mut kernel = vec![0.0; map.len()];
                synthesis(&basis, top, grid, &mut kernel, &mut work).unwrap();
                let s = std_dev[if std_dev.len() == 1 { 0 } else { k }];
                for (v, h) in variance.iter_mut().zip(kernel) {
                    *v += (h * s).powi(2);
                }
            }
            for (u, v) in u.iter().zip(variance) {
                close(u * u, v);
            }
        }
    }
}

#[test]
fn analysis_uncertainties_match_direct_squares_and_bits() {
    use ricemath_sht::{ComplexVariance, analysis_u};
    for n in [5, 6, 8, 9] {
        let top = 2;
        let grid = Grid {
            rings: Rings::GaussLegendre(4),
            longitudes: n,
        };
        let a = coefficients::<f64>(top);
        let mut work = vec![0.0; grid.scratch_len(top).unwrap()];
        let mut map = vec![0.0; 4 * n];
        synthesis(&a, top, grid, &mut map, &mut work).unwrap();
        let mut output = vec![Complex::ZERO; a.len()];
        let mut plain = output.clone();
        let mut variances = vec![ComplexVariance::ZERO; a.len()];
        analysis(&map, grid, top, &mut plain, &mut work).unwrap();
        for std_dev in [
            vec![0.0],
            vec![0.4],
            (0..map.len())
                .map(|j| f64::from(u32::try_from(j).unwrap()) / 10.0)
                .collect(),
        ] {
            analysis_u(
                &map,
                &std_dev,
                grid,
                top,
                &mut output,
                &mut variances,
                &mut work,
            )
            .unwrap();
            assert!(
                output
                    .iter()
                    .zip(&plain)
                    .all(|(a, b)| a.re.to_bits() == b.re.to_bits()
                        && a.im.to_bits() == b.im.to_bits())
            );
            let mut direct = vec![ComplexVariance::ZERO; a.len()];
            for j in 0..map.len() {
                let mut basis = vec![0.0; map.len()];
                basis[j] = 1.0;
                let mut kernel = output.clone();
                analysis(&basis, grid, top, &mut kernel, &mut work).unwrap();
                let s = std_dev[if std_dev.len() == 1 { 0 } else { j }];
                for (v, h) in direct.iter_mut().zip(kernel) {
                    v.re += (s * h.re).powi(2);
                    v.im += (s * h.im).powi(2);
                    v.covariance += s * s * h.re * h.im;
                }
            }
            for (got, want) in variances.iter().zip(direct) {
                close(got.re, want.re);
                close(got.im, want.im);
                close(got.covariance, want.covariance);
            }
        }
    }
}

#[cfg(test)]
fn error_name<T>(result: Result<T, ricemath_sht::Error>) -> &'static str {
    match result {
        Err(
            ricemath_sht::Error::InvalidInput { name, .. }
            | ricemath_sht::Error::Length { name, .. },
        ) => name,
        other => {
            assert!(other.is_err());
            "other"
        }
    }
}

#[test]
fn invalid_inputs_name_arguments_without_panics() {
    use ricemath_sht::coefficient_index;
    let grid = Grid {
        rings: Rings::GaussLegendre(2),
        longitudes: 3,
    };
    let a = coefficients::<f64>(1);
    let mut map = [0.0; 6];
    let mut work = vec![0.0; grid.scratch_len(1).unwrap()];
    let mut output = [Complex::ZERO; 3];
    assert_eq!(error_name(coefficient_index(usize::MAX, 0, 0)), "top");
    assert_eq!(error_name(coefficient_index(1, 2, 0)), "l");
    assert_eq!(error_name(coefficient_index(1, 0, 1)), "m");
    assert_eq!(error_name(synthesis_at(&a, 1, f64::NAN, 0.0)), "longitude");
    assert_eq!(error_name(synthesis_at(&a, 1, 0.0, 2.0)), "cosine");
    assert_eq!(
        error_name(synthesis_at(&[], 1, 0.0_f64, 0.0)),
        "coefficients"
    );
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut bad_a = a.clone();
        bad_a[0].re = bad;
        assert_eq!(
            error_name(synthesis(&bad_a, 1, grid, &mut map, &mut work)),
            "coefficients"
        );
        let mut bad_map = map;
        bad_map[0] = bad;
        assert_eq!(
            error_name(analysis(&bad_map, grid, 1, &mut output, &mut work)),
            "map"
        );
    }
    let mut bad_a = a.clone();
    bad_a[0].im = 1.0;
    assert_eq!(
        error_name(synthesis(&bad_a, 1, grid, &mut map, &mut work)),
        "coefficients"
    );
}

#[test]
fn grid_and_buffer_errors_name_arguments() {
    let grid = Grid {
        rings: Rings::GaussLegendre(2),
        longitudes: 3,
    };
    let a = coefficients::<f64>(1);
    let mut map = [0.0; 6];
    let mut work = vec![0.0; grid.scratch_len(1).unwrap()];
    for rings in [
        Rings::GaussLegendre(0),
        Rings::GaussLegendre(1),
        Rings::GaussLegendre(usize::MAX),
        Rings::ClenshawCurtis(2),
        Rings::Fejer(2),
        Rings::DriscollHealy(2),
    ] {
        assert_eq!(
            error_name(
                Grid {
                    rings,
                    longitudes: 3
                }
                .scratch_len(1)
            ),
            "grid"
        );
    }
    for longitudes in [0, 2, usize::MAX] {
        assert_eq!(
            error_name(Grid { longitudes, ..grid }.scratch_len(1)),
            "grid"
        );
    }
    assert_eq!(
        error_name(synthesis(&a, 1, grid, &mut [], &mut work)),
        "map"
    );
    assert_eq!(
        error_name(synthesis(&a, 1, grid, &mut map, &mut [])),
        "scratch"
    );
    assert_eq!(
        error_name(analysis(&map, grid, 1, &mut [], &mut work)),
        "coefficients"
    );
}

#[test]
fn invalid_deviations_name_std_dev_and_preserve_outputs() {
    use ricemath_sht::{ComplexVariance, analysis_u, synthesis_u};
    let grid = Grid {
        rings: Rings::GaussLegendre(2),
        longitudes: 3,
    };
    let a = coefficients::<f64>(1);
    let mut map = [0.0; 6];
    let mut work = vec![0.0; grid.scratch_len(1).unwrap()];
    let mut output = [Complex::ZERO; 3];
    let mut u = map;
    let mut variance = [ComplexVariance::ZERO; 3];
    for s in [
        vec![],
        vec![1.0, 2.0],
        vec![-1.0],
        vec![f64::NAN],
        vec![f64::INFINITY],
    ] {
        assert_eq!(
            error_name(synthesis_u(&a, &s, 1, grid, &mut map, &mut u, &mut work)),
            "std_dev"
        );
        assert_eq!(
            error_name(analysis_u(
                &map,
                &s,
                grid,
                1,
                &mut output,
                &mut variance,
                &mut work
            )),
            "std_dev"
        );
    }
    assert_eq!(
        error_name(synthesis_u(
            &a,
            &[0.0],
            1,
            grid,
            &mut map,
            &mut [],
            &mut work
        )),
        "uncertainty"
    );
    assert_eq!(
        error_name(analysis_u(
            &map,
            &[0.0],
            grid,
            1,
            &mut output,
            &mut [],
            &mut work
        )),
        "variance"
    );
    assert_eq!(map, [0.0; 6]);
}

#[test]
fn f32_uncertainty_values_match_bits_and_zero_errors_stay_zero() {
    use ricemath_sht::{ComplexVariance, analysis_u, synthesis_u};
    let top = 7;
    let grid = Grid {
        rings: Rings::GaussLegendre(9),
        longitudes: 17,
    };
    let a = coefficients::<f32>(top);
    let mut map = vec![0.0; 9 * 17];
    let mut plain = map.clone();
    let mut u = map.clone();
    let mut scratch = vec![0.0; grid.scratch_len(top).unwrap()];
    synthesis(&a, top, grid, &mut plain, &mut scratch).unwrap();
    let mut out = vec![Complex::ZERO; a.len()];
    let mut expected = out.clone();
    let mut variance = vec![ComplexVariance::ZERO; a.len()];
    for deviation in [0.0, 0.25] {
        synthesis_u(&a, &[deviation], top, grid, &mut map, &mut u, &mut scratch).unwrap();
        assert!(
            map.iter()
                .zip(&plain)
                .all(|(a, b)| a.to_bits() == b.to_bits())
        );
        analysis(&map, grid, top, &mut expected, &mut scratch).unwrap();
        analysis_u(
            &map,
            &[deviation],
            grid,
            top,
            &mut out,
            &mut variance,
            &mut scratch,
        )
        .unwrap();
        assert!(
            out.iter()
                .zip(&expected)
                .all(|(a, b)| a.re.to_bits() == b.re.to_bits() && a.im.to_bits() == b.im.to_bits())
        );
        if deviation == 0.0 {
            assert!(u.iter().all(|v| *v == 0.0));
            assert!(variance.iter().all(|v| *v == ComplexVariance::ZERO));
        }
        assert!(
            variance
                .iter()
                .all(|v| v.re.is_finite() && v.im.is_finite() && v.covariance.is_finite())
        );
    }
}

#[test]
fn finite_extreme_longitudes_and_endpoint_cosines_do_not_overflow_angles() {
    let a = coefficients::<f64>(7);
    for phi in [f64::MAX, -f64::MAX, 0.0] {
        for x in [-1.0, 0.0, 1.0] {
            assert!(synthesis_at(&a, 7, phi, x).unwrap().is_finite());
        }
    }
    let a = coefficients::<f32>(7);
    assert!(synthesis_at(&a, 7, f32::MAX, 0.5).unwrap().is_finite());
}

#[test]
fn concentrated_sample_uncertainty_has_nonnegative_f32_variances() {
    use ricemath_sht::{ComplexVariance, analysis_u};
    for n in [5, 6, 7, 8, 9, 17, 31] {
        let grid = Grid {
            rings: Rings::GaussLegendre(3),
            longitudes: n,
        };
        let map = vec![0.0_f32; 3 * n];
        let mut std_dev = map.clone();
        std_dev[0] = 1.0;
        let mut a = [Complex::ZERO; 6];
        let mut v = [ComplexVariance::ZERO; 6];
        let mut scratch = vec![0.0; grid.scratch_len(2).unwrap()];
        analysis_u(&map, &std_dev, grid, 2, &mut a, &mut v, &mut scratch).unwrap();
        for variance in v {
            assert!(
                variance.re >= 0.0 && variance.im >= 0.0,
                "n={n}: {variance:?}"
            );
            assert!(variance.im < 1e-6);
            assert!(variance.covariance.abs() <= variance.re.sqrt() * variance.im.sqrt());
        }
    }
}

// Standalone release timing driver. This is not a gate test.
#[cfg(test)]
fn main() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_sht::{Complex, Grid, Rings, analysis, synthesis};
    use std::time::Instant;
    for top in [255_usize, 1023, 4095] {
        let grid = Grid {
            rings: Rings::GaussLegendre(top + 1),
            longitudes: 2 * top + 1,
        };
        let mut a = vec![Complex::new(0.125_f64, 0.0); (top + 1) * (top + 2) / 2];
        let mut map = vec![0.0; (top + 1) * grid.longitudes];
        let mut scratch = vec![0.0; grid.scratch_len(top)?];
        let start = Instant::now();
        synthesis(&a, top, grid, &mut map, &mut scratch)?;
        let synthesis_time = start.elapsed();
        let start = Instant::now();
        analysis(&map, grid, top, &mut a, &mut scratch)?;
        println!(
            "top={top}: synthesis={synthesis_time:?}, analysis={:?}",
            start.elapsed()
        );
    }
    Ok(())
}
