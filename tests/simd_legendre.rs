//! The vector kernels give the same bits as the one-ring code. Run with `--features simd`.
#![cfg(feature = "simd")]
use ricemath_sht::{Complex, Float, Grid, Rings, analysis, set_simd_off, synthesis};

/// Run synthesis then analysis once with the kernels on or off. Give the bits of the results.
#[cfg(test)]
fn run<T: Float>(top: usize, rings: Rings, off: bool) -> (Vec<u64>, Vec<u64>) {
    set_simd_off(off);
    let grid = Grid {
        rings,
        longitudes: 2 * top + 1,
    };
    let count = (top + 1) * (top + 2) / 2;
    let a: Vec<Complex<T>> = (0..count)
        .map(|i| {
            let k = f64::from(u32::try_from(i).unwrap_or(0));
            let im = if i <= top { 0.0 } else { 0.5 / (2.0 + k) };
            Complex::new(T::from_f64(1.0 / (1.0 + k)), T::from_f64(im))
        })
        .collect();
    let mut scratch = vec![T::ZERO; grid.scratch_len(top).unwrap()];
    let mut map = vec![T::ZERO; (2 * top + 1) * rows(rings)];
    synthesis(&a, top, grid, &mut map, &mut scratch).unwrap();
    let mut back = vec![Complex::ZERO; count];
    analysis(&map, grid, top, &mut back, &mut scratch).unwrap();
    set_simd_off(false);
    let m = map.iter().map(|v| v.to_f64().to_bits()).collect();
    let b = back
        .iter()
        .flat_map(|c| [c.re.to_f64().to_bits(), c.im.to_f64().to_bits()])
        .collect();
    (m, b)
}

/// Number of rings of a family.
#[cfg(test)]
fn rows(rings: Rings) -> usize {
    match rings {
        Rings::GaussLegendre(n)
        | Rings::ClenshawCurtis(n)
        | Rings::Fejer(n)
        | Rings::DriscollHealy(n) => n,
    }
}

#[test]
fn same_bits_as_one_ring_code() {
    for top in [0_usize, 1, 2, 7, 63, 255] {
        for rings in [
            Rings::GaussLegendre(top + 1),
            Rings::ClenshawCurtis(2 * (top + 1)),
            Rings::Fejer(2 * (top + 1)),
        ] {
            assert_eq!(run::<f64>(top, rings, true), run::<f64>(top, rings, false), "f64 {top} {rings:?}");
            assert_eq!(run::<f32>(top, rings, true), run::<f32>(top, rings, false), "f32 {top} {rings:?}");
        }
    }
}
