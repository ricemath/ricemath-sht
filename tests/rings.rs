//! Equiangular quadrature and transform tests.
#[cfg(test)]
mod common;

use ricemath_sht::{
    Complex, ComplexVariance, Error, Float, Grid, Rings, analysis, analysis_u, ring_weights,
    synthesis, synthesis_u,
};

#[cfg(test)]
fn families(n: usize) -> [Rings; 3] {
    [
        Rings::ClenshawCurtis(n),
        Rings::Fejer(n),
        Rings::DriscollHealy(n),
    ]
}

#[cfg(test)]
fn replay<T: Float>() {
    let mut seen = 0;
    for row in common::rows("ring_weights") {
        assert_eq!(row.error, "");
        let n = row.args[1].parse().unwrap();
        let rings = match row.args[0] {
            "clenshaw_curtis" => Rings::ClenshawCurtis(n),
            "fejer" => Rings::Fejer(n),
            "driscoll_healy" => Rings::DriscollHealy(n),
            _ => panic!("unknown ring fixture"),
        };
        let (mut z, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        ring_weights(rings, &mut z, &mut w).unwrap();
        let expected: Vec<f64> = common::list(row.value);
        assert_eq!(expected.len(), n);
        let scale: f64 = row.scale.parse().unwrap();
        for (got, want) in w.iter().zip(expected) {
            assert!((got.to_f64() - want).abs() < 64.0 * T::EPSILON.to_f64() * scale);
        }
        seen += 1;
    }
    assert_eq!(seen, 12);
}

#[test]
fn every_fixture_agrees_in_both_types() {
    replay::<f64>();
    replay::<f32>();
}

#[cfg(test)]
fn quadrature_properties<T: Float>() {
    for n in [2, 4, 5, 7, 10, 17, 32, 65] {
        for rings in families(n) {
            let (mut z, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]);
            ring_weights(rings, &mut z, &mut w).unwrap();
            assert!(z.windows(2).all(|p| p[0] > p[1]));
            assert!(w.iter().all(|x| x.is_finite() && *x >= T::ZERO));
            for (j, x) in z.iter().enumerate() {
                let j = f64::from(u32::try_from(j).unwrap());
                let nf = f64::from(u32::try_from(n).unwrap());
                let turn = match rings {
                    Rings::ClenshawCurtis(_) => j / (nf - 1.0),
                    Rings::Fejer(_) => (j + 0.5) / nf,
                    _ => j / nf,
                };
                assert!(
                    (x.to_f64() - (core::f64::consts::PI * turn).cos()).abs()
                        < 8.0 * T::EPSILON.to_f64()
                );
            }
            for degree in 0..n {
                let degree = i32::try_from(degree).unwrap();
                let got: f64 = z
                    .iter()
                    .zip(&w)
                    .map(|(x, w)| w.to_f64() * x.to_f64().powi(degree))
                    .sum();
                let want = if degree % 2 == 0 {
                    2.0 / f64::from(degree + 1)
                } else {
                    0.0
                };
                assert!(
                    (got - want).abs() < 64.0 * T::EPSILON.to_f64(),
                    "{rings:?}, degree {degree}: {got} != {want}"
                );
            }
        }
    }
}

#[test]
fn unlisted_sizes_integrate_polynomials_and_order_nodes() {
    quadrature_properties::<f64>();
    quadrature_properties::<f32>();
}

#[cfg(test)]
fn coefficients<T: Float>(top: usize) -> Vec<Complex<T>> {
    (0..(top + 1) * (top + 2) / 2)
        .map(|i| {
            let v = f64::from(u32::try_from(i + 1).unwrap());
            Complex::new(
                T::from_f64(v.sin() / v),
                if i <= top {
                    T::ZERO
                } else {
                    T::from_f64(v.cos() / v)
                },
            )
        })
        .collect()
}

#[cfg(test)]
fn round_trips<T: Float>() {
    for top in [0, 1, 3, 8, 15] {
        for extra in [0, 1] {
            let r = 2 * (top + 1) + extra;
            for rings in families(r) {
                let n = 2 * top + 1;
                let grid = Grid {
                    rings,
                    longitudes: n,
                };
                let input = coefficients::<T>(top);
                let mut output = vec![Complex::ZERO; input.len()];
                let mut map = vec![T::ZERO; r * n];
                let mut scratch = vec![T::ZERO; grid.scratch_len(top).unwrap()];
                synthesis(&input, top, grid, &mut map, &mut scratch).unwrap();
                analysis(&map, grid, top, &mut output, &mut scratch).unwrap();
                for (a, b) in input.iter().zip(output) {
                    assert!((a.re.to_f64() - b.re.to_f64()).abs() < 512.0 * T::EPSILON.to_f64());
                    assert!((a.im.to_f64() - b.im.to_f64()).abs() < 512.0 * T::EPSILON.to_f64());
                }
            }
        }
    }
}

#[test]
fn analysis_of_synthesis_recovers_each_grid() {
    round_trips::<f64>();
    round_trips::<f32>();
}

#[cfg(test)]
fn error_name<T>(result: Result<T, Error>) -> &'static str {
    match result.err() {
        Some(Error::InvalidInput { name, .. } | Error::Length { name, .. }) => name,
        _ => panic!("expected a named input error"),
    }
}

#[test]
fn ring_errors_name_arguments_and_preserve_buffers() {
    for rings in [
        Rings::ClenshawCurtis(0),
        Rings::ClenshawCurtis(1),
        Rings::Fejer(0),
        Rings::DriscollHealy(0),
        Rings::Fejer(65536),
        Rings::DriscollHealy(usize::MAX),
    ] {
        let (mut z, mut w) = ([7.0_f64; 2], [8.0; 2]);
        assert_eq!(error_name(ring_weights(rings, &mut z, &mut w)), "rings");
        assert_eq!(z, [7.0; 2]);
        assert_eq!(w, [8.0; 2]);
    }
    for rings in families(4) {
        assert_eq!(
            error_name(ring_weights(rings, &mut [0.0_f64; 3], &mut [0.0; 4])),
            "cosines"
        );
        assert_eq!(
            error_name(ring_weights(rings, &mut [0.0_f64; 4], &mut [0.0; 3])),
            "weights"
        );
        let grid = Grid {
            rings,
            longitudes: 3,
        };
        let a = coefficients::<f64>(1);
        let mut map = [0.0; 12];
        let mut scratch = vec![0.0; grid.scratch_len(1).unwrap()];
        assert_eq!(
            error_name(synthesis(&a, 1, grid, &mut [], &mut scratch)),
            "map"
        );
        assert_eq!(
            error_name(synthesis(&a, 1, grid, &mut map, &mut [])),
            "scratch"
        );
        assert_eq!(
            error_name(analysis(&map, grid, 1, &mut [], &mut scratch)),
            "coefficients"
        );
        map[0] = f64::NAN;
        assert_eq!(
            error_name(analysis(
                &map,
                grid,
                1,
                &mut [Complex::ZERO; 3],
                &mut scratch
            )),
            "map"
        );
    }
    for rings in families(3) {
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
}

#[cfg(test)]
fn close<T: Float>(got: T, want: T) {
    let want = want.to_f64();
    assert!(
        (got.to_f64() - want).abs() < 512.0 * T::EPSILON.to_f64() * (1.0 + want.abs()),
        "{got} != {want}"
    );
}

#[cfg(test)]
fn test_deviations<T: Float>(mode: usize, length: usize) -> Vec<T> {
    (0..if mode == 2 { length } else { 1 })
        .map(|j| {
            T::from_f64(if mode == 0 {
                0.0
            } else {
                f64::from(u32::try_from(j + 1).unwrap()) / 10.0
            })
        })
        .collect()
}

#[cfg(test)]
fn synthesis_variances<T: Float>(
    input: &[Complex<T>],
    grid: Grid,
    plain: &[T],
    std_dev: &[T],
    scratch: &mut [T],
) {
    let mut map = vec![T::ZERO; plain.len()];
    let mut u = map.clone();
    synthesis_u(input, std_dev, 2, grid, &mut map, &mut u, scratch).unwrap();
    assert!(
        map.iter()
            .zip(plain)
            .all(|(a, b)| a.to_f64().to_bits() == b.to_f64().to_bits())
    );
    let mut direct = vec![T::ZERO; map.len()];
    for k in 0..2 * input.len() {
        if k < 6 && k % 2 == 1 {
            continue;
        }
        let mut basis = vec![Complex::ZERO; input.len()];
        if k % 2 == 0 {
            basis[k / 2].re = T::ONE;
        } else {
            basis[k / 2].im = T::ONE;
        }
        let mut kernel = map.clone();
        synthesis(&basis, 2, grid, &mut kernel, scratch).unwrap();
        let s = std_dev[if std_dev.len() == 1 { 0 } else { k }];
        for (v, h) in direct.iter_mut().zip(kernel) {
            *v = *v + (s * h) * (s * h);
        }
    }
    for (got, want) in u.iter().zip(direct) {
        close(*got * *got, want);
        if std_dev.iter().all(|s| *s == T::ZERO) {
            assert_eq!(got.to_f64().to_bits(), 0.0_f64.to_bits());
        }
    }
}

#[cfg(test)]
fn analysis_variances<T: Float>(
    map: &[T],
    grid: Grid,
    plain: &[Complex<T>],
    std_dev: &[T],
    scratch: &mut [T],
) {
    let mut output = plain.to_vec();
    let mut variance = vec![ComplexVariance::ZERO; plain.len()];
    analysis_u(map, std_dev, grid, 2, &mut output, &mut variance, scratch).unwrap();
    assert!(
        output
            .iter()
            .zip(plain)
            .all(|(a, b)| a.re.to_f64().to_bits() == b.re.to_f64().to_bits()
                && a.im.to_f64().to_bits() == b.im.to_f64().to_bits())
    );
    let mut direct = vec![ComplexVariance::ZERO; plain.len()];
    for j in 0..map.len() {
        let mut basis = vec![T::ZERO; map.len()];
        basis[j] = T::ONE;
        let mut kernel = output.clone();
        analysis(&basis, grid, 2, &mut kernel, scratch).unwrap();
        let s = std_dev[if std_dev.len() == 1 { 0 } else { j }];
        for (v, h) in direct.iter_mut().zip(kernel) {
            v.re = v.re + (s * h.re) * (s * h.re);
            v.im = v.im + (s * h.im) * (s * h.im);
            v.covariance = v.covariance + s * s * h.re * h.im;
        }
    }
    for (got, want) in variance.iter().zip(direct) {
        close(got.re, want.re);
        close(got.im, want.im);
        close(got.covariance, want.covariance);
        if std_dev.iter().all(|s| *s == T::ZERO) {
            assert_eq!(*got, ComplexVariance::ZERO);
        }
    }
}

#[cfg(test)]
fn uncertainty_properties<T: Float>() {
    for r in [6, 7] {
        for rings in families(r) {
            for n in [5, 8] {
                let grid = Grid {
                    rings,
                    longitudes: n,
                };
                let input = coefficients::<T>(2);
                let mut scratch = vec![T::ZERO; grid.scratch_len(2).unwrap()];
                let mut map = vec![T::ZERO; r * n];
                synthesis(&input, 2, grid, &mut map, &mut scratch).unwrap();
                let mut plain = vec![Complex::ZERO; input.len()];
                analysis(&map, grid, 2, &mut plain, &mut scratch).unwrap();
                for mode in 0..3 {
                    let std_a = test_deviations(mode, 2 * input.len());
                    let std_map = test_deviations(mode, map.len());
                    synthesis_variances(&input, grid, &map, &std_a, &mut scratch);
                    analysis_variances(&map, grid, &plain, &std_map, &mut scratch);
                }
            }
        }
    }
}

#[test]
fn uncertainties_match_direct_squares_and_value_bits_on_each_grid() {
    uncertainty_properties::<f64>();
    uncertainty_properties::<f32>();
}

#[test]
fn invalid_deviations_name_std_dev_on_each_grid() {
    for rings in families(4) {
        let grid = Grid {
            rings,
            longitudes: 3,
        };
        let input = coefficients::<f64>(1);
        let mut map = [7.0; 12];
        let mut u = [8.0; 12];
        let mut output = [Complex::new(9.0, 0.0); 3];
        let mut variance = [ComplexVariance::ZERO; 3];
        let mut scratch = vec![0.0; grid.scratch_len(1).unwrap()];
        for std_dev in [
            vec![],
            vec![1.0; 2],
            vec![-1.0],
            vec![f64::NAN],
            vec![f64::INFINITY],
            vec![f64::NEG_INFINITY],
        ] {
            assert_eq!(
                error_name(synthesis_u(
                    &input,
                    &std_dev,
                    1,
                    grid,
                    &mut map,
                    &mut u,
                    &mut scratch
                )),
                "std_dev"
            );
            assert_eq!(
                error_name(analysis_u(
                    &map,
                    &std_dev,
                    grid,
                    1,
                    &mut output,
                    &mut variance,
                    &mut scratch
                )),
                "std_dev"
            );
            assert_eq!(map, [7.0; 12]);
            assert_eq!(u, [8.0; 12]);
            assert_eq!(output, [Complex::new(9.0, 0.0); 3]);
            assert_eq!(variance, [ComplexVariance::ZERO; 3]);
        }
    }
}

#[test]
fn minimum_rules_and_gauss_delegation() {
    for rings in [Rings::Fejer(1), Rings::DriscollHealy(1)] {
        let (mut z, mut w) = ([0.0_f64], [0.0]);
        ring_weights(rings, &mut z, &mut w).unwrap();
        assert_eq!(w, [2.0]);
        assert_eq!(
            z[0],
            if matches!(rings, Rings::Fejer(_)) {
                libm::cos(core::f64::consts::FRAC_PI_2)
            } else {
                1.0
            }
        );
    }
    for n in [1, 2, 5, 16] {
        let (mut z, mut w) = (vec![0.0_f64; n], vec![0.0; n]);
        let (mut expected_z, mut expected_w) = (z.clone(), w.clone());
        ricemath_sht::gauss_legendre_rings(&mut expected_z, &mut expected_w).unwrap();
        ring_weights(Rings::GaussLegendre(n), &mut z, &mut w).unwrap();
        assert_eq!(z, expected_z);
        assert_eq!(w, expected_w);
    }
    for rings in families(2) {
        let (mut z, mut w) = ([7.0_f64; 3], [8.0; 3]);
        assert_eq!(error_name(ring_weights(rings, &mut z, &mut w)), "cosines");
        assert_eq!(z, [7.0; 3]);
        assert_eq!(w, [8.0; 3]);
        assert_eq!(
            error_name(ring_weights(rings, &mut z[..2], &mut w)),
            "weights"
        );
        assert_eq!(z, [7.0; 3]);
        assert_eq!(w, [8.0; 3]);
    }
}
