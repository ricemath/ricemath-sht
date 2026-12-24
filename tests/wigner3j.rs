//! Wigner 3j symbols, Clebsch-Gordan coefficients and Gaunt coefficients: reference values from
//! `tests/fixtures/wigner.tsv` (made by `tools/oracle/gen_wigner.py`), sum rules and symmetry.
#[cfg(test)]
mod common;
use ricemath_sht::{
    Error, Float, clebsch_gordan, gaunt, wigner_3j, wigner_3j_all, wigner_3j_range,
};

/// The absolute tolerance for values of size at most 1 (f64 arithmetic inside).
#[cfg(test)]
const TOL: f64 = 1e-14;

#[cfg(test)]
fn ints(row: &common::Row) -> Vec<isize> {
    row.args.iter().map(|a| a.parse().unwrap()).collect()
}

#[cfg(test)]
fn deg(v: isize) -> usize {
    usize::try_from(v).unwrap()
}

#[cfg(test)]
fn tol<T: Float>() -> f64 {
    // f64 arithmetic gives TOL; f32 is limited by the rounding of the result.
    TOL.max(4.0 * T::EPSILON.to_f64())
}

#[cfg(test)]
fn exact_value(text: &str) -> f64 {
    let sign = if text.starts_with('-') { -1.0 } else { 1.0 };
    let (n, d) = text[1..].split_once('/').unwrap();
    sign * (n.parse::<f64>().unwrap() / d.parse::<f64>().unwrap()).sqrt()
}

#[cfg(test)]
fn symbol<T: Float>(a: &[isize]) -> T {
    wigner_3j(deg(a[0]), deg(a[1]), deg(a[2]), a[3], a[4], a[5]).unwrap()
}

#[cfg(test)]
fn exact_rows<T: Float>() {
    let rows = common::rows("w3j_exact");
    assert!(rows.len() > 150);
    for r in &rows {
        let got = symbol::<T>(&ints(r)).to_f64();
        let want = exact_value(r.value);
        assert!(
            (got - want).abs() <= tol::<T>(),
            "{:?}: {got} {want}",
            r.args
        );
    }
}

#[test]
fn exact_square_roots_of_rationals_f64() {
    exact_rows::<f64>();
}

#[test]
fn exact_square_roots_of_rationals_f32() {
    exact_rows::<f32>();
}

#[test]
fn single_values_up_to_degree_1000() {
    let rows = common::rows("w3j_big");
    assert!(rows.iter().any(|r| r.args[0] == "1000"));
    for r in &rows {
        let got: f64 = symbol(&ints(r));
        let want: f64 = r.value.parse().unwrap();
        assert!((got - want).abs() <= TOL, "{:?}: {got} {want}", r.args);
    }
}

#[test]
fn whole_families_match_the_reference_in_both_floats() {
    let rows = common::rows("w3j_all");
    for r in &rows {
        let a = ints(r);
        let want: Vec<f64> = common::list(r.value);
        let (jmin, count) = wigner_3j_range(deg(a[0]), deg(a[1]), a[2], a[3]).unwrap();
        assert_eq!(count, want.len(), "{:?}", r.args);
        let mut out = vec![0.0_f64; count];
        let first = wigner_3j_all(deg(a[0]), deg(a[1]), a[2], a[3], &mut out).unwrap();
        assert_eq!(first, jmin);
        let worst = out
            .iter()
            .zip(&want)
            .map(|(g, w)| (g - w).abs())
            .fold(0.0, f64::max);
        assert!(worst <= TOL, "{:?}: worst {worst}", r.args);
        let mut small = vec![0.0_f32; count];
        wigner_3j_all(deg(a[0]), deg(a[1]), a[2], a[3], &mut small).unwrap();
        let worst32 = small
            .iter()
            .zip(&want)
            .map(|(g, w)| (f64::from(*g) - w).abs())
            .fold(0.0, f64::max);
        assert!(worst32 <= tol::<f32>(), "{:?}: worst {worst32}", r.args);
    }
    assert!(
        rows.iter()
            .any(|r| r.args[0] == "1000" && r.args[1] == "1000")
    );
}

#[test]
fn clebsch_gordan_matches_the_reference() {
    for r in &common::rows("cg") {
        let a = ints(r);
        let got: f64 = clebsch_gordan(deg(a[0]), a[1], deg(a[2]), a[3], deg(a[4]), a[5]).unwrap();
        let want: f64 = r.value.parse().unwrap();
        assert!((got - want).abs() <= TOL, "{:?}: {got} {want}", r.args);
    }
}

#[test]
fn gaunt_matches_the_reference_in_both_floats() {
    for r in &common::rows("gaunt") {
        let a = ints(r);
        let want: f64 = r.value.parse().unwrap();
        let got: f64 = gaunt(deg(a[0]), deg(a[1]), deg(a[2]), a[3], a[4], a[5]).unwrap();
        assert!((got - want).abs() <= TOL, "{:?}: {got} {want}", r.args);
        let low: f32 = gaunt(deg(a[0]), deg(a[1]), deg(a[2]), a[3], a[4], a[5]).unwrap();
        assert!(
            (f64::from(low) - want).abs() <= tol::<f32>(),
            "{:?}",
            r.args
        );
    }
}

#[test]
fn orthogonality_over_third_degree_and_order() {
    // sum over j3 and m3 of (2 j3 + 1) (j1 j2 j3; m1 m2 m3) (j1 j2 j3; m1' m2' m3) = delta.
    let (j1, j2) = (9_usize, 6_usize);
    let mut sums = 0;
    for m1 in -9_isize..=9 {
        for m2 in -6_isize..=6 {
            let (jmin, count) = wigner_3j_range(j1, j2, m1, m2).unwrap();
            let mut f = vec![0.0_f64; count];
            wigner_3j_all(j1, j2, m1, m2, &mut f).unwrap();
            let norm: f64 = f
                .iter()
                .enumerate()
                .map(|(i, v)| (2.0 * (jmin + i) as f64 + 1.0) * v * v)
                .sum();
            assert!((norm - 1.0).abs() < 1e-13, "{m1} {m2}: {norm}");
            // The other pair with the same m3 and the same j3 range.
            let other = (m1 - 1, m2 + 1);
            if other.0.abs() <= 9 && other.1.abs() <= 6 {
                let (jo, co) = wigner_3j_range(j1, j2, other.0, other.1).unwrap();
                let mut g = vec![0.0_f64; co];
                wigner_3j_all(j1, j2, other.0, other.1, &mut g).unwrap();
                let mut dot = 0.0;
                for (i, v) in f.iter().enumerate() {
                    if let Some(w) = (jmin + i).checked_sub(jo).and_then(|k| g.get(k)) {
                        dot += (2.0 * (jmin + i) as f64 + 1.0) * v * w;
                    }
                }
                assert!(dot.abs() < 1e-13, "{m1} {m2}: {dot}");
                sums += 1;
            }
        }
    }
    assert!(sums > 100);
}

#[test]
fn orthogonality_over_the_orders() {
    // sum over m1, m2 of (2 j3 + 1) (j1 j2 j3; m1 m2 m3) (j1 j2 j3'; m1 m2 m3') = delta.
    let (j1, j2) = (7_usize, 5_usize);
    for m3 in [-3_isize, 0, 2] {
        let mut sum = [[0.0_f64; 13]; 13];
        for m1 in -7_isize..=7 {
            let m2 = -m1 - m3;
            if m2.abs() > 5 {
                continue;
            }
            for a in 3..=12_usize {
                for b in 3..=12_usize {
                    let x: f64 = wigner_3j(j1, j2, a, m1, m2, m3).unwrap();
                    let y: f64 = wigner_3j(j1, j2, b, m1, m2, m3).unwrap();
                    sum[a][b] += (2.0 * a as f64 + 1.0) * x * y;
                }
            }
        }
        for a in 3..=12_usize {
            for b in 3..=12_usize {
                let allowed = a >= m3.unsigned_abs();
                let want = if a == b && allowed { 1.0 } else { 0.0 };
                assert!(
                    (sum[a][b] - want).abs() < 1e-13,
                    "{m3} {a} {b}: {}",
                    sum[a][b]
                );
            }
        }
    }
}

#[test]
fn symmetry_under_exchange_of_columns_and_sign_of_orders() {
    let cases = [
        (4, 3, 5, 1, -3, 2),
        (6, 6, 4, 2, -5, 3),
        (10, 7, 9, -4, 1, 3),
        (8, 2, 8, 0, 2, -2),
    ];
    for (j1, j2, j3, m1, m2, m3) in cases {
        let base: f64 = wigner_3j(j1, j2, j3, m1, m2, m3).unwrap();
        assert!(base.abs() > 1e-6);
        let odd = if (j1 + j2 + j3) % 2 == 0 { 1.0 } else { -1.0 };
        let swaps = [
            wigner_3j::<f64>(j2, j1, j3, m2, m1, m3).unwrap(),
            wigner_3j::<f64>(j1, j3, j2, m1, m3, m2).unwrap(),
            wigner_3j::<f64>(j3, j2, j1, m3, m2, m1).unwrap(),
        ];
        for s in swaps {
            assert!((s - odd * base).abs() < 1e-13, "{j1} {j2} {j3}");
        }
        let cyc1: f64 = wigner_3j(j2, j3, j1, m2, m3, m1).unwrap();
        let cyc2: f64 = wigner_3j(j3, j1, j2, m3, m1, m2).unwrap();
        assert!((cyc1 - base).abs() < 1e-13 && (cyc2 - base).abs() < 1e-13);
        let flip: f64 = wigner_3j(j1, j2, j3, -m1, -m2, -m3).unwrap();
        assert!((flip - odd * base).abs() < 1e-13);
    }
}

#[test]
fn family_agrees_with_single_values() {
    for (j1, j2, m1, m2) in [
        (5_usize, 8_usize, 2_isize, -4_isize),
        (12, 12, 5, 5),
        (0, 7, 0, 3),
    ] {
        let (jmin, count) = wigner_3j_range(j1, j2, m1, m2).unwrap();
        let mut out = vec![0.0_f64; count];
        assert_eq!(wigner_3j_all(j1, j2, m1, m2, &mut out).unwrap(), jmin);
        for (i, v) in out.iter().enumerate() {
            let one: f64 = wigner_3j(j1, j2, jmin + i, m1, m2, -m1 - m2).unwrap();
            assert!((one - v).abs() < 1e-15);
        }
    }
}

#[test]
fn forbidden_combinations_are_zero() {
    let z = |v: Result<f64, Error>| assert_eq!(v.unwrap(), 0.0);
    z(wigner_3j(3, 3, 3, 1, 1, 1)); // orders do not sum to zero
    z(wigner_3j(2, 2, 5, 0, 0, 0)); // above the triangle
    z(wigner_3j(5, 2, 2, 0, 0, 0)); // below the triangle
    z(wigner_3j(2, 3, 2, 0, 0, 0)); // odd sum with all orders 0
    z(clebsch_gordan(1, 1, 1, 1, 1, 1)); // m1 + m2 != m
    z(clebsch_gordan(1, 0, 1, 0, 3, 0)); // j above the triangle
    z(gaunt(1, 1, 1, 0, 0, 0)); // odd l sum
    z(gaunt(2, 2, 2, 1, 1, 1)); // orders
    z(gaunt(1, 1, 4, 0, 0, 0)); // triangle
    // A family with no member: |m1 + m2| above j1 + j2.
    assert_eq!(wigner_3j_range(1, 1, 1, 1).unwrap(), (2, 1));
    let mut none: [f64; 0] = [];
    let (jmin, count) = wigner_3j_range(0, 0, 0, 0).unwrap();
    assert_eq!((jmin, count), (0, 1));
    assert!(wigner_3j_all(1, 1, 1, 1, &mut none).is_err());
}

#[test]
fn one_invalid_input_for_each_limited_argument() {
    fn name<T>(r: Result<T, Error>) -> &'static str {
        match r {
            Err(Error::InvalidInput { name, .. }) => name,
            Err(Error::Length { name, .. }) => name,
            _ => "ok",
        }
    }
    assert_eq!(name(wigner_3j::<f64>(1024, 1, 1, 0, 0, 0)), "j1");
    assert_eq!(name(wigner_3j::<f64>(1, 1024, 1, 0, 0, 0)), "j2");
    assert_eq!(name(wigner_3j::<f64>(1, 1, 2047, 0, 0, 0)), "j3");
    assert_eq!(name(wigner_3j::<f64>(1, 1, 1, 2, -1, -1)), "m1");
    assert_eq!(name(wigner_3j::<f64>(1, 1, 1, -1, 2, -1)), "m2");
    assert_eq!(name(wigner_3j::<f64>(1, 1, 1, 0, 0, 2)), "m3");
    assert_eq!(name(wigner_3j_range(1024, 1, 0, 0)), "j1");
    assert_eq!(name(wigner_3j_range(1, 1024, 0, 0)), "j2");
    assert_eq!(name(wigner_3j_range(1, 1, 2, 0)), "m1");
    assert_eq!(name(wigner_3j_range(1, 1, 0, -2)), "m2");
    let mut out = [0.0_f64; 2];
    assert_eq!(name(wigner_3j_all(1, 1, 0, 0, &mut out)), "out");
    assert_eq!(out, [0.0, 0.0]);
    assert_eq!(name(wigner_3j_all(1, 1, 5, 0, &mut out)), "m1");
    assert_eq!(name(clebsch_gordan::<f64>(1024, 0, 1, 0, 1, 0)), "j1");
    assert_eq!(name(clebsch_gordan::<f64>(1, 0, 1024, 0, 1, 0)), "j2");
    assert_eq!(name(clebsch_gordan::<f64>(1, 0, 1, 0, 2047, 0)), "j");
    assert_eq!(name(clebsch_gordan::<f64>(1, 2, 1, 0, 1, 2)), "m1");
    assert_eq!(name(clebsch_gordan::<f64>(1, 0, 1, 2, 1, 2)), "m2");
    assert_eq!(name(clebsch_gordan::<f64>(1, 0, 1, 0, 1, 2)), "m");
    assert_eq!(name(gaunt::<f64>(1024, 0, 0, 0, 0, 0)), "l1");
    assert_eq!(name(gaunt::<f64>(0, 1024, 0, 0, 0, 0)), "l2");
    assert_eq!(name(gaunt::<f64>(0, 0, 2047, 0, 0, 0)), "l3");
    assert_eq!(name(gaunt::<f64>(1, 1, 2, 2, 0, 0)), "m1");
    assert_eq!(name(gaunt::<f64>(1, 1, 2, 0, 2, 0)), "m2");
    assert_eq!(name(gaunt::<f64>(1, 1, 2, 0, 0, 3)), "m3");
}

#[test]
fn sum_rules_hold_at_the_largest_tested_degree() {
    let (j1, j2) = (1000_usize, 1000_usize);
    for (m1, m2) in [(0_isize, 0_isize), (400, -250), (-999, 3)] {
        let (jmin, count) = wigner_3j_range(j1, j2, m1, m2).unwrap();
        let mut f = vec![0.0_f64; count];
        wigner_3j_all(j1, j2, m1, m2, &mut f).unwrap();
        let norm: f64 = f
            .iter()
            .enumerate()
            .map(|(i, v)| (2.0 * (jmin + i) as f64 + 1.0) * v * v)
            .sum();
        assert!((norm - 1.0).abs() < 1e-12, "{m1} {m2}: {norm}");
        assert!(f.iter().all(|v| v.is_finite()));
    }
}

#[test]
fn odd_parity_symbols_with_zero_orders_are_exact_zeros() {
    let mut out = vec![0.0_f64; 41];
    let first = wigner_3j_all(20, 20, 0, 0, &mut out).unwrap();
    assert_eq!(first, 0);
    for (j3, v) in out.iter().enumerate() {
        assert_eq!(*v == 0.0, j3 % 2 == 1, "{j3}");
    }
}
