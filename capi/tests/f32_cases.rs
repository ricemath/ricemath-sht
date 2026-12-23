//! All export comparisons with direct Rust calls.
#[cfg(test)]
#[path = "support/mod.rs"]
mod support;
use ricemath_sht::{Complex, ComplexVariance, Polar};
use ricemath_sht_capi::{Detail, Grid, f32_api::*};
use support::{bits, check, input, output};
#[test]
fn gauss_legendre_rings_matches_rust() {
    let mut cosines = [0.5_f32; 2];
    let mut rust_cosines = cosines;
    let mut weights = [0.5_f32; 2];
    let mut rust_weights = weights;
    let expected = ricemath_sht::gauss_legendre_rings(&mut rust_cosines, &mut rust_weights);
    let mut detail = Detail::default();
    let args = GaussLegendreRingsArgs {
        cosines: output(&mut cosines),
        weights: output(&mut weights),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_gauss_legendre_rings_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&cosines, &rust_cosines);
    bits(&weights, &rust_weights);
}
#[test]
fn legendre_column_matches_rust() {
    let m = 0;
    let cosine = 0.3_f32;
    let mut out = [0.5_f32; 3];
    let mut rust_out = out;
    let expected = ricemath_sht::legendre_column(m, cosine, &mut rust_out);
    let mut detail = Detail::default();
    let args = LegendreColumnArgs {
        m,
        cosine,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_legendre_column_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&out, &rust_out);
}
#[test]
fn legendre_value_matches_rust() {
    let m = 0;
    let degree = 2;
    let x = 0.3_f32;
    let mut out = [0.5_f32; 1];
    let mut rust_out = out;
    let expected = ricemath_sht::legendre_value(m, degree, x);
    let mut detail = Detail::default();
    let args = LegendreValueArgs {
        m,
        degree,
        x,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_legendre_value_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    if let Ok(value) = expected {
        rust_out[0] = value;
    }
    bits(&out, &rust_out);
}
#[test]
fn ring_weights_matches_rust() {
    let rings = Grid {
        kind: 0,
        count: 2,
        longitudes: 3,
    };
    let mut cosines = [0.5_f32; 2];
    let mut rust_cosines = cosines;
    let mut weights = [0.5_f32; 2];
    let mut rust_weights = weights;
    let expected = ricemath_sht::ring_weights(
        ricemath_sht::Grid {
            rings: ricemath_sht::Rings::GaussLegendre(2),
            longitudes: 3,
        }
        .rings,
        &mut rust_cosines,
        &mut rust_weights,
    );
    let mut detail = Detail::default();
    let args = RingWeightsArgs {
        rings,
        cosines: output(&mut cosines),
        weights: output(&mut weights),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_ring_weights_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&cosines, &rust_cosines);
    bits(&weights, &rust_weights);
}
#[test]
fn coefficient_index_matches_rust() {
    let top = 1;
    let l = 1;
    let m = 0;
    let mut out = [0_usize; 1];
    let mut rust_out = out;
    let expected = ricemath_sht::coefficient_index(top, l, m);
    let mut detail = Detail::default();
    let args = CoefficientIndexArgs {
        top,
        l,
        m,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_coefficient_index_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    if let Ok(value) = expected {
        rust_out[0] = value;
    }
    bits(&out, &rust_out);
}
#[test]
fn synthesis_at_matches_rust() {
    let coefficients = [Complex::<f32>::new(0.5, 0.0); 3];
    let rust_coefficients = coefficients;
    let top = 1;
    let longitude = 0.3_f32;
    let cosine = 0.3_f32;
    let mut out = [0.5_f32; 1];
    let mut rust_out = out;
    let expected = ricemath_sht::synthesis_at(&rust_coefficients, top, longitude, cosine);
    let mut detail = Detail::default();
    let args = SynthesisAtArgs {
        coefficients: input(&coefficients),
        top,
        longitude,
        cosine,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_synthesis_at_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    if let Ok(value) = expected {
        rust_out[0] = value;
    }
    bits(&coefficients, &rust_coefficients);
    bits(&out, &rust_out);
}
#[test]
fn synthesis_matches_rust() {
    let coefficients = [Complex::<f32>::new(0.5, 0.0); 3];
    let rust_coefficients = coefficients;
    let top = 1;
    let grid = Grid {
        kind: 0,
        count: 2,
        longitudes: 3,
    };
    let mut map = [0.5_f32; 6];
    let mut rust_map = map;
    let mut scratch = [0.5_f32; 64];
    let mut rust_scratch = scratch;
    let expected = ricemath_sht::synthesis(
        &rust_coefficients,
        top,
        ricemath_sht::Grid {
            rings: ricemath_sht::Rings::GaussLegendre(2),
            longitudes: 3,
        },
        &mut rust_map,
        &mut rust_scratch,
    );
    let mut detail = Detail::default();
    let args = SynthesisArgs {
        coefficients: input(&coefficients),
        top,
        grid,
        map: output(&mut map),
        scratch: output(&mut scratch),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_synthesis_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&coefficients, &rust_coefficients);
    bits(&map, &rust_map);
    bits(&scratch, &rust_scratch);
}
#[test]
fn analysis_matches_rust() {
    let map = [0.5_f32; 6];
    let rust_map = map;
    let grid = Grid {
        kind: 0,
        count: 2,
        longitudes: 3,
    };
    let top = 1;
    let mut coefficients = [Complex::<f32>::new(0.5, 0.0); 3];
    let mut rust_coefficients = coefficients;
    let mut scratch = [0.5_f32; 64];
    let mut rust_scratch = scratch;
    let expected = ricemath_sht::analysis(
        &rust_map,
        ricemath_sht::Grid {
            rings: ricemath_sht::Rings::GaussLegendre(2),
            longitudes: 3,
        },
        top,
        &mut rust_coefficients,
        &mut rust_scratch,
    );
    let mut detail = Detail::default();
    let args = AnalysisArgs {
        map: input(&map),
        grid,
        top,
        coefficients: output(&mut coefficients),
        scratch: output(&mut scratch),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_analysis_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&map, &rust_map);
    bits(&coefficients, &rust_coefficients);
    bits(&scratch, &rust_scratch);
}
#[test]
fn synthesis_u_matches_rust() {
    for sigma in [0.0, 0.25, -1.0, f32::NAN, f32::INFINITY] {
        let coefficients = [Complex::<f32>::new(0.5, 0.0); 3];
        let rust_coefficients = coefficients;
        let std_dev = [sigma; 1];
        let rust_std_dev = std_dev;
        let top = 1;
        let grid = Grid {
            kind: 0,
            count: 2,
            longitudes: 3,
        };
        let mut map = [0.5_f32; 6];
        let mut rust_map = map;
        let mut uncertainty = [0.5_f32; 6];
        let mut rust_uncertainty = uncertainty;
        let mut scratch = [0.5_f32; 64];
        let mut rust_scratch = scratch;
        let expected = ricemath_sht::synthesis_u(
            &rust_coefficients,
            &rust_std_dev,
            top,
            ricemath_sht::Grid {
                rings: ricemath_sht::Rings::GaussLegendre(2),
                longitudes: 3,
            },
            &mut rust_map,
            &mut rust_uncertainty,
            &mut rust_scratch,
        );
        let mut detail = Detail::default();
        let args = SynthesisUArgs {
            coefficients: input(&coefficients),
            std_dev: input(&std_dev),
            top,
            grid,
            map: output(&mut map),
            uncertainty: output(&mut uncertainty),
            scratch: output(&mut scratch),
        };
        // SAFETY: All buffers are initialized, live, and disjoint.
        let status = unsafe { rm_sht_synthesis_u_f32(args, &raw mut detail) };
        check(status, &detail, &expected);
        bits(&coefficients, &rust_coefficients);
        bits(&std_dev, &rust_std_dev);
        bits(&map, &rust_map);
        bits(&uncertainty, &rust_uncertainty);
        bits(&scratch, &rust_scratch);
    }
}
#[test]
fn analysis_u_matches_rust() {
    for sigma in [0.0, 0.25, -1.0, f32::NAN, f32::INFINITY] {
        let map = [0.5_f32; 6];
        let rust_map = map;
        let std_dev = [sigma; 1];
        let rust_std_dev = std_dev;
        let grid = Grid {
            kind: 0,
            count: 2,
            longitudes: 3,
        };
        let top = 1;
        let mut coefficients = [Complex::<f32>::new(0.5, 0.0); 3];
        let mut rust_coefficients = coefficients;
        let mut variance = [ComplexVariance::<f32>::ZERO; 3];
        let mut rust_variance = variance;
        let mut scratch = [0.5_f32; 64];
        let mut rust_scratch = scratch;
        let expected = ricemath_sht::analysis_u(
            &rust_map,
            &rust_std_dev,
            ricemath_sht::Grid {
                rings: ricemath_sht::Rings::GaussLegendre(2),
                longitudes: 3,
            },
            top,
            &mut rust_coefficients,
            &mut rust_variance,
            &mut rust_scratch,
        );
        let mut detail = Detail::default();
        let args = AnalysisUArgs {
            map: input(&map),
            std_dev: input(&std_dev),
            grid,
            top,
            coefficients: output(&mut coefficients),
            variance: output(&mut variance),
            scratch: output(&mut scratch),
        };
        // SAFETY: All buffers are initialized, live, and disjoint.
        let status = unsafe { rm_sht_analysis_u_f32(args, &raw mut detail) };
        check(status, &detail, &expected);
        bits(&map, &rust_map);
        bits(&std_dev, &rust_std_dev);
        bits(&coefficients, &rust_coefficients);
        bits(&variance, &rust_variance);
        bits(&scratch, &rust_scratch);
    }
}
#[test]
fn wigner_d_matches_rust() {
    let l = 1;
    let beta = 0.3_f32;
    let mut out = [0.5_f32; 9];
    let mut rust_out = out;
    let expected = ricemath_sht::wigner_d(l, beta, &mut rust_out);
    let mut detail = Detail::default();
    let args = WignerDArgs {
        l,
        beta,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_wigner_d_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&out, &rust_out);
}
#[test]
fn rotate_matches_rust() {
    let mut coefficients = [Complex::<f32>::new(0.5, 0.0); 3];
    let mut rust_coefficients = coefficients;
    let top = 1;
    let alpha = 0.3_f32;
    let beta = 0.3_f32;
    let gamma = 0.3_f32;
    let mut scratch = [0.5_f32; 64];
    let mut rust_scratch = scratch;
    let expected = ricemath_sht::rotate(
        &mut rust_coefficients,
        top,
        alpha,
        beta,
        gamma,
        &mut rust_scratch,
    );
    let mut detail = Detail::default();
    let args = RotateArgs {
        coefficients: output(&mut coefficients),
        top,
        alpha,
        beta,
        gamma,
        scratch: output(&mut scratch),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_rotate_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&coefficients, &rust_coefficients);
    bits(&scratch, &rust_scratch);
}
#[test]
fn rotate_u_matches_rust() {
    for sigma in [0.0, 0.25, -1.0, f32::NAN, f32::INFINITY] {
        let mut coefficients = [Complex::<f32>::new(0.5, 0.0); 3];
        let mut rust_coefficients = coefficients;
        let std_dev = [sigma; 1];
        let rust_std_dev = std_dev;
        let top = 1;
        let alpha = 0.3_f32;
        let beta = 0.3_f32;
        let gamma = 0.3_f32;
        let mut uncertainty = [ComplexVariance::<f32>::ZERO; 3];
        let mut rust_uncertainty = uncertainty;
        let mut scratch = [0.5_f32; 64];
        let mut rust_scratch = scratch;
        let expected = ricemath_sht::rotate_u(
            &mut rust_coefficients,
            &rust_std_dev,
            top,
            alpha,
            beta,
            gamma,
            &mut rust_uncertainty,
            &mut rust_scratch,
        );
        let mut detail = Detail::default();
        let args = RotateUArgs {
            coefficients: output(&mut coefficients),
            std_dev: input(&std_dev),
            top,
            alpha,
            beta,
            gamma,
            uncertainty: output(&mut uncertainty),
            scratch: output(&mut scratch),
        };
        // SAFETY: All buffers are initialized, live, and disjoint.
        let status = unsafe { rm_sht_rotate_u_f32(args, &raw mut detail) };
        check(status, &detail, &expected);
        bits(&coefficients, &rust_coefficients);
        bits(&std_dev, &rust_std_dev);
        bits(&uncertainty, &rust_uncertainty);
        bits(&scratch, &rust_scratch);
    }
}
#[test]
fn power_spectrum_matches_rust() {
    let coefficients = [Complex::<f32>::new(0.5, 0.0); 3];
    let rust_coefficients = coefficients;
    let top = 1;
    let mut out = [0.5_f32; 2];
    let mut rust_out = out;
    let expected = ricemath_sht::power_spectrum(&rust_coefficients, top, &mut rust_out);
    let mut detail = Detail::default();
    let args = PowerSpectrumArgs {
        coefficients: input(&coefficients),
        top,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_power_spectrum_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&coefficients, &rust_coefficients);
    bits(&out, &rust_out);
}
#[test]
fn power_spectrum_u_matches_rust() {
    for sigma in [0.0, 0.25, -1.0, f32::NAN, f32::INFINITY] {
        let coefficients = [Complex::<f32>::new(0.5, 0.0); 3];
        let rust_coefficients = coefficients;
        let std_dev = [sigma; 1];
        let rust_std_dev = std_dev;
        let top = 1;
        let mut out = [0.5_f32; 2];
        let mut rust_out = out;
        let mut uncertainty = [0.5_f32; 2];
        let mut rust_uncertainty = uncertainty;
        let mut noise_bias = [0.5_f32; 2];
        let mut rust_noise_bias = noise_bias;
        let expected = ricemath_sht::power_spectrum_u(
            &rust_coefficients,
            &rust_std_dev,
            top,
            &mut rust_out,
            &mut rust_uncertainty,
            &mut rust_noise_bias,
        );
        let mut detail = Detail::default();
        let args = PowerSpectrumUArgs {
            coefficients: input(&coefficients),
            std_dev: input(&std_dev),
            top,
            out: output(&mut out),
            uncertainty: output(&mut uncertainty),
            noise_bias: output(&mut noise_bias),
        };
        // SAFETY: All buffers are initialized, live, and disjoint.
        let status = unsafe { rm_sht_power_spectrum_u_f32(args, &raw mut detail) };
        check(status, &detail, &expected);
        bits(&coefficients, &rust_coefficients);
        bits(&std_dev, &rust_std_dev);
        bits(&out, &rust_out);
        bits(&uncertainty, &rust_uncertainty);
        bits(&noise_bias, &rust_noise_bias);
    }
}
#[test]
fn spin_column_matches_rust() {
    let spin = 0;
    let m = 0;
    let theta = 0.3_f32;
    let mut out = [0.5_f32; 3];
    let mut rust_out = out;
    let expected = ricemath_sht::spin_column(spin, m, theta, &mut rust_out);
    let mut detail = Detail::default();
    let args = SpinColumnArgs {
        spin,
        m,
        theta,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_spin_column_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&out, &rust_out);
}
#[test]
fn spin_value_matches_rust() {
    let spin = 0;
    let m = 0;
    let degree = 2;
    let theta = 0.3_f32;
    let mut out = [0.5_f32; 1];
    let mut rust_out = out;
    let expected = ricemath_sht::spin_value(spin, m, degree, theta);
    let mut detail = Detail::default();
    let args = SpinValueArgs {
        spin,
        m,
        degree,
        theta,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_spin_value_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    if let Ok(value) = expected {
        rust_out[0] = value;
    }
    bits(&out, &rust_out);
}
#[test]
fn equal_area_rings_matches_rust() {
    let n_side = 1;
    let mut out = [0.5_f32; 9];
    let mut rust_out = out;
    let expected = ricemath_sht::equal_area_rings(n_side, &mut rust_out);
    let mut detail = Detail::default();
    let args = EqualAreaRingsArgs {
        n_side,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_equal_area_rings_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&out, &rust_out);
}
#[test]
fn spin_scratch_len_matches_rust() {
    let top = 1;
    let mut out = [0_usize; 1];
    let mut rust_out = out;
    let expected = Ok::<_, ricemath_sht::Error>(ricemath_sht::spin_scratch_len(top));
    let mut detail = Detail::default();
    let args = SpinScratchLenArgs {
        top,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_spin_scratch_len_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    if let Ok(value) = expected {
        rust_out[0] = value;
    }
    bits(&out, &rust_out);
}
#[test]
fn equal_area_pixels_matches_rust() {
    let n_side = 1;
    let mut out = [0_usize; 1];
    let mut rust_out = out;
    let expected = ricemath_sht::equal_area_pixels(n_side);
    let mut detail = Detail::default();
    let args = EqualAreaPixelsArgs {
        n_side,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_equal_area_pixels_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    if let Ok(value) = expected {
        rust_out[0] = value;
    }
    bits(&out, &rust_out);
}
#[test]
fn spin_coefficient_index_matches_rust() {
    let top = 1;
    let l = 1;
    let m = 0;
    let mut out = [0_usize; 1];
    let mut rust_out = out;
    let expected = ricemath_sht::spin_coefficient_index(top, l, m);
    let mut detail = Detail::default();
    let args = SpinCoefficientIndexArgs {
        top,
        l,
        m,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_spin_coefficient_index_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    if let Ok(value) = expected {
        rust_out[0] = value;
    }
    bits(&out, &rust_out);
}
#[test]
fn spin_synthesis_matches_rust() {
    let spin = 0;
    let coefficients = [Complex::<f32>::new(0.5, 0.0); 4];
    let rust_coefficients = coefficients;
    let top = 1;
    let n_side = 1;
    let mut map = [Complex::<f32>::new(0.5, 0.0); 12];
    let mut rust_map = map;
    let mut scratch = [0.5_f32; 64];
    let mut rust_scratch = scratch;
    let expected = ricemath_sht::spin_synthesis(
        spin,
        &rust_coefficients,
        top,
        n_side,
        &mut rust_map,
        &mut rust_scratch,
    );
    let mut detail = Detail::default();
    let args = SpinSynthesisArgs {
        spin,
        coefficients: input(&coefficients),
        top,
        n_side,
        map: output(&mut map),
        scratch: output(&mut scratch),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_spin_synthesis_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&coefficients, &rust_coefficients);
    bits(&map, &rust_map);
    bits(&scratch, &rust_scratch);
}
#[test]
fn spin_analysis_matches_rust() {
    let spin = 0;
    let map = [Complex::<f32>::new(0.5, 0.0); 12];
    let rust_map = map;
    let n_side = 1;
    let top = 1;
    let mut coefficients = [Complex::<f32>::new(0.5, 0.0); 4];
    let mut rust_coefficients = coefficients;
    let mut scratch = [0.5_f32; 64];
    let mut rust_scratch = scratch;
    let expected = ricemath_sht::spin_analysis(
        spin,
        &rust_map,
        n_side,
        top,
        &mut rust_coefficients,
        &mut rust_scratch,
    );
    let mut detail = Detail::default();
    let args = SpinAnalysisArgs {
        spin,
        map: input(&map),
        n_side,
        top,
        coefficients: output(&mut coefficients),
        scratch: output(&mut scratch),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_spin_analysis_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&map, &rust_map);
    bits(&coefficients, &rust_coefficients);
    bits(&scratch, &rust_scratch);
}
#[test]
fn spin_analysis_refined_matches_rust() {
    let spin = 0;
    let map = [Complex::<f32>::new(0.5, 0.0); 12];
    let rust_map = map;
    let n_side = 1;
    let top = 1;
    let iterations = 2;
    let mut coefficients = [Complex::<f32>::new(0.5, 0.0); 4];
    let mut rust_coefficients = coefficients;
    let mut residual = [Complex::<f32>::new(0.5, 0.0); 12];
    let mut rust_residual = residual;
    let mut delta = [Complex::<f32>::new(0.5, 0.0); 4];
    let mut rust_delta = delta;
    let mut scratch = [0.5_f32; 64];
    let mut rust_scratch = scratch;
    let expected = ricemath_sht::spin_analysis_refined(
        spin,
        &rust_map,
        n_side,
        top,
        iterations,
        &mut rust_coefficients,
        ricemath_sht::RefineBuffers {
            residual: &mut rust_residual,
            delta: &mut rust_delta,
            scratch: &mut rust_scratch,
        },
    );
    let mut detail = Detail::default();
    let args = SpinAnalysisRefinedArgs {
        spin,
        map: input(&map),
        n_side,
        top,
        iterations,
        coefficients: output(&mut coefficients),
        residual: output(&mut residual),
        delta: output(&mut delta),
        scratch: output(&mut scratch),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_spin_analysis_refined_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    bits(&map, &rust_map);
    bits(&coefficients, &rust_coefficients);
    bits(&residual, &rust_residual);
    bits(&delta, &rust_delta);
    bits(&scratch, &rust_scratch);
}
#[test]
fn spin_synthesis_u_matches_rust() {
    for sigma in [0.0, 0.25, -1.0, f32::NAN, f32::INFINITY] {
        let spin = 0;
        let coefficients = [Complex::<f32>::new(0.5, 0.0); 4];
        let rust_coefficients = coefficients;
        let std_dev = [sigma; 1];
        let rust_std_dev = std_dev;
        let top = 1;
        let n_side = 1;
        let mut map = [Complex::<f32>::new(0.5, 0.0); 12];
        let mut rust_map = map;
        let mut variance = [ComplexVariance::<f32>::ZERO; 12];
        let mut rust_variance = variance;
        let mut scratch = [0.5_f32; 64];
        let mut rust_scratch = scratch;
        let expected = ricemath_sht::spin_synthesis_u(
            spin,
            &rust_coefficients,
            &rust_std_dev,
            top,
            n_side,
            &mut rust_map,
            &mut rust_variance,
            &mut rust_scratch,
        );
        let mut detail = Detail::default();
        let args = SpinSynthesisUArgs {
            spin,
            coefficients: input(&coefficients),
            std_dev: input(&std_dev),
            top,
            n_side,
            map: output(&mut map),
            variance: output(&mut variance),
            scratch: output(&mut scratch),
        };
        // SAFETY: All buffers are initialized, live, and disjoint.
        let status = unsafe { rm_sht_spin_synthesis_u_f32(args, &raw mut detail) };
        check(status, &detail, &expected);
        bits(&coefficients, &rust_coefficients);
        bits(&std_dev, &rust_std_dev);
        bits(&map, &rust_map);
        bits(&variance, &rust_variance);
        bits(&scratch, &rust_scratch);
    }
}
#[test]
fn spin_analysis_u_matches_rust() {
    for sigma in [0.0, 0.25, -1.0, f32::NAN, f32::INFINITY] {
        let spin = 0;
        let map = [Complex::<f32>::new(0.5, 0.0); 12];
        let rust_map = map;
        let std_dev = [sigma; 1];
        let rust_std_dev = std_dev;
        let n_side = 1;
        let top = 1;
        let mut coefficients = [Complex::<f32>::new(0.5, 0.0); 4];
        let mut rust_coefficients = coefficients;
        let mut variance = [ComplexVariance::<f32>::ZERO; 4];
        let mut rust_variance = variance;
        let mut scratch = [0.5_f32; 64];
        let mut rust_scratch = scratch;
        let expected = ricemath_sht::spin_analysis_u(
            spin,
            &rust_map,
            &rust_std_dev,
            n_side,
            top,
            &mut rust_coefficients,
            &mut rust_variance,
            &mut rust_scratch,
        );
        let mut detail = Detail::default();
        let args = SpinAnalysisUArgs {
            spin,
            map: input(&map),
            std_dev: input(&std_dev),
            n_side,
            top,
            coefficients: output(&mut coefficients),
            variance: output(&mut variance),
            scratch: output(&mut scratch),
        };
        // SAFETY: All buffers are initialized, live, and disjoint.
        let status = unsafe { rm_sht_spin_analysis_u_f32(args, &raw mut detail) };
        check(status, &detail, &expected);
        bits(&map, &rust_map);
        bits(&std_dev, &rust_std_dev);
        bits(&coefficients, &rust_coefficients);
        bits(&variance, &rust_variance);
        bits(&scratch, &rust_scratch);
    }
}
#[test]
fn polar_matches_rust() {
    let value = Complex::<f32>::new(3.0, 4.0);
    let variance = ComplexVariance::<f32> {
        re: 0.25,
        im: 0.25,
        covariance: 0.0,
    };
    let mut out = [Polar::<f32> {
        amplitude: 0.0,
        amplitude_std_dev: 0.0,
        phase: 0.0,
        phase_std_dev: 0.0,
    }; 1];
    let mut rust_out = out;
    let expected = ricemath_sht::polar(value, variance);
    let mut detail = Detail::default();
    let args = PolarArgs {
        value,
        variance,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_polar_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    if let Ok(value) = expected {
        rust_out[0] = value;
    }
    bits(&out, &rust_out);
}
#[test]
fn grid_scratch_len_matches_rust() {
    let grid = Grid {
        kind: 0,
        count: 2,
        longitudes: 3,
    };
    let top = 1;
    let mut out = [0_usize; 1];
    let mut rust_out = out;
    let expected = ricemath_sht::Grid {
        rings: ricemath_sht::Rings::GaussLegendre(2),
        longitudes: 3,
    }
    .scratch_len(top);
    let mut detail = Detail::default();
    let args = GridScratchLenArgs {
        grid,
        top,
        out: output(&mut out),
    };
    // SAFETY: All buffers are initialized, live, and disjoint.
    let status = unsafe { rm_sht_grid_scratch_len_f32(args, &raw mut detail) };
    check(status, &detail, &expected);
    if let Ok(value) = expected {
        rust_out[0] = value;
    }
    bits(&out, &rust_out);
}
