//! The power spectrum of a masked field: reference values from `tests/fixtures/masked.tsv`
//! (made by `tools/oracle/gen_masked.py`), the unit matrix for the mask 1, the solve, the errors,
//! and a fixed-seed ensemble that gives the input spectrum back.
#[cfg(test)]
mod common;
use core::f64::consts::PI;
use ricemath_sht::{
    Complex, Error, Float, Grid, Rings, analysis, apodised_cap, apodised_cap_spectrum,
    apodised_cap_work_len, bin_matrix, bin_spectrum, coefficient_index, decouple, decouple_u,
    decouple_work_len, gauss_legendre_rings, mask_coupling, power_spectrum, synthesis,
};

#[cfg(test)]
fn num(v: usize) -> f64 {
    f64::from(u32::try_from(v).unwrap())
}

#[cfg(test)]
fn parse_f64(text: &str) -> f64 {
    text.parse().unwrap()
}

#[cfg(test)]
fn cap_w(radius: f64, width: f64, top: usize) -> Vec<f64> {
    let mut work = vec![0.0; apodised_cap_work_len(top)];
    let mut w = vec![0.0; top + 1];
    apodised_cap_spectrum(radius, width, top, &mut work, &mut w).unwrap();
    w
}

#[cfg(test)]
fn coupling(w: &[f64], top: usize) -> Vec<f64> {
    let mut m = vec![0.0; (top + 1) * (top + 1)];
    mask_coupling(w, top, &mut m).unwrap();
    m
}

#[cfg(test)]
fn solve(k: &[f64], n: usize, c: &[f64]) -> Result<Vec<f64>, Error> {
    let mut work = vec![0.0; decouple_work_len(n)];
    let mut x = vec![0.0; n];
    decouple(k, n, c, &mut work, &mut x).map(|()| x)
}

#[cfg(test)]
fn name(e: &Error) -> &'static str {
    match e {
        Error::InvalidInput { name, .. } | Error::Length { name, .. } => name,
        _ => "other",
    }
}

#[test]
fn cap_spectrum_matches_reference() {
    for r in &common::rows("mask_w") {
        let top: usize = r.args[2].parse().unwrap();
        let got = cap_w(parse_f64(r.args[0]), parse_f64(r.args[1]), top);
        let want: Vec<f64> = common::list(r.value);
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(&want) {
            assert!((g - w).abs() <= 1e-10, "{:?}: {g} {w}", r.args);
        }
    }
}

#[test]
fn coupling_matches_triple_legendre_quadrature() {
    for r in &common::rows("mask_m") {
        let top: usize = r.args[0].parse().unwrap();
        let w: Vec<f64> = common::list(r.args[1]);
        let want: Vec<f64> = common::list(r.value);
        let got = coupling(&w, top);
        assert_eq!(got.len(), want.len());
        for (g, v) in got.iter().zip(&want) {
            assert!((g - v).abs() <= 1e-12, "{:?}: {g} {v}", r.args);
        }
        let mut single = vec![0.0_f32; got.len()];
        let w32: Vec<f32> = w.iter().map(|v| <f32 as Float>::from_f64(*v)).collect();
        mask_coupling(&w32, top, &mut single).unwrap();
        for (g, v) in single.iter().zip(&want) {
            assert!((f64::from(*g) - v).abs() <= 1e-5, "f32 {g} {v}");
        }
    }
}

#[test]
fn mask_one_gives_the_unit_matrix() {
    let top = 12;
    let mut w = vec![0.0; 2 * top + 1];
    w[0] = 4.0 * PI;
    for m in [coupling(&w, top), coupling(&cap_w(PI, 0.0, 2 * top), top)] {
        for l1 in 0..=top {
            for l2 in 0..=top {
                let want = f64::from(u8::from(l1 == l2));
                assert!((m[l1 * (top + 1) + l2] - want).abs() < 1e-11);
            }
        }
    }
}

#[test]
fn coupling_has_the_symmetry_of_the_triple_integral() {
    let top = 9;
    let m = coupling(&cap_w(1.0, 0.5, 2 * top), top);
    let n = top + 1;
    for l1 in 0..n {
        for l2 in 0..n {
            let a = num(2 * l1 + 1) * m[l1 * n + l2];
            let b = num(2 * l2 + 1) * m[l2 * n + l1];
            assert!((a - b).abs() < 1e-13);
        }
    }
}

#[test]
fn solve_matches_reference() {
    for r in &common::rows("mask_solve") {
        let n: usize = r.args[0].parse().unwrap();
        let k: Vec<f64> = common::list(r.args[1]);
        let c: Vec<f64> = common::list(r.args[2]);
        let want: Vec<f64> = common::list(r.value);
        let got = solve(&k, n, &c).unwrap();
        for (g, v) in got.iter().zip(&want) {
            assert!((g - v).abs() <= 1e-13, "{g} {v}");
        }
    }
}

#[test]
fn solve_uncertainty_is_the_exact_linear_rule() {
    let rows = common::rows("mask_solve");
    let r = rows.last().unwrap();
    let n: usize = r.args[0].parse().unwrap();
    let k: Vec<f64> = common::list(r.args[1]);
    let c: Vec<f64> = common::list(r.args[2]);
    let sd: Vec<f64> = (0..n).map(|i| 0.1 + 0.05 * num(i)).collect();
    let (mut work, mut x, mut u) = (vec![0.0; decouple_work_len(n)], vec![0.0; n], vec![0.0; n]);
    decouple_u(&k, n, &c, &sd, &mut work, &mut x, &mut u).unwrap();
    assert_eq!(x, solve(&k, n, &c).unwrap());
    let mut var = vec![0.0; n];
    for j in 0..n {
        let mut shifted = c.clone();
        shifted[j] += sd[j];
        let y = solve(&k, n, &shifted).unwrap();
        for (v, (a, b)) in var.iter_mut().zip(y.iter().zip(&x)) {
            *v += (a - b) * (a - b);
        }
    }
    for (a, v) in u.iter().zip(&var) {
        assert!((a - v.sqrt()).abs() < 1e-12);
    }
    let zero = vec![0.0; n];
    decouple_u(&k, n, &c, &zero, &mut work, &mut x, &mut u).unwrap();
    assert!(u.iter().all(|v| *v == 0.0));
}

#[test]
fn binning_averages_degrees() {
    let top = 3;
    let m: Vec<f64> = (0..16).map(f64::from).collect();
    let mut k = [0.0; 4];
    bin_matrix(&m, top, &[0, 2, 4], &mut k).unwrap();
    // bin 0, columns 0,1: (0+1+4+5)/2 = 5; and so on
    assert_eq!(k, [5.0, 9.0, 21.0, 25.0]);
    let mut b = [0.0; 1];
    bin_spectrum(&[1.0, 2.0, 6.0], &[1, 3], &mut b).unwrap();
    assert_eq!(b, [4.0]);
}

#[test]
fn matrix_that_cannot_be_solved_asks_for_wider_bins() {
    // A tiny cap: single-degree bins are not separable.
    let top = 6;
    let m = coupling(&cap_w(0.05, 0.0, 2 * top), top);
    let edges: Vec<usize> = (0..=top + 1).collect();
    let mut k = vec![0.0; (top + 1) * (top + 1)];
    bin_matrix(&m, top, &edges, &mut k).unwrap();
    let err = solve(&k, top + 1, &vec![1.0; top + 1]).unwrap_err();
    match err {
        Error::InvalidInput { name, reason } => {
            assert_eq!(name, "k");
            assert!(reason.contains("wider bins"));
        }
        other => panic!("{other:?}"),
    }
    let mut wide = [0.0; 4];
    bin_matrix(&m, top, &[0, 3, 7], &mut wide).unwrap();
    assert!(solve(&wide, 2, &[1.0, 1.0]).is_ok());
}

#[test]
fn invalid_inputs_name_their_argument() {
    let mut m = [0.0_f64; 4];
    assert_eq!(
        name(&mask_coupling(&[1.0], 1024, &mut m).unwrap_err()),
        "top"
    );
    assert_eq!(name(&mask_coupling(&[], 1, &mut m).unwrap_err()), "w");
    assert_eq!(name(&mask_coupling(&[-1.0], 1, &mut m).unwrap_err()), "w");
    assert_eq!(
        name(&mask_coupling(&[f64::NAN], 1, &mut m).unwrap_err()),
        "w"
    );
    assert_eq!(
        name(&mask_coupling(&[1.0], 1, &mut m[..3]).unwrap_err()),
        "out"
    );
    let mut k = [0.0_f64; 1];
    assert_eq!(
        name(&bin_matrix(&m, 1, &[0, 2], &mut k[..0]).unwrap_err()),
        "out"
    );
    assert_eq!(name(&bin_matrix(&m, 1, &[0], &mut k).unwrap_err()), "edges");
    assert_eq!(
        name(&bin_matrix(&m, 1, &[1, 1], &mut k).unwrap_err()),
        "edges"
    );
    assert_eq!(
        name(&bin_matrix(&m, 1, &[0, 3], &mut k).unwrap_err()),
        "edges"
    );
    assert_eq!(
        name(&bin_matrix(&m, 1024, &[0, 3], &mut k).unwrap_err()),
        "top"
    );
    assert_eq!(
        name(&bin_matrix(&m[..3], 1, &[0, 2], &mut k).unwrap_err()),
        "m"
    );
    let mut b = [0.0_f64; 1];
    assert_eq!(
        name(&bin_spectrum(&[1.0, 2.0], &[0, 3], &mut b).unwrap_err()),
        "edges"
    );
    assert_eq!(
        name(&bin_spectrum(&[1.0, 2.0], &[0, 2], &mut b[..0]).unwrap_err()),
        "out"
    );
}

#[test]
fn invalid_solve_inputs_name_their_argument() {
    let (mut work, mut x, mut u) = ([0.0; 2], [0.0], [0.0]);
    let e = decouple(&[1.0], 0, &[], &mut work, &mut x[..0]).unwrap_err();
    assert_eq!(name(&e), "n");
    let e = decouple(&[f64::NAN], 1, &[1.0], &mut work, &mut x).unwrap_err();
    assert_eq!(name(&e), "k");
    let e = decouple(&[1.0], 1, &[1.0, 2.0], &mut work, &mut x).unwrap_err();
    assert_eq!(name(&e), "c");
    let e = decouple(&[1.0], 1, &[1.0], &mut work[..1], &mut x).unwrap_err();
    assert_eq!(name(&e), "work");
    let e = decouple_u(&[1.0], 1, &[1.0], &[-1.0], &mut work, &mut x, &mut u).unwrap_err();
    assert_eq!(name(&e), "std_dev");
    let e = decouple_u(&[1.0], 1, &[1.0], &[f64::NAN], &mut work, &mut x, &mut u).unwrap_err();
    assert_eq!(name(&e), "std_dev");
    assert_eq!(
        name(&apodised_cap(-0.1_f64, 1.0, 0.5).unwrap_err()),
        "theta"
    );
    assert_eq!(name(&apodised_cap(4.0_f64, 1.0, 0.5).unwrap_err()), "theta");
    assert_eq!(
        name(&apodised_cap(0.5_f64, 0.0, 0.0).unwrap_err()),
        "radius"
    );
    assert_eq!(
        name(&apodised_cap(0.5_f64, 4.0, 0.5).unwrap_err()),
        "radius"
    );
    assert_eq!(name(&apodised_cap(0.5_f64, 1.0, 1.5).unwrap_err()), "width");
    assert_eq!(
        name(&apodised_cap(0.5_f64, 1.0, -0.5).unwrap_err()),
        "width"
    );
    let mut w = [0.0_f64; 3];
    let mut work = [0.0_f64; apodised_cap_work_len(2)];
    let e = apodised_cap_spectrum(1.0, 0.5, 2047, &mut work, &mut w).unwrap_err();
    assert_eq!(name(&e), "top");
    let e = apodised_cap_spectrum(1.0, 0.5, 2, &mut work, &mut w[..2]).unwrap_err();
    assert_eq!(name(&e), "out");
    let e = apodised_cap_spectrum(1.0, 0.5, 2, &mut work[..5], &mut w).unwrap_err();
    assert_eq!(name(&e), "work");
    let e = apodised_cap_spectrum(0.0, 0.0, 2, &mut work, &mut w).unwrap_err();
    assert_eq!(name(&e), "radius");
    assert_eq!(apodised_cap(0.2_f64, 1.0, 0.5).unwrap(), 1.0);
    assert_eq!(apodised_cap(1.0_f64, 1.0, 0.5).unwrap(), 0.0);
}

/// A small fixed-seed generator (xorshift64*) with normal values (Box-Muller).
#[cfg(test)]
struct Rng(u64);

#[cfg(test)]
impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let v = u32::try_from(self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32).unwrap();
        (f64::from(v) + 0.5) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * self.uniform().ln()).sqrt() * (2.0 * PI * self.uniform()).cos()
    }
}

#[test]
fn ensemble_returns_the_input_spectrum_within_five_sigma() {
    let (top, radius, width, runs) = (8, 1.2, 0.4, 600);
    let (rings, lon) = (48, 32);
    let grid = Grid {
        rings: Rings::GaussLegendre(rings),
        longitudes: lon,
    };
    let scratch_len = grid.scratch_len(top).unwrap();
    let mut z = vec![0.0_f64; rings];
    let mut wt = vec![0.0; rings];
    gauss_legendre_rings(&mut z, &mut wt).unwrap();
    let mask: Vec<f64> = z
        .iter()
        .map(|c| apodised_cap(c.acos(), radius, width).unwrap())
        .collect();
    // The model of the binned solve: the spectrum is constant inside each bin.
    let truth: Vec<f64> = (0..=top).map(|l| [1.0, 0.5, 0.25][l / 3]).collect();
    let edges = [0, 3, 6, 9];
    let nb = edges.len() - 1;
    let (mut sum, mut sum2) = (vec![0.0; nb], vec![0.0; nb]);
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let count = (top + 1) * (top + 2) / 2;
    let (mut map, mut scratch) = (vec![0.0; rings * lon], vec![0.0; scratch_len]);
    let mut back = vec![Complex::new(0.0, 0.0); count];
    let (mut pseudo, mut binned) = (vec![0.0; top + 1], vec![0.0; nb]);
    for _ in 0..runs {
        let mut alm = vec![Complex::new(0.0, 0.0); count];
        for (l, c) in truth.iter().enumerate() {
            for m in 0..=l {
                let s = c.sqrt();
                let i = coefficient_index(top, l, m).unwrap();
                alm[i] = if m == 0 {
                    Complex::new(s * rng.normal(), 0.0)
                } else {
                    let h = s * core::f64::consts::FRAC_1_SQRT_2;
                    Complex::new(h * rng.normal(), h * rng.normal())
                };
            }
        }
        synthesis(&alm, top, grid, &mut map, &mut scratch).unwrap();
        for (row, f) in map.chunks_mut(lon).zip(&mask) {
            for v in row.iter_mut() {
                *v *= f;
            }
        }
        analysis(&map, grid, top, &mut back, &mut scratch).unwrap();
        power_spectrum(&back, top, &mut pseudo).unwrap();
        bin_spectrum(&pseudo, &edges, &mut binned).unwrap();
        for (b, (s, s2)) in binned.iter().zip(sum.iter_mut().zip(sum2.iter_mut())) {
            *s += b;
            *s2 += b * b;
        }
    }
    let n = f64::from(runs);
    let mean: Vec<f64> = sum.iter().map(|s| s / n).collect();
    let sd: Vec<f64> = sum2
        .iter()
        .zip(&mean)
        .map(|(s2, m)| ((s2 / n - m * m) * n / (n - 1.0)).sqrt() / n.sqrt())
        .collect();
    let m = coupling(&cap_w(radius, width, 2 * top), top);
    let mut k = vec![0.0; nb * nb];
    bin_matrix(&m, top, &edges, &mut k).unwrap();
    let (mut work, mut x, mut u) = (
        vec![0.0; decouple_work_len(nb)],
        vec![0.0; nb],
        vec![0.0; nb],
    );
    decouple_u(&k, nb, &mean, &sd, &mut work, &mut x, &mut u).unwrap();
    let mut want = vec![0.0; nb];
    bin_spectrum(&truth, &edges, &mut want).unwrap();
    for b in 0..nb {
        let (xb, wb, ub) = (x[b], want[b], u[b]);
        assert!((xb - wb).abs() <= 5.0 * ub, "bin {b}: {xb} {wb} {ub}");
        assert!(ub < 0.1 * wb, "the ensemble is too small to test bin {b}");
    }
}
