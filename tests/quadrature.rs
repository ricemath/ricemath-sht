//! The seed functions against the fixtures.

#[cfg(test)]
mod common;

use ricemath_sht::{Float, gauss_legendre_rings};

#[cfg(test)]
fn replay<T: Float>() {
    for r in common::rows("gauss_legendre_rings") {
        let n = r.args[0].parse().unwrap();
        let (mut z, mut w) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        gauss_legendre_rings(&mut z, &mut w).unwrap();
        let expected: Vec<f64> = common::list(r.value);
        let limit = 8.0 * T::EPSILON.to_f64();
        for (g, e) in z.iter().chain(&w).zip(expected) {
            assert!((g.to_f64() - e).abs() <= limit, "{n} {g} {e}");
        }
    }
}

#[test]
fn gauss_legendre_rings_replays_the_fixtures() {
    replay::<f64>();
    replay::<f32>();
}

#[test]
fn the_weights_of_a_large_grid_have_the_sum_2() {
    let (mut z, mut w) = (vec![0.0_f64; 4097], vec![0.0; 4097]);
    gauss_legendre_rings(&mut z, &mut w).unwrap();
    assert!((w.iter().sum::<f64>() - 2.0).abs() < 1e-11);
    let second: f64 = z.iter().zip(&w).map(|(z, w)| z * z * w).sum();
    assert!((second - 2.0 / 3.0).abs() < 1e-11);
    assert!(z.windows(2).all(|p| p[0] > p[1]));
}

#[test]
fn input_rules() {
    let empty: &mut [f64] = &mut [];
    assert!(gauss_legendre_rings(empty, &mut []).is_err());
    assert!(gauss_legendre_rings(&mut [0.0; 2], &mut [0.0; 3]).is_err());
}
