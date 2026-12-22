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
