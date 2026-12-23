//! All oracle fixtures replayed against direct Rust calls.
#[cfg(test)]
#[path = "support/mod.rs"]
mod support;
#[cfg(test)]
mod f64_replay {
    use super::support;
    use ricemath_sht_capi::f64_api::*;

    use ricemath_sht as rust;
    use ricemath_sht::{Complex, ComplexVariance, Polar};
    use ricemath_sht_capi::{Detail, Grid};
    use support::{bits, check, input, output};
    type Real = f64;

    #[cfg(test)]
    fn real(s: &str) -> Real {
        s.parse().unwrap()
    }
    #[cfg(test)]
    fn integer(s: &str) -> usize {
        s.parse().unwrap()
    }
    #[cfg(test)]
    fn list(s: &str) -> Vec<Real> {
        s.split(',').map(real).collect()
    }
    #[cfg(test)]
    fn complex(s: &str) -> Vec<Complex<Real>> {
        list(s)
            .chunks_exact(2)
            .map(|a| Complex::new(a[0], a[1]))
            .collect()
    }

    #[cfg(test)]
    fn replay_gauss_legendre_rings(args: &[&str], name: &str) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let is_gauss = name == "gauss_legendre_rings";
        let n = integer(args[usize::from(!is_gauss)]);
        let mut z = vec![0.0; n];
        let mut w = z.clone();
        let mut rz = z.clone();
        let mut rw = w.clone();
        let (status, expected) = if is_gauss {
            let a = GaussLegendreRingsArgs {
                cosines: output(&mut z),
                weights: output(&mut w),
            };
            // SAFETY: All buffers are live and disjoint.
            (
                unsafe { rm_sht_gauss_legendre_rings(a, d) },
                rust::gauss_legendre_rings(&mut rz, &mut rw),
            )
        } else {
            let kind = match args[0] {
                "clenshaw_curtis" => 1,
                "fejer" => 2,
                "driscoll_healy" => 3,
                _ => 0,
            };
            let rings = match kind {
                1 => rust::Rings::ClenshawCurtis(n),
                2 => rust::Rings::Fejer(n),
                3 => rust::Rings::DriscollHealy(n),
                _ => rust::Rings::GaussLegendre(n),
            };
            let a = RingWeightsArgs {
                rings: Grid {
                    kind,
                    count: n,
                    longitudes: 0,
                },
                cosines: output(&mut z),
                weights: output(&mut w),
            };
            // SAFETY: All buffers are live and disjoint.
            (
                unsafe { rm_sht_ring_weights(a, d) },
                rust::ring_weights(rings, &mut rz, &mut rw),
            )
        };
        check(status, &detail, &expected);
        bits(&z, &rz);
        bits(&w, &rw);
    }

    #[cfg(test)]
    fn replay_legendre_column(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let m = integer(args[0]);
        let mut values = vec![0.0; integer(args[1]) - m + 1];
        let mut direct = values.clone();
        let a = LegendreColumnArgs {
            m,
            cosine: real(args[2]),
            out: output(&mut values),
        };
        // SAFETY: The result buffer is live and disjoint.
        let status = unsafe { rm_sht_legendre_column(a, d) };
        check(
            status,
            &detail,
            &rust::legendre_column(m, real(args[2]), &mut direct),
        );
        bits(&values, &direct);
    }

    #[cfg(test)]
    fn replay_legendre_value(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;
        let mut out = [0.0];

        let a = LegendreValueArgs {
            m: integer(args[0]),
            degree: integer(args[1]),
            x: real(args[2]),
            out: output(&mut out),
        };
        let expected = rust::legendre_value(a.m, a.degree, a.x);
        // SAFETY: The result buffer is live and disjoint.
        let status = unsafe { rm_sht_legendre_value(a, d) };
        check(status, &detail, &expected);
        if let Ok(value) = expected {
            bits(&out, &[value]);
        }
    }

    #[cfg(test)]
    fn replay_spin_value(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;
        let mut out = [0.0];

        let a = SpinValueArgs {
            spin: args[0].parse().unwrap(),
            m: args[1].parse().unwrap(),
            degree: integer(args[2]),
            theta: real(args[3]),
            out: output(&mut out),
        };
        let expected = rust::spin_value(a.spin, a.m, a.degree, a.theta);
        // SAFETY: The result buffer is live and disjoint.
        let status = unsafe { rm_sht_spin_value(a, d) };
        check(status, &detail, &expected);
        if let Ok(value) = expected {
            bits(&out, &[value]);
        }
    }

    #[cfg(test)]
    fn replay_synthesis_at(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;
        let mut out = [0.0];

        let coefficients = complex(args[3]);
        let a = SynthesisAtArgs {
            coefficients: input(&coefficients),
            top: integer(args[0]),
            longitude: real(args[1]),
            cosine: real(args[2]),
            out: output(&mut out),
        };
        let expected = rust::synthesis_at(&coefficients, a.top, a.longitude, a.cosine);
        // SAFETY: All buffers are live and disjoint.
        let status = unsafe { rm_sht_synthesis_at(a, d) };
        check(status, &detail, &expected);
        if let Ok(value) = expected {
            bits(&out, &[value]);
        }
    }

    #[cfg(test)]
    fn replay_power_spectrum(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let coefficients = complex(args[1]);
        let top = integer(args[0]);
        let mut values = vec![0.0; top + 1];
        let mut direct = values.clone();
        let a = PowerSpectrumArgs {
            coefficients: input(&coefficients),
            top,
            out: output(&mut values),
        };
        // SAFETY: All buffers are live and disjoint.
        let status = unsafe { rm_sht_power_spectrum(a, d) };
        check(
            status,
            &detail,
            &rust::power_spectrum(&coefficients, top, &mut direct),
        );
        bits(&values, &direct);
    }

    #[cfg(test)]
    fn replay_wigner_d(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let l = integer(args[0]);
        let beta = real(args[1]);
        let mut values = vec![0.0; (2 * l + 1).pow(2)];
        let mut direct = values.clone();
        let a = WignerDArgs {
            l,
            beta,
            out: output(&mut values),
        };
        // SAFETY: The result buffer is live and disjoint.
        let status = unsafe { rm_sht_wigner_d(a, d) };
        check(status, &detail, &rust::wigner_d(l, beta, &mut direct));
        bits(&values, &direct);
    }

    #[cfg(test)]
    fn replay_rotate(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let top = integer(args[0]);
        let mut values = complex(args[4]);
        let mut direct = values.clone();
        let mut scratch = vec![0.0; (2 * top + 1).pow(2) + 2 * (top + 1)];
        let mut work = scratch.clone();
        let (alpha, beta, gamma) = (real(args[1]), real(args[2]), real(args[3]));
        let a = RotateArgs {
            coefficients: output(&mut values),
            top,
            alpha,
            beta,
            gamma,
            scratch: output(&mut scratch),
        };
        // SAFETY: All buffers are live and disjoint.
        let status = unsafe { rm_sht_rotate(a, d) };
        check(
            status,
            &detail,
            &rust::rotate(&mut direct, top, alpha, beta, gamma, &mut work),
        );
        bits(&values, &direct);
    }

    #[cfg(test)]
    fn replay_equal_area_rings(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let n_side = integer(args[0]);
        let mut values = vec![0.0; 3 * (4 * n_side - 1)];
        let mut direct = values.clone();
        let a = EqualAreaRingsArgs {
            n_side,
            out: output(&mut values),
        };
        // SAFETY: The result buffer is live and disjoint.
        let status = unsafe { rm_sht_equal_area_rings(a, d) };
        check(
            status,
            &detail,
            &rust::equal_area_rings(n_side, &mut direct),
        );
        bits(&values, &direct);
    }

    #[cfg(test)]
    fn replay_polar(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let value = Complex::new(real(args[0]), real(args[1]));
        let variance = ComplexVariance {
            re: real(args[2]),
            im: real(args[3]),
            covariance: real(args[4]),
        };
        let mut values = [Polar {
            amplitude: 0.0,
            amplitude_std_dev: 0.0,
            phase: 0.0,
            phase_std_dev: 0.0,
        }];
        let a = PolarArgs {
            value,
            variance,
            out: output(&mut values),
        };
        let expected = rust::polar(value, variance);
        // SAFETY: The result buffer is live and disjoint.
        let status = unsafe { rm_sht_polar(a, d) };
        check(status, &detail, &expected);
        if let Ok(value) = expected {
            bits(&values, &[value]);
        }
    }

    #[test]
    fn all_fixtures_match_rust_bits() {
        let text = include_str!("../../tests/fixtures/values.tsv");
        for line in text.lines().skip(2) {
            let row: Vec<_> = line.split('\t').collect();
            let args: Vec<_> = row[1].split(';').collect();
            match row[0] {
                "gauss_legendre_rings" | "ring_weights" => {
                    replay_gauss_legendre_rings(&args, row[0])
                }
                "legendre_column" => replay_legendre_column(&args),
                "legendre_value" => replay_legendre_value(&args),
                "spin_value" => replay_spin_value(&args),
                "synthesis_at" => replay_synthesis_at(&args),
                "power_spectrum" => replay_power_spectrum(&args),
                "wigner_d" => replay_wigner_d(&args),
                "rotate" => replay_rotate(&args),
                "equal_area_rings" => replay_equal_area_rings(&args),
                "polar" => replay_polar(&args),
                name => panic!("fixture family has no C replay: {name}"),
            }
        }
    }
}
#[cfg(test)]
mod f32_replay {
    use super::support;
    use ricemath_sht_capi::f32_api::*;

    use ricemath_sht as rust;
    use ricemath_sht::{Complex, ComplexVariance, Polar};
    use ricemath_sht_capi::{Detail, Grid};
    use support::{bits, check, input, output};
    type Real = f32;

    #[cfg(test)]
    fn real(s: &str) -> Real {
        s.parse().unwrap()
    }
    #[cfg(test)]
    fn integer(s: &str) -> usize {
        s.parse().unwrap()
    }
    #[cfg(test)]
    fn list(s: &str) -> Vec<Real> {
        s.split(',').map(real).collect()
    }
    #[cfg(test)]
    fn complex(s: &str) -> Vec<Complex<Real>> {
        list(s)
            .chunks_exact(2)
            .map(|a| Complex::new(a[0], a[1]))
            .collect()
    }

    #[cfg(test)]
    fn replay_gauss_legendre_rings(args: &[&str], name: &str) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let is_gauss = name == "gauss_legendre_rings";
        let n = integer(args[usize::from(!is_gauss)]);
        let mut z = vec![0.0; n];
        let mut w = z.clone();
        let mut rz = z.clone();
        let mut rw = w.clone();
        let (status, expected) = if is_gauss {
            let a = GaussLegendreRingsArgs {
                cosines: output(&mut z),
                weights: output(&mut w),
            };
            // SAFETY: All buffers are live and disjoint.
            (
                unsafe { rm_sht_gauss_legendre_rings_f32(a, d) },
                rust::gauss_legendre_rings(&mut rz, &mut rw),
            )
        } else {
            let kind = match args[0] {
                "clenshaw_curtis" => 1,
                "fejer" => 2,
                "driscoll_healy" => 3,
                _ => 0,
            };
            let rings = match kind {
                1 => rust::Rings::ClenshawCurtis(n),
                2 => rust::Rings::Fejer(n),
                3 => rust::Rings::DriscollHealy(n),
                _ => rust::Rings::GaussLegendre(n),
            };
            let a = RingWeightsArgs {
                rings: Grid {
                    kind,
                    count: n,
                    longitudes: 0,
                },
                cosines: output(&mut z),
                weights: output(&mut w),
            };
            // SAFETY: All buffers are live and disjoint.
            (
                unsafe { rm_sht_ring_weights_f32(a, d) },
                rust::ring_weights(rings, &mut rz, &mut rw),
            )
        };
        check(status, &detail, &expected);
        bits(&z, &rz);
        bits(&w, &rw);
    }

    #[cfg(test)]
    fn replay_legendre_column(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let m = integer(args[0]);
        let mut values = vec![0.0; integer(args[1]) - m + 1];
        let mut direct = values.clone();
        let a = LegendreColumnArgs {
            m,
            cosine: real(args[2]),
            out: output(&mut values),
        };
        // SAFETY: The result buffer is live and disjoint.
        let status = unsafe { rm_sht_legendre_column_f32(a, d) };
        check(
            status,
            &detail,
            &rust::legendre_column(m, real(args[2]), &mut direct),
        );
        bits(&values, &direct);
    }

    #[cfg(test)]
    fn replay_legendre_value(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;
        let mut out = [0.0];

        let a = LegendreValueArgs {
            m: integer(args[0]),
            degree: integer(args[1]),
            x: real(args[2]),
            out: output(&mut out),
        };
        let expected = rust::legendre_value(a.m, a.degree, a.x);
        // SAFETY: The result buffer is live and disjoint.
        let status = unsafe { rm_sht_legendre_value_f32(a, d) };
        check(status, &detail, &expected);
        if let Ok(value) = expected {
            bits(&out, &[value]);
        }
    }

    #[cfg(test)]
    fn replay_spin_value(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;
        let mut out = [0.0];

        let a = SpinValueArgs {
            spin: args[0].parse().unwrap(),
            m: args[1].parse().unwrap(),
            degree: integer(args[2]),
            theta: real(args[3]),
            out: output(&mut out),
        };
        let expected = rust::spin_value(a.spin, a.m, a.degree, a.theta);
        // SAFETY: The result buffer is live and disjoint.
        let status = unsafe { rm_sht_spin_value_f32(a, d) };
        check(status, &detail, &expected);
        if let Ok(value) = expected {
            bits(&out, &[value]);
        }
    }

    #[cfg(test)]
    fn replay_synthesis_at(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;
        let mut out = [0.0];

        let coefficients = complex(args[3]);
        let a = SynthesisAtArgs {
            coefficients: input(&coefficients),
            top: integer(args[0]),
            longitude: real(args[1]),
            cosine: real(args[2]),
            out: output(&mut out),
        };
        let expected = rust::synthesis_at(&coefficients, a.top, a.longitude, a.cosine);
        // SAFETY: All buffers are live and disjoint.
        let status = unsafe { rm_sht_synthesis_at_f32(a, d) };
        check(status, &detail, &expected);
        if let Ok(value) = expected {
            bits(&out, &[value]);
        }
    }

    #[cfg(test)]
    fn replay_power_spectrum(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let coefficients = complex(args[1]);
        let top = integer(args[0]);
        let mut values = vec![0.0; top + 1];
        let mut direct = values.clone();
        let a = PowerSpectrumArgs {
            coefficients: input(&coefficients),
            top,
            out: output(&mut values),
        };
        // SAFETY: All buffers are live and disjoint.
        let status = unsafe { rm_sht_power_spectrum_f32(a, d) };
        check(
            status,
            &detail,
            &rust::power_spectrum(&coefficients, top, &mut direct),
        );
        bits(&values, &direct);
    }

    #[cfg(test)]
    fn replay_wigner_d(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let l = integer(args[0]);
        let beta = real(args[1]);
        let mut values = vec![0.0; (2 * l + 1).pow(2)];
        let mut direct = values.clone();
        let a = WignerDArgs {
            l,
            beta,
            out: output(&mut values),
        };
        // SAFETY: The result buffer is live and disjoint.
        let status = unsafe { rm_sht_wigner_d_f32(a, d) };
        check(status, &detail, &rust::wigner_d(l, beta, &mut direct));
        bits(&values, &direct);
    }

    #[cfg(test)]
    fn replay_rotate(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let top = integer(args[0]);
        let mut values = complex(args[4]);
        let mut direct = values.clone();
        let mut scratch = vec![0.0; (2 * top + 1).pow(2) + 2 * (top + 1)];
        let mut work = scratch.clone();
        let (alpha, beta, gamma) = (real(args[1]), real(args[2]), real(args[3]));
        let a = RotateArgs {
            coefficients: output(&mut values),
            top,
            alpha,
            beta,
            gamma,
            scratch: output(&mut scratch),
        };
        // SAFETY: All buffers are live and disjoint.
        let status = unsafe { rm_sht_rotate_f32(a, d) };
        check(
            status,
            &detail,
            &rust::rotate(&mut direct, top, alpha, beta, gamma, &mut work),
        );
        bits(&values, &direct);
    }

    #[cfg(test)]
    fn replay_equal_area_rings(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let n_side = integer(args[0]);
        let mut values = vec![0.0; 3 * (4 * n_side - 1)];
        let mut direct = values.clone();
        let a = EqualAreaRingsArgs {
            n_side,
            out: output(&mut values),
        };
        // SAFETY: The result buffer is live and disjoint.
        let status = unsafe { rm_sht_equal_area_rings_f32(a, d) };
        check(
            status,
            &detail,
            &rust::equal_area_rings(n_side, &mut direct),
        );
        bits(&values, &direct);
    }

    #[cfg(test)]
    fn replay_polar(args: &[&str]) {
        let mut detail = Detail::default();
        let d = &raw mut detail;

        let value = Complex::new(real(args[0]), real(args[1]));
        let variance = ComplexVariance {
            re: real(args[2]),
            im: real(args[3]),
            covariance: real(args[4]),
        };
        let mut values = [Polar {
            amplitude: 0.0,
            amplitude_std_dev: 0.0,
            phase: 0.0,
            phase_std_dev: 0.0,
        }];
        let a = PolarArgs {
            value,
            variance,
            out: output(&mut values),
        };
        let expected = rust::polar(value, variance);
        // SAFETY: The result buffer is live and disjoint.
        let status = unsafe { rm_sht_polar_f32(a, d) };
        check(status, &detail, &expected);
        if let Ok(value) = expected {
            bits(&values, &[value]);
        }
    }

    #[test]
    fn all_fixtures_match_rust_bits() {
        let text = include_str!("../../tests/fixtures/values.tsv");
        for line in text.lines().skip(2) {
            let row: Vec<_> = line.split('\t').collect();
            let args: Vec<_> = row[1].split(';').collect();
            match row[0] {
                "gauss_legendre_rings" | "ring_weights" => {
                    replay_gauss_legendre_rings(&args, row[0])
                }
                "legendre_column" => replay_legendre_column(&args),
                "legendre_value" => replay_legendre_value(&args),
                "spin_value" => replay_spin_value(&args),
                "synthesis_at" => replay_synthesis_at(&args),
                "power_spectrum" => replay_power_spectrum(&args),
                "wigner_d" => replay_wigner_d(&args),
                "rotate" => replay_rotate(&args),
                "equal_area_rings" => replay_equal_area_rings(&args),
                "polar" => replay_polar(&args),
                name => panic!("fixture family has no C replay: {name}"),
            }
        }
    }
}
