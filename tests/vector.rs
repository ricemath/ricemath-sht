//! Vector harmonics, gradient, divergence, vertical curl, Laplacian and smoothing checks.
#[cfg(test)]
mod common;
use ricemath_sht::{
    Complex, ComplexVariance, Error, Float, VectorBuffers, Wind, coefficient_index, divergence,
    equal_area_rings, gaussian_smooth, gaussian_smooth_u, gradient_field, inverse_laplacian,
    inverse_laplacian_u, laplacian, laplacian_u, spin_coefficient_index, spin_scratch_len,
    spin_synthesis, vector_analysis, vector_synthesis, vector_work_len, vertical_curl,
};

#[cfg(test)]
fn zero<T: Float>() -> Complex<T> {
    Complex::new(T::ZERO, T::ZERO)
}

#[cfg(test)]
fn unit<T: Float>(top: usize, l: usize, m: usize) -> Vec<Complex<T>> {
    let mut a = vec![zero::<T>(); (top + 1) * (top + 2) / 2];
    a[coefficient_index(top, l, m).unwrap()] = Complex::new(T::ONE, T::ZERO);
    a
}

#[cfg(test)]
fn tolerance<T: Float>(scale: f64) -> f64 {
    4096.0 * T::EPSILON.to_f64() * scale
}

#[cfg(test)]
fn fixtures<T: Float>() {
    for row in common::rows("vector_gradient")
        .into_iter()
        .zip(common::rows("vector_curl"))
    {
        let (g, c) = row;
        let l: usize = g.args[0].parse().unwrap();
        let m: usize = g.args[1].parse().unwrap();
        let n: usize = g.args[2].parse().unwrap();
        let radius = T::from_f64(g.args[3].parse().unwrap());
        let pixels = 12 * n * n;
        let top = l;
        let (mut north, mut east) = (vec![T::ZERO; pixels], vec![T::ZERO; pixels]);
        let mut work = vec![zero::<T>(); vector_work_len(top, n)];
        let mut scratch = vec![T::ZERO; spin_scratch_len(top)];
        let a = unit::<T>(top, l, m);
        gradient_field(
            &a,
            top,
            radius,
            n,
            &mut north,
            &mut east,
            VectorBuffers::new(&mut work, &mut scratch),
        )
        .unwrap();
        let expected: Vec<f64> = common::list(g.value);
        for (k, v) in north.iter().chain(&east).enumerate() {
            assert!(
                (v.to_f64() - expected[k]).abs() < tolerance::<T>(1.0),
                "grad {l} {m} {k}"
            );
        }
        let none = vec![zero::<T>(); a.len()];
        vector_synthesis(
            &none,
            &a,
            top,
            radius,
            n,
            &mut north,
            &mut east,
            VectorBuffers::new(&mut work, &mut scratch),
        )
        .unwrap();
        let expected: Vec<f64> = common::list(c.value);
        for (k, v) in north.iter().chain(&east).enumerate() {
            assert!(
                (v.to_f64() - expected[k]).abs() < tolerance::<T>(1.0),
                "curl {l} {m} {k}"
            );
        }
    }
    for row in common::rows("smooth_factor") {
        let l: usize = row.args[0].parse().unwrap();
        let radius = T::from_f64(row.args[1].parse().unwrap());
        let sigma = T::from_f64(row.args[2].parse().unwrap());
        let mut a = unit::<T>(l, l, 0);
        gaussian_smooth(&mut a, l, radius, sigma).unwrap();
        let expected: f64 = row.value.parse().unwrap();
        let got = a[coefficient_index(l, l, 0).unwrap()].re.to_f64();
        assert!(
            (got - expected).abs() < tolerance::<T>(1.0),
            "{:?}",
            row.args
        );
    }
}

#[test]
fn fixture_rows_f64_and_f32() {
    fixtures::<f64>();
    fixtures::<f32>();
}

/// Real scalar coefficients as the spin-0 coefficients of the full complex layout.
#[cfg(test)]
fn scalar_map(a: &[Complex<f64>], top: usize, n: usize) -> Vec<f64> {
    let mut full = vec![Complex::new(0.0, 0.0); (top + 1) * (top + 1)];
    for l in 0..=top {
        for m in 0..=l {
            let v = a[coefficient_index(top, l, m).unwrap()];
            let s = if m % 2 == 0 { 1.0 } else { -1.0 };
            full[spin_coefficient_index(top, l, i32::try_from(m).unwrap()).unwrap()] = v;
            full[spin_coefficient_index(top, l, -i32::try_from(m).unwrap()).unwrap()] =
                Complex::new(s * v.re, -s * v.im);
        }
    }
    let mut map = vec![Complex::new(0.0, 0.0); 12 * n * n];
    spin_synthesis(
        0,
        &full,
        top,
        n,
        &mut map,
        &mut vec![0.0; spin_scratch_len(top)],
    )
    .unwrap();
    map.iter().map(|v| v.re).collect()
}

#[test]
fn laplacian_matches_the_oracle_and_the_eigenvalue() {
    for row in common::rows("laplacian_scalar") {
        let l: usize = row.args[0].parse().unwrap();
        let m: usize = row.args[1].parse().unwrap();
        let radius: f64 = row.args[3].parse().unwrap();
        let mut a = unit::<f64>(l, l, m);
        laplacian(&mut a, l, radius).unwrap();
        let expected: Vec<f64> = common::list(row.value);
        let map = scalar_map(&a, l, 2);
        for (v, e) in map.iter().zip(&expected) {
            assert!((v - e).abs() < 1e-9, "{:?}", row.args);
        }
        let got = a[coefficient_index(l, l, m).unwrap()].re;
        let factor = -f64::from(u32::try_from(l * (l + 1)).unwrap()) / (radius * radius);
        assert!((got - factor).abs() < 1e-14);
    }
}

#[test]
fn inverse_laplacian_undoes_it_and_zeroes_degree_zero() {
    let mut a: Vec<Complex<f64>> = (0..10)
        .map(|i| Complex::new(f64::from(i) + 1.0, 0.0))
        .collect();
    let first = a.clone();
    laplacian(&mut a, 3, 2.5).unwrap();
    assert_eq!(a[0].re, 0.0);
    inverse_laplacian(&mut a, 3, 2.5).unwrap();
    assert_eq!(a[0].re, 0.0);
    for (x, y) in a.iter().zip(&first).skip(1) {
        assert!((x.re - y.re).abs() < 1e-13);
    }
}

#[cfg(test)]
fn random(seed: &mut u64) -> f64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    f64::from(u32::try_from(*seed >> 40).unwrap()) / 8_388_608.0 - 1.0
}

#[cfg(test)]
fn random_scalar(top: usize, seed: &mut u64) -> Vec<Complex<f64>> {
    let mut a = vec![Complex::new(0.0, 0.0); (top + 1) * (top + 2) / 2];
    for l in 1..=top {
        for m in 0..=l {
            let im = if m == 0 { 0.0 } else { random(seed) };
            a[coefficient_index(top, l, m).unwrap()] = Complex::new(random(seed), im);
        }
    }
    a
}

#[cfg(test)]
fn largest(a: &[Complex<f64>]) -> f64 {
    a.iter()
        .map(|v| v.re.abs().max(v.im.abs()))
        .fold(0.0, f64::max)
}

#[test]
fn synthesis_then_analysis_returns_the_coefficients() {
    let (top, n, radius) = (5, 8, 3.0);
    let mut seed = 7;
    let (g, c) = (random_scalar(top, &mut seed), random_scalar(top, &mut seed));
    let (mut north, mut east) = (vec![0.0; 12 * n * n], vec![0.0; 12 * n * n]);
    let mut work = vec![Complex::new(0.0, 0.0); vector_work_len(top, n)];
    let mut scratch = vec![0.0; spin_scratch_len(top)];
    vector_synthesis(
        &g,
        &c,
        top,
        radius,
        n,
        &mut north,
        &mut east,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    let (mut g2, mut c2) = (vec![zero::<f64>(); g.len()], vec![zero::<f64>(); g.len()]);
    vector_analysis(
        Wind::new(&north, &east),
        n,
        top,
        radius,
        4,
        &mut g2,
        &mut c2,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    for (x, y) in g.iter().zip(&g2).chain(c.iter().zip(&c2)) {
        assert!((x.re - y.re).abs() < 1e-4 * largest(&g), "{x:?} {y:?}");
        assert!((x.im - y.im).abs() < 1e-4 * largest(&g), "{x:?} {y:?}");
    }
}

#[test]
fn curl_of_a_gradient_and_divergence_of_a_curl_are_zero() {
    let (top, n, radius) = (5, 8, 2.0);
    let mut seed = 99;
    let s = random_scalar(top, &mut seed);
    let (mut north, mut east) = (vec![0.0; 12 * n * n], vec![0.0; 12 * n * n]);
    let mut work = vec![Complex::new(0.0, 0.0); vector_work_len(top, n)];
    let mut scratch = vec![0.0; spin_scratch_len(top)];
    let mut out = vec![zero::<f64>(); s.len()];
    gradient_field(
        &s,
        top,
        radius,
        n,
        &mut north,
        &mut east,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    vertical_curl(
        Wind::new(&north, &east),
        n,
        top,
        radius,
        4,
        &mut out,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    assert!(largest(&out) < 1e-4 * largest(&s), "{}", largest(&out));
    divergence(
        Wind::new(&north, &east),
        n,
        top,
        radius,
        4,
        &mut out,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    let mut lap = s.clone();
    laplacian(&mut lap, top, radius).unwrap();
    for (x, y) in out.iter().zip(&lap) {
        assert!((x.re - y.re).abs() < 1e-3 * largest(&lap));
    }
    let none = vec![zero::<f64>(); s.len()];
    vector_synthesis(
        &none,
        &s,
        top,
        radius,
        n,
        &mut north,
        &mut east,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    divergence(
        Wind::new(&north, &east),
        n,
        top,
        radius,
        4,
        &mut out,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    assert!(largest(&out) < 1e-4 * largest(&lap));
}

#[test]
fn solid_body_rotation_has_vertical_curl_two_omega_cos_theta() {
    let (top, n, radius, omega) = (3, 8, 6.371e6, 7.292e-5);
    let mut rings = vec![0.0; 3 * (4 * n - 1)];
    equal_area_rings(n, &mut rings).unwrap();
    let mut east = vec![];
    for (k, r) in rings.chunks(3).enumerate() {
        let near = (k + 1).min(4 * n - k - 1);
        let count = if near < n { 4 * near } else { 4 * n };
        let speed = omega * radius * (1.0 - r[0] * r[0]).sqrt();
        east.extend(core::iter::repeat_n(speed, count));
    }
    let north = vec![0.0; east.len()];
    let mut work = vec![Complex::new(0.0, 0.0); vector_work_len(top, n)];
    let mut scratch = vec![0.0; spin_scratch_len(top)];
    let mut out = vec![zero::<f64>(); (top + 1) * (top + 2) / 2];
    vertical_curl(
        Wind::new(&north, &east),
        n,
        top,
        radius,
        4,
        &mut out,
        VectorBuffers::new(&mut work, &mut scratch),
    )
    .unwrap();
    let expected = 2.0 * omega * (4.0 * core::f64::consts::PI / 3.0).sqrt();
    for l in 0..=top {
        for m in 0..=l {
            let v = out[coefficient_index(top, l, m).unwrap()];
            let want = if (l, m) == (1, 0) { expected } else { 0.0 };
            assert!((v.re - want).abs() < 1e-4 * expected && v.im.abs() < 1e-4 * expected);
        }
    }
}

#[test]
fn invalid_arguments_give_errors() {
    let a = vec![zero::<f64>(); 3];
    let (mut north, mut east) = (vec![0.0; 12], vec![0.0; 12]);
    let mut work = vec![zero::<f64>(); vector_work_len(1, 1)];
    let mut scratch = vec![0.0; spin_scratch_len(1)];
    let mut call = |top: usize, radius: f64, n: usize| {
        gradient_field(
            &a,
            top,
            radius,
            n,
            &mut north,
            &mut east,
            VectorBuffers::new(&mut work, &mut scratch),
        )
    };
    assert!(call(1, 1.0, 1).is_ok());
    assert!(matches!(
        call(5000, 1.0, 1),
        Err(Error::InvalidInput { name: "top", .. })
    ));
    assert!(matches!(
        call(1, 0.0, 1),
        Err(Error::InvalidInput { name: "radius", .. })
    ));
    assert!(matches!(
        call(1, f64::NAN, 1),
        Err(Error::InvalidInput { name: "radius", .. })
    ));
    assert!(matches!(
        call(1, 1.0, 0),
        Err(Error::InvalidInput { name: "n_side", .. })
    ));
    assert!(matches!(
        call(2, 1.0, 1),
        Err(Error::Length {
            name: "gradient",
            ..
        })
    ));
}

#[test]
fn invalid_buffers_and_inputs_give_errors() {
    let a = vec![zero::<f64>(); 3];
    let (mut north, mut east) = (vec![0.0; 12], vec![0.0; 12]);
    let mut work = vec![zero::<f64>(); vector_work_len(1, 1)];
    let mut scratch = vec![0.0; spin_scratch_len(1)];
    let mut short = vec![zero::<f64>(); 3];
    let r = gradient_field(
        &a,
        1,
        1.0,
        1,
        &mut north,
        &mut east,
        VectorBuffers::new(&mut short, &mut scratch),
    );
    assert!(matches!(r, Err(Error::Length { name: "work", .. })));
    let bad = [Complex::new(0.0, 1.0), zero(), zero()];
    let r = gradient_field(
        &bad,
        1,
        1.0,
        1,
        &mut north,
        &mut east,
        VectorBuffers::new(&mut work, &mut scratch),
    );
    assert!(matches!(
        r,
        Err(Error::InvalidInput {
            name: "gradient",
            ..
        })
    ));
    let mut out = vec![zero::<f64>(); 3];
    let r = divergence(
        Wind::new(&north, &east),
        1,
        1,
        -1.0,
        1,
        &mut out,
        VectorBuffers::new(&mut work, &mut scratch),
    );
    assert!(matches!(r, Err(Error::InvalidInput { name: "radius", .. })));
    north[0] = f64::INFINITY;
    let r = vertical_curl(
        Wind::new(&north, &east),
        1,
        1,
        1.0,
        1,
        &mut out,
        VectorBuffers::new(&mut work, &mut scratch),
    );
    assert!(r.is_err());
    let mut c = a.clone();
    assert!(laplacian(&mut c, 1, -2.0).is_err());
    assert!(inverse_laplacian(&mut c, 2, 1.0).is_err());
    assert!(gaussian_smooth(&mut c, 1, 1.0, -1.0).is_err());
    assert!(gaussian_smooth(&mut c, 1, 1.0, f64::NAN).is_err());
}

#[test]
fn uncertainty_forms_scale_the_deviations() {
    let mut a = vec![Complex::new(1.0_f64, 0.5); 6];
    for l in 0..=2 {
        a[coefficient_index(2, l, 0).unwrap()].im = 0.0;
    }
    let (mut u, mut v) = (
        vec![ComplexVariance::ZERO; 6],
        vec![ComplexVariance::ZERO; 6],
    );
    let mut b = a.clone();
    laplacian_u(&mut b, &[0.5], 2, 2.0, &mut u).unwrap();
    let mut plain = a.clone();
    laplacian(&mut plain, 2, 2.0).unwrap();
    assert_eq!(b, plain);
    let i = coefficient_index(2, 2, 1).unwrap();
    assert!((u[i].re - (6.0 / 4.0 * 0.5_f64).powi(2)).abs() < 1e-15);
    assert_eq!(u[i].covariance, 0.0);
    inverse_laplacian_u(&mut b, &[0.0], 2, 2.0, &mut v).unwrap();
    assert!(v.iter().all(|x| x.re == 0.0 && x.im == 0.0));
    gaussian_smooth_u(&mut a, &[1.0], 2, 1.0, 0.0, &mut u).unwrap();
    assert_eq!(u[i].re, 1.0);
    assert!(laplacian_u(&mut a, &[-1.0], 2, 1.0, &mut u).is_err());
    assert!(laplacian_u(&mut a, &[1.0, 1.0], 2, 1.0, &mut u).is_err());
    assert!(laplacian_u(&mut a, &[1.0], 2, 1.0, &mut u[..2]).is_err());
}
