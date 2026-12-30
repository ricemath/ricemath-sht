//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_sht::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// Like `close`, with a tolerance in the unit of the values.
fn near(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance,
        "{what}: {got:e}, not {want:e}"
    );
}

/// A whole number from a random number in `low..high`.
fn whole(x: f64) -> usize {
    format!("{:.0}", x.floor()).parse().unwrap()
}

/// A whole number, with a sign, from a random number.
fn signed(x: f64) -> isize {
    format!("{:.0}", x.floor()).parse().unwrap()
}

/// Coefficients of a real field up to degree `top`, from random numbers.
fn field(top: usize, random: &mut Random) -> Vec<Complex<f64>> {
    let mut c = vec![Complex::new(0.0, 0.0); (top + 1) * (top + 2) / 2];
    for l in 0..=top {
        for m in 0..=l {
            let im = if m == 0 {
                0.0
            } else {
                random.number(-1.0, 1.0)
            };
            c[coefficient_index(top, l, m).unwrap()] = Complex::new(random.number(-1.0, 1.0), im);
        }
    }
    c
}

#[test]
fn legendre_functions_have_the_parity_of_degree_and_order() {
    law(3, [(0.0, 8.0), (0.0, 8.0), (-1.0, 1.0)], |[a, b, x]| {
        let (m, l) = (whole(a.min(b)), whole(a.max(b)));
        let up = legendre_value::<f64>(m, l, x).unwrap();
        let down = legendre_value::<f64>(m, l, -x).unwrap();
        let sign = if (l + m) % 2 == 0 { 1.0 } else { -1.0 };
        near("parity", down, sign * up, 1e-12);
    });
}

#[test]
fn gauss_legendre_weights_add_up_to_the_length_of_the_interval() {
    law(5, [(1.0, 40.0)], |[n]| {
        let n = whole(n);
        let (mut z, mut w) = (vec![0.0; n], vec![0.0; n]);
        gauss_legendre_rings(&mut z, &mut w).unwrap();
        near("sum of weights", w.iter().sum::<f64>(), 2.0, 1e-12);
        assert!(
            z.windows(2).all(|p| p[0] > p[1]),
            "nodes are in order, north first"
        );
    });
}

#[test]
fn ring_weights_of_each_family_add_up_to_two() {
    law(7, [(2.0, 30.0), (0.0, 4.0)], |[n, family]| {
        let n = whole(n);
        let rings = match whole(family) {
            0 => Rings::GaussLegendre(n),
            1 => Rings::ClenshawCurtis(n),
            2 => Rings::Fejer(n),
            _ => Rings::DriscollHealy(n),
        };
        let (mut z, mut w) = (vec![0.0; n], vec![0.0; n]);
        ring_weights(rings, &mut z, &mut w).unwrap();
        near("sum of weights", w.iter().sum::<f64>(), 2.0, 1e-11);
    });
}

#[test]
fn a_rotation_and_its_inverse_give_back_the_coefficients() {
    law(
        11,
        [(-3.0, 3.0), (0.1, 3.0), (-3.0, 3.0), (1.0, 1.0e9)],
        |[a, b, g, seed]| {
            let mut random = Random(whole(seed) as u64 | 1);
            let c = field(4, &mut random);
            let mut r = c.clone();
            let mut scratch = [0.0; 200];
            rotate(&mut r, 4, a, b, g, &mut scratch).unwrap();
            let (mut p, mut q) = ([0.0; 5], [0.0; 5]);
            power_spectrum(&c, 4, &mut p).unwrap();
            power_spectrum(&r, 4, &mut q).unwrap();
            for l in 0..5 {
                near("power is invariant", q[l], p[l], 1e-12 * (1.0 + p[l]));
            }
            rotate(&mut r, 4, -g, -b, -a, &mut scratch).unwrap();
            for (x, y) in r.iter().zip(&c) {
                near("round trip re", x.re, y.re, 1e-11);
                near("round trip im", x.im, y.im, 1e-11);
            }
        },
    );
}

#[test]
fn analysis_of_a_synthesis_gives_back_the_coefficients() {
    law(17, [(1.0, 1.0e9), (1.0, 6.0)], |[seed, top]| {
        let top = whole(top);
        let mut random = Random(whole(seed) as u64 | 1);
        let c = field(top, &mut random);
        let grid = Grid {
            rings: Rings::GaussLegendre(top + 1),
            longitudes: 2 * top + 1,
        };
        let mut scratch = vec![0.0; grid.scratch_len(top).unwrap()];
        let mut map = vec![0.0; (top + 1) * (2 * top + 1)];
        synthesis(&c, top, grid, &mut map, &mut scratch).unwrap();
        let mut back = vec![Complex::new(0.0, 0.0); c.len()];
        analysis(&map, grid, top, &mut back, &mut scratch).unwrap();
        for (x, y) in back.iter().zip(&c) {
            near("re", x.re, y.re, 1e-12);
            near("im", x.im, y.im, 1e-12);
        }
    });
}

#[test]
fn the_equal_area_grid_has_twelve_pixels_in_each_square_of_the_side() {
    law(19, [(1.0, 200.0)], |[n]| {
        let n = whole(n);
        assert_eq!(equal_area_pixels(n).unwrap(), 12 * n * n);
    });
}

#[test]
fn the_polar_form_has_the_absolute_value_and_a_phase_in_range() {
    law(23, [(-5.0, 5.0), (-5.0, 5.0)], |[re, im]| {
        let none = ComplexVariance::ZERO;
        let p = polar(Complex::new(re, im), none).unwrap();
        close("amplitude", p.amplitude, re.hypot(im), 1e-14);
        assert!(p.phase.abs() <= core::f64::consts::PI);
    });
}

#[test]
fn the_cap_mask_is_between_zero_and_one_and_does_not_grow() {
    law(
        29,
        [(0.0, 3.0), (0.0, 0.2), (0.3, 3.0), (0.0, 0.3)],
        |[t, dt, r, w]| {
            let w = w.min(r);
            let first = apodised_cap(t, r, w).unwrap();
            let second = apodised_cap((t + dt).min(core::f64::consts::PI), r, w).unwrap();
            assert!((0.0..=1.0).contains(&first));
            assert!(second <= first + 1e-15, "{second} after {first}");
        },
    );
}

#[test]
fn binning_a_constant_gives_the_constant() {
    law(31, [(-9.0, 9.0), (2.0, 30.0)], |[value, n]| {
        let n = whole(n);
        let c = vec![value; n];
        let mut out = [0.0; 2];
        bin_spectrum(&c, &[0, 1, n], &mut out).unwrap();
        near("bin", out[0], value, 1e-14);
        near("bin", out[1], value, 1e-14);
    });
}

#[test]
fn the_inverse_laplacian_undoes_the_laplacian_from_degree_one() {
    law(37, [(0.5, 20.0), (1.0, 1.0e9)], |[radius, seed]| {
        let mut random = Random(whole(seed) as u64 | 1);
        let c = field(5, &mut random);
        let mut x = c.clone();
        laplacian(&mut x, 5, radius).unwrap();
        inverse_laplacian(&mut x, 5, radius).unwrap();
        for (a, b) in x.iter().zip(c.iter()).skip(1) {
            near("re", a.re, b.re, 1e-12);
            near("im", a.im, b.im, 1e-12);
        }
    });
}

#[test]
fn smoothing_with_a_width_of_zero_changes_nothing() {
    law(41, [(0.5, 20.0), (1.0, 1.0e9)], |[radius, seed]| {
        let mut random = Random(whole(seed) as u64 | 1);
        let c = field(5, &mut random);
        let mut x = c.clone();
        gaussian_smooth(&mut x, 5, radius, 0.0).unwrap();
        assert_eq!(x, c);
    });
}

#[test]
fn the_3j_symbol_changes_sign_for_an_odd_swap_of_two_columns() {
    law(
        43,
        [(0.0, 6.0), (0.0, 6.0), (0.0, 6.0), (-6.0, 6.0), (-6.0, 6.0)],
        |[a, b, d, x, y]| {
            let (j1, j2, j3) = (whole(a), whole(b), whole(d));
            let (m1, m2) = (signed(x), signed(y));
            let m3 = -(m1 + m2);
            let one = wigner_3j::<f64>(j1, j2, j3, m1, m2, m3);
            let two = wigner_3j::<f64>(j2, j1, j3, m2, m1, m3);
            if let (Ok(one), Ok(two)) = (one, two) {
                let sign = if (j1 + j2 + j3) % 2 == 0 { 1.0 } else { -1.0 };
                near("swap", two, sign * one, 1e-13);
            } else {
                assert_eq!(one.is_ok(), two.is_ok(), "a swap keeps the rule of input");
            }
        },
    );
}
